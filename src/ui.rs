mod calendar;
mod clock;
mod focus;
mod icons;
mod settings;
mod tasks;

use crate::api;
use crate::note::Notepad;
use calendar::AgendaView;
use chrono::{DateTime, Local, Timelike};
use clock::Clock;
use dashed_model::{Dashboard, Preferences, Theme};
use focus::FocusTimer;
use gloo_events::EventListener;
use gloo_timers::callback::Interval;
pub(crate) use icons::icon;
use serde::Serialize;
use settings::Settings;
use tasks::Tasks;
use wasm_bindgen_futures::spawn_local;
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

fn current_minute() -> DateTime<Local> {
    let now = Local::now();
    now - chrono::TimeDelta::seconds(i64::from(now.second()))
        - chrono::TimeDelta::nanoseconds(i64::from(now.nanosecond()))
}

fn system_dark() -> bool {
    api::window()
        .match_media("(prefers-color-scheme: dark)")
        .ok()
        .flatten()
        .is_some_and(|media| media.matches())
}

#[hook]
fn use_online() -> bool {
    let network = use_state_eq(|| api::window().navigator().on_line());
    let online = network.clone();
    let offline = network.clone();
    use_effect_with((), move |_| {
        let window = api::window();
        let connected = EventListener::new(&window, "online", move |_| online.set(true));
        let disconnected = EventListener::new(&window, "offline", move |_| offline.set(false));
        move || drop((connected, disconnected))
    });
    *network
}

#[hook]
fn use_appearance(choice: Theme) -> &'static str {
    let dark = use_state_eq(system_dark);
    let current = dark.clone();
    use_effect_with((), move |_| {
        let media = api::window()
            .match_media("(prefers-color-scheme: dark)")
            .ok()
            .flatten();
        let listener = media
            .map(|media| EventListener::new(&media, "change", move |_| current.set(system_dark())));
        move || drop(listener)
    });
    let theme = match choice {
        Theme::Dark => "dark",
        Theme::Light => "light",
        Theme::System if *dark => "dark",
        Theme::System => "light",
    };
    use_effect_with(theme, move |theme| {
        if let Some(root) = api::document().document_element() {
            let _ = root.set_attribute("data-theme", theme);
        }
    });
    theme
}

#[function_component(App)]
pub fn app() -> Html {
    let dashboard = use_state(|| None::<Dashboard>);
    let error = use_state(String::new);
    let attempt = use_state(|| 0_u32);
    {
        let (dashboard, error) = (dashboard.clone(), error.clone());
        use_effect_with(*attempt, move |_| {
            spawn_local(async move {
                error.set(String::new());
                match api::call("dashboard", &()).await {
                    Ok(data) => dashboard.set(Some(data)),
                    Err(fault) => error.set(fault.message),
                }
            });
            || ()
        });
    }
    if let Some(value) = &*dashboard {
        html! { <Workspace initial={value.clone()} /> }
    } else {
        let retry = Callback::from(move |_| attempt.set(*attempt + 1));
        html! {
            <main class="boot">
                <h1 class="brand"><img src="./assets/dashed.svg" alt="Dashed" width="36" height="36" /></h1>
                if error.is_empty() {
                    <p role="status">{"Opening your dashboard…"}</p>
                } else {
                    <p role="alert">{&*error}</p>
                    <button class="button secondary" onclick={retry}>{"Try again"}</button>
                }
            </main>
        }
    }
}

#[derive(Properties, PartialEq)]
struct WorkspaceProps {
    initial: Dashboard,
}

#[derive(Serialize)]
struct SavePreferences<'a> {
    value: &'a Preferences,
}

#[function_component(Workspace)]
fn workspace(props: &WorkspaceProps) -> Html {
    let show_settings = use_state(|| false);

    let network = use_online();
    let prefs = use_state(|| props.initial.preferences.clone());
    let theme = use_appearance(prefs.theme);
    let now = use_current_minute();
    let feedback = use_state(String::new);
    let saving = use_state(|| false);
    let pending = use_mut_ref(|| false);
    let save = {
        let (prefs, saving, feedback) = (prefs.clone(), saving.clone(), feedback.clone());
        Callback::from(move |next: Preferences| {
            if pending.replace(true) {
                return;
            }
            saving.set(true);
            let (prefs, saving, feedback, pending) = (
                prefs.clone(),
                saving.clone(),
                feedback.clone(),
                pending.clone(),
            );
            spawn_local(async move {
                let result = api::call("preferences", &SavePreferences { value: &next }).await;
                *pending.borrow_mut() = false;
                saving.set(false);
                match result {
                    Ok(value) => {
                        prefs.set(value);
                        feedback.set(String::new());
                    }
                    Err(fault) => feedback.set(fault.message),
                }
            });
        })
    };
    let settings = {
        let state = show_settings.clone();
        Callback::from(move |_| state.set(true))
    };
    let close_settings = {
        let state = show_settings.clone();
        Callback::from(move |_| state.set(false))
    };
    let choose_theme = {
        let (prefs, save) = (prefs.clone(), save.clone());
        Callback::from(move |_| {
            let mut value = (*prefs).clone();
            value.theme = if theme == "dark" {
                Theme::Light
            } else {
                Theme::Dark
            };
            save.emit(value);
        })
    };
    let dismiss = {
        let feedback = feedback.clone();
        Callback::from(move |_| feedback.set(String::new()))
    };
    html! {
        <div class="shell">
            <header class="masthead">
                <div class="masthead-content">
                    <h1 class="brand"><img src="./assets/dashed.svg" alt="Dashed" width="36" height="36" /></h1>
                    <div class="header-actions">
                        if !network { <span class="offline-status">{icon("offline")}{"Offline"}</span> }
                        <button class="icon-button header-icon" aria-label={if theme == "dark" { "Switch to light mode" } else { "Switch to dark mode" }}
                            onclick={choose_theme} disabled={*saving}>{icon(if theme == "dark" { "sun" } else { "moon" })}</button>
                        <button class="icon-button header-icon" aria-label="Settings" title="Settings" onclick={settings.clone()}>{icon("settings")}</button>
                    </div>
                </div>
            </header>
            if !feedback.is_empty() {
                <div class="workspace-alert" role="alert"><span>{&*feedback}</span>
                    <button class="icon-button" aria-label="Dismiss message" onclick={dismiss}>{icon("close")}</button></div>
            }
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
                <section class="widget widget-tasks" aria-label="Tasks">
                    <div class="widget-header">
                        <div class="widget-label">{icon("tasks")}<h2>{"Tasks"}</h2></div>
                    </div>
                    <div class="widget-body"><Tasks initial={props.initial.tasks.clone()} /></div>
                </section>
                <section class="widget widget-note" aria-label="Notepad">
                    <div class="widget-header">
                        <div class="widget-label">{icon("notes")}<h2>{"Notepad"}</h2></div>
                    </div>
                    <div class="widget-body"><Notepad initial={props.initial.note.clone()} /></div>
                </section>
                <section class="widget widget-calendar" aria-label="Calendar">
                    <div class="widget-header">
                        <div class="widget-label">{icon("calendar")}<h2>{"Calendar"}</h2></div>
                    </div>
                    <div class="widget-body"><AgendaView {now} /></div>
                </section>
            </main>
            if *show_settings {
                <Settings prefs={(*prefs).clone()} {save} close={close_settings} busy={*saving} />
            }
        </div>
    }
}
