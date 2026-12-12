mod calendar;
mod clock;
use calendar::AgendaView;
mod focus;
mod icons;

use crate::api;
use focus::FocusTimer;
use icons::icon;

use chrono::{DateTime, Local, Timelike};
use clock::Clock;
use gloo_events::EventListener;
use gloo_timers::callback::Interval;
use yew::prelude::*;

#[hook]
fn use_current_minute() -> DateTime<Local> {
    let now = use_state_eq(current_minute);
    let current = now.clone();
    use_effect_with((), move |_| {
        let tick = move || current.set(current_minute());
        let wake = tick.clone();
        let window = api::window();
        let focus = EventListener::new(&window, "focus", move |_| wake());
        let timer = Interval::new(1_000, tick);
        move || drop((focus, timer))
    });
    *now
}

#[function_component(App)]
pub fn app() -> Html {
    let now = use_current_minute();
    html! {
        <div class="shell">
            <header class="masthead">
                <div class="masthead-content">
                    <h1 class="brand"><img src="./assets/dashed.svg" alt="Dashed" width="36" height="36" /></h1>
                </div>
            </header>
            <main class="board-frame" aria-label="Dashboard">
                <section class="widget widget-clock" aria-label="Clock">
                    <div class="widget-body"><Clock {now} /></div>
                </section>
                <section class="widget widget-focus" aria-label="Focus timer">
                    <div class="widget-header">
                        <div class="widget-label">{icon("timer")}<h2>{"Focus timer"}</h2></div>
                    </div>
                    <div class="widget-body"><FocusTimer /></div>
                </section>
                <section class="widget widget-calendar" aria-label="Calendar">
                    <div class="widget-header">
                        <div class="widget-label">{icon("calendar")}<h2>{"Calendar"}</h2></div>
                    </div>
                    <div class="widget-body"><AgendaView {now} /></div>
                </section>
            </main>
        </div>
    }
}

fn current_minute() -> DateTime<Local> {
    let now = Local::now();
    now - chrono::TimeDelta::seconds(i64::from(now.second()))
        - chrono::TimeDelta::nanoseconds(i64::from(now.nanosecond()))
}
