//! বাংলা সংখ্যা, সময় লেখা এবং ব্যবহারকারীর লেখা সময় পড়া

pub const WAQT: [&str; 5] = ["ফজর", "যোহর", "আসর", "মাগরিব", "এশা"];

pub fn digits(s: &str) -> String {
    s.chars()
        .map(|c| match c.to_digit(10) {
            Some(d) => char::from_u32('০' as u32 + d).unwrap(),
            None => c,
        })
        .collect()
}

fn period(min: u32) -> &'static str {
    match min / 60 {
        3..=5 => "ভোর",
        6..=11 => "সকাল",
        12..=14 => "দুপুর",
        15..=17 => "বিকাল",
        18..=19 => "সন্ধ্যা",
        _ => "রাত",
    }
}

fn h12(min: u32) -> u32 {
    match (min / 60) % 12 {
        0 => 12,
        h => h,
    }
}

/// যেমন: ১২:০৫
pub fn clock(min: u32) -> String {
    digits(&format!("{}:{:02}", h12(min), min % 60))
}

/// যেমন: দুপুর ১২:০৫
pub fn clock_long(min: u32) -> String {
    format!("{} {}", period(min), clock(min))
}

/// বাকি সময়: ০১:২৩:৪৫
pub fn countdown(secs: i64) -> String {
    let s = secs.max(0);
    digits(&format!("{:02}:{:02}:{:02}", s / 3600, (s / 60) % 60, s % 60))
}

/// "1:30", "১.৩০", "13:30" থেকে মিনিট। AM/PM ওয়াক্ত দেখে ঠিক করা হয়।
pub fn parse_time(text: &str, waqt: usize) -> Option<u32> {
    let ascii: String = text
        .trim()
        .chars()
        .map(|c| match c {
            '০'..='৯' => char::from_digit(c as u32 - '০' as u32, 10).unwrap(),
            '.' | '।' => ':',
            c => c,
        })
        .collect();
    let (h, m) = ascii.split_once(':')?;
    let h: u32 = h.trim().parse().ok()?;
    let m: u32 = m.trim().parse().ok()?;
    if h > 23 || m > 59 {
        return None;
    }
    let hour = if h >= 13 {
        h
    } else {
        match waqt {
            0 => h % 12,
            1 if h == 10 || h == 11 => h,
            1 => h % 12 + 12,
            _ if h == 12 || h == 0 => return None,
            _ => h + 12,
        }
    };
    // ওয়াক্তের সাথে একেবারে বেমানান সময় বাতিল
    let ok = match waqt {
        0 => (2..=7).contains(&hour),
        1 => (10..=16).contains(&hour),
        2 => (13..=18).contains(&hour),
        3 => (16..=20).contains(&hour),
        _ => (17..=23).contains(&hour),
    };
    ok.then_some(hour * 60 + m)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parsing() {
        assert_eq!(parse_time("5:15", 0), Some(5 * 60 + 15));
        assert_eq!(parse_time("১:৩০", 1), Some(13 * 60 + 30));
        assert_eq!(parse_time("12:45", 1), Some(12 * 60 + 45));
        assert_eq!(parse_time("4.15", 2), Some(16 * 60 + 15));
        assert_eq!(parse_time("17:25", 3), Some(17 * 60 + 25));
        assert_eq!(parse_time("8:00", 4), Some(20 * 60));
        assert_eq!(parse_time("12:00", 4), None);
        assert_eq!(parse_time("9:00", 0), None);
        assert_eq!(parse_time("abc", 0), None);
    }
}
