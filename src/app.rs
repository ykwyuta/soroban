use super::*;
use std::cell::{Cell, RefCell};
#[path = "view.rs"]
mod view;
use std::fmt::Write;
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlInputElement, HtmlSelectElement, PointerEvent};
struct Gesture {
    id: i32,
    rod: usize,
    bead: usize,
    x: i32,
    y: i32,
    capture: Element,
}
struct App {
    board: Board,
    problem: Problem,
    level: u16,
    solved: u32,
    scored: bool,
    message: String,
    success: bool,
    steps: Vec<Step>,
    cursor: usize,
    teaching: bool,
    animate: bool,
    paused: bool,
    ticks: u8,
    slow: bool,
    pointer: Option<Gesture>,
    compact: bool,
    sound: bool,
    digits: usize,
    tutorial: Option<usize>,
    saved_practice: Option<(Board, bool, String)>,
}
impl Default for App {
    fn default() -> Self {
        Self {
            board: Board::default(),
            problem: Problem {
                a: 3,
                b: 2,
                op: Op::Add,
            },
            level: 0,
            solved: 0,
            scored: false,
            message: "たまを うごかして、こたえを つくろう。".into(),
            success: false,
            steps: vec![],
            cursor: 0,
            teaching: false,
            animate: false,
            paused: false,
            ticks: 0,
            slow: false,
            pointer: None,
            compact: false,
            sound: true,
            digits: 3,
            tutorial: None,
            saved_practice: None,
        }
    }
}
thread_local! { static APP: RefCell<App> = RefCell::new(App::default()); static SIZE: Cell<(f64,f64)> = const {Cell::new((1024.,768.))}; }
fn document() -> web_sys::Document {
    web_sys::window().unwrap().document().unwrap()
}
fn op_id(op: Op) -> usize {
    match op {
        Op::Add => 0,
        Op::Sub => 1,
        Op::Mul => 2,
        Op::Div => 3,
    }
}
fn parse_op(s: &str) -> Op {
    match s {
        "1" => Op::Sub,
        "2" => Op::Mul,
        "3" => Op::Div,
        _ => Op::Add,
    }
}
fn reset(a: &mut App) {
    a.pointer = None;
    a.tutorial = None;
    a.saved_practice = None;
    a.animate = false;
    a.teaching = false;
    a.steps.clear();
    a.board = Board::default();
    a.success = false;
    a.ticks = 0;
    a.message = "たまを うごかして、こたえを つくろう。".into();
}
fn new_problem(a: &mut App) {
    a.scored = false;
    a.problem = generate(
        a.problem.op,
        a.level,
        (js_sys::Math::random() * u32::MAX as f64) as u32 | 1,
        a.digits,
    );
    reset(a);
}
fn compact_layout() -> bool {
    web_sys::window()
        .and_then(|w| {
            w.match_media("(max-width: 1100px), (any-pointer: coarse)")
                .ok()
                .flatten()
        })
        .is_some_and(|m| m.matches())
}
/// Character count of the rendered equation, used by CSS to fit it on one line.
fn equation_len(p: &Problem) -> usize {
    p.a.to_string().len() + p.b.to_string().len() + 3
}
fn display_digits(a: &App) -> usize {
    if a.tutorial.is_some() {
        3
    } else if a.teaching {
        // Soroban multiplication needs spare rods for the multiplicand.
        a.digits.max(lesson_rods(a.problem))
    } else {
        a.digits
    }
}
fn is_large(a: &App) -> bool {
    display_digits(a) > 3
}
fn measure_viewport() {
    let w = web_sys::window().unwrap();
    SIZE.with(|s| {
        s.set((
            w.inner_width()
                .ok()
                .and_then(|v| v.as_f64())
                .unwrap_or(1024.),
            w.inner_height()
                .ok()
                .and_then(|v| v.as_f64())
                .unwrap_or(768.),
        ))
    });
}
fn viewport() -> (f64, f64) {
    SIZE.with(Cell::get)
}
fn visible_spec(a: &App) -> (usize, usize) {
    let count = display_digits(a);
    (RODS - count, count)
}
fn visible_rods(a: &App) -> usize {
    visible_spec(a).1
}
fn model_rod(a: &App, rod: usize) -> usize {
    visible_spec(a).0 + rod
}
fn bead_y(r: Rod, bead: usize, _compact: bool) -> usize {
    if viewport().1 < 320. {
        return if bead == 0 {
            if r.five {
                55
            } else {
                36
            }
        } else if bead <= r.ones as usize {
            113 + (bead - 1) * 54
        } else {
            118 + (bead - 1) * 54
        };
    }
    if bead == 0 {
        if r.five {
            84
        } else {
            48
        }
    } else if bead <= r.ones as usize {
        136 + (bead - 1) * 52
    } else {
        158 + (bead - 1) * 52
    }
}
fn board_svg(a: &App) -> String {
    let count = visible_rods(a);
    let offset = visible_spec(a).0;
    let compact = true;
    let width = 60 + 110 * count;
    let short = viewport().1 < 320.;
    let teaching = a.teaching;
    let mut s = format!(
        r##"<svg class="soroban" data-teaching="{teaching}" viewBox="0 0 660 374" role="group" aria-label="そろばん、{count}けた"><defs><linearGradient id="wood" x2="0" y2="1"><stop stop-color="#ba7654"/><stop offset="1" stop-color="#975637"/></linearGradient><linearGradient id="bead" x2="0" y2="1"><stop stop-color="#c0a5ee"/><stop offset=".48" stop-color="#a383d6"/><stop offset="1" stop-color="#8460bb"/></linearGradient><linearGradient id="active" x2="0" y2="1"><stop stop-color="#9167c9"/><stop offset=".5" stop-color="#754aa9"/><stop offset="1" stop-color="#5c358d"/></linearGradient><filter id="shadow"><feDropShadow dx="0" dy="3" stdDeviation="2" flood-opacity=".13"/></filter></defs><rect x="12" y="8" width="636" height="354" rx="24" fill="url(#wood)" filter="url(#shadow)"/><rect x="32" y="29" width="596" height="311" rx="9" fill="#f7eddf"/><path d="M39 23h581M39 348h581" stroke="#dcab83" stroke-opacity=".5" stroke-width="2"/>"##,
    );
    if compact {
        s = s
            .replace("0 0 660 374", "0 0 390 350")
            .replace(
                r#"x="12" y="8" width="636" height="354""#,
                r#"x="10" y="8" width="370" height="334""#,
            )
            .replace(
                r#"x="32" y="29" width="596" height="311""#,
                r#"x="25" y="26" width="340" height="305""#,
            )
            .replace("M39 23h581M39 348h581", "M28 20h334M28 338h334");
    }
    if count != 3 {
        s = s
            .replace("0 0 390 350", &format!("0 0 {width} 350"))
            .replace(r#"width="370""#, &format!(r#"width="{}""#, width - 20))
            .replace(r#"width="340""#, &format!(r#"width="{}""#, width - 50))
            .replace(
                "M28 20h334M28 338h334",
                &format!("M28 20h{}M28 338h{}", width - 56, width - 56),
            );
    }
    let rod_height = 301;
    for i in 0..count {
        let x = if compact { 85 + i * 110 } else { 150 + i * 180 };
        s += &format!(
            r##"<rect x="{}" y="30" width="7" height="{rod_height}" rx="3" fill="#c9aa86"/><rect x="{}" y="30" width="2" height="{rod_height}" fill="#e4cdb1"/>"##,
            x - 3,
            x - 2
        );
    }
    s += r##"<rect x="31" y="118" width="598" height="15" rx="3" fill="#aa6947"/><path d="M32 119h596" stroke="#d4a07a" stroke-width="3"/>"##;
    if compact {
        s = s
            .replace(
                r#"x="31" y="118" width="598""#,
                r#"x="24" y="106" width="342""#,
            )
            .replace("M32 119h596", "M25 107h340")
            .replace(r#"cx="510" cy="125""#, r#"cx="305" cy="113""#);
    }
    if count != 3 {
        s = s
            .replace(r#"width="342""#, &format!(r#"width="{}""#, width - 48))
            .replace("M25 107h340", &format!("M25 107h{}", width - 50))
            .replace(
                r#"cx="305" cy="113""#,
                &format!(r#"cx="{}" cy="113""#, 85 + (count - 1) * 110),
            );
    }
    for i in 0..count {
        let x = if compact { 85 + i * 110 } else { 150 + i * 180 };
        let r = a.board.0[offset + i];
        for bead in 0..5 {
            let active = if bead == 0 {
                r.five
            } else {
                bead <= r.ones as usize
            };
            let y = bead_y(r, bead, compact);
            let prev = if a.teaching && a.animate && a.cursor > 0 {
                bead_y(a.steps[a.cursor - 1].board.0[offset + i], bead, compact)
            } else {
                y
            };
            let dy = prev as i32 - y as i32;
            let focused = a.teaching
                && a.steps
                    .get(a.cursor)
                    .is_some_and(|st| st.rod == Some(offset + i) && st.bead == bead);
            let label = format!(
                "{}のくらい、{}のたま{}",
                PLACES[offset + i],
                if bead == 0 { 5 } else { 1 },
                if active {
                    "、はりについている"
                } else {
                    "、はりからはなれている"
                }
            );
            // Adjacent hit rectangles meet without overlapping, including the flat edges.
            let (half_width, half_height, visual_half, slope, middle, depth) = if compact {
                (50, if short { 27 } else { 26 }, 44, 16, 56, 18)
            } else {
                (60, 15, 52, 20, 64, 15)
            };
            let hit_width = half_width * 2;
            let hit_height = half_height * 2;
            s += &format!(
                r##"<g class="bead moving {}" style="--dy:{dy}px" role="button" tabindex="{}" data-rod="{i}" data-bead="{bead}" data-y="{y}" aria-label="{label}" aria-disabled="{}"><rect class="bead-hit" x="{}" y="{}" width="{hit_width}" height="{hit_height}" fill="transparent" pointer-events="all"/><path d="M{},{} l{slope},-{depth} h{middle} l{slope},{depth} l-{slope},{depth} h-{middle} z" fill="url(#{})" stroke="{}" stroke-width="{}" filter="url(#shadow)"/><path d="M{},{} h65" stroke="#ffffff" stroke-opacity=".25" stroke-width="2"/></g>"##,
                if focused { "hint" } else { "" },
                if a.teaching { -1 } else { 0 },
                a.teaching,
                x - half_width,
                y - half_height,
                x - visual_half,
                y,
                if active { "active" } else { "bead" },
                if focused { "#edac48" } else { "#72509e" },
                if focused { 4 } else { 1 },
                x - 32,
                y - 9
            );
            if focused {
                let direction = if a.cursor > 0 {
                    bead_y(a.steps[a.cursor - 1].board.0[offset + i], bead, compact) as i32
                        - y as i32
                } else {
                    0
                };
                let hand_height = if short { 36 } else { 48 };
                let hand_width = if short { 27 } else { 36 };
                let hand_y = if direction < 0 {
                    y.saturating_sub(hand_height + 4)
                } else if short {
                    y.saturating_sub(4)
                } else {
                    y + 4
                };
                let hand_transform = if direction < 0 {
                    if short {
                        "rotate(180 13.5 18)"
                    } else {
                        "rotate(180 18 24)"
                    }
                } else {
                    ""
                };
                s += &format!(
                    r##"<g transform="translate({}, {})" pointer-events="none"><g class="finger moving" style="--dy:{dy}px"><image href="/finger.svg" width="{hand_width}" height="{hand_height}" transform="{hand_transform}"/><text x="40" y="29" fill="#6b4697" font-size="16" font-weight="bold">{}</text></g></g>"##,
                    x - 18,
                    hand_y,
                    if direction < 0 { "↓" } else { "↑" }
                );
            }
        }
    }
    for i in 0..count {
        let x = 85 + i * 110;
        let label = PLACES[offset + i];
        s += &format!(
            r##"<text class="place-label" x="{x}" y="114" text-anchor="middle" dominant-baseline="middle" pointer-events="none">{label}</text>"##
        );
    }
    s += "</svg>";
    if short {
        s = s
            .replace(&format!("0 0 {width} 350"), &format!("0 0 {width} 310"))
            .replace(r#"height="334""#, r#"height="294""#)
            .replace(r#"y="26""#, r#"y="18""#)
            .replace(r#"height="305""#, r#"height="282""#)
            .replace("M28 338h", "M28 298h")
            .replace(r#"height="301""#, r#"height="272""#)
            .replace(r#"y="106""#, r#"y="80""#)
            .replace("M25 107h", "M25 81h")
            .replace(r#"y="114""#, r#"y="88""#);
    }
    s
}
fn render(a: &App) {
    if view::fast_render(a) {
        return;
    }
    let large = is_large(a);
    let digits_count = display_digits(a);
    let digits = format!("{:0width$}", a.board.value(), width = digits_count)
        .chars()
        .fold(String::new(), |mut out, c| {
            write!(out, "<span>{c}</span>").unwrap();
            out
        });
    let mut ops = String::new();
    let mut options = String::new();
    for op in [Op::Add, Op::Sub, Op::Mul, Op::Div] {
        write!(
            ops,
            r#"<button class="op" data-action="op-{}" aria-pressed="{}"><b>{}</b>{}</button>"#,
            op_id(op),
            a.problem.op == op,
            op.symbol(),
            op.name()
        )
        .unwrap();
        write!(
            options,
            r#"<option value="{}" {}>{}</option>"#,
            op_id(op),
            if op == a.problem.op { "selected" } else { "" },
            op.symbol()
        )
        .unwrap();
    }
    let mut digit_options = String::new();
    for n in 3..=RODS {
        write!(
            digit_options,
            r#"<option value="{n}" {}>{n}けた</option>"#,
            if n == a.digits { "selected" } else { "" }
        )
        .unwrap();
    }
    let mut level_options = String::new();
    for (i, (name, detail)) in LEVELS.iter().enumerate() {
        write!(
            level_options,
            r#"<option value="{i}" {}>{}. {name}{}</option>"#,
            if i as u16 == a.level { "selected" } else { "" },
            i + 1,
            if detail.is_empty() {
                String::new()
            } else {
                format!("（{detail}）")
            }
        )
        .unwrap();
    }
    let mut courses = String::new();
    for (i, (title, description)) in crate::tutorial::COURSES.iter().enumerate() {
        write!(courses,r#"<button class="course-card" data-action="course-{i}"><b>{title}</b><small>{description}</small></button>"#).unwrap();
    }
    let cap = max_for_digits(a.digits);
    let many = digits_count > 7;
    let equation = format!(
        r#"<div class="equation" style="--len:{}"><span>{}</span><span class="math-op">{}</span><span>{}</span><span class="equals">=</span><span class="answer-question">?</span></div>"#,
        equation_len(&a.problem),
        a.problem.a,
        a.problem.op.symbol(),
        a.problem.b
    );
    let lesson_text = a.steps.get(a.cursor).map(|s| s.text.as_str()).unwrap_or("");
    let primary = if a.teaching {
        let title = a
            .tutorial
            .map(|i| crate::tutorial::COURSES[i].0)
            .unwrap_or("おてほん");
        let exit = if a.tutorial.is_some() {
            r#"<button class="tutorial-exit" data-action="practice" aria-label="もとのれんしゅうへ">×</button>"#
        } else {
            ""
        };
        let back = if a.tutorial.is_some() {
            format!(
                r#"<button data-action="back" aria-label="ひとつ もどる" {}>←</button>"#,
                if a.cursor == 0 { "disabled" } else { "" }
            )
        } else {
            String::new()
        };
        let pause = if a.tutorial.is_some() {
            if a.paused {
                "▶"
            } else {
                "Ⅱ"
            }
        } else if a.paused {
            "▶ つづける"
        } else {
            "Ⅱ とめる"
        };
        let practice_action = if a.tutorial.is_some() && a.cursor + 1 == a.steps.len() {
            "try-course"
        } else {
            "practice"
        };
        let practice_label = if a.tutorial.is_some() {
            if practice_action == "try-course" {
                "このもんだいで れんしゅう"
            } else {
                "もとの れんしゅうへ"
            }
        } else {
            "じぶんで やってみる"
        };
        format!(
            r#"<section class="lesson-panel"><div class="lesson-heading"><b>{title}</b><span>{} / {}</span>{exit}</div><p class="lesson-text" role="status">{lesson_text}</p><div class="lesson-controls {}">{back}<button data-action="pause" aria-label="{}">{pause}</button><button data-action="step" {}>1て すすむ →</button></div><button class="practice-button" data-action="{practice_action}">{practice_label}</button><label class="speed"><input id="slow" type="checkbox" {}>もっと ゆっくり</label></section>"#,
            a.cursor + 1,
            a.steps.len(),
            if a.tutorial.is_some() {
                "tutorial-controls"
            } else {
                ""
            },
            if a.paused {
                "つづける"
            } else {
                "とめる"
            },
            if a.cursor + 1 >= a.steps.len() {
                "disabled"
            } else {
                ""
            },
            if a.slow { "checked" } else { "" }
        )
    } else {
        format!(
            r#"<div class="feedback {}" role="status">{}</div><div class="actions"><button class="check-button" data-action="check">✓ こたえあわせ</button><button class="next-button" data-action="next">つぎへ →</button><button class="teach-button" data-action="teach">☞ おしえて</button><button class="edit-button" data-action="edit">⚙ もんだい</button></div>"#,
            if a.success { "success" } else { "" },
            a.message
        )
    };
    let count = visible_rods(a);
    let teaching = a.teaching;
    let tutorial = a.tutorial.is_some();
    let sound = a.sound;
    let html = format!(
        r##"
<div class="app-shell" data-tutorial="{tutorial}"><header class="top-bar"><a class="brand" href="/" aria-label="そろばんのもり"><span class="brand-icon">☷</span><span class="brand-name">そろばんのもり</span></a><div class="equation-slot">{equation}</div><div class="progress"><span>✦</span><b>{} もん</b><small>できた！</small></div><button class="sound-button" data-action="sound" aria-pressed="{sound}" aria-label="こうかおん {}">♪ {}</button></header><section class="board-region" aria-label="{}けたの そろばん"><div class="board-wrap">{}</div></section><main class="control-bar" data-large="{large}" data-many="{many}" data-teaching="{teaching}"><div class="board-head"><div class="number" aria-label="いまのかず {}">{digits}</div><button class="reset" data-action="clear" {} aria-label="ゼロに もどす">↻</button></div>{primary}</main></div>
<div id="editor" class="modal" hidden><div class="dialog" role="dialog" aria-modal="true" aria-labelledby="edit-title"><div class="dialog-title"><h2 id="edit-title">もんだいを えらぼう</h2><button type="button" data-action="close" aria-label="とじる">×</button></div><div class="settings-row"><label class="level-label">レベル<select id="level">{level_options}</select></label><label class="level-label digits-label">けた<select id="digits" aria-label="そろばんのけたすう">{digit_options}</select></label></div><nav class="operations">{ops}</nav><form id="problem-form"><div class="editor-row"><label>はじめの かず<input id="a" type="text" inputmode="numeric" pattern="[0-9]+" maxlength="23" autocomplete="off" value="{}" required></label><label>けいさん<select id="custom-op">{options}</select></label><label>つぎの かず<input id="b" type="text" inputmode="numeric" pattern="[0-9]+" maxlength="23" autocomplete="off" value="{}" required></label></div><p id="edit-error" role="alert">0〜{cap}。けたを ふやすと、たまは ちいさくなるよ。</p><button class="check-button" type="submit">この もんだいで あそぶ →</button></form><p class="parent-note">うえのたまは5、したはひとつで1。はりに ついたたまを かぞえよう。大きな乗除算は位ごとのまとまりで説明します。</p></div></div>
<div id="learning" class="modal" hidden><div class="dialog learning-dialog" role="dialog" aria-modal="true" aria-labelledby="learning-title"><div class="dialog-title"><h2 id="learning-title">そろばんを まなぼう</h2><button data-action="learn-close" aria-label="とじる">×</button></div><button class="example-button" data-action="example">☞ いまの もんだいの おてほん</button><div class="course-grid">{courses}</div></div></div>
<div class="portrait-note"><div class="rotate-icon" aria-hidden="true">▯ ↷ ▭</div><h1>よこに してね</h1><p>そろばんを おおきく つかうために、<br>スマートフォン・タブレットを<br>よこむきに して あそぼう。</p><button class="start-landscape" data-action="landscape">よこがめんで はじめる →</button><p id="orientation-help">うまく かわらない ときは、<br>がめんの かいてんロックを はずしてね。</p><span>♪ たまを うごかすと おとが なるよ</span></div>
"##,
        a.solved,
        if sound { "あり" } else { "なし" },
        if sound { "あり" } else { "なし" },
        count,
        board_svg(a),
        a.board.value(),
        if a.teaching { "disabled" } else { "" },
        a.problem.a,
        a.problem.b
    );
    document()
        .get_element_by_id("app")
        .unwrap()
        .set_inner_html(&html);
    view::refresh(a);
}
// Keep the touched SVG and controls alive until the browser completes its touch sequence.
// Replacing the whole page on pointerup can swallow the next tap on mobile browsers.
fn render_board(a: &App) {
    if !view::update_board(a) {
        render(a);
    }
}
async fn request_landscape() {
    // Fullscreen is required for orientation locking in supporting mobile browsers.
    // Unsupported browsers keep the manual rotation instructions usable.
    let doc = document();
    if let Some(root) = doc.document_element() {
        if let Ok(f) = js_sys::Reflect::get(&root, &JsValue::from_str("requestFullscreen")) {
            if let Ok(f) = f.dyn_into::<js_sys::Function>() {
                if let Ok(v) = f.call0(&root) {
                    if let Ok(p) = v.dyn_into::<js_sys::Promise>() {
                        let _ = wasm_bindgen_futures::JsFuture::from(p).await;
                    }
                }
            }
        }
    }
    let attempt = || -> Result<js_sys::Promise, JsValue> {
        let screen =
            js_sys::Reflect::get(&web_sys::window().unwrap(), &JsValue::from_str("screen"))?;
        let orientation = js_sys::Reflect::get(&screen, &JsValue::from_str("orientation"))?;
        let lock = js_sys::Reflect::get(&orientation, &JsValue::from_str("lock"))?
            .dyn_into::<js_sys::Function>()?;
        lock.call1(&orientation, &JsValue::from_str("landscape"))?
            .dyn_into::<js_sys::Promise>()
    };
    let locked = if let Ok(p) = attempt() {
        wasm_bindgen_futures::JsFuture::from(p).await.is_ok()
    } else {
        false
    };
    if !locked {
        if let Some(help) = doc.get_element_by_id("orientation-help") {
            help.set_text_content(Some("このブラウザーでは じどうで かえられないよ。かいてんロックを はずして、たんまつを よこにしてね。"));
        }
    }
}
fn action(name: &str) {
    APP.with(|state| {
        let mut a = state.borrow_mut();
        match name {
            "landscape" => {
                wasm_bindgen_futures::spawn_local(request_landscape());
                return;
            }
            "learn-close" => {
                document()
                    .get_element_by_id("learning")
                    .unwrap()
                    .set_attribute("hidden", "")
                    .unwrap();
                if let Ok(Some(button)) = document().query_selector("[data-action=teach]") {
                    focus(&button);
                }
                return;
            }
            n if n.starts_with("course-") => {
                let Ok(course) = n[7..].parse::<usize>() else {
                    return;
                };
                if course >= crate::tutorial::COURSES.len() {
                    return;
                }
                a.saved_practice = Some((a.board.clone(), a.success, a.message.clone()));
                a.tutorial = Some(course);
                let steps = crate::tutorial::steps(course);
                begin_demo(&mut a, steps, false);
            }
            "try-course" => {
                if let Some(course) = a.tutorial {
                    a.problem = crate::tutorial::exercise(course);
                    a.level = 0;
                    a.digits = 3;
                    a.scored = false;
                    reset(&mut a);
                } else {
                    return;
                }
            }
            "sound" => {
                a.sound = !a.sound;
                super::sound::set_preference(a.sound);
                super::sound::unlock(a.sound);
                super::sound::play(a.sound, super::sound::Cue::Bead);
            }
            "next" => new_problem(&mut a),
            "clear" if !a.teaching => {
                if a.board.value() != 0 {
                    super::sound::play(a.sound, super::sound::Cue::Bead);
                }
                a.board = Board::default();
                a.success = false;
                a.message = "ゼロに なったよ。もういちど やってみよう。".into();
            }
            "check" if !a.teaching => {
                if a.board.value() == a.problem.answer().unwrap() {
                    if !a.scored {
                        a.scored = true;
                        a.solved += 1;
                        super::sound::play(a.sound, super::sound::Cue::Correct);
                    }
                    a.success = true;
                    a.message = "せいかい！ じょうずに できたね！".into();
                } else {
                    a.success = false;
                    a.message = "おしい！ はりに ついた たまを もういちど かぞえてみよう。".into();
                }
            }
            "teach" => {
                a.paused = true;
                document()
                    .get_element_by_id("learning")
                    .unwrap()
                    .remove_attribute("hidden")
                    .unwrap();
                if let Ok(Some(button)) = document().query_selector("[data-action=example]") {
                    focus(&button);
                }
                return;
            }
            "example" => {
                a.tutorial = None;
                a.saved_practice = None;
                let steps = lesson(a.problem);
                begin_demo(&mut a, steps, true);
            }
            "back" if a.tutorial.is_some() && a.cursor > 0 => {
                a.paused = true;
                a.animate = false;
                a.cursor -= 1;
                a.board = a.steps[a.cursor].board.clone();
                a.ticks = 0;
            }
            "pause" => {
                a.paused = !a.paused;
                a.animate = false;
            }
            "step" => {
                a.paused = true;
                advance(&mut a);
            }
            "practice" => {
                let saved = a.saved_practice.take();
                reset(&mut a);
                if let Some((board, success, message)) = saved {
                    a.board = board;
                    a.success = success;
                    a.message = message;
                }
            }
            "edit" => {
                a.paused = true;
                render(&a);
                let modal = document().get_element_by_id("editor").unwrap();
                modal.remove_attribute("hidden").unwrap();
                let _ = document()
                    .get_element_by_id("a")
                    .unwrap()
                    .dyn_into::<HtmlInputElement>()
                    .unwrap()
                    .focus();
                a.paused = true;
                return;
            }
            "close" => {
                let modal = document().get_element_by_id("editor").unwrap();
                if modal.has_attribute("hidden") {
                    return;
                }
                modal.set_attribute("hidden", "").unwrap();
                if let Ok(Some(button)) = document().query_selector("[data-action='edit']") {
                    focus(&button);
                }
                return;
            }
            n if n.starts_with("op-") => {
                a.problem.op = parse_op(&n[3..]);
                new_problem(&mut a);
            }
            _ => return,
        }
        render(&a);
    });
}
fn begin_demo(a: &mut App, steps: Vec<Step>, autoplay: bool) {
    a.steps = steps;
    a.cursor = 0;
    a.ticks = 0;
    a.teaching = true;
    a.animate = false;
    a.paused = !autoplay;
    a.pointer = None;
    a.board = a.steps[0].board.clone();
    a.success = false;
    a.message = "おてほんを みたら、じぶんで やってみよう。".into();
}
fn advance(a: &mut App) {
    if a.cursor + 1 < a.steps.len() {
        let before = a.board.value();
        a.animate = true;
        a.cursor += 1;
        a.board = a.steps[a.cursor].board.clone();
        if a.board.value() != before {
            super::sound::play(a.sound, super::sound::Cue::Bead);
        }
        a.ticks = 0;
    } else {
        a.paused = true;
    }
}
fn bead(el: &Element) -> Option<(usize, usize)> {
    let e = el.closest("[data-rod]").ok()??;
    Some((
        e.get_attribute("data-rod")?.parse().ok()?,
        e.get_attribute("data-bead")?.parse().ok()?,
    ))
}
fn bead_at_point(svg: &Element, p: &PointerEvent, a: &App) -> Option<(usize, usize)> {
    // One geometry read, then numeric hit testing; retain exact edge behaviour on mobile.
    let matrix = svg
        .dyn_ref::<web_sys::SvgGraphicsElement>()?
        .get_screen_ctm()?;
    let (ma, mb, mc, md, me, mf) = (
        matrix.a() as f64,
        matrix.b() as f64,
        matrix.c() as f64,
        matrix.d() as f64,
        matrix.e() as f64,
        matrix.f() as f64,
    );
    let determinant = ma * md - mb * mc;
    if determinant.abs() < f64::EPSILON {
        return None;
    }
    let px = p.client_x() as f64 - me;
    let py = p.client_y() as f64 - mf;
    let x = (md * px - mc * py) / determinant;
    let y = (ma * py - mb * px) / determinant;
    let (offset, count) = visible_spec(a);
    let half = if viewport().1 < 320. { 27. } else { 26. };
    for rod in 0..count {
        let center = (85 + rod * 110) as f64;
        if x < center - 50. || x >= center + 50. {
            continue;
        }
        for bead in 0..5 {
            let center = bead_y(a.board.0[offset + rod], bead, true) as f64;
            if y >= center - half && y < center + half {
                return Some((rod, bead));
            }
        }
    }
    None
}
fn focus(el: &Element) {
    if let Ok(f) = js_sys::Reflect::get(el, &JsValue::from_str("focus")) {
        if let Ok(f) = f.dyn_into::<js_sys::Function>() {
            let _ = f.call0(el);
        }
    }
}
fn element(e: &web_sys::Event) -> Option<Element> {
    e.target()?.dyn_into::<Element>().ok()
}
#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    measure_viewport();
    APP.with(|a| {
        let mut a = a.borrow_mut();
        a.compact = compact_layout();
        a.sound = super::sound::preference();
        render(&a);
    });
    super::sound::prepare_when_idle();
    let click = Closure::<dyn FnMut(web_sys::Event)>::new(|e: web_sys::Event| {
        if let Some(el) = element(&e) {
            if let Ok(Some(button)) = el.closest("[data-action]") {
                if !button.has_attribute("disabled") {
                    APP.with(|a| super::sound::unlock(a.borrow().sound));
                    action(&button.get_attribute("data-action").unwrap());
                }
            }
        }
    });
    document().add_event_listener_with_callback("click", click.as_ref().unchecked_ref())?;
    click.forget();
    let down = Closure::<dyn FnMut(PointerEvent)>::new(|p: PointerEvent| {
        if !p.is_primary() || p.button() != 0 {
            return;
        }
        APP.with(|a| super::sound::unlock(a.borrow().sound));
        let Some(el) = p.target().and_then(|t| t.dyn_into::<Element>().ok()) else {
            return;
        };
        let Some(svg) = el.closest(".soroban").ok().flatten() else {
            return;
        };
        APP.with(|a| {
            let mut a = a.borrow_mut();
            if a.teaching || a.pointer.is_some() {
                return;
            }
            // Mobile browsers may retarget an edge touch to a nearby button.
            // Resolve the bead from its actual rectangle and the original coordinates.
            let selected = if p.is_trusted() {
                bead_at_point(&svg, &p, &a)
            } else {
                bead(&el)
            };
            let Some((rod, bead)) = selected else {
                return;
            };
            // Capture on the stable SVG so dragging past a bead or the frame keeps working.
            let _ = svg.set_pointer_capture(p.pointer_id());
            view::grab(rod, bead);
            let rod = model_rod(&a, rod);
            a.pointer = Some(Gesture {
                id: p.pointer_id(),
                rod,
                bead,
                x: p.client_x(),
                y: p.client_y(),
                capture: svg,
            });
        });
    });
    document().add_event_listener_with_callback("pointerdown", down.as_ref().unchecked_ref())?;
    down.forget();
    let up = Closure::<dyn FnMut(PointerEvent)>::new(|p: PointerEvent| {
        let gesture = APP.with(|a| {
            let mut a = a.borrow_mut();
            if a.pointer.as_ref().is_some_and(|g| g.id == p.pointer_id()) {
                a.pointer.take()
            } else {
                None
            }
        });
        let Some(g) = gesture else {
            return;
        };
        let _ = g.capture.release_pointer_capture(g.id);
        APP.with(|a| {
            let mut a = a.borrow_mut();
            if a.teaching {
                return;
            }
            let before = a.board.value();
            let dx = (p.client_x() - g.x).abs();
            let dy = p.client_y() - g.y;
            // A sideways gesture is not a bead move. Small finger wobble remains a tap.
            if dx <= 12 || dy.abs() > dx {
                if dy.abs() < 10 {
                    a.board.touch(g.rod, g.bead);
                } else if g.bead == 0 {
                    a.board.0[g.rod].five = dy > 0;
                } else {
                    a.board.0[g.rod].ones = if dy < 0 {
                        g.bead as u8
                    } else {
                        g.bead as u8 - 1
                    };
                }
                a.success = false;
                a.message = "できたら「こたえあわせ」を おしてね。".into();
            }
            if a.board.value() != before {
                super::sound::play(a.sound, super::sound::Cue::Bead);
            }
            render_board(&a);
        });
    });
    document().add_event_listener_with_callback("pointerup", up.as_ref().unchecked_ref())?;
    up.forget();
    let cancel = Closure::<dyn FnMut(PointerEvent)>::new(|p: PointerEvent| {
        APP.with(|a| {
            let mut a = a.borrow_mut();
            if a.pointer.as_ref().is_some_and(|g| g.id == p.pointer_id()) {
                a.pointer = None;
                render_board(&a);
            }
        });
    });
    for name in ["pointercancel", "lostpointercapture"] {
        document().add_event_listener_with_callback(name, cancel.as_ref().unchecked_ref())?;
    }
    cancel.forget();
    let blur = Closure::<dyn FnMut()>::new(|| {
        APP.with(|a| {
            let mut a = a.borrow_mut();
            if a.pointer.take().is_some() {
                render_board(&a);
            }
        })
    });
    web_sys::window()
        .unwrap()
        .add_event_listener_with_callback("blur", blur.as_ref().unchecked_ref())?;
    blur.forget();
    let resize = Closure::<dyn FnMut()>::new(|| {
        measure_viewport();
        APP.with(|a| {
            let mut a = a.borrow_mut();
            a.compact = compact_layout();
            a.pointer = None;
            if viewport().0 <= viewport().1 {
                a.paused = true;
            }
            a.animate = false;
            if a.teaching {
                if let Ok(Some(button)) = document().query_selector("[data-action=pause]") {
                    button.set_text_content(Some(if a.tutorial.is_some() {
                        if a.paused {
                            "▶"
                        } else {
                            "Ⅱ"
                        }
                    } else if a.paused {
                        "▶ つづける"
                    } else {
                        "Ⅱ とめる"
                    }));
                    let _ = button.set_attribute(
                        "aria-label",
                        if a.paused {
                            "つづける"
                        } else {
                            "とめる"
                        },
                    );
                }
            }
            if let Ok(Some(svg)) = document().query_selector(".soroban") {
                svg.set_outer_html(&board_svg(&a));
            }
            view::refresh(&a);
        })
    });
    web_sys::window()
        .unwrap()
        .add_event_listener_with_callback("resize", resize.as_ref().unchecked_ref())?;
    resize.forget();
    let key = Closure::<dyn FnMut(web_sys::KeyboardEvent)>::new(|e: web_sys::KeyboardEvent| {
        let editor_open = !document()
            .get_element_by_id("editor")
            .unwrap()
            .has_attribute("hidden");
        let learning_open = !document()
            .get_element_by_id("learning")
            .unwrap()
            .has_attribute("hidden");
        if e.key() == "Tab" && (editor_open || learning_open) {
            let first = document()
                .query_selector(if editor_open {
                    "[data-action=close]"
                } else {
                    "[data-action=learn-close]"
                })
                .unwrap()
                .unwrap();
            let last = document()
                .query_selector(if editor_open {
                    "#problem-form button[type=submit]"
                } else {
                    "[data-action=course-7]"
                })
                .unwrap()
                .unwrap();
            if let Some(active) = document().active_element() {
                if e.shift_key() && active == first {
                    e.prevent_default();
                    focus(&last);
                } else if !e.shift_key() && active == last {
                    e.prevent_default();
                    focus(&first);
                }
            }
            return;
        }
        if e.key() == "Escape" {
            action(if learning_open {
                "learn-close"
            } else {
                "close"
            });
            return;
        }
        if e.key() == "Enter" || e.key() == " " {
            APP.with(|a| super::sound::unlock(a.borrow().sound));
            if let Some(el) = e.target().and_then(|t| t.dyn_into::<Element>().ok()) {
                if let Some((r, b)) = bead(&el) {
                    e.prevent_default();
                    APP.with(|a| {
                        let mut a = a.borrow_mut();
                        if !a.teaching {
                            let rod = model_rod(&a, r);
                            let before = a.board.value();
                            a.board.touch(rod, b);
                            if a.board.value() != before {
                                super::sound::play(a.sound, super::sound::Cue::Bead);
                            }
                            a.success = false;
                            render(&a);
                            if let Ok(Some(next)) = document()
                                .query_selector(&format!("[data-rod='{r}'][data-bead='{b}']"))
                            {
                                if let Ok(f) =
                                    js_sys::Reflect::get(&next, &JsValue::from_str("focus"))
                                {
                                    if let Ok(f) = f.dyn_into::<js_sys::Function>() {
                                        let _ = f.call0(&next);
                                    }
                                }
                            }
                        }
                    });
                }
            }
        }
    });
    document().add_event_listener_with_callback("keydown", key.as_ref().unchecked_ref())?;
    key.forget();
    // Replacing a focused input can synchronously emit its change event.
    // Ignore text-field changes before borrowing state and allow reentrant delivery.
    let change = Closure::<dyn Fn(web_sys::Event)>::new(|e: web_sys::Event| {
        if let Some(el) = element(&e) {
            if !matches!(el.id().as_str(), "level" | "digits" | "slow") {
                return;
            }
            APP.with(|a| {
                let mut a = a.borrow_mut();
                match el.id().as_str() {
                    "level" => {
                        a.level = el
                            .dyn_into::<HtmlSelectElement>()
                            .unwrap()
                            .value()
                            .parse::<u16>()
                            .unwrap_or(0)
                            .min(FULL_LEVEL);
                        // Larger levels need more rods for their answers.
                        a.digits = a.digits.max(level_min_digits(a.level));
                        new_problem(&mut a);
                        render(&a);
                        document()
                            .get_element_by_id("editor")
                            .unwrap()
                            .remove_attribute("hidden")
                            .unwrap();
                        focus(&document().get_element_by_id("level").unwrap());
                    }
                    "digits" => {
                        let value = el
                            .dyn_into::<HtmlSelectElement>()
                            .unwrap()
                            .value()
                            .parse::<usize>()
                            .unwrap_or(3);
                        let draft_a = document()
                            .get_element_by_id("a")
                            .unwrap()
                            .unchecked_into::<HtmlInputElement>()
                            .value();
                        let draft_b = document()
                            .get_element_by_id("b")
                            .unwrap()
                            .unchecked_into::<HtmlInputElement>()
                            .value();
                        let draft_op = document()
                            .get_element_by_id("custom-op")
                            .unwrap()
                            .unchecked_into::<HtmlSelectElement>()
                            .value();
                        a.digits = value.clamp(3, RODS);
                        // Fewer rods than the level needs: step down to a level that fits.
                        while level_min_digits(a.level) > a.digits {
                            a.level -= 1;
                        }
                        let cap = max_for_digits(a.digits);
                        if a.problem.a > cap
                            || a.problem.b > cap
                            || a.problem.answer().is_none_or(|n| n > cap)
                        {
                            new_problem(&mut a);
                        } else if a.board.value() > cap {
                            a.board = Board::default();
                            a.success = false;
                            a.message = "けたを へらしたので、たまを0に もどしたよ。".into();
                        }
                        render(&a);
                        document()
                            .get_element_by_id("a")
                            .unwrap()
                            .unchecked_into::<HtmlInputElement>()
                            .set_value(&draft_a);
                        document()
                            .get_element_by_id("b")
                            .unwrap()
                            .unchecked_into::<HtmlInputElement>()
                            .set_value(&draft_b);
                        document()
                            .get_element_by_id("custom-op")
                            .unwrap()
                            .unchecked_into::<HtmlSelectElement>()
                            .set_value(&draft_op);
                        document()
                            .get_element_by_id("editor")
                            .unwrap()
                            .remove_attribute("hidden")
                            .unwrap();
                        focus(&document().get_element_by_id("digits").unwrap());
                    }
                    "slow" => {
                        a.slow = el.dyn_into::<HtmlInputElement>().unwrap().checked();
                        a.ticks = 0;
                    }
                    _ => {}
                }
            });
        }
    });
    document().add_event_listener_with_callback("change", change.as_ref().unchecked_ref())?;
    change.forget();
    let submit = Closure::<dyn FnMut(web_sys::Event)>::new(|e: web_sys::Event| {
        e.prevent_default();
        let val = |id: &str| {
            document()
                .get_element_by_id(id)
                .unwrap()
                .dyn_into::<HtmlInputElement>()
                .unwrap()
                .value()
                .parse::<u128>()
                .ok()
        };
        let p = val("a").zip(val("b")).map(|(a, b)| Problem {
            a,
            b,
            op: parse_op(
                &document()
                    .get_element_by_id("custom-op")
                    .unwrap()
                    .dyn_into::<HtmlSelectElement>()
                    .unwrap()
                    .value(),
            ),
        });
        let cap = APP.with(|a| max_for_digits(a.borrow().digits));
        if let Some(p) =
            p.filter(|p| p.a <= cap && p.b <= cap && p.answer().is_some_and(|n| n <= cap))
        {
            APP.with(|a| {
                let mut a = a.borrow_mut();
                a.problem = p;
                a.scored = false;
                reset(&mut a);
                render(&a);
            });
        } else {
            document()
                .get_element_by_id("edit-error")
                .unwrap()
                .set_text_content(Some(&format!(
                "0〜{cap} の せいすうにしてね。おおきなかずは けたを ふやそう。0では われないよ。"
            )));
        }
    });
    document().add_event_listener_with_callback("submit", submit.as_ref().unchecked_ref())?;
    submit.forget();
    let timer = Closure::<dyn FnMut()>::new(|| {
        APP.with(|a| {
            let mut a = a.borrow_mut();
            if a.teaching && !a.paused && viewport().0 > viewport().1 {
                a.ticks += 1;
                if a.ticks >= if a.slow { 8 } else { 5 } {
                    advance(&mut a);
                    render(&a);
                }
            }
        })
    });
    web_sys::window()
        .unwrap()
        .set_interval_with_callback_and_timeout_and_arguments_0(
            timer.as_ref().unchecked_ref(),
            1000,
        )?;
    timer.forget();
    Ok(())
}
