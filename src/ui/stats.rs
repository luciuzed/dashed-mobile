use super::poll::use_device_poll;
use dashed_model::{Reply, SystemStats};
use yew::prelude::*;

fn metric(label: &str, load: Option<f64>, detail: Option<String>) -> Html {
    let percent = load
        .filter(|load| load.is_finite())
        .map(|load| load.clamp(0.0, 100.0).round());
    let value = percent.map_or_else(|| "—".to_owned(), |load| format!("{load:.0}"));
    let spoken = percent.map_or_else(|| "unavailable".to_owned(), |load| format!("{load:.0}%"));
    html! {
        <li class="metric">
            <div class="metric-ring" aria-hidden="true" style={format!("--metric-load:{}%", percent.unwrap_or(0.0))}>
                <span class="metric-value">{value}{percent.map(|_| html! { <small>{"%"}</small> })}</span>
            </div>
            <span class="metric-label">{label}<span class="sr-only">{format!(" {spoken}")}</span></span>
            <span class="metric-detail numeric">{detail}</span>
        </li>
    }
}

#[function_component(DeviceStats)]
pub(super) fn device_stats() -> Html {
    let sample = use_state(|| None::<Reply<SystemStats>>);
    let current = sample.clone();
    use_device_poll(
        "system_stats",
        true,
        3_000,
        || (),
        Callback::from(move |result| {
            current.set(Some(result));
        }),
    );
    let gib = |bytes: u64| bytes as f64 / 1_073_741_824.0;
    html! {
        <div class="stats-body">
            if let Some(Ok(stats)) = &*sample {
                <ul class="stats-grid plain-list" aria-label="Hardware utilization">
                    {metric(&stats.cpu_label, stats.cpu, None)}
                    {metric(&stats.ram_label, (stats.ram_total > 0).then(|| 100.0 * stats.ram_used as f64 / stats.ram_total as f64),
                        (stats.ram_total > 0).then(|| format!("{:.1} / {:.1} GiB", gib(stats.ram_used), gib(stats.ram_total))))}
                </ul>
            } else if let Some(Err(fault)) = &*sample {
                <p class="widget-message" role="alert">{&fault.message}</p>
            } else {
                <p class="widget-message" role="status">{"Reading device statistics…"}</p>
            }
        </div>
    }
}
