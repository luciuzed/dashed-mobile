#![cfg(any(target_arch = "wasm32", test))]
use chrono::{Datelike, NaiveDate};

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

#[cfg(test)]
mod tests {
    use super::*;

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
}
