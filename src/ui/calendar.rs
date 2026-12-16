use super::{icon, poll::use_device_poll};
use crate::{agenda, api};
use chrono::{Datelike, Days, Local, Months, NaiveDate};
use dashed_model::{Agenda, AgendaEvent, Platform, Preferences, Reply};
use serde::Serialize;
use yew::prelude::*;

#[derive(Serialize)]
struct AgendaQuery {
    #[serde(rename = "startMs")]
    start: i64,
    #[serde(rename = "endMs")]
    end: i64,
    request: bool,
}

fn agenda_query(request: bool) -> AgendaQuery {
    let (start, end) = agenda::window(&Local::now());
    AgendaQuery {
        start,
        end,
        request,
    }
}

pub(super) async fn fetch_agenda(request: bool) -> Reply<Agenda> {
    api::call("device_agenda", &agenda_query(request)).await
}

#[hook]
pub(super) fn use_agenda(enabled: bool) -> (UseStateHandle<Agenda>, UseStateHandle<String>) {
    let agenda = use_state(Agenda::default);
    let error = use_state(String::new);
    let receive = {
        let (agenda, error) = (agenda.clone(), error.clone());
        Callback::from(move |result: Reply<Agenda>| match result {
            Ok(value) => {
                agenda.set(value);
                error.set(String::new());
            }
            Err(fault) => {
                agenda.set(Agenda::default());
                error.set(fault.message);
            }
        })
    };
    use_device_poll(
        "device_agenda",
        enabled,
        300_000,
        || agenda_query(false),
        receive.clone(),
    );
    use_effect_with(enabled, move |&enabled| {
        if !enabled {
            receive.emit(Ok(Agenda::default()));
        }
    });
    (agenda, error)
}

#[derive(Properties, PartialEq)]
pub(super) struct AgendaProps {
    pub(super) now: chrono::DateTime<Local>,
    pub(super) data: Agenda,
    pub(super) prefs: Preferences,
    pub(super) platform: Platform,
    pub(super) online: bool,
    pub(super) error: String,
    pub(super) settings: Callback<MouseEvent>,
}

fn upcoming_events<'a>(
    events: &'a [AgendaEvent],
    selected: Option<&[String]>,
    today: NaiveDate,
) -> Vec<(NaiveDate, Vec<&'a AgendaEvent>)> {
    let mut visible: Vec<_> = events
        .iter()
        .filter(|event| selected.is_none_or(|ids| ids.contains(&event.calendar_id)))
        .collect();
    visible.sort_by_key(|event| (event.all_day_start.is_none(), event.start_ms));

    let mut groups = Vec::new();
    for offset in 0..agenda::AGENDA_DAYS {
        let day = today + Days::new(offset);
        let items: Vec<_> = visible
            .iter()
            .copied()
            .filter(|event| agenda::on_day(event, day, &Local))
            .collect();
        if !items.is_empty() {
            groups.push((day, items));
        }
    }
    groups
}

fn calendar_title<'a>(data: &'a Agenda, id: &str) -> &'a str {
    data.sources
        .iter()
        .find(|source| source.id == id)
        .map(|source| source.title.as_str())
        .unwrap_or_default()
}

#[function_component(AgendaView)]
pub(super) fn agenda_view(props: &AgendaProps) -> Html {
    let viewed_month = use_state(|| None::<NaiveDate>);
    let today = props.now.date_naive();
    let current_month = today.with_day(1).unwrap();
    let month = viewed_month.unwrap_or(current_month);
    let month_title = month.format("%B %Y").to_string();
    let month_button = |previous| {
        let (label, glyph, next) = if previous {
            (
                "Previous month",
                "left",
                month.checked_sub_months(Months::new(1)),
            )
        } else {
            (
                "Next month",
                "right",
                month.checked_add_months(Months::new(1)),
            )
        };
        let viewed_month = viewed_month.clone();
        html! {
            <button class="icon-button" aria-label={label} title={label} disabled={next.is_none()}
                onclick={Callback::from(move |_| viewed_month.set(next.filter(|date| *date != current_month)))}>
                {icon(glyph)}
            </button>
        }
    };
    let connected = props.prefs.calendar_enabled && props.data.accessible;
    let groups = if props.online && connected {
        upcoming_events(
            &props.data.events,
            props.prefs.calendar_ids.as_deref(),
            today,
        )
    } else {
        Vec::new()
    };
    html! {
        <div class="calendar-body">
            <div class="calendar-month-bar">
                {month_button(true)}
                <h3 aria-live="polite">{&month_title}</h3>
                {month_button(false)}
            </div>
            <table class="calendar-month" aria-label={month_title}>
                <thead><tr>
                    {for ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"].iter().map(|name| html! {
                        <th scope="col" abbr={*name}>{&name[..3]}</th>
                    })}
                </tr></thead>
                <tbody>
                    {for agenda::month_weeks(month).iter().map(|week| html! {
                        <tr>{for week.iter().map(|date| html! {
                            <td>
                                if let Some(date) = date {
                                    <time datetime={date.to_string()} aria-current={(*date == today).then_some("date")}>
                                        {date.day()}
                                        if groups.iter().any(|(day, _)| day == date) {
                                            <span class="calendar-event-dot"><span class="sr-only">{"Has upcoming events"}</span></span>
                                        }
                                    </time>
                                }
                            </td>
                        })}</tr>
                    })}
                </tbody>
            </table>
            if !groups.is_empty() {
                <div class="agenda-list">
                    <div class="agenda-range">{"Next 14 days"}</div>
                    {for groups.iter().map(|(day, items)| html! {
                        <div class="agenda-group" key={day.to_string()}>
                            <h4>{day.format("%a, %b %-d").to_string()}</h4>
                            {for items.iter().map(|event| html! {
                                <div class="agenda-event" key={event.id.clone()}>
                                    <time class={agenda::dates(event).is_none().then_some("numeric")}>
                                        {agenda::time_label(event, *day)}
                                    </time>
                                    <div>
                                        <strong>{&event.title}</strong>
                                        <span>{calendar_title(&props.data, &event.calendar_id)}</span>
                                    </div>
                                </div>
                            })}
                        </div>
                    })}
                </div>
            }
            if props.platform != Platform::Desktop {
                <div class="calendar-sync">
                    if !props.online {
                        if props.prefs.calendar_enabled {
                            <p>{"Calendar event sync is paused"}</p>
                        }
                    } else if !props.error.is_empty() {
                        <p role="status">{&props.error}</p>
                        <button class="button secondary" onclick={props.settings.clone()}>{"Calendar settings"}</button>
                    } else if !connected {
                        <button class="button secondary" onclick={props.settings.clone()}>{"Connect device calendars"}</button>
                    } else if groups.is_empty() {
                        <p>{"No upcoming events"}</p>
                        <button class="button secondary" onclick={props.settings.clone()}>{"Manage calendars"}</button>
                    }
                </div>
            }
        </div>
    }
}
