//! Windows-নির্ভর কাজ: একবারই চালু থাকা, পিসি চালুর সাথে স্টার্ট, শব্দ, উইজেট উইন্ডো

#[cfg(windows)]
mod imp {
    use slint::winit_030::{winit, WinitWindowAccessor};
    use windows_sys::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
    use windows_sys::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_FILENAME, SND_MEMORY, SND_NODEFAULT};
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW, HKEY,
        HKEY_CURRENT_USER, KEY_READ, KEY_SET_VALUE, REG_SZ,
    };
    use windows_sys::Win32::System::Threading::CreateMutexW;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SetWindowPos, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    };

    const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    const APP_KEY: &str = "MuslimSalatTimer";

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(Some(0)).collect()
    }

    /// আগে থেকে অ্যাপ চালু থাকলে false
    pub fn single_instance() -> bool {
        let name = wide("Local\\MuslimSalatTimerMutex");
        // হ্যান্ডেল ইচ্ছা করেই বন্ধ করা হয় না: অ্যাপ বন্ধ হলে Windows নিজেই ছেড়ে দেয়
        unsafe {
            let handle = CreateMutexW(std::ptr::null(), 0, name.as_ptr());
            !handle.is_null() && GetLastError() != ERROR_ALREADY_EXISTS
        }
    }

    fn open_run_key(access: u32) -> Option<HKEY> {
        let mut key: HKEY = std::ptr::null_mut();
        let r = unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, wide(RUN_KEY).as_ptr(), 0, access, &mut key) };
        (r == 0).then_some(key)
    }

    pub fn autostart_enabled() -> bool {
        let Some(key) = open_run_key(KEY_READ) else { return false };
        unsafe {
            let r = RegQueryValueExW(
                key,
                wide(APP_KEY).as_ptr(),
                std::ptr::null(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            );
            RegCloseKey(key);
            r == 0
        }
    }

    pub fn set_autostart(on: bool) -> bool {
        let Some(key) = open_run_key(KEY_SET_VALUE) else { return false };
        let ok = unsafe {
            if on {
                let Ok(exe) = std::env::current_exe() else { return false };
                let value = wide(&format!("\"{}\" --background", exe.display()));
                RegSetValueExW(key, wide(APP_KEY).as_ptr(), 0, REG_SZ, value.as_ptr().cast(), (value.len() * 2) as u32) == 0
            } else {
                let r = RegDeleteValueW(key, wide(APP_KEY).as_ptr());
                r == 0 || r == 2 // 2 = আগে থেকেই ছিল না
            }
        };
        unsafe { RegCloseKey(key) };
        ok
    }

    /// exe-এর পাশে azan.wav থাকলে সেটা, না থাকলে ভেতরের ঘণ্টাধ্বনি
    pub fn play_sound(chime: &'static [u8]) {
        let custom = std::env::current_exe()
            .ok()
            .map(|p| p.with_file_name("azan.wav"))
            .filter(|p| p.is_file());
        unsafe {
            match custom {
                Some(p) => {
                    let path = wide(&p.to_string_lossy());
                    PlaySoundW(path.as_ptr(), std::ptr::null_mut(), SND_FILENAME | SND_ASYNC | SND_NODEFAULT);
                }
                None => {
                    PlaySoundW(chime.as_ptr().cast(), std::ptr::null_mut(), SND_MEMORY | SND_ASYNC | SND_NODEFAULT);
                }
            }
        }
    }

    pub fn stop_sound() {
        unsafe { PlaySoundW(std::ptr::null(), std::ptr::null_mut(), 0) };
    }

    /// টাস্কবারে বাটন না দেখানো এবং গোল কোণা
    pub fn style_floating(window: &slint::Window) {
        use winit::platform::windows::{CornerPreference, WindowExtWindows};
        window.with_winit_window(|w| {
            w.set_skip_taskbar(true);
            w.set_corner_preference(CornerPreference::Round);
        });
    }

    /// টাস্কবারের উপরে রাখলেও যেন ঢাকা না পড়ে
    pub fn keep_on_top(window: &slint::Window) {
        use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
        window.with_winit_window(|w| {
            if let Ok(RawWindowHandle::Win32(h)) = w.window_handle().map(|h| h.as_raw()) {
                unsafe {
                    SetWindowPos(h.hwnd.get() as _, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
                }
            }
        });
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn single_instance() -> bool {
        true
    }
    pub fn autostart_enabled() -> bool {
        false
    }
    pub fn set_autostart(_on: bool) -> bool {
        false
    }
    pub fn play_sound(_chime: &'static [u8]) {}
    pub fn stop_sound() {}
    pub fn style_floating(_window: &slint::Window) {}
    pub fn keep_on_top(_window: &slint::Window) {}
}

pub use imp::*;

/// নরম তিন-সুরের ঘণ্টাধ্বনি (WAV) তৈরি
pub fn make_chime() -> Vec<u8> {
    const RATE: u32 = 22050;
    let total = RATE as usize * 3;
    let mut samples = vec![0f32; total];
    for (i, freq) in [523.25f32, 659.25, 783.99].iter().enumerate() {
        let start = i * RATE as usize / 2;
        for n in start..total {
            let t = (n - start) as f32 / RATE as f32;
            let attack = (t * 60.0).min(1.0);
            samples[n] += (std::f32::consts::TAU * freq * t).sin() * (-2.2 * t).exp() * attack * 0.28;
        }
    }
    let data = (total * 2) as u32;
    let mut wav = Vec::with_capacity(44 + data as usize);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&RATE.to_le_bytes());
    wav.extend_from_slice(&(RATE * 2).to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data.to_le_bytes());
    for s in samples {
        wav.extend_from_slice(&((s.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
    }
    wav
}
