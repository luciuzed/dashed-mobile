use super::{api, icon};
use gloo_events::EventListener;
use gloo_timers::callback::Interval;
use js_sys::{Date, JSON};
use serde::{Deserialize, Serialize};
use web_sys::HtmlSelectElement;
use yew::prelude::*;

const DURATIONS: [u32; 5] = [5, 15, 25, 45, 60];
const MINUTE: f64 = 60_000.0;
const KEY: &str = "dashed.focus-timer.v1";

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct Timer {
    minutes: u32,
    remaining_ms: f64,
    deadline: Option<f64>,
}

impl Timer {
    fn ready(minutes: u32) -> Self {
        Self {
            minutes,
            remaining_ms: f64::from(minutes) * MINUTE,
            deadline: None,
        }
    }

    fn read() -> Self {
        let read = || {
            let value = api::window().local_storage().ok()??.get_item(KEY).ok()??;
            let timer: Self = serde_wasm_bindgen::from_value(JSON::parse(&value).ok()?).ok()?;
            (DURATIONS.contains(&timer.minutes)
                && timer.remaining_ms > 0.0
                && timer.remaining_ms <= timer.duration()
                && timer
                    .deadline
                    .is_none_or(|deadline| deadline.is_finite() && deadline > 0.0))
            .then_some(timer)
        };
        read().unwrap_or_else(|| Self::ready(25))
    }

    fn save(self) {
        if let Ok(Some(storage)) = api::window().local_storage()
            && let Ok(value) = self.serialize(&serde_wasm_bindgen::Serializer::json_compatible())
            && let Ok(json) = JSON::stringify(&value)
            && let Some(json) = json.as_string()
        {
            let _ = storage.set_item(KEY, &json);
        }
    }

    fn duration(self) -> f64 {
        f64::from(self.minutes) * MINUTE
    }

    fn remaining(self, now: f64) -> f64 {
        self.deadline.map_or(self.remaining_ms, |deadline| {
            (deadline - now).clamp(0.0, self.duration())
        })
    }

    fn toggle(self, now: f64) -> Self {
        let remaining = self.remaining(now);
        match self.deadline {
            Some(_) if remaining > 0.0 => Self {
                remaining_ms: remaining,
                deadline: None,
                ..self
            },
            _ => {
                let remaining_ms = if remaining > 0.0 {
                    remaining
                } else {
                    self.duration()
                };
                Self {
                    remaining_ms,
                    deadline: Some(now + remaining_ms),
                    ..self
                }
            }
        }
    }
}

#[function_component(FocusTimer)]
pub(super) fn focus_timer() -> Html {
    let timer = use_state(Timer::read);
    let now = use_state_eq(Date::now);
    let duration = timer.duration();
    let remaining = timer.remaining(*now);
    let complete = timer.deadline.is_some() && remaining == 0.0;
    let running = timer.deadline.is_some() && !complete;
    let paused = timer.deadline.is_none() && remaining < duration;
    let seconds = (remaining / 1000.0).ceil() as u32;
    let digits = format!("{:02}:{:02}", seconds / 60, seconds % 60);
    {
        let now = now.clone();
        use_effect_with(running, move |&running| {
            let tick = move || now.set(Date::now());
            let listeners = running.then(|| {
                tick();
                let focus = tick.clone();
                let visible = tick.clone();
                (
                    Interval::new(1_000, tick),
                    EventListener::new(&api::window(), "focus", move |_| focus()),
                    EventListener::new(&api::document(), "visibilitychange", move |_| visible()),
                )
            });
            move || drop(listeners)
        });
    }
    let update = {
        let (timer, now) = (timer.clone(), now.clone());
        Callback::from(move |next: Timer| {
            next.save();
            now.set(Date::now());
            timer.set(next);
        })
    };
    let toggle = {
        let (timer, update) = (timer.clone(), update.clone());
        Callback::from(move |_| update.emit(timer.toggle(Date::now())))
    };
    let choose = {
        let update = update.clone();
        Callback::from(move |event: Event| {
            if let Some(minutes) =
                api::field::<HtmlSelectElement>(&event).and_then(|field| field.value().parse().ok())
                && DURATIONS.contains(&minutes)
            {
                update.emit(Timer::ready(minutes));
            }
        })
    };
    let minutes = timer.minutes;
    let reset = Callback::from(move |_| update.emit(Timer::ready(minutes)));
    let (status, action) = if complete {
        ("Time’s up", "Start")
    } else if running {
        ("Focusing", "Pause")
    } else if paused {
        ("Paused", "Resume")
    } else {
        ("Ready", "Start")
    };

    html! {
        <div class="focus-body">
            <div class="focus-readout">
                <span class="focus-digits numeric" role="timer" aria-label="Time remaining">{digits}</span>
                <span class="focus-status" role="status">{status}</span>
            </div>
            <progress class="focus-progress" aria-label="Focus session progress" value={(duration - remaining).to_string()} max={duration.to_string()} />
            <div class="focus-controls">
                <select aria-label="Focus duration" disabled={running || paused} onchange={choose}>
                    {for DURATIONS.map(|item| html! {
                        <option value={item.to_string()} selected={item == minutes}>{format!("{item} min")}</option>
                    })}
                </select>
                <button class="button primary" onclick={toggle}>{action}</button>
                <button class="icon-button secondary" title="Reset timer" aria-label="Reset timer"
                    disabled={!running && !paused && !complete} onclick={reset}>{icon("reset")}</button>
            </div>
        </div>
    }
}
