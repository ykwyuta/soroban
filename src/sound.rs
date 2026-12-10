use std::cell::{Cell, RefCell};
use wasm_bindgen::{closure::Closure, JsCast, JsValue};
use web_sys::{AudioBuffer, AudioContext};

thread_local! { static LAST_GESTURE: Cell<f64> = const {Cell::new(0.)}; static AUDIO: RefCell<Option<Engine>> = const { RefCell::new(None) }; }
struct Engine {
    ctx: AudioContext,
    bead: AudioBuffer,
    correct: AudioBuffer,
}
pub enum Cue {
    Bead,
    Correct,
}
pub fn preference() -> bool {
    web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item("soroban-sound").ok().flatten())
        .as_deref()
        != Some("off")
}
pub fn set_preference(enabled: bool) {
    if let Some(s) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
        let _ = s.set_item("soroban-sound", if enabled { "on" } else { "off" });
    }
}
pub fn prepare_when_idle() {
    if !preference() {
        return;
    }
    let callback = Closure::once_into_js(|| {
        if preference() {
            prepare();
        }
    });
    let window = web_sys::window().unwrap();
    let idle = js_sys::Reflect::get(&window, &JsValue::from_str("requestIdleCallback"))
        .ok()
        .and_then(|f| f.dyn_into::<js_sys::Function>().ok());
    if let Some(idle) = idle {
        let options = js_sys::Object::new();
        let _ = js_sys::Reflect::set(
            &options,
            &JsValue::from_str("timeout"),
            &JsValue::from_f64(250.),
        );
        if idle.call2(&window, &callback, &options).is_ok() {
            return;
        }
    }
    let _ =
        window.set_timeout_with_callback_and_timeout_and_arguments_0(callback.unchecked_ref(), 32);
}
fn prepare() {
    AUDIO.with(|cell| {
        let mut engine = cell.borrow_mut();
        if engine.is_some() {
            return;
        }
        let options = web_sys::AudioContextOptions::new();
        options.set_latency_hint(&JsValue::from_str("interactive"));
        let Ok(ctx) =
            AudioContext::new_with_context_options(&options).or_else(|_| AudioContext::new())
        else {
            return;
        };
        let Some(bead) = make_buffer(&ctx, Cue::Bead) else {
            return;
        };
        let Some(correct) = make_buffer(&ctx, Cue::Correct) else {
            return;
        };
        *engine = Some(Engine { ctx, bead, correct });
    });
}
pub fn unlock(enabled: bool) {
    if !enabled {
        return;
    }
    LAST_GESTURE.with(|t| t.set(js_sys::Date::now()));
    prepare();
    AUDIO.with(|engine| {
        if let Some(engine) = engine.borrow().as_ref() {
            if engine.ctx.state() == web_sys::AudioContextState::Suspended {
                let _ = engine.ctx.resume();
            }
        }
    });
}
fn make_buffer(ctx: &AudioContext, cue: Cue) -> Option<AudioBuffer> {
    let duration = match cue {
        Cue::Bead => 0.045,
        Cue::Correct => 0.36,
    };
    let rate = ctx.sample_rate();
    let len = (rate * duration) as usize;
    let buffer = ctx.create_buffer(1, len as u32, rate).ok()?;
    let mut samples = vec![0f32; len];
    let mut seed = 0x51f15e5du32;
    for (i, sample) in samples.iter_mut().enumerate() {
        let t = i as f32 / rate;
        *sample = match cue {
            Cue::Bead => {
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                let noise = (seed as f32 / u32::MAX as f32) * 2. - 1.;
                let attack = (t / 0.0015).min(1.);
                attack
                    * (noise * (-160. * t).exp() * 0.13
                        + (std::f32::consts::TAU * 1050. * t).sin() * (-130. * t).exp() * 0.08)
            }
            Cue::Correct => {
                let (local, freq) = if t < 0.14 {
                    (t, 659.25)
                } else {
                    (t - 0.14, 880.)
                };
                let attack = (local / 0.008).min(1.);
                (std::f32::consts::TAU * freq * local).sin() * attack * (-18. * local).exp() * 0.12
            }
        };
    }
    // A short fade also avoids a pop at the end of a buffer.
    for (i, sample) in samples
        .iter_mut()
        .rev()
        .take((rate * 0.005) as usize)
        .enumerate()
    {
        *sample *= i as f32 / (rate * 0.005);
    }
    buffer.copy_to_channel(&samples, 0).ok()?;
    Some(buffer)
}
pub fn play(enabled: bool, cue: Cue) {
    if !enabled {
        return;
    }
    AUDIO.with(|engine| {
        let engine = engine.borrow();
        let Some(engine) = engine.as_ref() else {
            return;
        };
        let ctx = &engine.ctx;
        if ctx.state() != web_sys::AudioContextState::Running
            && LAST_GESTURE.with(|t| js_sys::Date::now() - t.get() > 1000.)
        {
            return;
        }
        if web_sys::window()
            .and_then(|w| w.document())
            .is_some_and(|d| d.hidden())
        {
            return;
        }
        let buffer = match cue {
            Cue::Bead => &engine.bead,
            Cue::Correct => &engine.correct,
        };
        if let Ok(source) = ctx.create_buffer_source() {
            source.set_buffer(Some(buffer));
            if source.connect_with_audio_node(&ctx.destination()).is_ok() {
                let _ = source.start();
            }
        }
    });
}
