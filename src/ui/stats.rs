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

fn memory(stats: &SystemStats) -> Html {
    if stats.ram_total == 0 {
        return metric(&stats.ram_label, None, None);
    }
    let gib = |bytes: u64| bytes as f64 / 1_073_741_824.0;
    let used = gib(stats.ram_used);
    let total = gib(stats.ram_total);
    let detail = format!("{used:.1} / {total:.1} GiB");
    metric(&stats.ram_label, Some(100.0 * used / total), Some(detail))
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

    html! {
        <div class="stats-body">
            if let Some(Ok(stats)) = &*sample {
                <ul class="stats-grid plain-list" aria-label="Hardware utilization">
                    {metric(&stats.cpu_label, stats.cpu, None)}
                    {memory(stats)}
                </ul>
            } else if let Some(Err(fault)) = &*sample {
                <p class="widget-message" role="alert">{&fault.message}</p>
            } else {
                <p class="widget-message" role="status">{"Reading device statistics…"}</p>
            }
        </div>
    }
}
