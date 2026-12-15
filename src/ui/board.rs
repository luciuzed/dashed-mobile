use super::{api, icon, layout::move_rect};
use dashed_model::{Widget, WidgetImage, WidgetRect};
use gloo_events::EventListener;
use gloo_timers::callback::Interval;
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement};
use yew::prelude::*;

const EDGES: [&str; 8] = ["n", "s", "e", "w", "ne", "nw", "se", "sw"];

#[derive(Properties, PartialEq)]
pub(super) struct Props {
    pub layout: Vec<WidgetRect>,
    pub working: bool,
    pub editing: bool,
    pub frame: NodeRef,
    pub width: f64,
    pub show_media: bool,
    pub show_stats: bool,
    pub children: ChildrenWithProps<Panel>,
    pub update: Callback<Vec<WidgetRect>>,
}

#[derive(Properties, PartialEq)]
pub(super) struct PanelProps {
    pub widget: Widget,
    pub children: Children,
}

#[function_component(Panel)]
pub(super) fn panel(props: &PanelProps) -> Html {
    html! { {for props.children.iter()} }
}

#[derive(Clone)]
struct Gesture {
    pointer: i32,
    start_x: f64,
    start_y: f64,
    start_scroll: i32,
    x: f64,
    y: f64,
    rect: WidgetRect,
    edge: &'static str,
}

#[derive(Properties, PartialEq)]
struct PhotoProps {
    image: WidgetImage,
}

#[function_component(Photo)]
fn photo(props: &PhotoProps) -> Html {
    let image = &props.image;
    let source = use_memo(image.source.clone(), |source| {
        AttrValue::from(source.to_string())
    });
    html! {
        <img class={image.cropped.then_some("is-cropped")} src={(*source).clone()} alt={image.name.clone()} draggable="false" />
    }
}

fn replace_rect(layout: &mut [WidgetRect], picked: &WidgetRect) {
    let mut stack: Vec<_> = layout.iter().map(|rect| (rect.widget, rect.z)).collect();
    stack.sort_by_key(|(widget, z)| (*widget == picked.widget, *z));
    for rect in layout {
        let z = stack
            .iter()
            .position(|(widget, _)| *widget == rect.widget)
            .expect("every widget has a layer")
            + 1;
        if rect.widget == picked.widget {
            *rect = picked.clone();
        }
        rect.z = z;
    }
}

#[hook]
pub(super) fn use_board_width(frame: NodeRef) -> f64 {
    let width = use_state_eq(|| 0_u32);
    let current = width.clone();
    use_effect_with((), move |_| {
        let measure = move || {
            if let Some(frame) = frame.cast::<HtmlElement>()
                && frame.client_width() > 0
            {
                current.set(frame.client_width() as u32);
            }
        };
        measure();
        let resize = EventListener::new(&api::window(), "resize", move |_| measure());
        move || drop(resize)
    });
    f64::from(*width)
}

#[function_component(Board)]
pub(super) fn board(props: &Props) -> Html {
    let live = use_mut_ref(Vec::<WidgetRect>::new);
    let gesture = use_mut_ref(|| None::<Gesture>);
    let rects = &props.layout;
    let board_width = props.width;
    *live.borrow_mut() = rects.clone();

    let update_rect = {
        let (live, update) = (live.clone(), props.update.clone());
        Callback::from(move |rect: WidgetRect| {
            let mut rects = live.borrow_mut();
            replace_rect(&mut rects, &rect);
            let layout = rects.clone();
            drop(rects);
            update.emit(layout);
        })
    };
    let apply_pointer = {
        let (frame, gesture, update_rect) =
            (props.frame.clone(), gesture.clone(), update_rect.clone());
        Callback::from(move |()| {
            let Some(state) = gesture.borrow().clone() else {
                return;
            };
            let Some(frame) = frame.cast::<HtmlElement>() else {
                return;
            };
            update_rect.emit(move_rect(
                &state.rect,
                state.edge,
                state.x - state.start_x,
                state.y - state.start_y + f64::from(frame.scroll_top() - state.start_scroll),
                board_width,
            ));
        })
    };
    {
        let (frame, gesture, apply_pointer) =
            (props.frame.clone(), gesture.clone(), apply_pointer.clone());
        use_effect_with(
            (props.editing, props.working, board_width),
            move |&(editing, working, _)| {
                if !editing || *working {
                    gesture.borrow_mut().take();
                }
                let interval = (editing && !working).then(|| {
                    Interval::new(24, move || {
                        let Some(y) = gesture.borrow().as_ref().map(|state| state.y) else {
                            return;
                        };
                        let Some(frame) = frame.cast::<HtmlElement>() else {
                            return;
                        };
                        let bounds = frame.get_bounding_client_rect();
                        let step = if y < bounds.top() + 40.0 {
                            -12
                        } else if y > bounds.bottom() - 40.0 {
                            12
                        } else {
                            return;
                        };
                        let scroll = frame.scroll_top();
                        frame.set_scroll_top(scroll + step);
                        if frame.scroll_top() != scroll {
                            apply_pointer.emit(());
                        }
                    })
                });
                move || drop(interval)
            },
        );
    }

    let handle = |rect: &WidgetRect, edge| {
        let down = {
            let (frame, gesture, update_rect, working) = (
                props.frame.clone(),
                gesture.clone(),
                update_rect.clone(),
                props.working,
            );
            let rect = rect.clone();
            Callback::from(move |event: PointerEvent| {
                if working || event.button() != 0 || gesture.borrow().is_some() {
                    return;
                }
                let Some(button) = event
                    .target()
                    .and_then(|target| target.dyn_into::<Element>().ok())
                    .and_then(|element| element.closest("button").ok().flatten())
                else {
                    return;
                };
                let Some(frame) = frame.cast::<HtmlElement>() else {
                    return;
                };
                if button.set_pointer_capture(event.pointer_id()).is_err() {
                    return;
                }
                event.prevent_default();
                let x = f64::from(event.client_x());
                let y = f64::from(event.client_y());
                *gesture.borrow_mut() = Some(Gesture {
                    pointer: event.pointer_id(),
                    start_x: x,
                    start_y: y,
                    start_scroll: frame.scroll_top(),
                    x,
                    y,
                    rect: rect.clone(),
                    edge,
                });
                update_rect.emit(rect.clone());
            })
        };
        let drag = {
            let (gesture, apply_pointer) = (gesture.clone(), apply_pointer.clone());
            Callback::from(move |event: PointerEvent| {
                {
                    let mut gesture = gesture.borrow_mut();
                    let Some(state) = gesture
                        .as_mut()
                        .filter(|state| state.pointer == event.pointer_id())
                    else {
                        return;
                    };
                    state.x = f64::from(event.client_x());
                    state.y = f64::from(event.client_y());
                }
                apply_pointer.emit(());
            })
        };
        let end = {
            let (gesture, drag) = (gesture.clone(), drag.clone());
            Callback::from(move |event: PointerEvent| {
                if !gesture
                    .borrow()
                    .as_ref()
                    .is_some_and(|state| state.pointer == event.pointer_id())
                {
                    return;
                }
                if event.type_() == "pointerup" {
                    drag.emit(event);
                }
                gesture.borrow_mut().take();
            })
        };
        let key = {
            let (update_rect, rect, working) = (update_rect.clone(), rect.clone(), props.working);
            Callback::from(move |event: KeyboardEvent| {
                if working {
                    return;
                }
                let (x, y) = match event.key().as_str() {
                    "ArrowLeft" => (-1.0, 0.0),
                    "ArrowRight" => (1.0, 0.0),
                    "ArrowUp" => (0.0, -1.0),
                    "ArrowDown" => (0.0, 1.0),
                    _ => return,
                };
                event.prevent_default();
                update_rect.emit(move_rect(&rect, edge, x, y, board_width));
            })
        };
        let moving = edge == "move";
        let direction = match edge {
            "n" => "top edge",
            "s" => "bottom edge",
            "w" => "left edge",
            "e" => "right edge",
            "ne" => "top-right corner",
            "nw" => "top-left corner",
            "se" => "bottom-right corner",
            "sw" => "bottom-left corner",
            _ => "",
        };
        let name = rect
            .image
            .as_ref()
            .map_or(rect.widget.label(), |image| image.name.as_str());
        html! {
            <button type="button" disabled={props.working} class={if moving { "icon-button drag-handle".to_owned() } else { format!("resize-handle handle-{edge}") }}
                aria-label={if moving { format!("Move {name}") } else { format!("Resize {direction} of {name}") }}
                onpointerdown={down} onpointermove={drag} onpointerup={end.clone()} onpointercancel={end.clone()} onlostpointercapture={end} onkeydown={key}>
                {if moving { icon("move") } else { Html::default() }}
            </button>
        }
    };

    let visible = || {
        rects.iter().filter(|rect| {
            (rect.widget != Widget::Media || props.show_media)
                && (rect.widget != Widget::Stats || props.show_stats)
        })
    };
    let bottom = visible()
        .map(|rect| rect.y + rect.height)
        .fold(0.0, f64::max)
        + 24.0;
    html! {
        <main ref={props.frame.clone()} class={classes!("board-frame", props.editing.then_some("is-editing"))} aria-label="Dashboard">
            if board_width > 0.0 {
                <div class="board" style={format!("height:{bottom}px")}>
                    {for visible().map(|rect| {
                        let widget = rect.widget;
                        let move_handle = if props.editing { handle(rect, "move") } else { Html::default() };
                        let resize_handles = if props.editing {
                            html! { {for EDGES.map(|edge| handle(rect, edge))} }
                        } else {
                            Html::default()
                        };
                        let style = format!("left:{}px;top:{}px;width:{}px;height:{}px;z-index:{}",rect.x,rect.y,rect.width,rect.height,rect.z);
                        if let (Widget::Image(id), Some(image)) = (widget, &rect.image) {
                            let remove = {
                                let (gesture, live, update) = (gesture.clone(), live.clone(), props.update.clone());
                                Callback::from(move |_| {
                                    if gesture.borrow().is_some() {
                                        return;
                                    }
                                    let mut rects = live.borrow().clone();
                                    rects.retain(|rect| rect.widget != widget);
                                    update.emit(rects);
                                })
                            };
                            return html! {
                                <section key={format!("image-{id}")} class="widget widget-image" aria-label={image.name.clone()} {style}>
                                    <Photo image={image.clone()} />
                                    if props.editing {
                                        <div class="image-actions">
                                            {move_handle}
                                            <button class="icon-button" aria-label={format!("Remove {}", image.name)} title="Remove image"
                                                disabled={props.working} onclick={remove}>{icon("trash")}</button>
                                        </div>
                                    }
                                    {resize_handles}
                                </section>
                            };
                        }
                        let heading = match widget {
                            Widget::Clock | Widget::Image(_) => "",
                            Widget::Tasks => "tasks",
                            Widget::Note => "notes",
                            Widget::Calendar => "calendar",
                            Widget::Media => "media",
                            Widget::Focus => "timer",
                            Widget::Stats => "pulse",
                        };
                        let panel = props.children.iter().find(|panel| panel.props.widget == widget);
                        html! {
                            <section key={widget.id()} class={format!("widget widget-{}",widget.id())} data-widget={widget.id()}
                                aria-label={widget.label()} {style}>
                                if widget == Widget::Clock {
                                    {move_handle}
                                } else {
                                    <div class="widget-header">
                                        <div class="widget-label">{icon(heading)}<h2>{widget.label()}</h2></div>
                                        {move_handle}
                                    </div>
                                }
                                <div class="widget-body" inert={props.editing}>{panel}</div>
                                {resize_handles}
                            </section>
                        }
                    })}
                </div>
            }
        </main>
    }
}
