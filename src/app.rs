use super::*;
use std::cell::RefCell;
use std::fmt::Write;
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlInputElement, HtmlSelectElement, PointerEvent};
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
    paused: bool,
    ticks: u8,
    slow: bool,
    pointer: Option<(usize, usize, f64)>,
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
            paused: false,
            ticks: 0,
            slow: false,
            pointer: None,
        }
    }
}
thread_local! { static APP: RefCell<App> = RefCell::new(App::default()); }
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
    );
    reset(a);
}
fn bead_y(r: Rod, bead: usize) -> usize {
    if bead == 0 {
        if r.five {
            99
        } else {
            55
        }
    } else if bead <= r.ones as usize {
        152 + (bead - 1) * 38
    } else {
        181 + bead * 31
    }
}
fn board_svg(a: &App) -> String {
    let mut s = String::from(
        r##"<svg class="soroban" viewBox="0 0 660 374" role="group" aria-label="そろばん。ひゃく、じゅう、いちのくらい"><defs><linearGradient id="wood" x2="0" y2="1"><stop stop-color="#ba7654"/><stop offset="1" stop-color="#975637"/></linearGradient><linearGradient id="bead" x2="0" y2="1"><stop stop-color="#c0a5ee"/><stop offset=".48" stop-color="#a383d6"/><stop offset="1" stop-color="#8460bb"/></linearGradient><linearGradient id="active" x2="0" y2="1"><stop stop-color="#9167c9"/><stop offset=".5" stop-color="#754aa9"/><stop offset="1" stop-color="#5c358d"/></linearGradient><filter id="shadow"><feDropShadow dx="0" dy="3" stdDeviation="2" flood-opacity=".13"/></filter></defs><rect x="12" y="8" width="636" height="354" rx="24" fill="url(#wood)" filter="url(#shadow)"/><rect x="32" y="29" width="596" height="311" rx="9" fill="#f7eddf"/><path d="M39 23h581M39 348h581" stroke="#dcab83" stroke-opacity=".5" stroke-width="2"/>"##,
    );
    for i in 0..3 {
        let x = 150 + i * 180;
        s += &format!(
            r##"<rect x="{}" y="30" width="7" height="309" rx="3" fill="#c9aa86"/><rect x="{}" y="30" width="2" height="309" fill="#e4cdb1"/>"##,
            x - 3,
            x - 2
        );
    }
    s += r##"<rect x="31" y="118" width="598" height="15" rx="3" fill="#aa6947"/><path d="M32 119h596" stroke="#d4a07a" stroke-width="3"/><circle cx="510" cy="125" r="4" fill="#fff6e6"/>"##;
    for i in 0..3 {
        let x = 150 + i * 180;
        let r = a.board.0[i];
        for bead in 0..5 {
            let active = if bead == 0 {
                r.five
            } else {
                bead <= r.ones as usize
            };
            let y = bead_y(r, bead);
            let prev = if a.teaching && a.cursor > 0 {
                bead_y(a.steps[a.cursor - 1].board.0[i], bead)
            } else {
                y
            };
            let dy = prev as i32 - y as i32;
            let focused = a.teaching
                && a.steps
                    .get(a.cursor)
                    .is_some_and(|st| st.rod == Some(i) && st.bead == bead);
            let label = format!(
                "{}のくらい、{}のたま{}",
                ["ひゃく", "じゅう", "いち"][i],
                if bead == 0 { 5 } else { 1 },
                if active {
                    "、はりについている"
                } else {
                    "、はりからはなれている"
                }
            );
            s += &format!(
                r##"<g class="bead moving {}" style="--dy:{dy}px" role="button" tabindex="{}" data-rod="{i}" data-bead="{bead}" aria-label="{label}" aria-disabled="{}"><rect x="{}" y="{}" width="120" height="40" rx="10" fill="transparent"/><path d="M{},{} l20,-15 h64 l20,15 l-20,15 h-64 z" fill="url(#{})" stroke="{}" stroke-width="{}" filter="url(#shadow)"/><path d="M{},{} h65" stroke="#ffffff" stroke-opacity=".25" stroke-width="2"/></g>"##,
                if focused { "hint" } else { "" },
                if a.teaching { -1 } else { 0 },
                a.teaching,
                x - 60,
                y - 20,
                x - 52,
                y,
                if active { "active" } else { "bead" },
                if focused { "#edac48" } else { "#72509e" },
                if focused { 4 } else { 1 },
                x - 32,
                y - 9
            );
            if focused {
                s += &format!(
                    r##"<g transform="translate({}, {})" pointer-events="none"><g class="finger moving" style="--dy:{dy}px"><image href="/finger.svg" width="68" height="90"/><text x="72" y="62" fill="#6b4697" font-size="16" font-weight="bold">{}</text></g></g>"##,
                    x + 20,
                    if bead == 0 { y + 5 } else { y + 4 },
                    if dy < 0 { "↓" } else { "↑" }
                );
            }
        }
        s += &format!(
            r##"<text x="{x}" y="393" text-anchor="middle">{}</text>"##,
            ["ひゃくのくらい", "じゅうのくらい", "いちのくらい"][i]
        );
    }
    s += "</svg>";
    s
}
fn render(a: &App) {
    let mut tabs = String::new();
    for op in [Op::Add, Op::Sub, Op::Mul, Op::Div] {
        write!(
            tabs,
            r##"<button class="op {}" data-action="op-{}" aria-pressed="{}"><b>{}</b>{}</button>"##,
            if a.problem.op == op { "selected" } else { "" },
            op_id(op),
            a.problem.op == op,
            op.symbol(),
            op.name()
        )
        .unwrap();
    }
    let mut digits = String::new();
    for c in format!("{:03}", a.board.value()).chars() {
        write!(digits, "<span>{c}</span>").unwrap();
    }
    let mut options = String::new();
    for op in [Op::Add, Op::Sub, Op::Mul, Op::Div] {
        write!(
            options,
            "<option value=\"{}\" {}>{}</option>",
            op_id(op),
            if op == a.problem.op { "selected" } else { "" },
            op.symbol()
        )
        .unwrap();
    }
    let lesson_text = if a.teaching {
        a.steps.get(a.cursor).map(|s| s.text.as_str()).unwrap_or("")
    } else {
        "うえのたまは「5」、したのたまは ひとつで「1」。まんなかの はりに くっついた たまを かぞえるよ。"
    };
    let controls = if a.teaching {
        format!(
            r##"<div class="lesson-controls"><button data-action="pause">{}</button><button data-action="step" {}>ひとつ すすむ →</button></div><button class="text-button" data-action="practice">じぶんで やってみる ↗</button>"##,
            if a.paused {
                "▶ つづける"
            } else {
                "Ⅱ とめる"
            },
            if a.cursor + 1 >= a.steps.len() {
                "disabled"
            } else {
                ""
            }
        )
    } else {
        r##"<button class="teach-button" data-action="teach">☞ おしえて <span>おてほんを みる</span></button>"##.into()
    };
    let html = format!(
        r##"
<header><a class="brand" href="/" aria-label="そろばんのもり ホーム"><span class="brand-icon">☷</span>そろばんのもり<span class="brand-dot">.</span></a><span class="header-note">ちいさな「できた！」を、ひとつずつ。</span><span class="badge">はじめての そろばん</span></header>
<main><div class="intro"><div><div class="eyebrow">あそんで、うごかして、まなぼう</div><h1>たまを うごかすと、<br class="mobile-break">すうじが わかる。</h1><p>きょうは どんな「できた！」に あえるかな？</p></div><div class="progress"><span>✦</span><div><b>{} もん</b><small>きょうの できた！</small></div></div></div>
<div class="workspace"><section class="practice" aria-label="そろばんのれんしゅう"><div class="practice-top"><span class="section-label"><i></i> れんしゅう ひろば</span><label class="level-label">レベル <select id="level"><option value="0" {}>はじめの いっぽ</option><option value="1" {}>ちょっと ちょうせん</option></select></label></div><nav class="operations" aria-label="けいさんのしゅるい">{tabs}</nav>
<div class="problem"><div class="problem-caption">この こたえを そろばんで つくろう</div><div class="equation"><span>{}</span><span class="math-op">{}</span><span>{}</span><span class="equals">=</span><span class="answer-question">?</span></div><button class="edit-button" data-action="edit">✎ もんだいを いれる</button></div>
<div class="board-head"><span>いまの そろばん</span><div class="number" aria-label="いまのかず {}">{digits}</div><button class="reset" data-action="clear" {}>↻ ゼロに もどす</button></div><div class="board-wrap">{}</div><div class="place-labels"><span>ひゃくのくらい</span><span>じゅうのくらい</span><span>いちのくらい</span></div><p class="board-tip">↕ たまを タップ、または ゆびで うごかしてね</p>
<div class="feedback {}" role="status">{} {}</div><div class="actions"><button class="check-button" data-action="check" {}>こたえあわせ <span>✓</span></button><button class="next-button" data-action="next">つぎの もんだい <span>→</span></button></div></section>
<aside><section class="guide"><div class="section-label">いっしょに やってみよう</div><div class="mascot" aria-hidden="true"><span class="ear left"></span><span class="ear right"></span><div class="face"><span>•</span><span>ᴗ</span><span>•</span></div><span class="cheek c-left"></span><span class="cheek c-right"></span></div><span class="guide-kicker">もりの そろばん せんせい</span><h2>{}</h2><p class="lesson-text" aria-live="polite">{lesson_text}</p>{controls}<div class="speed"><label><input id="slow" type="checkbox" {}> もっと ゆっくり</label>{}</div></section>
<section class="little-note"><span>✧</span><div><h3>まちがえても だいじょうぶ。</h3><p>なんどでも やってみよう。<br>じぶんの ペースで いいんだよ。</p></div></section><details class="parents"><summary>おうちのかたへ</summary><p>3桁の日本式そろばんです。上の珠は5、下の珠は各1。梁に寄せた珠だけを数えます。タップ・上下スワイプ、または Tab と Enter / Space で操作できます。</p><p>お手本は、数の理解を助ける導入です。掛け算は繰り返す足し算、割り算は繰り返す引き算で示します。伝統的な乗除算の運珠法ではありません。自動出題の割り算は割り切れる整数のみ。入力は0〜999、答えも0〜999の整数です。</p><p>お手本の途中は珠を交換しているため、表示される数が一時的に計算結果と異なる場合があります。</p></details></aside></div>
<footer><span>そろばんのもり</span><span>ひとつ うごかす。ひとつ わかる。</span><span>保護者のかたと いっしょに あそぼう</span></footer></main>
<div id="editor" class="modal" hidden><div class="dialog" role="dialog" aria-modal="true" aria-labelledby="edit-title"><h2 id="edit-title">もんだいを つくろう</h2><p>0〜999 の すうじを いれてね。</p><form id="problem-form"><div class="editor-row"><label>はじめの かず<input id="a" type="number" min="0" max="999" value="{}" required></label><label>けいさん<select id="custom-op">{}</select></label><label>つぎの かず<input id="b" type="number" min="0" max="999" value="{}" required></label></div><p id="edit-error" role="alert"></p><div class="actions"><button class="check-button" type="submit">この もんだいにする</button><button class="next-button" type="button" data-action="close">とじる</button></div></form></div></div>
"##,
        a.solved,
        if a.level == 0 { "selected" } else { "" },
        if a.level == 1 { "selected" } else { "" },
        a.problem.a,
        a.problem.op.symbol(),
        a.problem.b,
        a.board.value(),
        if a.teaching { "disabled" } else { "" },
        board_svg(a),
        if a.success { "success" } else { "" },
        if a.success { "✦" } else { "✧" },
        a.message,
        if a.teaching { "disabled" } else { "" },
        if a.teaching {
            "ゆびの うごきを みてね"
        } else {
            "はじめてでも、だいじょうぶ。"
        },
        if a.slow { "checked" } else { "" },
        if a.teaching {
            format!("<span>{} / {}</span>", a.cursor + 1, a.steps.len())
        } else {
            String::new()
        },
        a.problem.a,
        options,
        a.problem.b
    );
    document()
        .get_element_by_id("app")
        .unwrap()
        .set_inner_html(&html);
}
fn action(name: &str) {
    APP.with(|state| {
        let mut a = state.borrow_mut();
        match name {
            "next" => new_problem(&mut a),
            "clear" if !a.teaching => {
                a.board = Board::default();
                a.success = false;
                a.message = "ゼロに なったよ。もういちど やってみよう。".into();
            }
            "check" if !a.teaching => {
                if a.board.value() == a.problem.answer().unwrap() {
                    if !a.scored {
                        a.scored = true;
                        a.solved += 1;
                    }
                    a.success = true;
                    a.message = "せいかい！ じょうずに できたね！".into();
                } else {
                    a.success = false;
                    a.message = "おしい！ はりに ついた たまを もういちど かぞえてみよう。".into();
                }
            }
            "teach" => {
                a.steps = lesson(a.problem);
                a.cursor = 0;
                a.ticks = 0;
                a.teaching = true;
                a.paused = false;
                a.board = a.steps[0].board.clone();
                a.success = false;
                a.message = "おてほんを みたら、じぶんで やってみよう。".into();
            }
            "pause" => a.paused = !a.paused,
            "step" => {
                a.paused = true;
                advance(&mut a);
            }
            "practice" => reset(&mut a),
            "edit" => {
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
                document()
                    .get_element_by_id("editor")
                    .unwrap()
                    .set_attribute("hidden", "")
                    .unwrap();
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
fn advance(a: &mut App) {
    if a.cursor + 1 < a.steps.len() {
        a.cursor += 1;
        a.board = a.steps[a.cursor].board.clone();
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
fn element(e: &web_sys::Event) -> Option<Element> {
    e.target()?.dyn_into::<Element>().ok()
}
#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    APP.with(|a| render(&a.borrow()));
    let click = Closure::<dyn FnMut(web_sys::Event)>::new(|e: web_sys::Event| {
        if let Some(el) = element(&e) {
            if let Ok(Some(button)) = el.closest("[data-action]") {
                action(&button.get_attribute("data-action").unwrap());
            }
        }
    });
    document().add_event_listener_with_callback("click", click.as_ref().unchecked_ref())?;
    click.forget();
    let down = Closure::<dyn FnMut(web_sys::Event)>::new(|e: web_sys::Event| {
        if let Some(el) = element(&e) {
            if let Some((r, b)) = bead(&el) {
                if let Some(p) = e.dyn_ref::<PointerEvent>() {
                    e.prevent_default();
                    APP.with(|a| {
                        let mut a = a.borrow_mut();
                        if !a.teaching {
                            a.pointer = Some((r, b, p.client_y() as f64));
                        }
                    });
                }
            }
        }
    });
    document().add_event_listener_with_callback("pointerdown", down.as_ref().unchecked_ref())?;
    down.forget();
    let up = Closure::<dyn FnMut(web_sys::Event)>::new(|e: web_sys::Event| {
        APP.with(|a| {
            let mut a = a.borrow_mut();
            if let Some((r, b, y)) = a.pointer.take() {
                if a.teaching {
                    return;
                }
                let dy = e
                    .dyn_ref::<PointerEvent>()
                    .map(|p| p.client_y() as f64 - y)
                    .unwrap_or(0.);
                if dy.abs() < 12. {
                    a.board.touch(r, b);
                } else if b == 0 {
                    a.board.0[r].five = dy > 0.;
                } else {
                    a.board.0[r].ones = if dy < 0. { b as u8 } else { b as u8 - 1 };
                }
                a.success = false;
                a.message = "できたら「こたえあわせ」を おしてね。".into();
                render(&a);
            }
        });
    });
    document().add_event_listener_with_callback("pointerup", up.as_ref().unchecked_ref())?;
    up.forget();
    let cancel =
        Closure::<dyn FnMut(web_sys::Event)>::new(|_| APP.with(|a| a.borrow_mut().pointer = None));
    document()
        .add_event_listener_with_callback("pointercancel", cancel.as_ref().unchecked_ref())?;
    cancel.forget();
    let key = Closure::<dyn FnMut(web_sys::KeyboardEvent)>::new(|e: web_sys::KeyboardEvent| {
        if e.key() == "Escape" {
            action("close");
        }
        if e.key() == "Enter" || e.key() == " " {
            if let Some(el) = e.target().and_then(|t| t.dyn_into::<Element>().ok()) {
                if let Some((r, b)) = bead(&el) {
                    e.prevent_default();
                    APP.with(|a| {
                        let mut a = a.borrow_mut();
                        if !a.teaching {
                            a.board.touch(r, b);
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
    let change = Closure::<dyn FnMut(web_sys::Event)>::new(|e: web_sys::Event| {
        if let Some(el) = element(&e) {
            APP.with(|a| {
                let mut a = a.borrow_mut();
                match el.id().as_str() {
                    "level" => {
                        a.level = el
                            .dyn_into::<HtmlSelectElement>()
                            .unwrap()
                            .value()
                            .parse()
                            .unwrap_or(0);
                        new_problem(&mut a);
                        render(&a);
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
                .parse::<u16>()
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
        if let Some(p) = p.filter(|p| p.a <= 999 && p.b <= 999 && p.answer().is_some()) {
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
                .set_text_content(Some(
                    "こたえが 0〜999 の せいすうになる もんだいにしてね。0 では われないよ。",
                ));
        }
    });
    document().add_event_listener_with_callback("submit", submit.as_ref().unchecked_ref())?;
    submit.forget();
    let timer = Closure::<dyn FnMut()>::new(|| {
        APP.with(|a| {
            let mut a = a.borrow_mut();
            if a.teaching && !a.paused {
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
