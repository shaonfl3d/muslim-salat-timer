//! নামাজের সময় হিসাব (জ্যোতির্বিজ্ঞান ভিত্তিক), বাংলাদেশ সময় UTC+6।
//! পদ্ধতি: University of Islamic Sciences, Karachi (ফজর ১৮°, এশা ১৮°)।

use chrono::{Datelike, NaiveDate};

pub const BD_UTC_OFFSET_HOURS: f64 = 6.0;

/// সব সময় "রাত ১২টা থেকে কত মিনিট" হিসেবে
#[derive(Debug, Clone, Copy)]
pub struct DayTimes {
    pub fajr: u32,
    pub sunrise: u32,
    pub dhuhr: u32,
    pub asr: u32,
    pub maghrib: u32,
    pub isha: u32,
}

impl DayTimes {
    /// ০=ফজর ১=যোহর ২=আসর ৩=মাগরিব ৪=এশা
    pub fn waqt(&self, i: usize) -> u32 {
        [self.fajr, self.dhuhr, self.asr, self.maghrib, self.isha][i]
    }
}

/// (সূর্যের ডিক্লিনেশন ডিগ্রিতে, সময়ের সমীকরণ ঘণ্টায়)
fn sun_position(julian_day: f64) -> (f64, f64) {
    let d = julian_day - 2451545.0;
    let g = (357.529 + 0.98560028 * d).rem_euclid(360.0).to_radians();
    let q = (280.459 + 0.98564736 * d).rem_euclid(360.0);
    let l = (q + 1.915 * g.sin() + 0.020 * (2.0 * g).sin()).rem_euclid(360.0).to_radians();
    let e = (23.439 - 0.00000036 * d).to_radians();
    let ra = (e.cos() * l.sin()).atan2(l.cos()).to_degrees().rem_euclid(360.0) / 15.0;
    let mut eqt = q / 15.0 - ra;
    if eqt > 12.0 {
        eqt -= 24.0;
    }
    if eqt < -12.0 {
        eqt += 24.0;
    }
    ((e.sin() * l.sin()).asin().to_degrees(), eqt)
}

/// সূর্য দিগন্ত থেকে `altitude` ডিগ্রিতে পৌঁছাতে দুপুর থেকে কত ঘণ্টা
fn hour_angle(lat: f64, decl: f64, altitude: f64) -> f64 {
    let (lat, decl, alt) = (lat.to_radians(), decl.to_radians(), altitude.to_radians());
    let c = (alt.sin() - lat.sin() * decl.sin()) / (lat.cos() * decl.cos());
    c.clamp(-1.0, 1.0).acos().to_degrees() / 15.0
}

pub fn calculate(date: NaiveDate, lat: f64, lon: f64, hanafi: bool) -> DayTimes {
    // 1970-01-01 = JD 2440587.5
    let epoch = NaiveDate::from_ymd_opt(1970, 1, 1).unwrap();
    let days = (date - epoch).num_days() as f64;
    let jd = 2440587.5 + days + 0.5 - BD_UTC_OFFSET_HOURS / 24.0;
    let (decl, eqt) = sun_position(jd);
    debug_assert!(date.year() > 1970);

    let noon = 12.0 + BD_UTC_OFFSET_HOURS - lon / 15.0 - eqt;
    let factor = if hanafi { 2.0 } else { 1.0 };
    let asr_alt = (1.0 / (factor + (lat - decl).abs().to_radians().tan()))
        .atan()
        .to_degrees();

    let to_min = |h: f64| (h * 60.0).round() as u32;
    DayTimes {
        fajr: to_min(noon - hour_angle(lat, decl, -18.0)),
        sunrise: to_min(noon - hour_angle(lat, decl, -0.833)),
        // ঠিক মধ্যাহ্নের ১ মিনিট পরে যোহর শুরু
        dhuhr: to_min(noon) + 1,
        asr: to_min(noon + hour_angle(lat, decl, asr_alt)),
        maghrib: to_min(noon + hour_angle(lat, decl, -0.833)),
        isha: to_min(noon + hour_angle(lat, decl, -18.0)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dhaka_order_and_range() {
        let mut d = NaiveDate::from_ymd_opt(2027, 1, 1).unwrap();
        for _ in 0..365 {
            let t = calculate(d, 23.8103, 90.4125, true);
            assert!(t.fajr < t.sunrise && t.sunrise < t.dhuhr);
            assert!(t.dhuhr < t.asr && t.asr < t.maghrib && t.maghrib < t.isha);
            assert!((3 * 60..6 * 60).contains(&t.fajr), "{d} {t:?}");
            assert!((17 * 60..19 * 60 + 5).contains(&t.maghrib), "{d} {t:?}");
            d = d.succ_opt().unwrap();
        }
    }
}
