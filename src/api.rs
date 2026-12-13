use dashed_model::{Fault, Reply};
use js_sys::Promise;
use serde::{Serialize, de::DeserializeOwned};
use wasm_bindgen::{JsCast, JsValue, prelude::wasm_bindgen};
use wasm_bindgen_futures::JsFuture;
use web_sys::{Document, Window};

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(catch, js_namespace = ["window", "__TAURI__", "core"], js_name = invoke)]
    fn invoke(command: &str, args: JsValue) -> Result<Promise, JsValue>;
}

pub async fn call<T: DeserializeOwned>(command: &str, args: &impl Serialize) -> Reply<T> {
    let args = args
        .serialize(&serde_wasm_bindgen::Serializer::json_compatible())
        .map_err(|_| Fault::new("Could not prepare that action."))?;
    let failure = |value: JsValue| {
        serde_wasm_bindgen::from_value::<Fault>(value.clone()).unwrap_or_else(|_| {
            Fault::new(
                value
                    .as_string()
                    .unwrap_or_else(|| "Could not complete that action.".to_owned()),
            )
        })
    };
    let result = JsFuture::from(invoke(command, args).map_err(failure)?)
        .await
        .map_err(failure)?;
    serde_wasm_bindgen::from_value(result)
        .map_err(|_| Fault::new("Dashed could not read the result."))
}

pub fn window() -> Window {
    web_sys::window().expect("the Dashed window")
}

pub fn document() -> Document {
    window().document().expect("the Dashed document")
}

pub fn field<T: JsCast>(event: &web_sys::Event) -> Option<T> {
    event.target()?.dyn_into().ok()
}
