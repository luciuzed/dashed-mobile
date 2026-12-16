mod board;
mod calendar;
mod clock;
mod focus;
mod icons;
mod image;
mod playback;
mod poll;
mod settings;
mod stats;
mod tasks;

use crate::note::Notepad;
use crate::{api, layout};
use board::{Board, Panel, use_board_width};
use calendar::{AgendaView, fetch_agenda, use_agenda};
use chrono::{DateTime, Local, Timelike};
use clock::Clock;
use dashed_model::{Dashboard, MAX_IMAGES, Platform, Preferences, Theme, Widget, WidgetRect};
use focus::FocusTimer;
use gloo_events::EventListener;
use gloo_timers::callback::Interval;
pub(crate) use icons::icon;
use playback::{NowPlaying, use_playback};
use serde::Serialize;
use settings::Settings;
use stats::DeviceStats;
use tasks::Tasks;
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlInputElement;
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

#[hook]
fn use_scroll_to_new_image(frame: NodeRef, count: usize, editing: bool) {
    let previous = use_mut_ref(|| None);
    use_effect_with((count, editing), move |&(count, editing)| {
        let old_count = previous.borrow_mut().replace(count);
        if editing
            && old_count.is_some_and(|old| count > old)
            && let Some(frame) = frame.cast::<web_sys::HtmlElement>()
        {
            frame.set_scroll_top(frame.scroll_height());
        }
    });
}

#[function_component(Workspace)]
fn workspace(props: &WorkspaceProps) -> Html {
    let show_settings = use_state(|| false);

    let layout_edit = use_state(|| None::<Vec<WidgetRect>>);
    let frame = use_node_ref();
    let width = use_board_width(frame.clone());
    let image_picker = use_node_ref();
    let adding_image = use_state(|| false);
    let network = use_online();
    let prefs = use_state(|| props.initial.preferences.clone());
    let theme = use_appearance(prefs.theme);
    let now = use_current_minute();
    let feedback = use_state(String::new);
    let saving = use_state(|| false);
    let pending = use_mut_ref(|| false);
    let working = *saving || *adding_image;
    let platform = props.initial.platform;
    let show_stats = platform != Platform::Desktop;
    let show_media = platform == Platform::Android;
    let playback = use_playback(show_media);
    let sync_calendar = prefs.calendar_enabled && network && platform != Platform::Desktop;
    let (agenda_state, calendar_error) = use_agenda(sync_calendar);

    let save = {
        let pending = pending.clone();
        let layout_edit = layout_edit.clone();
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
            let layout_edit = layout_edit.clone();
            spawn_local(async move {
                let result = api::call("preferences", &SavePreferences { value: &next }).await;
                *pending.borrow_mut() = false;
                saving.set(false);
                match result {
                    Ok(value) => {
                        prefs.set(value);
                        layout_edit.set(None);
                        feedback.set(String::new());
                    }
                    Err(fault) => feedback.set(fault.message),
                }
            });
        })
    };
    let connect = {
        let (prefs, save, agenda_state, calendar_error, saving, pending) = (
            prefs.clone(),
            save.clone(),
            agenda_state.clone(),
            calendar_error.clone(),
            saving.clone(),
            pending.clone(),
        );
        Callback::from(move |_| {
            if pending.replace(true) {
                return;
            }
            saving.set(true);
            let mut next = (*prefs).clone();
            let (save, agenda_state, calendar_error, saving, pending) = (
                save.clone(),
                agenda_state.clone(),
                calendar_error.clone(),
                saving.clone(),
                pending.clone(),
            );
            spawn_local(async move {
                let result = fetch_agenda(true).await;
                *pending.borrow_mut() = false;
                saving.set(false);
                match result {
                    Ok(data) if data.accessible => {
                        next.calendar_enabled = true;
                        agenda_state.set(data);
                        calendar_error.set(String::new());
                        save.emit(next);
                    }
                    Ok(_) => calendar_error
                        .set("Allow Dashed to read calendars in your device settings.".into()),
                    Err(fault) => calendar_error.set(fault.message),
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
    let edit = {
        let (state, prefs, save) = (layout_edit.clone(), prefs.clone(), save.clone());
        Callback::from(move |_| {
            if let Some(layout) = &*state {
                let mut value = (*prefs).clone();
                value.layout = layout.clone();
                save.emit(value);
            } else {
                state.set(Some(prefs.layout.clone()));
            }
        })
    };
    let stop_editing = {
        let state = layout_edit.clone();
        Callback::from(move |_| state.set(None))
    };
    let escape = {
        let state = layout_edit.clone();
        Callback::from(move |event: KeyboardEvent| {
            if event.key() == "Escape" && state.is_some() && !working {
                state.set(None);
            }
        })
    };
    let reset = {
        let (state, prefs, save) = (layout_edit.clone(), prefs.clone(), save.clone());
        Callback::from(move |_| {
            if !api::window()
                .confirm_with_message("Restore the default widget positions?")
                .unwrap_or(false)
            {
                return;
            }
            let mut layout = state.as_ref().unwrap_or(&prefs.layout).clone();
            layout.retain(|rect| rect.image.is_some());
            if state.is_some() {
                state.set(Some(layout));
            } else {
                let mut value = (*prefs).clone();
                value.layout = layout;
                save.emit(value);
            }
        })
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
    let move_widget = {
        let state = layout_edit.clone();
        Callback::from(move |layout| state.set(Some(layout)))
    };
    let editing = layout_edit.is_some();
    let visible_layout = layout::positioned(
        layout_edit.as_ref().unwrap_or(&prefs.layout),
        width.max(132.0),
        show_media,
        show_stats,
    );
    let images = visible_layout
        .iter()
        .filter(|rect| rect.image.is_some())
        .count();
    let at_image_limit = images >= MAX_IMAGES;
    let image_button = if *adding_image {
        "Adding image…"
    } else if at_image_limit {
        "Image limit reached"
    } else {
        "Add image"
    };
    use_scroll_to_new_image(frame.clone(), images, editing);
    let pick_image = {
        let picker = image_picker.clone();
        Callback::from(move |_| {
            if let Some(picker) = picker.cast::<HtmlInputElement>() {
                picker.click();
            }
        })
    };
    let add_image = {
        let (state, adding, feedback, layout) = (
            layout_edit.clone(),
            adding_image.clone(),
            feedback.clone(),
            visible_layout.clone(),
        );
        Callback::from(move |event: Event| {
            let Some(picker) = api::field::<HtmlInputElement>(&event) else {
                return;
            };
            let file = picker.files().and_then(|files| files.get(0));
            picker.set_value("");
            let Some(file) = file else {
                return;
            };
            if working || !editing || at_image_limit {
                return;
            }
            adding.set(true);
            let (state, adding, feedback, mut layout) = (
                state.clone(),
                adding.clone(),
                feedback.clone(),
                layout.clone(),
            );
            spawn_local(async move {
                match image::prepare(file).await {
                    Ok(photo) => {
                        if layout::place_image(
                            &mut layout,
                            width.max(132.0),
                            photo.image,
                            photo.width,
                            photo.height,
                        ) {
                            state.set(Some(layout));
                            feedback.set(String::new());
                        }
                    }
                    Err(fault) => feedback.set(fault.message),
                }
                adding.set(false);
            });
        })
    };
    let dismiss = {
        let feedback = feedback.clone();
        Callback::from(move |_| feedback.set(String::new()))
    };
    html! {
        <div class="shell" onkeydown={escape}>
            <header class="masthead">
                <div class="masthead-content">
                    <h1 class="brand"><img src="./assets/dashed.svg" alt="Dashed" width="36" height="36" /></h1>
                    <div class="header-actions">
                        if !network { <span class="offline-status">{icon("offline")}{"Offline"}</span> }
                        if editing {
                            <button class="button primary layout-done" disabled={working} onclick={edit}>
                                {icon("check")}{if *saving { "Saving…" } else { "Done" }}
                            </button>
                            <button class="button quiet cancel-edit" onclick={stop_editing} disabled={working}>{"Cancel"}</button>
                        } else {
                            <button class="icon-button header-icon" aria-label="Edit layout" title="Edit layout"
                                onclick={edit} disabled={*saving}>{icon("move")}</button>
                            <button class="icon-button header-icon" aria-label={if theme == "dark" { "Switch to light mode" } else { "Switch to dark mode" }}
                                onclick={choose_theme} disabled={*saving}>{icon(if theme == "dark" { "sun" } else { "moon" })}</button>
                            <button class="icon-button header-icon" aria-label="Settings" title="Settings" onclick={settings.clone()}>{icon("settings")}</button>
                        }
                    </div>
                </div>
            </header>
            if editing {
                <div class="edit-hint">
                    <span>{"Drag to move. Pull any border to resize."}</span>
                    <div class="edit-actions">
                        <input ref={image_picker} type="file" accept="image/*" hidden={true} onchange={add_image} />
                        <button class="button secondary" disabled={working || at_image_limit} onclick={pick_image}>
                            {icon("plus")}{image_button}
                        </button>
                        <button class="button quiet" disabled={working} onclick={reset.clone()}>{"Reset arrangement"}</button>
                    </div>
                </div>
            }
            if !feedback.is_empty() {
                <div class="workspace-alert" role="alert"><span>{&*feedback}</span>
                    <button class="icon-button" aria-label="Dismiss message" onclick={dismiss}>{icon("close")}</button></div>
            }
            <Board layout={visible_layout} update={move_widget} {editing} {working} {frame} {width} {show_media} {show_stats}>
                <Panel widget={Widget::Clock}><Clock {now} /></Panel>
                <Panel widget={Widget::Focus}><FocusTimer /></Panel>
                <Panel widget={Widget::Media}><NowPlaying playback={(*playback).clone()} settings={settings.clone()} /></Panel>
                <Panel widget={Widget::Stats}><DeviceStats /></Panel>
                <Panel widget={Widget::Tasks}><Tasks initial={props.initial.tasks.clone()} /></Panel>
                <Panel widget={Widget::Note}><Notepad initial={props.initial.note.clone()} /></Panel>
                <Panel widget={Widget::Calendar}><AgendaView {now} data={(*agenda_state).clone()} prefs={(*prefs).clone()}
                    {platform} online={network} error={(*calendar_error).clone()} settings={settings.clone()} /></Panel>
            </Board>
            if *show_settings {
                <Settings prefs={(*prefs).clone()} data={(*agenda_state).clone()} playback={(*playback).clone()} {platform}
                    {save} {connect} {reset} close={close_settings} online={network} busy={*saving} calendar_error={(*calendar_error).clone()} />
            }
        </div>
    }
}
