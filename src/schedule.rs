//! কোন ওয়াক্ত কখন, পরের নামাজ কোনটা, আর কখন রিমাইন্ডার দিতে হবে

use crate::bangla::{self, WAQT};
use crate::districts::DISTRICTS;
use crate::prayer::{self, DayTimes};
use crate::settings::Settings;
use chrono::{Datelike, NaiveDate, NaiveDateTime, TimeDelta, Weekday};

#[derive(Debug, Clone)]
pub struct Waqt {
    pub index: usize,
    pub name: &'static str,
    pub azan: u32,
    pub time: NaiveDateTime,
    pub custom: bool,
}

pub fn day_times(date: NaiveDate, s: &Settings) -> DayTimes {
    let (_, lat, lon) = DISTRICTS[s.district.min(DISTRICTS.len() - 1)];
    prayer::calculate(date, lat, lon, s.hanafi)
}

pub fn day(date: NaiveDate, s: &Settings) -> Vec<Waqt> {
    let t = day_times(date, s);
    let friday = date.weekday() == Weekday::Fri;
    (0..5)
        .map(|i| {
            let jumuah = friday && i == 1;
            let text = if jumuah && !s.jumuah.trim().is_empty() { &s.jumuah } else { &s.custom[i] };
            let custom = bangla::parse_time(text, i);
            let min = custom.unwrap_or_else(|| t.waqt(i));
            Waqt {
                index: i,
                name: if jumuah { "জুমা" } else { WAQT[i] },
                azan: t.waqt(i),
                time: date.and_hms_opt(min / 60, min % 60, 0).unwrap(),
                custom: custom.is_some(),
            }
        })
        .collect()
}

pub fn next(now: NaiveDateTime, s: &Settings) -> Waqt {
    day(now.date(), s)
        .into_iter()
        .find(|w| w.time > now)
        .unwrap_or_else(|| day(now.date() + TimeDelta::days(1), s).remove(0))
}

#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    /// নামাজের আগে ছোট রিমাইন্ডার
    Soon { index: usize, minutes: u32 },
    /// নামাজের সময় হয়েছে
    Now { index: usize },
}

/// `from` এর পরে এবং `now` পর্যন্ত যেসব ঘটনা ঘটেছে
pub fn events_between(from: NaiveDateTime, now: NaiveDateTime, s: &Settings) -> Vec<Event> {
    // পিসি ঘুমিয়ে থাকলে অনেক পুরনো রিমাইন্ডার দেখানো হবে না
    let from = from.max(now - TimeDelta::minutes(10));
    let hit = |t: NaiveDateTime| t > from && t <= now;
    let mut out = Vec::new();
    for date in [now.date(), now.date() + TimeDelta::days(1)] {
        for w in day(date, s) {
            if !s.popup[w.index] {
                continue;
            }
            if s.remind_before > 0 && hit(w.time - TimeDelta::minutes(s.remind_before as i64)) {
                out.push(Event::Soon { index: w.index, minutes: s.remind_before });
            }
            if hit(w.time) {
                out.push(Event::Now { index: w.index });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(d: u32, h: u32, m: u32, s: u32) -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 12, d).unwrap().and_hms_opt(h, m, s).unwrap()
    }

    #[test]
    fn custom_time_fires_once() {
        let mut s = Settings::default();
        s.custom[1] = "1:30".into();
        // ২২ ডিসেম্বর ২০২৬ মঙ্গলবার
        assert_eq!(events_between(at(22, 13, 19, 59), at(22, 13, 20, 0), &s), vec![Event::Soon { index: 1, minutes: 10 }]);
        assert_eq!(events_between(at(22, 13, 29, 59), at(22, 13, 30, 0), &s), vec![Event::Now { index: 1 }]);
        assert!(events_between(at(22, 13, 30, 0), at(22, 13, 30, 1), &s).is_empty());
    }

    #[test]
    fn friday_uses_jumuah_and_night_rolls_over() {
        let mut s = Settings::default();
        s.jumuah = "1:45".into();
        let w = next(at(25, 10, 0, 0), &s); // শুক্রবার
        assert_eq!((w.name, w.time), ("জুমা", at(25, 13, 45, 0)));
        let w = next(at(22, 23, 0, 0), &s);
        assert_eq!((w.index, w.time.date().day()), (0, 23));
    }

    #[test]
    fn old_events_skipped_after_sleep() {
        let s = Settings::default();
        assert!(events_between(at(22, 1, 0, 0), at(22, 11, 0, 0), &s).is_empty());
    }
}
