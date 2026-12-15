use crate::api;
use dashed_model::{DocumentAction, Note};
use gloo_events::EventListener;
use gloo_timers::callback::Timeout;
use serde::Serialize;
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen_futures::spawn_local;
use web_sys::{HtmlTextAreaElement, VisibilityState};
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct Props {
    pub initial: Note,
}

struct Draft {
    value: Note,
    persisted: u64,
    pending: Option<Timeout>,
    locked: bool,
}

type DraftRef = Rc<RefCell<Draft>>;

#[derive(Serialize)]
struct Edit<'a> {
    text: &'a str,
    revision: u64,
}

#[derive(Serialize)]
struct Action {
    action: DocumentAction,
    revision: u64,
    discard: bool,
}

fn flush(draft: DraftRef, status: UseStateHandle<String>) {
    let note = {
        let draft = draft.borrow();
        if draft.locked || draft.persisted >= draft.value.revision {
            return;
        }
        draft.value.clone()
    };
    spawn_local(async move {
        let result = api::call::<Note>(
            "save_draft",
            &Edit {
                text: &note.text,
                revision: note.revision,
            },
        )
        .await;
        let mut draft = draft.borrow_mut();
        if let Ok(saved) = &result {
            draft.persisted = draft.persisted.max(saved.revision);
        }
        if draft.value.revision == note.revision && !draft.locked {
            status.set(match result {
                Ok(_) => "Draft saved locally".into(),
                Err(error) => error.message,
            });
        }
    });
}

#[function_component(Notepad)]
pub fn notepad(props: &Props) -> Html {
    let draft = use_mut_ref(|| Draft {
        value: props.initial.clone(),
        persisted: props.initial.revision,
        pending: None,
        locked: false,
    });
    let current = use_state(|| props.initial.clone());
    let busy = use_state(|| false);
    let status = use_state(|| "Draft saved locally".to_owned());

    {
        let (draft, status) = (draft.clone(), status.clone());
        use_effect_with((), move |_| {
            let document = api::document();
            let listener = EventListener::new(&document.clone(), "visibilitychange", move |_| {
                if document.visibility_state() == VisibilityState::Hidden {
                    flush(draft.clone(), status.clone());
                }
            });
            move || drop(listener)
        });
    }

    let input = {
        let (draft, current, status) = (draft.clone(), current.clone(), status.clone());
        Callback::from(move |event: InputEvent| {
            let Some(input) = api::field::<HtmlTextAreaElement>(&event) else {
                return;
            };
            let text = input.value();
            let mut state = draft.borrow_mut();
            if state.locked || text.len() > 2 * 1024 * 1024 || text.contains('\0') {
                input.set_value(&state.value.text);
                status.set("Use plain text up to 2 MiB.".into());
                return;
            }
            if state.value.text == text {
                return;
            }
            state.value.text = text;
            state.value.revision += 1;
            state.value.dirty = true;
            current.set(state.value.clone());
            status.set("Saving draft…".into());
            let (draft, status) = (draft.clone(), status.clone());
            state.pending = Some(Timeout::new(400, move || flush(draft, status)));
        })
    };

    let act = |action| {
        let (draft, current, busy, status) =
            (draft.clone(), current.clone(), busy.clone(), status.clone());
        Callback::from(move |_| {
            let original = {
                let mut state = draft.borrow_mut();
                if state.locked {
                    return;
                }
                let replacing = matches!(action, DocumentAction::New | DocumentAction::Open);
                if replacing
                    && state.value.dirty
                    && !api::window()
                        .confirm_with_message("Replace the current unsaved draft?")
                        .unwrap_or(false)
                {
                    return;
                }
                state.pending.take();
                state.locked = true;
                state.value.clone()
            };
            busy.set(true);
            let (draft, current, busy, status) =
                (draft.clone(), current.clone(), busy.clone(), status.clone());
            spawn_local(async move {
                let saved = api::call::<Note>(
                    "save_draft",
                    &Edit {
                        text: &original.text,
                        revision: original.revision,
                    },
                )
                .await;
                let result = match saved {
                    Ok(saved) => {
                        draft.borrow_mut().persisted = saved.revision;
                        api::call::<Option<Note>>(
                            "document_action",
                            &Action {
                                action,
                                revision: saved.revision,
                                discard: true,
                            },
                        )
                        .await
                    }
                    Err(error) => Err(error),
                };
                let mut state = draft.borrow_mut();
                state.locked = false;
                status.set(match result {
                    Ok(Some(note)) => {
                        state.persisted = note.revision;
                        state.value = note.clone();
                        current.set(note);
                        if matches!(action, DocumentAction::Save | DocumentAction::SaveAs) {
                            "File saved".into()
                        } else {
                            "Draft saved locally".into()
                        }
                    }
                    Ok(None) => "Draft saved locally".into(),
                    Err(error) => error.message,
                });
                busy.set(false);
            });
        })
    };

    let quick_save = act(DocumentAction::Save);
    let quick_save_as = act(DocumentAction::SaveAs);
    let keyboard = Callback::from(move |event: KeyboardEvent| {
        if (event.ctrl_key() || event.meta_key()) && event.key().eq_ignore_ascii_case("s") {
            event.prevent_default();
            let trigger = MouseEvent::new("click");
            if let Ok(trigger) = trigger {
                if event.shift_key() {
                    quick_save_as.emit(trigger);
                } else {
                    quick_save.emit(trigger);
                }
            }
        }
    });
    html! {
        <div class="notes-body">
            <div class="note-toolbar">
                <div class="note-file" title={current.name.as_deref().unwrap_or("Untitled").to_owned()}>
                    {crate::ui::icon("notes")}
                    <span>{current.name.as_deref().unwrap_or("Untitled")}</span>
                    if current.dirty { <span class="dirty-dot" aria-label="Unsaved file">{"●"}</span> }
                </div>
                <div class="note-controls">
                    <button class="button quiet" disabled={*busy} onclick={act(DocumentAction::New)}>{"New"}</button>
                    <button class="button quiet" disabled={*busy} onclick={act(DocumentAction::Open)}>{"Open"}</button>
                    <button class="button quiet note-save" disabled={*busy} onclick={act(DocumentAction::Save)}>{"Save"}</button>
                    <button class="button quiet" disabled={*busy} onclick={act(DocumentAction::SaveAs)}>{"Save As"}</button>
                </div>
            </div>
            <textarea aria-label="Notepad text" placeholder="Write a note…" value={current.text.clone()} oninput={input}
                readonly={*busy} onkeydown={keyboard} spellcheck="false" />
            <div class="note-status" role="status">
                <span>{&*status}</span><span><span class="numeric">{current.text.chars().count()}</span>{" characters"}</span>
            </div>
        </div>
    }
}
