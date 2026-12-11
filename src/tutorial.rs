//! Small, deliberate examples: each bead move illustrates an arithmetic idea.
use crate::{paginate_steps, Board, Op, Problem, Step, RODS};
pub const COURSES: [(&str, &str); 8] = [
    ("たまを よもう", "0・1・5・6 の あらわしかた"),
    ("くらいを しろう", "ひとつ ひだりは 10ばい"),
    ("たしざん", "たすと たまが ふえるよ"),
    ("5の まとまり", "3 は 5 より 2 すくない"),
    ("10の まとまり", "くりあがりを かんがえよう"),
    ("ひきざん", "5や10を つかって ひこう"),
    ("かけざん", "くくで かけて みぎに おく"),
    ("わりざん", "しょうを たてて くくで ひく"),
];
pub fn exercise(course: usize) -> Problem {
    let (a, b, op) = match course {
        0 => (5, 1, Op::Add),
        1 => (9, 1, Op::Add),
        2 => (2, 1, Op::Add),
        3 => (4, 3, Op::Add),
        4 => (8, 4, Op::Add),
        5 => (12, 4, Op::Sub),
        6 => (3, 2, Op::Mul),
        _ => (6, 2, Op::Div),
    };
    Problem { a, b, op }
}
pub fn steps(course: usize) -> Vec<Step> {
    if course >= COURSES.len() {
        return vec![];
    }
    let one = RODS - 1;
    let ten = RODS - 2;
    let hundred = RODS - 3;
    let mut s = Vec::new();
    let mut add = |value, rod, bead, text: &str| {
        s.push(Step {
            board: Board::from_value(value),
            rod,
            bead,
            text: text.into(),
        })
    };
    add(
        0,
        None,
        0,
        "まんなかの はりに ついた たまだけを かぞえるよ。はなれた たまは かぞえないよ。",
    );
    match course {
        0 => {
            add(
                1,
                Some(one),
                1,
                "したの たまは ひとつで1。おやゆびで はりへ あげると、1だよ。",
            );
            add(
                0,
                Some(one),
                1,
                "したへ もどすと、0。たまが あっても、はりから はなれると0だよ。",
            );
            add(
                5,
                Some(one),
                0,
                "うえの たまは ひとつで5。ひとさしゆびで はりへ さげよう。",
            );
            add(
                6,
                Some(one),
                1,
                "5と1を あわせると6。うえの5と したの1を かぞえるんだよ。",
            );
            add(
                9,
                Some(one),
                4,
                "5と4で9。この くらいで あらわせるのは0から9まで。",
            );
            add(
                6,
                Some(one),
                2,
                "できた！ 5と1の6に もどしたよ。つぎは5+1を じぶんで やってみよう。",
            );
        }
        1 => {
            add(5, Some(one), 0, "いちの くらいに、まず5を おくよ。");
            add(9, Some(one), 4, "5と4で9。あと1を たしたら、10になるね。");
            add(
                4,
                Some(one),
                0,
                "10こは ひとつ ひだりへ こうかんするよ。いちの たまを もどそう。",
            );
            add(
                0,
                Some(one),
                1,
                "したの たまも もどすよ。まだ こうかんの とちゅうだよ。",
            );
            add(
                10,
                Some(ten),
                1,
                "じゅうの くらいに1を おくと10。ひとつ ひだりは10ばいになるよ。",
            );
            add(
                12,
                Some(one),
                2,
                "10と2で12。くらいを わけると、10より おおきな かずも あらわせるよ。",
            );
            add(
                10,
                Some(one),
                1,
                "できた！ 9+1=10を、じぶんでも やってみよう。",
            );
        }
        2 => {
            add(
                2,
                Some(one),
                2,
                "2+1を かんがえよう。さいしょに2を おくよ。",
            );
            add(
                3,
                Some(one),
                3,
                "たすことは、かずを ふやすこと。もう1この たまを はりへ あげよう。",
            );
            add(3, None, 0, "できた！ はりに ついた たまは3こ。2+1=3だね。");
        }
        3 => {
            add(
                4,
                Some(one),
                4,
                "4+3を かんがえよう。4を おくと、したの たまが たりないね。",
            );
            add(
                4,
                None,
                0,
                "3は5より2すくない。5を たしてから2を ひけば、3を たしたことになるよ。",
            );
            add(
                9,
                Some(one),
                0,
                "まず、うえの5を たすよ。いまは4+5=9。まだ とちゅうだよ。",
            );
            add(
                7,
                Some(one),
                3,
                "つぎに、したの2こを もどすよ。5を たして2を ひいたから、3ふえたね。",
            );
            add(
                7,
                None,
                0,
                "できた！ 4+3=7。5の まとまりを つかうと、たまが たりなくても たせるよ。",
            );
        }
        4 => {
            add(5, Some(one), 0, "8+4を かんがえよう。まず5を おくよ。");
            add(
                8,
                Some(one),
                3,
                "5と3で8。いちの くらいに4を たすには、10の まとまりを つかうよ。",
            );
            add(8, None, 0, "4は10より6すくない。6を ひいて、10を たそう。");
            add(3, Some(one), 0, "6を ひくために、まず5を もどすよ。8-5=3。");
            add(2, Some(one), 3, "もう1こ もどすと2。これで6を ひけたよ。");
            add(
                12,
                Some(ten),
                1,
                "じゅうの くらいに1を たすと12。ひだりの1は10だよ。",
            );
            add(
                12,
                None,
                0,
                "できた！ 8+4=12。6を ひいて10を たすと、4ふえるんだね。",
            );
        }
        5 => {
            add(
                5,
                Some(one),
                0,
                "ひくことは、かずを へらすこと。まず7-3を かんがえるよ。",
            );
            add(
                7,
                Some(one),
                2,
                "5と2で7。したに3この たまが ないときは、5を つかおう。",
            );
            add(2, Some(one), 0, "3は5より2すくない。まず5を ひくよ。");
            add(
                4,
                Some(one),
                4,
                "2を もどすと4。5を ひいて2を たすと、3へったね。",
            );
            add(0, Some(one), 1, "つぎは12-4。いったん0に もどそう。");
            add(10, Some(ten), 1, "じゅうの くらいに1を おくよ。");
            add(
                12,
                Some(one),
                2,
                "いちの くらいに2を おくと12。4は10より6すくないね。",
            );
            add(
                2,
                Some(ten),
                1,
                "まず10を ひくよ。いまは2。あとで6を もどそう。",
            );
            add(7, Some(one), 0, "6を もどすために、まず5を たすよ。");
            add(
                8,
                Some(one),
                3,
                "もう1を たして8。できた！ 10を ひいて6を もどすと、4へるよ。",
            );
        }
        6 => {
            add(
                300,
                Some(hundred),
                3,
                "3×2を そろばんの やりかたで。かけられる かず 3を ひだりの ひゃくの くらいに おくよ。",
            );
            add(
                300,
                None,
                0,
                "かける かず 2は おかずに、あたまで おぼえておくよ。",
            );
            add(
                300,
                None,
                0,
                "くくで 3×2=6。こたえは 2けたの 0・6と かんがえて、3の すぐ みぎから おくよ。",
            );
            add(
                300,
                None,
                0,
                "すぐ みぎの じゅうの くらいは 0。たまは うごかさないよ。",
            );
            add(
                305,
                Some(one),
                0,
                "つぎの いちの くらいに 6。まず うえの 5を さげよう。",
            );
            add(306, Some(one), 1, "したの 1を あげると 6。");
            add(
                6,
                Some(hundred),
                1,
                "かけおわった 3は はらうよ。したの たまを ぜんぶ さげよう。",
            );
            add(
                6,
                None,
                0,
                "できた！ 3×2=6。くくで かけて、すぐ みぎから こたえを おくのが そろばんの かけざんだよ。",
            );
        }
        _ => {
            add(
                5,
                Some(one),
                0,
                "6÷2を そろばんの やりかたで。わられる かず 6を いちの くらいに おくよ。まず 5。",
            );
            add(
                6,
                Some(one),
                1,
                "したの 1を あげて 6。わる かず 2は おかずに、あたまで おぼえておくよ。",
            );
            add(
                6,
                None,
                0,
                "6は 2より おおきいので、しょう（こたえ）は 6の 2つ ひだりに たてるよ。",
            );
            add(
                306,
                Some(hundred),
                3,
                "6の なかに 2は 3こ。ひゃくの くらいに しょう 3を おこう。",
            );
            add(
                306,
                None,
                0,
                "くくで 3×2=6。2けたの 0・6と かんがえて、3の すぐ みぎから ひくよ。",
            );
            add(
                301,
                Some(one),
                0,
                "じゅうの くらいは 0。いちの くらいから 6を ひくよ。まず うえの 5を あげよう。",
            );
            add(300, Some(one), 1, "したの 1も さげると 0。のこりは 0だね。");
            add(
                300,
                None,
                0,
                "たてた 3が こたえ。こたえは わられる かずより 2つ ひだりに できるよ。",
            );
            add(
                303,
                Some(one),
                3,
                "よみやすいように みぎはしへ うつそう。いちの くらいに 3。",
            );
            add(
                3,
                Some(hundred),
                1,
                "ひゃくの 3を はらうよ。できた！ 6÷2=3。しょうを たてて くくで ひくのが わりざんだよ。",
            );
        }
    }
    paginate_steps(s)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_course_has_a_complete_example() {
        for c in 0..COURSES.len() {
            let steps = steps(c);
            assert_eq!(steps[0].board.value(), 0);
            assert_eq!(
                steps.last().unwrap().board.value(),
                exercise(c).answer().unwrap()
            );
            for s in &steps {
                assert!(s.text.chars().count() <= 48);
                assert!(s.rod.is_none_or(|r| r < RODS));
            }
            for pair in steps.windows(2) {
                let changes: usize = pair[0]
                    .board
                    .0
                    .iter()
                    .zip(pair[1].board.0.iter())
                    .map(|(a, b)| usize::from(a.five != b.five) + usize::from(a.ones != b.ones))
                    .sum();
                assert!(changes <= 1, "one finger move at a time");
            }
        }
    }
}
