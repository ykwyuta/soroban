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
    pub a: u128,
    pub b: u128,
    pub op: Op,
}
impl Problem {
    pub fn answer(self) -> Option<u128> {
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
    fn digit(self) -> u128 {
        (if self.five { 5 } else { 0 }) + self.ones as u128
    }
}
pub const RODS: usize = 23;
pub const MAX_VALUE: u128 = 10u128.pow(RODS as u32) - 1;
const fn powers() -> [u128; RODS] {
    let mut p = [1; RODS];
    let mut i = RODS - 1;
    while i > 0 {
        p[i - 1] = p[i] * 10;
        i -= 1;
    }
    p
}
pub const POWERS: [u128; RODS] = powers();
pub const PLACES: [&str; RODS] = [
    "ひゃくがい",
    "じゅうがい",
    "がい",
    "せんけい",
    "ひゃくけい",
    "じゅうけい",
    "けい",
    "せんちょう",
    "ひゃくちょう",
    "じゅうちょう",
    "ちょう",
    "せんおく",
    "ひゃくおく",
    "じゅうおく",
    "おく",
    "せんまん",
    "ひゃくまん",
    "じゅうまん",
    "まん",
    "せん",
    "ひゃく",
    "じゅう",
    "いち",
];
pub fn max_for_digits(digits: usize) -> u128 {
    10u128.pow(digits.clamp(1, RODS) as u32) - 1
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Board(pub [Rod; RODS]);
impl Board {
    pub fn value(&self) -> u128 {
        self.0.iter().fold(0, |n, r| n * 10 + r.digit())
    }
    pub fn from_value(n: u128) -> Self {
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
fn set_steps(steps: &mut Vec<Step>, board: &mut Board, value: u128, context: &str) {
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
        Op::Mul => multiplication_steps(&mut steps, &mut board, p),
        Op::Div => {
            if lesson_rods(p) > 0 {
                division_steps(&mut steps, &mut board, p);
            } else {
                grouped_division_steps(&mut steps, &mut board, p);
            }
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
    paginate_steps(steps)
}
fn digits_of(n: u128) -> Vec<u128> {
    n.to_string()
        .bytes()
        .map(|b| u128::from(b - b'0'))
        .collect()
}
/// Rods a lesson needs. Soroban multiplication keeps the multiplicand on the
/// left while the product grows to its right, so it needs one spare rod.
/// Division keeps the dividend on the right while the quotient grows to its
/// left, ending len(b)+1 rods left of the ones rod.
pub fn lesson_rods(p: Problem) -> usize {
    let Some(answer) = p.answer() else {
        return 0;
    };
    let n = match p.op {
        Op::Mul => digits_of(p.a).len() + digits_of(p.b).len() + 1,
        Op::Div => digits_of(answer).len() + digits_of(p.b).len() + 1,
        _ => return 0,
    };
    if n <= RODS {
        n
    } else {
        0
    }
}
fn rod_name(offset: usize) -> String {
    if offset == 1 {
        "すぐ みぎの".into()
    } else {
        format!("みぎ {offset}つめの")
    }
}
/// Standard soroban multiplication: place the multiplicand, keep the
/// multiplier in mind, and work from the multiplicand's last digit. Each
/// digit is multiplied by the multiplier's digits from the left with the
/// times table; every two-digit product starts one rod further right, and
/// the finished multiplicand digit is cleared. The answer ends on the ones rod.
fn multiplication_steps(steps: &mut Vec<Step>, board: &mut Board, p: Problem) {
    let a = digits_of(p.a);
    let b = digits_of(p.b);
    let placed = lesson_rods(p) > 0;
    // The multiplicand's ones digit sits this many rods left of the ones rod.
    let shift = b.len() as u32 + 1;
    if placed {
        set_steps(
            steps,
            board,
            p.a * 10u128.pow(shift),
            &format!(
                "かけられる かず {} を ひだりがわに おくよ。かける かず {} は あたまで おぼえておこう。",
                p.a, p.b
            ),
        );
    } else {
        steps.push(Step {
            board: board.clone(),
            rod: None,
            bead: 0,
            text: format!(
                "{} と {} は あたまで おぼえて、くくの こたえだけを おいていくよ。",
                p.a, p.b
            ),
        });
    }
    for (i, &d) in a.iter().enumerate().rev() {
        // Power of ten of this multiplicand digit on the board.
        let power = (a.len() - 1 - i) as u32 + shift;
        if d == 0 {
            continue;
        }
        let place = if placed {
            PLACES[RODS - 1 - power as usize]
        } else {
            ""
        };
        let clear = |steps: &mut Vec<Step>, board: &mut Board| {
            debug_assert_eq!(
                board.0[RODS - 1 - power as usize].digit(),
                d,
                "a carry reached the multiplicand"
            );
            let n = board.value() - d * 10u128.pow(power);
            set_steps(
                steps,
                board,
                n,
                &format!("{place}のくらいの {d} は かけおわったので、はらって 0 に するよ。"),
            );
        };
        if placed {
            steps.push(Step {
                board: board.clone(),
                rod: None,
                bead: 0,
                text: if b.len() > 1 {
                    format!(
                        "{place}のくらいの {d} に、{} を ひだりの けたから じゅんに かけるよ。",
                        p.b
                    )
                } else {
                    format!("{place}のくらいの {d} に {} を かけるよ。", p.b)
                },
            });
        }
        for (j, &e) in b.iter().enumerate() {
            if e == 0 {
                continue;
            }
            let product = d * e;
            // Tens digit of the product goes j+1 rods right of the multiplicand digit.
            let ones_power = power - 2 - j as u32;
            let total = board.value() + product * 10u128.pow(ones_power);
            let text = if placed {
                format!(
                    "くくで {d}×{e}={product:02}。{d} の {} はりから {}・{} と 2けたで たすと {total}。",
                    rod_name(j + 1),
                    product / 10,
                    product % 10
                )
            } else {
                format!(
                    "くくで {d}×{e}={product}。いちの けたが {}のくらいに くるように たすと {total}。",
                    PLACES[RODS - 1 - ones_power as usize]
                )
            };
            set_steps(steps, board, total, &text);
        }
        // The k+len(b)+1 rods to the right always hold the partial product,
        // so no carry reaches this digit before it is cleared.
        if placed {
            clear(steps, board);
        }
    }
}
/// Standard soroban division: place the dividend, keep the divisor in mind,
/// and build the quotient to the left. Compare the leading digits with the
/// divisor: when they are as large, the quotient digit goes two rods left of
/// the leading digit, otherwise one. Times-table products of the quotient
/// digit and each divisor digit are then subtracted, starting one rod right
/// of the quotient digit.
fn division_steps(steps: &mut Vec<Step>, board: &mut Board, p: Problem) {
    let answer = p.answer().unwrap();
    let b = digits_of(p.b);
    let lb = b.len() as u32;
    set_steps(
        steps,
        board,
        p.a,
        &format!(
            "わられる かず {} を みぎはしに おくよ。わる かず {} は あたまで おぼえておこう。",
            p.a, p.b
        ),
    );
    let mut rest = p.a;
    let q_digits = digits_of(answer);
    for (i, &q) in q_digits.iter().enumerate() {
        let k = (q_digits.len() - 1 - i) as u32;
        if q == 0 {
            continue;
        }
        // The part of the remainder that the divisor goes into for this digit.
        let part = rest / 10u128.pow(k);
        let head_power = digits_of(rest).len() as u32 - 1;
        let head = rest / 10u128.pow(head_power + 1 - lb);
        let big = head >= p.b;
        let power = k + lb + 1;
        debug_assert_eq!(power, head_power + if big { 2 } else { 1 });
        let place = PLACES[RODS - 1 - power as usize];
        let total = board.value() + q * 10u128.pow(power);
        set_steps(
            steps,
            board,
            total,
            &format!(
                "あたまの {head} は {} {}ので、{} の {}に しょうを たてるよ。{part} の なかに {} は {q}こ。{place}のくらいに {q} を おこう。",
                p.b,
                if head == p.b {
                    "と おなじな"
                } else if big {
                    "より おおきい"
                } else {
                    "より ちいさい"
                },
                rest / 10u128.pow(head_power),
                if big { "2つ ひだり" } else { "すぐ ひだり" },
                p.b
            ),
        );
        for (j, &e) in b.iter().enumerate() {
            if e == 0 {
                continue;
            }
            let product = q * e;
            let amount = product * 10u128.pow(power - 2 - j as u32);
            rest -= amount;
            let after = board.value() - amount;
            set_steps(
                steps,
                board,
                after,
                &format!(
                    "くくで {q}×{e}={product:02}。{q} の {} はりから {}・{} を ひくと、のこりは {rest}。",
                    rod_name(j + 1),
                    product / 10,
                    product % 10
                ),
            );
        }
    }
    debug_assert_eq!(rest, 0);
    steps.push(Step {
        board: board.clone(),
        rod: None,
        bead: 0,
        text: format!(
            "のこりは 0。たてた {answer} が こたえ。わる かずが {lb}けた なので、こたえの いちのくらいは {}つ ひだりに できるよ。",
            lb + 1
        ),
    });
    set_steps(
        steps,
        board,
        answer,
        "よみやすいように、こたえを みぎはしへ うつそう。",
    );
}
/// Fallback for problems too long to place on the board: subtract the
/// divisor in place-value groups and then set the answer.
fn grouped_division_steps(steps: &mut Vec<Step>, board: &mut Board, p: Problem) {
    set_steps(
        steps,
        board,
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
                steps,
                board,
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
            set_steps(steps,board,rest,&format!("{place}のくらいで {groups}かいぶんを まとめるよ。{} × {groups} = {} を ひくと、のこりは {rest} だよ。",p.b,p.b*groups));
        }
    }
    set_steps(
        steps,
        board,
        p.answer().unwrap(),
        &format!(
            "{}かい とれたね。こたえの {} を おこう。",
            p.answer().unwrap(),
            p.answer().unwrap()
        ),
    );
}
pub(crate) fn paginate_steps(steps: Vec<Step>) -> Vec<Step> {
    let mut paged = Vec::new();
    for step in steps {
        let mut page = String::new();
        for token in step.text.split_inclusive(['。', ' ']) {
            let chars: Vec<char> = token.chars().collect();
            for chunk in chars.chunks(48) {
                if !page.is_empty() && page.chars().count() + chunk.len() > 48 {
                    paged.push(Step {
                        board: step.board.clone(),
                        rod: step.rod,
                        bead: step.bead,
                        text: std::mem::take(&mut page),
                    });
                }
                page.extend(chunk);
            }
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
/// Difficulty levels in the usual soroban order: single digits, carries and
/// borrows, then more digits. The last level fills the chosen rod count.
pub const LEVELS: [(&str, &str); 7] = [
    ("はじめの いっぽ", "こたえ 9まで"),
    ("くりあがり", "1けた・くく"),
    ("2けたと 1けた", ""),
    ("2けた どうし", ""),
    ("3けた", "かけざんは ×1けた"),
    ("4けた", "かけざんは 3けた×2けた"),
    ("けたいっぱい", ""),
];
/// The last level, whose numbers fill the selected rod count.
pub const FULL_LEVEL: u16 = LEVELS.len() as u16 - 1;
/// Rods a level's problems need, so the answer always fits on the board.
pub fn level_min_digits(level: u16) -> usize {
    match level {
        3 | 4 => 4,
        5 => 5,
        _ => 3,
    }
}
pub fn generate(op: Op, level: u16, mut seed: u32, digits: usize) -> Problem {
    let mut rand = |max: u128| {
        let mut bits = 0u128;
        for _ in 0..4 {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            bits = (bits << 32) | seed as u128;
        }
        bits % max
    };
    if level >= FULL_LEVEL {
        let cap = max_for_digits(digits);
        return match op {
            Op::Add => {
                let a = rand(cap);
                Problem {
                    a,
                    b: rand(cap - a + 1),
                    op,
                }
            }
            Op::Sub => {
                let a = rand(cap + 1);
                Problem {
                    a,
                    b: rand(a + 1),
                    op,
                }
            }
            Op::Mul => {
                let a = rand(max_for_digits(digits / 2)) + 1;
                let b = rand((cap / a).min(max_for_digits(digits - digits / 2))) + 1;
                Problem { a, b, op }
            }
            Op::Div => {
                let b = rand(max_for_digits(digits / 2)) + 1;
                let q = rand((cap / b).min(max_for_digits(digits - digits / 2))) + 1;
                Problem { a: b * q, b, op }
            }
        };
    }
    // Uniform integer in lo..=hi.
    let mut range = |lo: u128, hi: u128| lo + rand(hi - lo + 1);
    // A number with exactly n digits.
    let low = |n: u32| if n == 1 { 1 } else { 10u128.pow(n - 1) };
    let high = |n: u32| 10u128.pow(n) - 1;
    match op {
        Op::Add | Op::Sub => {
            let (a, b) = match level {
                // Answers up to 9; no carry or borrow beyond one rod.
                0 if op == Op::Add => {
                    let a = range(0, 9);
                    (a, range(0, 9 - a))
                }
                0 => {
                    let a = range(0, 9);
                    (a, range(0, a))
                }
                // Always carry into, or borrow from, the tens rod.
                1 if op == Op::Add => {
                    let a = range(2, 9);
                    (a, range(10 - a, 9))
                }
                1 => {
                    let a = range(10, 18);
                    (a, range(a - 9, 9))
                }
                _ => {
                    let (da, db) = match level {
                        2 => (2, 1),
                        3 => (2, 2),
                        4 => (3, 3),
                        _ => (4, 4),
                    };
                    let a = range(low(da), high(da));
                    let b = range(low(db), high(db));
                    if op == Op::Sub && b > a {
                        (b, a)
                    } else {
                        (a, b)
                    }
                }
            };
            Problem { a, b, op }
        }
        Op::Mul | Op::Div => {
            // For division these are the quotient and the divisor.
            let (x, y) = match level {
                0 => (range(1, 5), range(1, 5)),
                1 => (range(1, 9), range(1, 9)),
                2 if op == Op::Div => {
                    // Two-digit dividend divided by one digit.
                    let b = range(2, 9);
                    (range(10u128.div_ceil(b), 99 / b), b)
                }
                2 => (range(10, 99), range(2, 9)),
                3 if op == Op::Div => (range(2, 9), range(10, 99)),
                3 => (range(10, 99), range(10, 99)),
                4 if op == Op::Div => {
                    // Three-digit dividend divided by one digit.
                    let b = range(2, 9);
                    (range(100u128.div_ceil(b), 999 / b), b)
                }
                4 => (range(100, 999), range(2, 9)),
                _ if op == Op::Div => (range(10, 99), range(10, 99)),
                _ => (range(100, 999), range(10, 99)),
            };
            if op == Op::Mul {
                Problem { a: x, b: y, op }
            } else {
                Problem { a: x * y, b: y, op }
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod app;
#[cfg(target_arch = "wasm32")]
mod sound;
pub mod tutorial;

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
        b.touch(RODS - 1, 4);
        assert_eq!(b.value(), 4);
        b.touch(RODS - 1, 2);
        assert_eq!(b.value(), 1);
        b.touch(RODS - 1, 0);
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
            for level in 0..=FULL_LEVEL {
                for seed in 1..=500 {
                    let p = generate(op, level, seed, 7);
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
    fn configurable_digits_are_exact() {
        for digits in 3..=RODS {
            let cap = max_for_digits(digits);
            assert_eq!(Board::from_value(cap).value(), cap);
            for op in [Op::Add, Op::Sub, Op::Mul, Op::Div] {
                for seed in 1..=20 {
                    let p = generate(op, FULL_LEVEL, seed, digits);
                    assert!(p.a <= cap && p.b <= cap);
                    assert!(p.answer().unwrap() <= cap);
                }
            }
        }
        let p = Problem {
            a: MAX_VALUE - 1,
            b: 1,
            op: Op::Add,
        };
        assert_eq!(p.answer(), Some(MAX_VALUE));
        assert_eq!(lesson(p).last().unwrap().board.value(), MAX_VALUE);
        let p = Problem {
            a: 10u128.pow(22),
            b: 1,
            op: Op::Sub,
        };
        assert_eq!(lesson(p).last().unwrap().board.value(), p.a - 1);
        assert!(Problem {
            a: MAX_VALUE,
            b: 1,
            op: Op::Add
        }
        .answer()
        .is_none());
        assert!(Problem {
            a: MAX_VALUE,
            b: MAX_VALUE,
            op: Op::Mul
        }
        .answer()
        .is_none());
    }
    #[test]
    fn soroban_multiplication() {
        // Exhaustive small cases plus large ones; debug assertions check that
        // no carry ever lands on a multiplicand digit before it is cleared.
        let mut cases: Vec<(u128, u128)> = Vec::new();
        for a in 0..=120 {
            for b in 0..=120 {
                cases.push((a, b));
            }
        }
        cases.extend([
            (999, 999),
            (9999, 99),
            (12345, 678),
            (99999999999, 99999999999),
            (123456789012, 98765432109),
            (10u128.pow(22), 9),
        ]);
        for (a, b) in cases {
            let p = Problem { a, b, op: Op::Mul };
            if p.answer().is_none() {
                continue;
            }
            let steps = lesson(p);
            assert_eq!(steps.last().unwrap().board.value(), a * b, "{a}×{b}");
            if lesson_rods(p) > 0 {
                // The multiplicand is placed so that the product ends on the ones rod.
                assert!(steps
                    .iter()
                    .any(|s| s.board.value() == a * 10u128.pow(b.to_string().len() as u32 + 1)));
            }
        }
        let text: String = lesson(Problem {
            a: 23,
            b: 4,
            op: Op::Mul,
        })
        .iter()
        .map(|s| s.text.as_str())
        .collect();
        assert!(text.contains("くくで 3×4=12"), "{text}");
        assert!(!text.contains("かい たす"));
    }
    #[test]
    fn soroban_division() {
        // Debug assertions check the quotient-placement rule and that the
        // remainder reaches zero; every lesson ends on the answer.
        let mut cases: Vec<(u128, u128)> = Vec::new();
        for b in 1..=120 {
            for q in 0..=120 {
                cases.push((b * q, b));
            }
        }
        cases.extend([
            (998001, 999),
            (9999999, 9999999),
            (1000000, 1),
            (99999999980000000001, 9999999999),
            (12345678901234567890, 5),
        ]);
        for (a, b) in cases {
            let p = Problem { a, b, op: Op::Div };
            let answer = p.answer().unwrap();
            let steps = lesson(p);
            assert_eq!(steps.last().unwrap().board.value(), answer, "{a}÷{b}");
            if lesson_rods(p) > 0 {
                // The quotient forms len(b)+1 rods left of the ones rod.
                let shifted = answer * 10u128.pow(b.to_string().len() as u32 + 1);
                assert!(steps.iter().any(|s| s.board.value() == shifted), "{a}÷{b}");
            }
        }
        let text: String = lesson(Problem {
            a: 12,
            b: 4,
            op: Op::Div,
        })
        .iter()
        .map(|s| s.text.as_str())
        .collect();
        assert!(text.contains("すぐ ひだり"), "{text}");
        assert!(text.contains("くくで 3×4=12"), "{text}");
        assert!(!text.contains("ずつ とる"));
    }
    #[test]
    fn levels_grow_step_by_step() {
        let len = |n: u128| n.to_string().len();
        for level in 0..FULL_LEVEL {
            let cap = max_for_digits(level_min_digits(level));
            for op in [Op::Add, Op::Sub, Op::Mul, Op::Div] {
                for seed in 1..=2000 {
                    let p = generate(op, level, seed, 3);
                    let answer = p.answer().unwrap_or_else(|| panic!("{p:?}"));
                    assert!(p.a <= cap && p.b <= cap && answer <= cap, "{level} {p:?}");
                    let q = if op == Op::Div { answer } else { p.a };
                    match (level, op) {
                        (0, Op::Add | Op::Sub) => assert!(p.a.max(answer) <= 9),
                        (1, Op::Add) => assert!(p.a <= 9 && p.b <= 9 && answer >= 10),
                        (1, Op::Sub) => assert!(p.a >= 10 && p.b <= 9 && answer <= 9),
                        (0, _) => assert!(q <= 5 && p.b >= 1 && p.b <= 5),
                        (1, _) => assert!(q <= 9 && p.b >= 1 && p.b <= 9),
                        (2, Op::Div) => assert!(len(p.a) == 2 && len(p.b) == 1),
                        (3, Op::Div) => assert!(len(p.b) == 2 && len(answer) == 1),
                        (4, Op::Div) => assert!(len(p.a) == 3 && len(p.b) == 1),
                        (5, Op::Div) => assert!(len(answer) == 2 && len(p.b) == 2),
                        (_, Op::Sub) => {
                            let d = [0, 0, 2, 2, 3, 4][level as usize];
                            assert!(len(p.a) == d && answer <= p.a);
                        }
                        _ => {
                            let (da, db) =
                                [(0, 0), (0, 0), (2, 1), (2, 2), (3, 1), (3, 2)][level as usize];
                            let (da, db) = if op == Op::Add && level >= 4 {
                                (level as usize - 1, level as usize - 1)
                            } else {
                                (da, db)
                            };
                            assert_eq!((len(p.a), len(p.b)), (da, db), "{level} {p:?}");
                        }
                    }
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
