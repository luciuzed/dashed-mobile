use super::icon;
use dashed_model::{Agenda, Platform, Preferences, Theme};
use web_sys::HtmlDialogElement;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub(super) struct Props {
    pub prefs: Preferences,
    pub data: Agenda,
    pub platform: Platform,
    pub save: Callback<Preferences>,
    pub connect: Callback<MouseEvent>,
    pub reset: Callback<MouseEvent>,
    pub close: Callback<web_sys::Event>,
    pub online: bool,
    pub busy: bool,
    pub calendar_error: String,
}

#[function_component(Settings)]
pub(super) fn settings(props: &Props) -> Html {
    let dialog = use_node_ref();
    {
        let dialog = dialog.clone();
        use_effect_with((), move |_| {
            if let Some(dialog) = dialog.cast::<HtmlDialogElement>() {
                let _ = dialog.show_modal();
            }
            || ()
        });
    }
    let close = Callback::from({
        let dialog = dialog.clone();
        move |_| {
            if let Some(dialog) = dialog.cast::<HtmlDialogElement>() {
                dialog.close();
            }
        }
    });

    let save = |value: Preferences| {
        let save = props.save.clone();
        Callback::from(move |_| save.emit(value.clone()))
    };
    let theme = |value| {
        let mut prefs = props.prefs.clone();
        prefs.theme = value;
        save(prefs)
    };
    let mut disconnect = props.prefs.clone();
    disconnect.calendar_enabled = false;
    disconnect.calendar_ids = None;
    let description = if !props.online {
        "Calendar event sync is paused while offline."
    } else if props.data.accessible {
        "Read-only access to your selected calendars."
    } else {
        "Allow access to Google calendars synced to this device."
    };
    html! {
        <dialog ref={dialog} class="settings" aria-labelledby="settings-title" onclose={props.close.clone()}>
            <div class="dialog-title">
                <h2 id="settings-title">{"Settings"}</h2>
                <button class="icon-button" aria-label="Close settings" title="Close settings" onclick={close}>{icon("close")}</button>
            </div>
            <div class="settings-body">
                <section class="settings-row">
                    <div><h3>{"Appearance"}</h3><p>{"Choose a theme for this device."}</p></div>
                    <div class="segmented" aria-label="Appearance">
                        {for [(Theme::System, "System"), (Theme::Light, "Light"), (Theme::Dark, "Dark")].map(|(value, label)| html! {
                            <button class="button" aria-pressed={(props.prefs.theme == value).to_string()}
                                disabled={props.busy} onclick={theme(value)}>{label}</button>
                        })}
                    </div>
                </section>
                if props.platform != Platform::Desktop {
                    <section class="calendar-settings">
                        <div class="settings-row"><div><h3>{"Google Calendar"}</h3><p>{description}</p></div></div>
                        if !props.calendar_error.is_empty() {
                            <p class="widget-message" role="alert">{&props.calendar_error}</p>
                        }
                        <div class="settings-actions">
                            if !props.data.accessible {
                                <button class="button primary" disabled={props.busy || !props.online} onclick={props.connect.clone()}>
                                    {if props.prefs.calendar_enabled { "Reconnect" } else { "Connect" }}
                                </button>
                            }
                            if props.prefs.calendar_enabled {
                                <button class="button secondary" disabled={props.busy} onclick={save(disconnect)}>{"Disconnect"}</button>
                            }
                        </div>
                        if props.data.accessible && !props.data.sources.is_empty() {
                            <fieldset class="calendar-options" disabled={props.busy}>
                                <legend>{"Calendars to show"}</legend>
                                {for props.data.sources.iter().map(|source| {
                                    let mut next = props.prefs.clone();
                                    let ids = next.calendar_ids.get_or_insert_with(|| props.data.sources.iter().map(|source| source.id.clone()).collect());
                                    let checked = ids.contains(&source.id);
                                    if checked { ids.retain(|id| *id != source.id); } else { ids.push(source.id.clone()); }
                                    let update = props.save.clone();
                                    html! {
                                        <label class="calendar-option"><input type="checkbox" {checked}
                                            onchange={Callback::from(move |_| update.emit(next.clone()))} />
                                            <span>{&source.title}<small>{&source.account}</small></span></label>
                                    }
                                })}
                            </fieldset>
                        }
                    </section>
                }
                <section class="settings-row">
                    <div><h3>{"Arrangement"}</h3><p>{"Restore the default widget positions."}</p></div>
                    <button class="button secondary" disabled={props.busy} onclick={props.reset.clone()}>{"Reset"}</button>
                </section>
            </div>
        </dialog>
    }
}
