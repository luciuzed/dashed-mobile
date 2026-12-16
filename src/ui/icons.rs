// Lucide geometry shared with the Dashed desktop interface. See third-party-notices.txt.
use yew::prelude::*;

pub(crate) fn icon(name: &str) -> Html {
    let body = match name {
        "tasks" => html! { <>
            <path d="M13 5h8" />
            <path d="M13 12h8" />
            <path d="M13 19h8" />
            <path d="m3 17 2 2 4-4" />
            <path d="m3 7 2 2 4-4" />
        </> },
        "notes" => html! { <>
            <path d="M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z" />
            <path d="M14 2v5a1 1 0 0 0 1 1h5" />
            <path d="M10 9H8" />
            <path d="M16 13H8" />
            <path d="M16 17H8" />
        </> },
        "settings" => html! { <>
            <path d="M9.671 4.136a2.34 2.34 0 0 1 4.659 0 2.34 2.34 0 0 0 3.319 1.915 2.34 2.34 0 0 1 2.33 4.033 2.34 2.34 0 0 0 0 3.831 2.34 2.34 0 0 1-2.33 4.033 2.34 2.34 0 0 0-3.319 1.915 2.34 2.34 0 0 1-4.659 0 2.34 2.34 0 0 0-3.32-1.915 2.34 2.34 0 0 1-2.33-4.033 2.34 2.34 0 0 0 0-3.831A2.34 2.34 0 0 1 6.35 6.051a2.34 2.34 0 0 0 3.319-1.915" />
            <circle cx="12" cy="12" r="3" />
        </> },
        "media" => html! { <>
            <path d="M21 16V3a1 1 0 0 0-1.28-.96l-10 2.917a1 1 0 0 0-.72.96V19" />
            <circle cx="18" cy="16" r="3" />
            <circle cx="6" cy="19" r="3" />
        </> },
        "calendar" => html! { <>
            <path d="M8 2v3" />
            <path d="M16 2v3" />
            <rect x="3" y="3" width="18" height="18" rx="2" />
            <path d="M3 9h18" />
            <path d="M8 13h.01" />
            <path d="M12 13h.01" />
            <path d="M16 13h.01" />
            <path d="M8 17h.01" />
            <path d="M12 17h.01" />
            <path d="M16 17h.01" />
        </> },
        "plus" => html! { <>
            <path d="M5 12h14" />
            <path d="M12 5v14" />
        </> },
        "down" => html! { <>
            <path d="m6 9 6 6 6-6" />
        </> },
        "left" => html! { <path d="m15 18-6-6 6-6" /> },
        "right" => html! { <path d="m9 18 6-6-6-6" /> },
        "close" => html! { <>
            <path d="M18 6 6 18" />
            <path d="m6 6 12 12" />
        </> },
        "edit" => html! { <>
            <path d="M21.174 6.812a1 1 0 0 0-3.986-3.987L3.842 16.174a2 2 0 0 0-.5.83l-1.321 4.352a.5.5 0 0 0 .623.622l4.353-1.32a2 2 0 0 0 .83-.497z" />
            <path d="m15 5 4 4" />
        </> },
        "trash" => html! { <>
            <path d="M10 11v6" />
            <path d="M14 11v6" />
            <path d="M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6" />
            <path d="M3 6h18" />
            <path d="M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2" />
        </> },
        "previous" => html! { <>
            <path d="M17.971 4.285A2 2 0 0 1 21 6v12a2 2 0 0 1-3.029 1.715l-9.997-5.998a2 2 0 0 1-.003-3.432z" />
            <path d="M3 20V4" />
        </> },
        "next" => html! { <>
            <path d="M21 4v16" />
            <path d="M6.029 4.285A2 2 0 0 0 3 6v12a2 2 0 0 0 3.029 1.715l9.997-5.998a2 2 0 0 0 .003-3.432z" />
        </> },
        "sun" => html! { <>
            <circle cx="12" cy="12" r="4" />
            <path d="M12 2v2" />
            <path d="M12 20v2" />
            <path d="m4.93 4.93 1.41 1.41" />
            <path d="m17.66 17.66 1.41 1.41" />
            <path d="M2 12h2" />
            <path d="M20 12h2" />
            <path d="m6.34 17.66-1.41 1.41" />
            <path d="m19.07 4.93-1.41 1.41" />
        </> },
        "moon" => html! { <>
            <path d="M20.985 12.486a9 9 0 1 1-9.473-9.472c.405-.022.617.46.402.803a6 6 0 0 0 8.268 8.268c.344-.215.825-.004.803.401" />
        </> },
        "move" => html! { <>
            <path d="M12 2v20" />
            <path d="m15 19-3 3-3-3" />
            <path d="m19 9 3 3-3 3" />
            <path d="M2 12h20" />
            <path d="m5 9-3 3 3 3" />
            <path d="m9 5 3-3 3 3" />
        </> },
        "offline" => html! { <>
            <path d="M12 20h.01" />
            <path d="M8.5 16.429a5 5 0 0 1 7 0" />
            <path d="M5 12.859a10 10 0 0 1 5.17-2.69" />
            <path d="M19 12.859a10 10 0 0 0-2.007-1.523" />
            <path d="M2 8.82a15 15 0 0 1 4.177-2.643" />
            <path d="M22 8.82a15 15 0 0 0-11.288-3.764" />
            <path d="m2 2 20 20" />
        </> },
        "play" => html! { <>
            <path d="M5 5a2 2 0 0 1 3.008-1.728l11.997 6.998a2 2 0 0 1 .003 3.458l-12 7A2 2 0 0 1 5 19z" />
        </> },
        "pause" => html! { <>
            <rect x="14" y="3" width="5" height="18" rx="1" />
            <rect x="5" y="3" width="5" height="18" rx="1" />
        </> },
        "check" => html! { <>
            <path d="M20 6 9 17l-5-5" />
        </> },
        "timer" => html! { <>
            <path d="M10 2h4M12 14l3-3" />
            <circle cx="12" cy="14" r="8" />
        </> },
        "reset" => html! { <>
            <path d="M3 12a9 9 0 1 1 9 9 9.75 9.75 0 0 1-6.74-2.74L3 16" />
            <path d="M3 21v-5h5" />
        </> },
        "pulse" => html! { <path d="M22 12h-4l-3 9L9 3l-3 9H2" /> },
        _ => return Html::default(),
    };
    let fill = if matches!(name, "play" | "pause" | "previous" | "next") {
        "currentColor"
    } else {
        "none"
    };
    html! {
        <svg class="glyph" width="17" height="17" aria-hidden="true" viewBox="0 0 24 24"
            {fill} stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round">
            {body}
        </svg>
    }
}
