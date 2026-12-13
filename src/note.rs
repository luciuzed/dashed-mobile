use crate::api;
use dashed_model::Note;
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

const AUTOSAVE_DELAY_MS: u32 = 400;

struct Draft {
    value: Note,
    persisted: u64,
    pending: Option<Timeout>,
}

type DraftRef = Rc<RefCell<Draft>>;

#[derive(Serialize)]
struct Edit<'a> {
    text: &'a str,
    revision: u64,
}

async fn save_draft(note: &Note) -> dashed_model::Reply<Note> {
    let edit = Edit {
        text: &note.text,
        revision: note.revision,
    };
    api::call("save_draft", &edit).await
}

fn flush(draft: DraftRef, status: UseStateHandle<String>) {
    let note = {
        let draft = draft.borrow();
        if draft.persisted >= draft.value.revision {
            return;
        }
        draft.value.clone()
    };
    spawn_local(async move {
        let result = save_draft(&note).await;
        let mut draft = draft.borrow_mut();
        if let Ok(saved) = &result {
            draft.persisted = draft.persisted.max(saved.revision);
        }
        if draft.value.revision == note.revision {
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
    });
    let current = use_state(|| props.initial.clone());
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
            if !dashed_model::valid_note_text(&text) {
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
            state.pending = Some(Timeout::new(AUTOSAVE_DELAY_MS, move || {
                flush(draft, status)
            }));
        })
    };

    html! {
        <div class="notes-body">
            <div class="note-toolbar">
                <div class="note-file" title={current.name.as_deref().unwrap_or("Untitled").to_owned()}>
                    {crate::ui::icon("notes")}
                    <span>{current.name.as_deref().unwrap_or("Untitled")}</span>
                    if current.dirty { <span class="dirty-dot" aria-label="Unsaved file">{"●"}</span> }
                </div>
            </div>
            <textarea aria-label="Notepad text" placeholder="Write a note…" value={current.text.clone()} oninput={input}
                spellcheck="false" />
            <div class="note-status" role="status">
                <span>{&*status}</span><span><span class="numeric">{current.text.chars().count()}</span>{" characters"}</span>
            </div>
        </div>
    }
}
