#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Op {
    Add,
    Sub,
    Mul,
    Div,
}
impl Op {
    pub fn symbol(self) -> &'static str {
        match self {
            Self::Add => "+",
            Self::Sub => "−",
            Self::Mul => "×",
            Self::Div => "÷",
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Add => "たしざん",
            Self::Sub => "ひきざん",
            Self::Mul => "かけざん",
            Self::Div => "わりざん",
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Problem {
    pub a: u32,
    pub b: u32,
    pub op: Op,
}
impl Problem {
    pub fn answer(self) -> Option<u32> {
        if self.a > MAX_VALUE || self.b > MAX_VALUE {
            return None;
        }
        let n = match self.op {
            Op::Add => self.a.checked_add(self.b)?,
            Op::Sub => self.a.checked_sub(self.b)?,
            Op::Mul => self.a.checked_mul(self.b)?,
            Op::Div => {
                if self.b == 0 || self.a % self.b != 0 {
                    return None;
                }
                self.a / self.b
            }
        };
        (n <= MAX_VALUE).then_some(n)
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rod {
    pub five: bool,
    pub ones: u8,
}
impl Rod {
    fn digit(self) -> u32 {
        (if self.five { 5 } else { 0 }) + self.ones as u32
    }
}
pub const RODS: usize = 7;
pub const MAX_VALUE: u32 = 9_999_999;
pub const POWERS: [u32; RODS] = [1_000_000, 100_000, 10_000, 1_000, 100, 10, 1];
pub const PLACES: [&str; RODS] = [
    "ひゃくまん",
    "じゅうまん",
    "いちまん",
    "せん",
    "ひゃく",
    "じゅう",
    "いち",
];
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Board(pub [Rod; RODS]);
impl Board {
    pub fn value(&self) -> u32 {
        self.0.iter().fold(0, |n, r| n * 10 + r.digit())
    }
    pub fn from_value(n: u32) -> Self {
        let mut b = Self::default();
        for (i, p) in POWERS.iter().enumerate() {
            let d = n / p % 10;
            b.0[i] = Rod {
                five: d >= 5,
                ones: (d % 5) as u8,
            };
        }
        b
    }
    pub fn touch(&mut self, rod: usize, bead: usize) {
        if rod >= RODS || bead > 4 {
            return;
        }
        let r = &mut self.0[rod];
        if bead == 0 {
            r.five = !r.five;
        } else {
            r.ones = if bead as u8 <= r.ones {
                bead as u8 - 1
            } else {
                bead as u8
            };
        }
    }
}
#[derive(Clone, Debug)]
pub struct Step {
    pub board: Board,
    pub rod: Option<usize>,
    pub bead: usize,
    pub text: String,
}
fn set_steps(steps: &mut Vec<Step>, board: &mut Board, value: u32, context: &str) {
    steps.push(Step {
        board: board.clone(),
        rod: None,
        bead: 0,
        text: context.into(),
    });
    let goal = Board::from_value(value);
    for i in (0..RODS).rev() {
        let place = PLACES[i];
        if board.0[i].five != goal.0[i].five {
            board.0[i].five = goal.0[i].five;
            steps.push(Step {
                board: board.clone(),
                rod: Some(i),
                bead: 0,
                text: format!(
                    "{place}のくらい。うえの 5 のたまを、{}。",
                    if goal.0[i].five {
                        "ひとさしゆびで はりに ちかづけよう"
                    } else {
                        "ひとさしゆびで はりから はなそう"
                    }
                ),
            });
        }
        if board.0[i].ones != goal.0[i].ones {
            let up = goal.0[i].ones > board.0[i].ones;
            let bead = if up {
                goal.0[i].ones as usize
            } else {
                goal.0[i].ones as usize + 1
            };
            board.0[i].ones = goal.0[i].ones;
            steps.push(Step {
                board: board.clone(),
                rod: Some(i),
                bead,
                text: format!(
                    "{place}のくらい。したのたまを {}こに。{}。",
                    goal.0[i].ones,
                    if up {
                        "おやゆびで おしあげよう"
                    } else {
                        "ひとさしゆびで さげよう"
                    }
                ),
            });
        }
    }
}
pub fn lesson(p: Problem) -> Vec<Step> {
    let mut steps = Vec::new();
    let mut board = Board::default();
    if p.answer().is_none() {
        return steps;
    }
    steps.push(Step {
        board: board.clone(),
        rod: None,
        bead: 0,
        text: "まずは ぜんぶのたまを はりから はなして、0 にするよ。".into(),
    });
    match p.op {
        Op::Add | Op::Sub => {
            set_steps(
                &mut steps,
                &mut board,
                p.a,
                &format!("さいしょに {} を おこう。", p.a),
            );
            for (place, unit) in PLACES.iter().zip(POWERS).rev() {
                let amount = p.b / unit % 10 * unit;
                if amount == 0 {
                    continue;
                }
                let n = if p.op == Op::Add {
                    board.value() + amount
                } else {
                    board.value() - amount
                };
                let before = board.value();
                let carry = before / (unit * 10) != n / (unit * 10);
                let five = (before / unit % 10 >= 5) != (n / unit % 10 >= 5);
                let exchange = if carry {
                    "10 のまとまりを となりのくらいと こうかんするよ。"
                } else if five {
                    "5 のたまと 1 のたまを いれかえるよ。"
                } else {
                    "はりに ついたたまを かぞえよう。"
                };
                set_steps(
                    &mut steps,
                    &mut board,
                    n,
                    &format!(
                        "{place}のくらいから {} を{}。{exchange} うごかしおわると {n} だよ。",
                        amount,
                        if p.op == Op::Add {
                            "たすよ"
                        } else {
                            "ひくよ"
                        }
                    ),
                );
            }
        }
        Op::Mul => {
            if p.b <= 9 {
                for i in 1..=p.b {
                    set_steps(
                        &mut steps,
                        &mut board,
                        p.a * i,
                        &format!(
                            "{} を {}かい たすよ。いまは {}かいめ。つぎは {} になるよ。",
                            p.a,
                            p.b,
                            i,
                            p.a * i
                        ),
                    );
                }
            } else {
                for (place, unit) in PLACES.iter().zip(POWERS).rev() {
                    let digit = p.b / unit % 10;
                    if digit == 0 {
                        continue;
                    }
                    let partial = p.a * (digit * unit);
                    let total = board.value() + partial;
                    set_steps(&mut steps,&mut board,total,&format!("かけるかずを くらいごとに わけるよ。{place}のくらいは {}。{} × {} = {partial} を たすと {total} だよ。",digit*unit,p.a,digit*unit));
                }
            }
        }
        Op::Div => {
            set_steps(
                &mut steps,
                &mut board,
                p.a,
                &format!(
                    "{} を おこう。{}ずつ とって、なんかい とれるか かぞえるよ。",
                    p.a, p.b
                ),
            );
            let answer = p.answer().unwrap();
            if answer <= 9 {
                for i in 1..=answer {
                    set_steps(
                        &mut steps,
                        &mut board,
                        p.a - p.b * i,
                        &format!(
                            "{}ずつ とるよ。{}かいめ。のこりは {}。",
                            p.b,
                            i,
                            p.a - p.b * i
                        ),
                    );
                }
            } else {
                for (place, unit) in PLACES.iter().zip(POWERS) {
                    let groups = (answer / unit % 10) * unit;
                    if groups == 0 {
                        continue;
                    }
                    let rest = board.value() - p.b * groups;
                    set_steps(&mut steps,&mut board,rest,&format!("{place}のくらいで {groups}かいぶんを まとめるよ。{} × {groups} = {} を ひくと、のこりは {rest} だよ。",p.b,p.b*groups));
                }
            }
            set_steps(
                &mut steps,
                &mut board,
                p.answer().unwrap(),
                &format!(
                    "{}かい とれたね。こたえの {} を おこう。",
                    p.answer().unwrap(),
                    p.answer().unwrap()
                ),
            );
        }
    }
    steps.push(Step {
        board,
        rod: None,
        bead: 0,
        text: format!(
            "できた！ {} {} {} = {}。つぎは じぶんで やってみよう。",
            p.a,
            p.op.symbol(),
            p.b,
            p.answer().unwrap()
        ),
    });
    // Keep every instruction readable in the fixed landscape pane without scrolling.
    let mut paged = Vec::new();
    for step in steps {
        let mut page = String::new();
        for sentence in step.text.split_inclusive('。') {
            if !page.is_empty() && page.chars().count() + sentence.chars().count() > 64 {
                paged.push(Step {
                    board: step.board.clone(),
                    rod: step.rod,
                    bead: step.bead,
                    text: std::mem::take(&mut page),
                });
            }
            page.push_str(sentence);
        }
        if !page.is_empty() {
            paged.push(Step {
                board: step.board,
                rod: step.rod,
                bead: step.bead,
                text: page,
            });
        }
    }
    paged
}
pub fn generate(op: Op, level: u16, mut seed: u32) -> Problem {
    let mut rand = |max: u32| {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed % max
    };
    if level == 2 {
        return match op {
            Op::Add => {
                let a = rand(MAX_VALUE / 2) + 1000;
                Problem {
                    a,
                    b: rand(MAX_VALUE - a + 1),
                    op,
                }
            }
            Op::Sub => {
                let a = rand(MAX_VALUE - 1000) + 1000;
                Problem {
                    a,
                    b: rand(a + 1),
                    op,
                }
            }
            Op::Mul => Problem {
                a: rand(9000) + 1000,
                b: rand(999) + 1,
                op,
            },
            Op::Div => {
                let b = rand(999) + 1;
                Problem {
                    a: (rand(9000) + 1000) * b,
                    b,
                    op,
                }
            }
        };
    }
    match op {
        Op::Add => {
            let max = if level == 0 { 10 } else { 99 };
            let a = rand(max);
            Problem {
                a,
                b: rand(max - a + 1),
                op,
            }
        }
        Op::Sub => {
            let a = rand(if level == 0 { 11 } else { 100 });
            Problem {
                a,
                b: rand(a + 1),
                op,
            }
        }
        Op::Mul => Problem {
            a: rand(if level == 0 { 5 } else { 9 }) + 1,
            b: rand(if level == 0 { 5 } else { 9 }) + 1,
            op,
        },
        Op::Div => {
            let b = rand(if level == 0 { 5 } else { 9 }) + 1;
            Problem {
                a: (rand(if level == 0 { 5 } else { 9 }) + 1) * b,
                b,
                op,
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod app;
#[cfg(target_arch = "wasm32")]
mod sound;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_board_value_roundtrips() {
        for n in 0..=999 {
            assert_eq!(Board::from_value(n).value(), n);
        }
    }
    #[test]
    fn beads_move_in_groups() {
        let mut b = Board::default();
        b.touch(6, 4);
        assert_eq!(b.value(), 4);
        b.touch(6, 2);
        assert_eq!(b.value(), 1);
        b.touch(6, 0);
        assert_eq!(b.value(), 6);
    }
    #[test]
    fn invalid_answers_rejected() {
        for p in [
            Problem {
                a: 1,
                b: 2,
                op: Op::Sub,
            },
            Problem {
                a: 1,
                b: 0,
                op: Op::Div,
            },
            Problem {
                a: 5,
                b: 2,
                op: Op::Div,
            },
            Problem {
                a: MAX_VALUE,
                b: 1,
                op: Op::Add,
            },
        ] {
            assert!(p.answer().is_none());
        }
    }
    #[test]
    fn generated_lessons_end_at_answer() {
        for op in [Op::Add, Op::Sub, Op::Mul, Op::Div] {
            for level in 0..=2 {
                for seed in 1..=500 {
                    let p = generate(op, level, seed);
                    assert_eq!(lesson(p).last().unwrap().board.value(), p.answer().unwrap());
                }
            }
        }
    }
    #[test]
    fn large_values_and_bounded_lessons() {
        for n in [1000, 9999, 1234567, MAX_VALUE] {
            assert_eq!(Board::from_value(n).value(), n);
        }
        for (a, b, op) in [
            (9999998, 1, Op::Add),
            (1000000, 1, Op::Sub),
            (12345, 678, Op::Mul),
            (9999999, 1, Op::Div),
            (9999999, 9999999, Op::Div),
        ] {
            let p = Problem { a, b, op };
            let steps = lesson(p);
            assert_eq!(steps.last().unwrap().board.value(), p.answer().unwrap());
            assert!(steps.len() < 150, "large lessons must remain practical");
        }
        assert!(Problem {
            a: MAX_VALUE,
            b: MAX_VALUE,
            op: Op::Mul
        }
        .answer()
        .is_none());
    }
    #[test]
    fn carries_and_borrows() {
        for (a, b, op) in [
            (8, 7, Op::Add),
            (99, 1, Op::Add),
            (10, 6, Op::Sub),
            (100, 99, Op::Sub),
        ] {
            let p = Problem { a, b, op };
            assert_eq!(lesson(p).last().unwrap().board.value(), p.answer().unwrap());
        }
    }
}
