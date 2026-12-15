use chrono::Local;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub(super) struct ClockProps {
    pub(super) now: chrono::DateTime<Local>,
}

#[function_component(Clock)]
pub(super) fn clock(props: &ClockProps) -> Html {
    let now = props.now;
    let date = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(
        now.timestamp_millis() as f64
    ));
    let options = |items: &[(&str, &str)]| {
        let values = js_sys::Object::new();
        for (key, value) in items {
            let _ = js_sys::Reflect::set(&values, &(*key).into(), &(*value).into());
        }
        js_sys::Intl::DateTimeFormat::new(&js_sys::Array::new(), &values)
    };
    let clock = options(&[("hour", "2-digit"), ("minute", "2-digit")]);
    let parts = clock.format_to_parts(&date);
    let mut digits = String::new();
    let mut period = String::new();
    for part in parts.iter() {
        let key = js_sys::Reflect::get(&part, &"type".into())
            .ok()
            .and_then(|value| value.as_string());
        let value = js_sys::Reflect::get(&part, &"value".into())
            .ok()
            .and_then(|value| value.as_string())
            .unwrap_or_default();
        if key.as_deref() == Some("dayPeriod") {
            period = value;
        } else {
            digits.push_str(&value);
        }
    }
    let date_text = options(&[("weekday", "long"), ("month", "long"), ("day", "numeric")])
        .format()
        .call1(&wasm_bindgen::JsValue::UNDEFINED, &date)
        .ok()
        .and_then(|value| value.as_string())
        .unwrap_or_else(|| now.format("%A, %B %-d").to_string());
    html! {
        <div class="clock-body">
            <div class="clock-values">
                <time class="clock-digits" datetime={now.to_rfc3339()}>{digits.trim()}</time>
                if !period.is_empty() { <span class="clock-period">{period}</span> }
            </div>
            <div class="clock-date">{date_text}</div>
        </div>
    }
}
