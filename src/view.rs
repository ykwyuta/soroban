//! Cached DOM bindings. Layout changes rebuild these; ordinary input only patches changed nodes.
use super::*;

struct BeadView {
    group: Element,
    path: Element,
    initial_y: i32,
}
struct View {
    svg: Element,
    beads: Vec<BeadView>,
    digits: Vec<Element>,
    number: Element,
    feedback: Option<Element>,
    equation: Vec<Element>,
    sound: Element,
    progress: Element,
    input_a: HtmlInputElement,
    input_b: HtmlInputElement,
    edit_error: Element,
    board: Board,
    problem: Problem,
    message: String,
    success: bool,
    solved: u32,
    sound_on: bool,
    level: u16,
    spec: (usize, usize),
    large: bool,
    teaching: bool,
    grabbed: Option<Element>,
}
thread_local! { static VIEW: RefCell<Option<View>> = const {RefCell::new(None)}; }
fn required(selector: &str) -> Element {
    document().query_selector(selector).unwrap().unwrap()
}
pub(super) fn refresh(a: &App) {
    let svg = required(".soroban");
    let spec = visible_spec(a);
    let mut beads = Vec::with_capacity(spec.1 * 5);
    for rod in 0..spec.1 {
        for bead in 0..5 {
            let group = svg
                .query_selector(&format!("[data-rod='{rod}'][data-bead='{bead}']"))
                .unwrap()
                .unwrap();
            let path = group.query_selector("path").unwrap().unwrap();
            let initial_y = group.get_attribute("data-y").unwrap().parse().unwrap();
            beads.push(BeadView {
                group,
                path,
                initial_y,
            });
        }
    }
    let number = required(".number");
    let digits = (1..=display_digits(a))
        .map(|i| {
            number
                .query_selector(&format!("span:nth-child({i})"))
                .unwrap()
                .unwrap()
        })
        .collect();
    let equation = [1, 2, 3]
        .into_iter()
        .map(|i| required(&format!(".equation > span:nth-child({i})")))
        .collect();
    let view = View {
        svg,
        beads,
        digits,
        number,
        equation,
        feedback: document().query_selector(".feedback").unwrap(),
        sound: required("[data-action=sound]"),
        progress: required(".progress b"),
        input_a: required("#a").unchecked_into(),
        input_b: required("#b").unchecked_into(),
        edit_error: required("#edit-error"),
        board: a.board.clone(),
        problem: a.problem,
        message: a.message.clone(),
        success: a.success,
        solved: a.solved,
        sound_on: a.sound,
        level: a.level,
        spec,
        large: is_large(a),
        teaching: a.teaching,
        grabbed: None,
    };
    VIEW.with(|cell| *cell.borrow_mut() = Some(view));
}
fn patch(v: &mut View, a: &App) {
    let offset = v.spec.0;
    for rod in 0..v.spec.1 {
        let model = offset + rod;
        let before = v.board.0[model];
        let after = a.board.0[model];
        if before == after {
            continue;
        }
        for bead in 0..5 {
            let node = &v.beads[rod * 5 + bead];
            let old_y = bead_y(before, bead, true);
            let new_y = bead_y(after, bead, true);
            if old_y != new_y {
                let _ = node.group.set_attribute(
                    "transform",
                    &format!("translate(0 {})", new_y as i32 - node.initial_y),
                );
            }
            let was = if bead == 0 {
                before.five
            } else {
                bead <= before.ones as usize
            };
            let active = if bead == 0 {
                after.five
            } else {
                bead <= after.ones as usize
            };
            if was != active {
                let _ = node
                    .path
                    .set_attribute("fill", if active { "url(#active)" } else { "url(#bead)" });
                let _ = node.group.set_attribute(
                    "aria-label",
                    &format!(
                        "{}のくらい、{}のたま、{}",
                        PLACES[model],
                        if bead == 0 { 5 } else { 1 },
                        if active {
                            "はりについている"
                        } else {
                            "はりからはなれている"
                        }
                    ),
                );
            }
        }
    }
    let value = a.board.value();
    if value != v.board.value() {
        let before = format!("{:0width$}", v.board.value(), width = v.digits.len());
        let after = format!("{:0width$}", value, width = v.digits.len());
        for ((node, old), new) in v.digits.iter().zip(before.chars()).zip(after.chars()) {
            if old != new {
                node.set_text_content(Some(&new.to_string()));
            }
        }
        let _ = v
            .number
            .set_attribute("aria-label", &format!("いまのかず {value}"));
    }
    if let Some(g) = v.grabbed.take() {
        let _ = g.remove_attribute("data-grabbed");
        let _ = v.svg.remove_attribute("data-dragging");
    }
    if a.success != v.success || a.message != v.message {
        if let Some(feedback) = &v.feedback {
            if a.success != v.success {
                feedback.set_class_name(if a.success {
                    "feedback success"
                } else {
                    "feedback"
                });
            }
            feedback.set_text_content(Some(&a.message));
        }
    }
    v.board = a.board.clone();
    v.message.clone_from(&a.message);
    v.success = a.success;
}
pub(super) fn update_board(a: &App) -> bool {
    VIEW.with(|cell| {
        let mut view = cell.borrow_mut();
        let Some(v) = view.as_mut() else {
            return false;
        };
        if v.spec != visible_spec(a) || v.large != is_large(a) {
            return false;
        }
        patch(v, a);
        true
    })
}
pub(super) fn fast_render(a: &App) -> bool {
    VIEW.with(|cell| {
        let mut view = cell.borrow_mut();
        let Some(v) = view.as_mut() else {
            return false;
        };
        if a.teaching
            || v.teaching
            || a.level != v.level
            || a.problem.op != v.problem.op
            || v.spec != visible_spec(a)
            || v.large != is_large(a)
            || !document()
                .get_element_by_id("editor")
                .unwrap()
                .has_attribute("hidden")
            || !document()
                .get_element_by_id("learning")
                .unwrap()
                .has_attribute("hidden")
        {
            return false;
        }
        patch(v, a);
        if (v.problem.a, v.problem.b, v.problem.op) != (a.problem.a, a.problem.b, a.problem.op) {
            for (node, text) in v.equation.iter().zip([
                a.problem.a.to_string(),
                a.problem.op.symbol().into(),
                a.problem.b.to_string(),
            ]) {
                node.set_text_content(Some(&text));
            }
            if let Some(parent) = v.equation[0].parent_element() {
                let _ =
                    parent.set_attribute("style", &format!("--len:{}", equation_len(&a.problem)));
            }
            v.input_a.set_value(&a.problem.a.to_string());
            v.input_b.set_value(&a.problem.b.to_string());
            v.edit_error.set_text_content(Some(&format!(
                "0〜{}。けたを ふやすと、たまは ちいさくなるよ。",
                max_for_digits(a.digits)
            )));
            v.problem = a.problem;
        }
        if v.sound_on != a.sound {
            let label = if a.sound { "あり" } else { "なし" };
            v.sound.set_text_content(Some(&format!("♪ {label}")));
            let _ = v
                .sound
                .set_attribute("aria-pressed", if a.sound { "true" } else { "false" });
            let _ = v
                .sound
                .set_attribute("aria-label", &format!("こうかおん {label}"));
            v.sound_on = a.sound;
        }
        if v.solved != a.solved {
            v.progress
                .set_text_content(Some(&format!("{} もん", a.solved)));
            v.solved = a.solved;
        }
        true
    })
}
pub(super) fn grab(rod: usize, bead: usize) {
    VIEW.with(|cell| {
        if let Some(v) = cell.borrow_mut().as_mut() {
            if let Some(node) = v.beads.get(rod * 5 + bead) {
                let _ = node.group.set_attribute("data-grabbed", "true");
                let _ = v.svg.set_attribute("data-dragging", "true");
                v.grabbed = Some(node.group.clone());
            }
        }
    });
}
