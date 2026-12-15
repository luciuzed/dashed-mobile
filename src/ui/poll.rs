use crate::api;
use dashed_model::Reply;
use gloo_events::EventListener;
use gloo_timers::callback::Interval;
use serde::{Serialize, de::DeserializeOwned};
use std::{cell::Cell, rc::Rc};
use wasm_bindgen_futures::spawn_local;
use web_sys::VisibilityState;
use yew::prelude::*;

#[derive(Clone, Copy)]
enum PollState {
    Idle,
    Pending,
    Closed,
}

#[hook]
pub(super) fn use_device_poll<T, A>(
    command: &'static str,
    enabled: bool,
    interval_ms: u32,
    args: fn() -> A,
    receive: Callback<Reply<T>>,
) where
    T: DeserializeOwned + 'static,
    A: Serialize + 'static,
{
    let latest = use_mut_ref(|| receive.clone());
    *latest.borrow_mut() = receive;
    use_effect_with(
        (command, enabled, interval_ms),
        move |&(command, enabled, interval_ms)| {
            // Ignore late replies after the widget is disabled or unmounted.
            let state = Rc::new(Cell::new(PollState::Idle));
            let listeners = enabled.then(|| {
                let request = state.clone();
                let refresh = move || {
                    if !matches!(request.get(), PollState::Idle)
                        || api::document().visibility_state() != VisibilityState::Visible
                    {
                        return;
                    }
                    request.set(PollState::Pending);
                    let (request, latest) = (request.clone(), latest.clone());
                    spawn_local(async move {
                        let result = api::call(command, &args()).await;
                        if matches!(request.get(), PollState::Pending) {
                            request.set(PollState::Idle);
                            let receive = latest.borrow().clone();
                            receive.emit(result);
                        }
                    });
                };
                refresh();
                let focus = refresh.clone();
                let visible = refresh.clone();
                (
                    Interval::new(interval_ms, refresh),
                    EventListener::new(&api::window(), "focus", move |_| focus()),
                    EventListener::new(&api::document(), "visibilitychange", move |_| visible()),
                )
            });
            move || {
                state.set(PollState::Closed);
                drop(listeners);
            }
        },
    );
}
