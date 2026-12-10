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
    pub a: u16,
    pub b: u16,
    pub op: Op,
}
impl Problem {
    pub fn answer(self) -> Option<u16> {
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
        (n <= 999).then_some(n)
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rod {
    pub five: bool,
    pub ones: u8,
}
impl Rod {
    fn digit(self) -> u16 {
        (if self.five { 5 } else { 0 }) + self.ones as u16
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Board(pub [Rod; 3]);
impl Board {
    pub fn value(&self) -> u16 {
        self.0.iter().fold(0, |n, r| n * 10 + r.digit())
    }
    pub fn from_value(n: u16) -> Self {
        let mut b = Self::default();
        for (i, p) in [100, 10, 1].iter().enumerate() {
            let d = n / p % 10;
            b.0[i] = Rod {
                five: d >= 5,
                ones: (d % 5) as u8,
            };
        }
        b
    }
    pub fn touch(&mut self, rod: usize, bead: usize) {
        if rod >= 3 || bead > 4 {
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
fn set_steps(steps: &mut Vec<Step>, board: &mut Board, value: u16, context: &str) {
    steps.push(Step {
        board: board.clone(),
        rod: None,
        bead: 0,
        text: context.into(),
    });
    let goal = Board::from_value(value);
    for i in (0..3).rev() {
        let place = ["ひゃく", "じゅう", "いち"][i];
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
            for (place, unit) in [("いち", 1), ("じゅう", 10), ("ひゃく", 100)] {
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
            for i in 1..=p.answer().unwrap() {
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
    steps
}
pub fn generate(op: Op, level: u16, mut seed: u32) -> Problem {
    let mut rand = |max: u16| {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        (seed % max as u32) as u16
    };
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
        b.touch(2, 4);
        assert_eq!(b.value(), 4);
        b.touch(2, 2);
        assert_eq!(b.value(), 1);
        b.touch(2, 0);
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
                a: 999,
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
            for level in 0..=1 {
                for seed in 1..=500 {
                    let p = generate(op, level, seed);
                    assert_eq!(lesson(p).last().unwrap().board.value(), p.answer().unwrap());
                }
            }
        }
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
