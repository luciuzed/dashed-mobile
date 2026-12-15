#![cfg(any(target_arch = "wasm32", test))]

#[cfg(target_arch = "wasm32")]
use chrono::Local;
use chrono::{DateTime, Datelike, Days, NaiveDate, TimeZone};
use dashed_model::AgendaEvent;

pub const AGENDA_DAYS: u64 = 14;

pub fn month_weeks(month: NaiveDate) -> Vec<[Option<NaiveDate>; 7]> {
    let first = month.with_day(1).unwrap();
    let offset = first.weekday().num_days_from_sunday();
    let days = first
        .iter_days()
        .take_while(|day| day.month() == first.month())
        .count() as u32;
    (0..(offset + days).div_ceil(7))
        .map(|week| {
            std::array::from_fn(|weekday| {
                let day = (week * 7 + weekday as u32).checked_sub(offset)? + 1;
                first.with_day(day)
            })
        })
        .collect()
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
    date(event.start_ms)
        .zip(date(event.end_ms.saturating_sub(1).max(event.start_ms)))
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
    use chrono::{FixedOffset, Utc};

    #[test]
    fn month_weeks_align_sunday_first_and_include_leap_day() {
        let date = |year, month, day| NaiveDate::from_ymd_opt(year, month, day);
        let august = month_weeks(date(2026, 8, 31).unwrap());
        assert_eq!(august.len(), 6);
        assert_eq!(
            august[0],
            [None, None, None, None, None, None, date(2026, 8, 1)]
        );
        assert_eq!(
            august[5],
            [
                date(2026, 8, 30),
                date(2026, 8, 31),
                None,
                None,
                None,
                None,
                None
            ]
        );
        let february = month_weeks(date(2028, 2, 1).unwrap());
        assert_eq!(february.iter().flatten().flatten().count(), 29);
        assert_eq!(
            february.iter().flatten().flatten().last().copied(),
            date(2028, 2, 29)
        );
    }

    #[test]
    fn preserves_all_day_dates_and_exclusive_ends() {
        let zone = FixedOffset::east_opt(7 * 3600).unwrap();
        let day = NaiveDate::from_ymd_opt(2026, 12, 11).unwrap();
        let (start, end) = window(
            &Utc.with_ymd_and_hms(2026, 12, 11, 6, 0, 0)
                .unwrap()
                .with_timezone(&zone),
        );
        assert_eq!(end - start, 14 * 86_400_000);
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
