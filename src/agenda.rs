#![cfg(any(target_arch = "wasm32", test))]

#[cfg(target_arch = "wasm32")]
use chrono::Local;
use chrono::{DateTime, Datelike, Days, NaiveDate, TimeZone};
use dashed_model::AgendaEvent;

pub const AGENDA_DAYS: u64 = 14;

pub fn month_weeks(month: NaiveDate) -> Vec<[Option<NaiveDate>; 7]> {
    let first = month.with_day(1).unwrap();
    let mut weeks = Vec::new();
    let mut week = [None; 7];
    for day in first
        .iter_days()
        .take_while(|day| day.month() == first.month())
    {
        let weekday = day.weekday().num_days_from_sunday() as usize;
        week[weekday] = Some(day);
        if weekday == 6 {
            weeks.push(week);
            week = [None; 7];
        }
    }
    if week.iter().any(Option::is_some) {
        weeks.push(week);
    }
    weeks
}

pub fn window<T: TimeZone>(now: &DateTime<T>) -> (i64, i64) {
    let today = now.date_naive();
    let zone = now.timezone();
    let boundary = |day: NaiveDate| {
        (0..24)
            .find_map(|hour| {
                zone.from_local_datetime(&day.and_hms_opt(hour, 0, 0)?)
                    .earliest()
            })
            .map(|time| time.timestamp_millis())
    };
    let end = today + Days::new(AGENDA_DAYS);
    (
        boundary(today).unwrap_or_else(|| now.timestamp_millis()),
        boundary(end).unwrap_or_else(|| now.timestamp_millis() + 86_400_000 * AGENDA_DAYS as i64),
    )
}

pub fn dates(event: &AgendaEvent) -> Option<(NaiveDate, NaiveDate)> {
    let parse = |date: &str| NaiveDate::parse_from_str(date, "%Y-%m-%d").ok();
    event
        .all_day_start
        .as_deref()
        .and_then(parse)
        .zip(event.all_day_end.as_deref().and_then(parse))
}

pub fn on_day<T: TimeZone>(event: &AgendaEvent, day: NaiveDate, zone: &T) -> bool {
    if let Some((start, end)) = dates(event) {
        return (start..end).contains(&day);
    }
    let date = |ms| {
        zone.timestamp_millis_opt(ms)
            .single()
            .map(|time| time.date_naive())
    };
    // An event ending at midnight belongs to the preceding day.
    let last_ms = event.end_ms.saturating_sub(1).max(event.start_ms);
    date(event.start_ms)
        .zip(date(last_ms))
        .is_some_and(|(start, end)| (start..=end).contains(&day))
}

#[cfg(target_arch = "wasm32")]
pub fn time_label(event: &AgendaEvent, day: NaiveDate) -> String {
    if dates(event).is_some() {
        return "All day".into();
    }
    Local
        .timestamp_millis_opt(event.start_ms)
        .single()
        .map(|stamp| {
            if stamp.date_naive() < day {
                "Ongoing".to_owned()
            } else {
                stamp.format("%H:%M").to_string()
            }
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::FixedOffset;

    #[test]
    fn saturday_start_can_need_six_calendar_rows() {
        let august = NaiveDate::from_ymd_opt(2026, 8, 1).unwrap();
        let weeks = month_weeks(august);

        assert_eq!(weeks.len(), 6);
        assert_eq!(weeks[0][6], Some(august));
        assert_eq!(weeks[5][1], august.with_day(31));
        assert_eq!(weeks[5][2], None);
    }

    #[test]
    fn includes_february_29_in_leap_years() {
        let leap_day = NaiveDate::from_ymd_opt(2028, 2, 29).unwrap();
        let weeks = month_weeks(leap_day);

        let days: Vec<_> = weeks.iter().flatten().flatten().collect();
        assert_eq!(days.len(), 29);
        assert_eq!(days.last(), Some(&&leap_day));
    }

    #[test]
    fn agenda_starts_at_local_midnight_and_covers_two_weeks() {
        let zone = FixedOffset::east_opt(7 * 3600).unwrap();
        let now = zone.with_ymd_and_hms(2026, 12, 11, 13, 0, 0).unwrap();
        let midnight = zone.with_ymd_and_hms(2026, 12, 11, 0, 0, 0).unwrap();

        let (start, end) = window(&now);

        assert_eq!(start, midnight.timestamp_millis());
        assert_eq!(end - start, 14 * 86_400_000);
    }

    #[test]
    fn midnight_ends_are_exclusive_and_all_day_dates_take_priority() {
        let zone = FixedOffset::east_opt(7 * 3600).unwrap();
        let midnight = zone.with_ymd_and_hms(2026, 12, 11, 0, 0, 0).unwrap();
        let day = midnight.date_naive();
        let start = midnight.timestamp_millis();
        let mut item = AgendaEvent {
            id: "1".into(),
            calendar_id: "main".into(),
            title: "Departure".into(),
            start_ms: start,
            end_ms: start + 86_400_000,
            all_day_start: None,
            all_day_end: None,
        };
        let tomorrow = day + Days::new(1);
        assert!(on_day(&item, day, &zone));
        assert!(!on_day(&item, tomorrow, &zone));
        item.all_day_start = Some("2026-12-12".into());
        item.all_day_end = Some("2026-12-13".into());
        assert!(!on_day(&item, day, &zone));
        assert!(on_day(&item, tomorrow, &zone));
    }
}
