use super::icon;
use dashed_model::{Preferences, Theme};
use web_sys::HtmlDialogElement;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub(super) struct Props {
    pub prefs: Preferences,
    pub save: Callback<Preferences>,
    pub close: Callback<web_sys::Event>,
    pub busy: bool,
    pub reset: Callback<MouseEvent>,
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
                <section class="settings-row">
                    <div><h3>{"Arrangement"}</h3><p>{"Restore the default widget positions."}</p></div>
                    <button class="button secondary" disabled={props.busy} onclick={props.reset.clone()}>{"Reset"}</button>
                </section>
            </div>
        </dialog>
    }
}
