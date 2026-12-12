use wasm_bindgen::JsCast;
use web_sys::{Document, Window};

pub fn window() -> Window {
    web_sys::window().expect("the Dashed window")
}

pub fn document() -> Document {
    window().document().expect("the Dashed document")
}

pub fn field<T: JsCast>(event: &web_sys::Event) -> Option<T> {
    event.target()?.dyn_into().ok()
}
