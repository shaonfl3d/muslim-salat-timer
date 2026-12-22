//! সেটিংস সেভ ও লোড: %APPDATA%\MuslimSalatTimer\settings.json

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub district: usize,
    pub hanafi: bool,
    /// প্রতি ওয়াক্তের মসজিদের সময় (ফাঁকা = স্বয়ংক্রিয়)
    pub custom: [String; 5],
    /// শুক্রবারের জুমার সময় (ফাঁকা = যোহরের সময়)
    pub jumuah: String,
    pub popup: [bool; 5],
    pub remind_before: u32,
    pub sound: bool,
    pub widget_visible: bool,
    pub widget_compact: bool,
    pub widget_pos: Option<(i32, i32)>,
    /// হিজরি তারিখ চাঁদ দেখার সাথে মেলানো (দিন)
    pub hijri_offset: i32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            district: 0,
            hanafi: true,
            custom: Default::default(),
            jumuah: String::new(),
            popup: [true; 5],
            remind_before: 10,
            sound: true,
            widget_visible: true,
            widget_compact: false,
            widget_pos: None,
            hijri_offset: crate::calendar::DEFAULT_OFFSET,
        }
    }
}

fn path() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("MuslimSalatTimer").join("settings.json")
}

impl Settings {
    pub fn load() -> Self {
        std::fs::read_to_string(path())
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) -> std::io::Result<()> {
        let p = path();
        if let Some(dir) = p.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(p, serde_json::to_string_pretty(self)?)
    }
}
