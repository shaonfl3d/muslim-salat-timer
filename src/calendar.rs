//! বাংলা সন (বাংলাদেশের সংশোধিত বর্ষপঞ্জি) ও হিজরি তারিখ

use crate::bangla;
use chrono::{Datelike, NaiveDate, TimeDelta};

/// বাংলাদেশের চাঁদ দেখার সাথে মেলানোর ডিফল্ট সমন্বয় (দিন)
pub const DEFAULT_OFFSET: i32 = 0;

const BANGLA_MONTHS: [&str; 12] = [
    "বৈশাখ", "জ্যৈষ্ঠ", "আষাঢ়", "শ্রাবণ", "ভাদ্র", "আশ্বিন",
    "কার্তিক", "অগ্রহায়ণ", "পৌষ", "মাঘ", "ফাল্গুন", "চৈত্র",
];

const HIJRI_MONTHS: [&str; 12] = [
    "মুহাররম", "সফর", "রবিউল আউয়াল", "রবিউস সানি", "জমাদিউল আউয়াল", "জমাদিউস সানি",
    "রজব", "শাবান", "রমজান", "শাওয়াল", "জিলকদ", "জিলহজ",
];

/// (দিন, মাস ০-১১, বঙ্গাব্দ)
fn bangla_parts(date: NaiveDate) -> (u32, usize, i32) {
    // ১ বৈশাখ = ১৪ এপ্রিল
    let new_year = |y| NaiveDate::from_ymd_opt(y, 4, 14).unwrap();
    let start_year = if date >= new_year(date.year()) { date.year() } else { date.year() - 1 };
    let leap = NaiveDate::from_ymd_opt(start_year + 1, 2, 29).is_some();
    let lengths = [31, 31, 31, 31, 31, 31, 30, 30, 30, 30, if leap { 30 } else { 29 }, 30];
    let mut days = (date - new_year(start_year)).num_days() as u32;
    let mut month = 0;
    while days >= lengths[month] {
        days -= lengths[month];
        month += 1;
    }
    (days + 1, month, start_year - 593)
}

/// (দিন, মাস ০-১১, হিজরি সন) — গাণিতিক (tabular) হিসাব
fn hijri_parts(date: NaiveDate) -> (u32, usize, i64) {
    let unix = (date - NaiveDate::from_ymd_opt(1970, 1, 1).unwrap()).num_days();
    let days = unix + 2440588 - 1948440;
    let year = (30 * days + 10646).div_euclid(10631);
    let year_start = (year - 1) * 354 + (3 + 11 * year).div_euclid(30);
    let in_year = days - year_start;
    // মাস পালা করে ৩০ ও ২৯ দিনের; শেষ মাস লিপ ইয়ারে ৩০
    let month = ((2 * in_year) / 59).min(11);
    let day = in_year - (59 * month + 1) / 2 + 1;
    (day as u32, month as usize, year)
}

pub fn bangla_date(date: NaiveDate) -> String {
    let (d, m, y) = bangla_parts(date);
    format!("{} {} {}", bangla::digits(&d.to_string()), BANGLA_MONTHS[m], bangla::digits(&y.to_string()))
}

/// `after_maghrib` হলে ইসলামী দিন পরেরটা; `offset` চাঁদ দেখার সাথে মেলানোর জন্য
pub fn hijri_date(date: NaiveDate, after_maghrib: bool, offset: i32) -> String {
    let shifted = date + TimeDelta::days(offset as i64 + after_maghrib as i64);
    let (d, m, y) = hijri_parts(shifted);
    format!("{} {} {}", bangla::digits(&d.to_string()), HIJRI_MONTHS[m], bangla::digits(&y.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ymd(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    #[test]
    fn bangla_known_dates() {
        assert_eq!(bangla_parts(ymd(2026, 4, 14)), (1, 0, 1433));
        assert_eq!(bangla_parts(ymd(2026, 12, 16)), (1, 8, 1433)); // বিজয় দিবস: ১ পৌষ
        assert_eq!(bangla_parts(ymd(2027, 2, 21)), (8, 10, 1433)); // ৮ ফাল্গুন
        assert_eq!(bangla_parts(ymd(2027, 3, 26)), (12, 11, 1433)); // ১২ চৈত্র
        assert_eq!(bangla_parts(ymd(2027, 4, 13)), (30, 11, 1433));
    }

    #[test]
    fn hijri_matches_bangladesh_rajab_1448() {
        // ১০ ডিসেম্বর ২০২৬ সন্ধ্যায় বাংলাদেশে রজবের চাঁদ দেখা যায়
        assert_eq!(hijri_date(ymd(2026, 12, 22), false, DEFAULT_OFFSET), "১২ রজব ১৪৪৮");
        assert_eq!(hijri_date(ymd(2026, 12, 22), true, DEFAULT_OFFSET), "১৩ রজব ১৪৪৮");
    }

    #[test]
    fn hijri_days_are_continuous() {
        let mut date = ymd(2026, 1, 1);
        let mut last = hijri_parts(date).0;
        for _ in 0..1500 {
            date = date.succ_opt().unwrap();
            let d = hijri_parts(date).0;
            assert!(d == last + 1 || (d == 1 && (29..=30).contains(&last)), "{date}");
            last = d;
        }
    }
}
