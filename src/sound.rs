use std::cell::{Cell, RefCell};
use web_sys::AudioContext;

thread_local! { static LAST_GESTURE: Cell<f64> = const {Cell::new(0.)}; static AUDIO: RefCell<Option<AudioContext>> = const { RefCell::new(None) }; }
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
pub fn unlock(enabled: bool) {
    if !enabled {
        return;
    }
    LAST_GESTURE.with(|t| t.set(js_sys::Date::now()));
    AUDIO.with(|cell| {
        let mut audio = cell.borrow_mut();
        if audio.is_none() {
            *audio = AudioContext::new().ok();
        }
        if let Some(ctx) = audio.as_ref() {
            if ctx.state() == web_sys::AudioContextState::Suspended {
                let _ = ctx.resume();
            }
        }
    });
}
pub fn play(enabled: bool, cue: Cue) {
    if !enabled {
        return;
    }
    AUDIO.with(|audio| {
        let audio = audio.borrow();
        let Some(ctx) = audio.as_ref() else {
            return;
        };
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
        let duration = match cue {
            Cue::Bead => 0.045,
            Cue::Correct => 0.36,
        };
        let rate = ctx.sample_rate();
        let len = (rate * duration) as usize;
        let Ok(buffer) = ctx.create_buffer(1, len as u32, rate) else {
            return;
        };
        let mut samples = vec![0f32; len];
        for (i, sample) in samples.iter_mut().enumerate() {
            let t = i as f32 / rate;
            *sample = match cue {
                Cue::Bead => {
                    let noise = (js_sys::Math::random() * 2. - 1.) as f32;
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
                    (std::f32::consts::TAU * freq * local).sin()
                        * attack
                        * (-18. * local).exp()
                        * 0.12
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
        if buffer.copy_to_channel(&samples, 0).is_err() {
            return;
        }
        if let Ok(source) = ctx.create_buffer_source() {
            source.set_buffer(Some(&buffer));
            if source.connect_with_audio_node(&ctx.destination()).is_ok() {
                let _ = source.start();
            }
        }
    });
}
