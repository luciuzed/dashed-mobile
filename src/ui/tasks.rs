use super::icon;
use crate::api;
use dashed_model::Task;
use serde::Serialize;
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlInputElement;
use yew::prelude::*;

#[derive(Serialize)]
struct TaskChange {
    id: Option<i64>,
    title: Option<String>,
    done: Option<bool>,
    remove: bool,
}

#[derive(Properties, PartialEq)]
pub(super) struct TaskProps {
    pub(super) initial: Vec<Task>,
}

#[function_component(Tasks)]
pub(super) fn tasks_view(props: &TaskProps) -> Html {
    let tasks = use_state(|| props.initial.clone());
    let input = use_state(String::new);
    let editing = use_state(|| None::<i64>);
    let rename = use_state(String::new);
    let busy = use_state(|| false);
    let lock = use_mut_ref(|| false);
    let error = use_state(String::new);
    let submit = {
        let (tasks, input, editing, busy, error, lock) = (
            tasks.clone(),
            input.clone(),
            editing.clone(),
            busy.clone(),
            error.clone(),
            lock.clone(),
        );
        Callback::from(move |change: TaskChange| {
            if lock.replace(true) {
                return;
            }
            busy.set(true);
            let (tasks, input, editing, busy, error, lock) = (
                tasks.clone(),
                input.clone(),
                editing.clone(),
                busy.clone(),
                error.clone(),
                lock.clone(),
            );
            spawn_local(async move {
                let adding = change.id.is_none();
                let renaming = change.id.is_some() && change.title.is_some();
                match api::call("change_task", &change).await {
                    Ok(items) => {
                        error.set(String::new());
                        tasks.set(items);
                        if adding {
                            input.set(String::new());
                        }
                        if renaming || change.remove {
                            editing.set(None);
                        }
                    }
                    Err(fault) => error.set(fault.message),
                }
                *lock.borrow_mut() = false;
                busy.set(false);
            });
        })
    };

    let update = |state: UseStateHandle<String>| {
        Callback::from(move |event: InputEvent| {
            if let Some(field) = api::field::<HtmlInputElement>(&event) {
                state.set(field.value());
            }
        })
    };
    let add = {
        let (input, submit) = (input.clone(), submit.clone());
        Callback::from(move |event: SubmitEvent| {
            event.prevent_default();
            if !input.trim().is_empty() {
                submit.emit(TaskChange {
                    id: None,
                    title: Some((*input).clone()),
                    done: None,
                    remove: false,
                });
            }
        })
    };
    let row = |item: &Task| {
        let id = item.id;
        let done = item.done;
        let toggle = {
            let submit = submit.clone();
            Callback::from(move |_| {
                submit.emit(TaskChange {
                    id: Some(id),
                    title: None,
                    done: Some(!done),
                    remove: false,
                })
            })
        };
        let remove = {
            let submit = submit.clone();
            Callback::from(move |_| {
                submit.emit(TaskChange {
                    id: Some(id),
                    title: None,
                    done: None,
                    remove: true,
                })
            })
        };
        let start = {
            let (editing, rename, title) = (editing.clone(), rename.clone(), item.title.clone());
            Callback::from(move |_| {
                rename.set(title.clone());
                editing.set(Some(id));
            })
        };
        let stop = {
            let editing = editing.clone();
            Callback::from(move |_| editing.set(None))
        };
        let commit = {
            let (submit, rename) = (submit.clone(), rename.clone());
            Callback::from(move |event: SubmitEvent| {
                event.prevent_default();
                if !rename.trim().is_empty() {
                    submit.emit(TaskChange {
                        id: Some(id),
                        title: Some((*rename).clone()),
                        done: None,
                        remove: false,
                    });
                }
            })
        };
        html! {
            <li key={id.to_string()} class={classes!("task-row", done.then_some("is-done"))}>
                <input type="checkbox" class="task-checkbox" checked={done} disabled={*busy}
                    aria-label={format!("{} {}", if done { "Reopen" } else { "Complete" }, item.title)} onchange={toggle} />
                if *editing == Some(id) {
                    <form class="rename-task" onsubmit={commit}>
                        <input type="text" aria-label="Task title" value={(*rename).clone()} oninput={update(rename.clone())}
                            maxlength="1000" required=true disabled={*busy} autofocus=true />
                        <button class="icon-button" type="submit" aria-label="Save task title" disabled={*busy || rename.trim().is_empty()}>{icon("check")}</button>
                        <button class="icon-button" type="button" aria-label="Cancel task edit" onclick={stop} disabled={*busy}>{icon("close")}</button>
                    </form>
                } else {
                    <span class="task-title">{&item.title}</span>
                    <button class="icon-button task-action" aria-label={format!("Rename {}", item.title)} onclick={start} disabled={*busy}>{icon("edit")}</button>
                    <button class="icon-button task-action" aria-label={format!("Delete {}", item.title)} onclick={remove} disabled={*busy}>{icon("trash")}</button>
                }
            </li>
        }
    };
    let complete = tasks.iter().filter(|item| item.done).count();
    let open = tasks.len() - complete;
    html! {
        <div class="tasks-body">
            <form class="task-input" onsubmit={add}>
                <input type="text" placeholder="Add a task…" aria-label="New task" value={(*input).clone()} oninput={update(input.clone())}
                    maxlength="1000" required=true disabled={*busy} />
                <button type="submit" class="button primary add-task" aria-label="Add task" disabled={*busy || input.trim().is_empty()}>{icon("plus")}</button>
            </form>
            if !error.is_empty() { <p class="widget-message" role="alert">{&*error}</p> }
            <div class="task-list">
                if open == 0 {
                    <p class="tasks-empty">{if complete == 0 { "No tasks yet" } else { "All tasks complete" }}</p>
                } else {
                    <ul class="plain-list" aria-label="Open tasks">{for tasks.iter().filter(|item| !item.done).map(row)}</ul>
                }
                if complete > 0 {
                    <details class="completed">
                        <summary>{icon("down")}{"Completed"}<span class="numeric">{complete}</span></summary>
                        <ul class="plain-list" aria-label="Completed tasks">{for tasks.iter().filter(|item| item.done).map(row)}</ul>
                    </details>
                }
            </div>
        </div>
    }
}
