use super::icon;
use crate::agenda;
use chrono::{Datelike, Local, Months, NaiveDate};
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub(super) struct AgendaProps {
    pub(super) now: chrono::DateTime<Local>,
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
                                    </time>
                                }
                            </td>
                        })}</tr>
                    })}
                </tbody>
            </table>
        </div>
    }
}
