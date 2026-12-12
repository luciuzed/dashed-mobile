// Lucide geometry shared with the Dashed desktop interface. See third-party-notices.txt.
use yew::prelude::*;

pub(crate) fn icon(name: &str) -> Html {
    let body = match name {
        "timer" => html! { <>
            <path d="M10 2h4M12 14l3-3" />
            <circle cx="12" cy="14" r="8" />
        </> },
        "reset" => html! { <>
            <path d="M3 12a9 9 0 1 1 9 9 9.75 9.75 0 0 1-6.74-2.74L3 16" />
            <path d="M3 21v-5h5" />
        </> },
        _ => return Html::default(),
    };
    html! {
        <svg class="glyph" width="17" height="17" aria-hidden="true" viewBox="0 0 24 24"
            fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round">
            {body}
        </svg>
    }
}
