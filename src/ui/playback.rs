use super::{icon, poll::use_device_poll};
use crate::api;
use dashed_model::{Playback, PlaybackAction, Reply};
use serde::Serialize;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

#[hook]
pub(super) fn use_playback(enabled: bool) -> UseStateHandle<Playback> {
    let playback = use_state(Playback::default);
    let current = playback.clone();
    use_device_poll(
        "device_playback",
        enabled,
        2_500,
        || (),
        Callback::from(move |result: Reply<Playback>| {
            // Stop offering controls for a stale session when a poll fails.
            current.set(result.unwrap_or_default());
        }),
    );
    playback
}

#[derive(Properties, PartialEq)]
pub(super) struct PlaybackProps {
    pub(super) playback: Playback,
    pub(super) settings: Callback<MouseEvent>,
}

#[derive(Serialize)]
struct PlayCommand {
    session: String,
    action: PlaybackAction,
}

#[function_component(NowPlaying)]
pub(super) fn now_playing(props: &PlaybackProps) -> Html {
    let error = use_state(String::new);
    let playing = props.playback.playing;
    let session = props.playback.session.clone();
    let transport = |action| {
        let (label, glyph) = match action {
            PlaybackAction::Previous => ("Previous track", "previous"),
            PlaybackAction::Play => ("Play", "play"),
            PlaybackAction::Pause => ("Pause", "pause"),
            PlaybackAction::Next => ("Next track", "next"),
        };
        let disabled = session.is_none() || !props.playback.actions.contains(&action);
        let (session, error) = (session.clone(), error.clone());
        let onclick = Callback::from(move |_| {
            let Some(session) = session.clone() else {
                return;
            };
            let error = error.clone();
            spawn_local(async move {
                let command = PlayCommand { session, action };
                let message = match api::call::<()>("playback_action", &command).await {
                    Ok(()) => String::new(),
                    Err(fault) => fault.message,
                };
                error.set(message);
            });
        });
        let main = matches!(action, PlaybackAction::Play | PlaybackAction::Pause);
        html! {
            <button class={classes!("icon-button", main.then_some("transport-main"))}
                aria-label={label} title={label} {disabled} {onclick}>{icon(glyph)}</button>
        }
    };
    let title = if !props.playback.title.is_empty() {
        &props.playback.title
    } else if session.is_some() {
        "Untitled media"
    } else {
        "Nothing playing"
    };
    let artist = if !props.playback.accessible {
        "Allow notification access in Settings"
    } else if session.is_none() {
        "Start playback in a media app"
    } else {
        &props.playback.artist
    };
    html! {
        <div class="media-body">
            <div class="media-details">
                <div class="track">
                    <div class="track-title">{title}</div>
                    <div class="track-source">{artist}</div>
                </div>
                <div class="media-artwork">
                    if let Some(artwork) = &props.playback.artwork {
                        <img src={artwork.clone()} alt="" />
                    } else { {icon("media")} }
                </div>
            </div>
            <div class="transport">
                {transport(PlaybackAction::Previous)}
                {transport(if playing { PlaybackAction::Pause } else { PlaybackAction::Play })}
                {transport(PlaybackAction::Next)}
            </div>
            if !props.playback.accessible {
                <button class="button secondary" onclick={props.settings.clone()}>{"Open settings"}</button>
            }
            if !error.is_empty() { <p class="widget-message" role="alert">{&*error}</p> }
        </div>
    }
}
