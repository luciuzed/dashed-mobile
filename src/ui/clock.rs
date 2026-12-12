use chrono::Local;
use js_sys::{Date, Intl::DateTimeFormat, Reflect};
use wasm_bindgen::JsValue;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub(super) struct ClockProps {
    pub(super) now: chrono::DateTime<Local>,
}

fn formatter(options: &[(&str, &str)]) -> DateTimeFormat {
    let values = js_sys::Object::new();
    for &(key, value) in options {
        let _ = Reflect::set(&values, &key.into(), &value.into());
    }
    DateTimeFormat::new(&js_sys::Array::new(), &values)
}

fn part_text(part: &JsValue, key: &str) -> String {
    Reflect::get(part, &key.into())
        .ok()
        .and_then(|value| value.as_string())
        .unwrap_or_default()
}

#[function_component(Clock)]
pub(super) fn clock(props: &ClockProps) -> Html {
    let now = props.now;
    let date = Date::new(&JsValue::from_f64(now.timestamp_millis() as f64));
    let clock = formatter(&[("hour", "2-digit"), ("minute", "2-digit")]);
    let parts = clock.format_to_parts(&date);
    let mut digits = String::new();
    let mut period = String::new();
    for part in parts.iter() {
        let value = part_text(&part, "value");
        if part_text(&part, "type") == "dayPeriod" {
            period = value;
        } else {
            digits.push_str(&value);
        }
    }
    let date_text = formatter(&[("weekday", "long"), ("month", "long"), ("day", "numeric")])
        .format()
        .call1(&JsValue::UNDEFINED, &date)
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
