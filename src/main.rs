// Muslim Salat Timer — Developed by Azizul Haque Shaon
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod bangla;
mod calendar;
mod content;
mod districts;
mod platform;
mod prayer;
mod schedule;
mod settings;
mod trayicon;

use chrono::{Datelike, NaiveDateTime, TimeDelta, Utc};
use settings::Settings;
use slint::winit_030::WinitWindowAccessor;
use slint::{CloseRequestResponse, ComponentHandle, Model, ModelRc, PhysicalPosition, SharedString, Timer, TimerMode, VecModel};
use std::cell::RefCell;
use std::rc::Rc;

slint::include_modules!();

/// পিসির টাইমজোন যা-ই হোক, সবসময় বাংলাদেশ সময়
fn bd_now() -> NaiveDateTime {
    Utc::now().naive_utc() + TimeDelta::hours(6)
}

/// টাস্কবারের ঠিক উপরে ডান কোণায় (width/height লজিক্যাল পিক্সেলে)
fn place_bottom_right(window: &slint::Window, width: f64, height: f64) {
    let info = window
        .with_winit_window(|w| w.current_monitor().map(|m| (m.position(), m.size(), w.scale_factor())))
        .flatten();
    if let Some((pos, screen, scale)) = info {
        let x = pos.x + screen.width as i32 - ((width + 16.0) * scale) as i32;
        let y = pos.y + screen.height as i32 - ((height + 64.0) * scale) as i32;
        window.set_position(PhysicalPosition::new(x, y));
    }
}

struct State {
    settings: Settings,
    last_check: NaiveDateTime,
    /// (কখন আবার দেখাবে, ওয়াক্ত)
    snooze: Option<(NaiveDateTime, usize)>,
    alert_waqt: usize,
    alert_open: bool,
    toast_until: Option<NaiveDateTime>,
    tray_label: String,
    quote: usize,
    widget_styled: bool,
}

struct App {
    main: MainWindow,
    widget: WidgetWindow,
    alert: AlertWindow,
    toast: ToastWindow,
    tray: Tray,
    rows: Rc<VecModel<WaqtRow>>,
    chime: &'static [u8],
    state: RefCell<State>,
}

impl App {
    /// সেভ করা সেটিংস থেকে সেটিংস পাতা ভরা
    fn load_form(&self) {
        let s = self.state.borrow().settings.clone();
        self.main.set_district(s.district as i32);
        self.main.set_hanafi(s.hanafi);
        self.main.set_jumuah(s.jumuah.as_str().into());
        self.main.set_remind_before(s.remind_before.to_string().into());
        self.main.set_sound(s.sound);
        self.main.set_autostart(platform::autostart_enabled());
        self.main.set_widget_visible(s.widget_visible);
        self.main.set_widget_compact(s.widget_compact);
        self.main.set_hijri_index((s.hijri_offset.clamp(-2, 2) + 2) as i32);
        self.widget.set_compact(s.widget_compact);
        for i in 0..5 {
            if let Some(mut row) = self.rows.row_data(i) {
                row.input = s.custom[i].as_str().into();
                row.popup = s.popup[i];
                row.error = SharedString::new();
                self.rows.set_row_data(i, row);
            }
        }
    }

    /// স্ক্রিনের সব লেখা হালনাগাদ
    fn refresh(&self) {
        let now = bd_now();
        let s = self.state.borrow().settings.clone();
        let next = schedule::next(now, &s);
        let minute_of = |t: NaiveDateTime| {
            use chrono::Timelike;
            t.hour() * 60 + t.minute()
        };

        for w in schedule::day(now.date(), &s) {
            let Some(mut row) = self.rows.row_data(w.index) else { continue };
            row.name = w.name.into();
            row.azan = bangla::clock(w.azan).into();
            row.time = bangla::clock_long(minute_of(w.time)).into();
            row.custom = w.custom;
            row.next = next.time == w.time;
            if self.rows.row_data(w.index).as_ref() != Some(&row) {
                self.rows.set_row_data(w.index, row);
            }
        }

        let secs = (next.time - now).num_seconds();
        let countdown: SharedString = bangla::countdown(secs).into();
        let next_time: SharedString = bangla::clock(minute_of(next.time)).into();

        // আগের ওয়াক্ত থেকে পরের ওয়াক্ত পর্যন্ত কতটা সময় পার হলো
        let previous = [now.date() - TimeDelta::days(1), now.date()]
            .into_iter()
            .flat_map(|date| schedule::day(date, &s))
            .filter(|w| w.time <= now)
            .last()
            .map_or(now, |w| w.time);
        let span = (next.time - previous).num_seconds().max(1);
        self.main.set_progress((now - previous).num_seconds() as f32 / span as f32);

        self.main.set_next_name(next.name.into());
        self.main.set_next_time(next_time.clone());
        self.main.set_countdown(countdown.clone());
        self.main.set_now_text(bangla::clock_long(minute_of(now)).into());
        self.main.set_sunrise_text(bangla::clock(schedule::day_times(now.date(), &s).sunrise).into());
        let weekday = ["সোমবার", "মঙ্গলবার", "বুধবার", "বৃহস্পতিবার", "শুক্রবার", "শনিবার", "রবিবার"];
        let months = ["জানুয়ারি", "ফেব্রুয়ারি", "মার্চ", "এপ্রিল", "মে", "জুন", "জুলাই", "আগস্ট", "সেপ্টেম্বর", "অক্টোবর", "নভেম্বর", "ডিসেম্বর"];
        self.main.set_date_text(
            format!(
                "{}, {} {} {}  •  {}",
                weekday[now.weekday().num_days_from_monday() as usize],
                bangla::digits(&now.day().to_string()),
                months[now.month0() as usize],
                bangla::digits(&now.year().to_string()),
                districts::DISTRICTS[s.district.min(63)].0,
            )
            .into(),
        );

        // ইসলামী দিন মাগরিব থেকে শুরু
        let maghrib = schedule::day_times(now.date(), &s).maghrib;
        let bangla_date: SharedString = format!("{} বঙ্গাব্দ", calendar::bangla_date(now.date())).into();
        let hijri_date: SharedString =
            format!("{} হিজরি", calendar::hijri_date(now.date(), minute_of(now) >= maghrib, s.hijri_offset)).into();
        self.main.set_bangla_date(bangla_date.clone());
        self.main.set_hijri_date(hijri_date.clone());
        // ছোট বারে জায়গা কম, তাই সন বাদ দিয়ে
        let without_year = |text: &str| text.split(' ').rev().skip(2).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join(" ");
        self.widget.set_english_date(now.format("%a, %-d %B %Y").to_string().into());
        self.widget.set_short_dates(
            format!("{}  •  {}  •  {}", now.format("%-d %b"), without_year(&bangla_date), without_year(&hijri_date)).into(),
        );
        self.widget.set_bangla_date(bangla_date);
        self.widget.set_hijri_date(hijri_date);

        self.widget.set_next_name(next.name.into());
        self.widget.set_next_time(next_time.clone());
        self.widget.set_countdown(countdown);

        // ট্রে আইকন ও টুলটিপ (মিনিট বদলালে তবেই)
        let minutes = (secs + 59) / 60;
        let line: SharedString = format!(
            "{} {} — বাকি {} ঘণ্টা {} মিনিট",
            next.name,
            next_time,
            bangla::digits(&(minutes / 60).to_string()),
            bangla::digits(&(minutes % 60).to_string()),
        )
        .into();
        if self.tray.get_next_line() != line {
            self.tray.set_next_line(line);
        }
        let label = trayicon::label(minutes);
        if self.state.borrow().tray_label != label {
            self.tray.set_badge(trayicon::render(&label));
            self.state.borrow_mut().tray_label = label;
        }
    }

    /// প্রতি সেকেন্ডে একবার
    fn tick(&self) {
        let now = bd_now();
        self.refresh();

        let (events, sound) = {
            let mut st = self.state.borrow_mut();
            let mut events = schedule::events_between(st.last_check, now, &st.settings);
            st.last_check = now;
            if let Some((at, index)) = st.snooze {
                if now >= at {
                    st.snooze = None;
                    events.push(schedule::Event::Now { index });
                }
            }
            (events, st.settings.sound)
        };

        for event in events {
            match event {
                schedule::Event::Now { index } => {
                    self.show_alert(index, "");
                    if sound {
                        platform::play_sound(self.chime);
                    }
                }
                schedule::Event::Soon { index, minutes } => {
                    let name = self.rows.row_data(index).map(|r| r.name).unwrap_or_default();
                    self.show_toast(format!("{} নামাজের আর {} মিনিট বাকি", name, bangla::digits(&minutes.to_string())));
                }
            }
        }

        if self.state.borrow().toast_until.is_some_and(|t| now >= t) {
            self.hide_toast();
        }

        // বন্ধ না করা পর্যন্ত পপ-আপ সামনে থাকবে
        if self.state.borrow().alert_open {
            self.alert.window().set_minimized(false);
            self.alert.window().set_fullscreen(true);
            platform::keep_on_top(self.alert.window());
        } else if self.widget.window().is_visible() {
            let styled = self.state.borrow().widget_styled;
            if !styled {
                platform::style_floating(self.widget.window());
                self.state.borrow_mut().widget_styled = true;
            }
            platform::keep_on_top(self.widget.window());
            let p = self.widget.window().position();
            // লুকানো/মিনিমাইজ অবস্থার অবাস্তব পজিশন সেভ করা হবে না
            if p.x > -10000 && p.y > -10000 && (p.x, p.y) != (0, 0) {
                let mut st = self.state.borrow_mut();
                if st.settings.widget_pos != Some((p.x, p.y)) {
                    st.settings.widget_pos = Some((p.x, p.y));
                    let _ = st.settings.save();
                }
            }
        }
    }

    fn show_alert(&self, index: usize, heading: &str) {
        let now = bd_now();
        let (quote, settings) = {
            let mut st = self.state.borrow_mut();
            st.alert_waqt = index;
            st.alert_open = true;
            st.quote = (st.quote + 1) % content::QUOTES.len();
            (st.quote, st.settings.clone())
        };
        let w = schedule::day(now.date(), &settings).remove(index);
        let (arabic, meaning, source) = content::QUOTES[quote];
        let title = if heading.is_empty() {
            format!("এখন {} নামাজের সময়", w.name)
        } else {
            heading.to_string()
        };
        self.alert.set_heading(title.into());
        self.alert.set_subheading("কাজ কিছুক্ষণ রেখে নামাজ আদায় করে নিন।".into());
        self.alert.set_arabic(arabic.into());
        self.alert.set_meaning(meaning.into());
        self.alert.set_source(source.into());
        self.hide_toast();
        let _ = self.alert.show();
        self.alert.window().set_fullscreen(true);
        self.alert.window().with_winit_window(|w| w.focus_window());
    }

    fn close_alert(&self, snooze: bool) {
        {
            let mut st = self.state.borrow_mut();
            st.alert_open = false;
            st.snooze = snooze.then(|| (bd_now() + TimeDelta::minutes(5), st.alert_waqt));
        }
        platform::stop_sound();
        let _ = self.alert.hide();
    }

    fn show_toast(&self, message: String) {
        self.toast.set_message(message.into());
        let _ = self.toast.show();
        // উইন্ডো তৈরি হতে একটু সময় লাগে, তাই সামান্য পরে জায়গায় বসানো
        let weak = self.toast.as_weak();
        Timer::single_shot(std::time::Duration::from_millis(150), move || {
            if let Some(toast) = weak.upgrade() {
                platform::style_floating(toast.window());
                place_bottom_right(toast.window(), 320.0, 110.0);
            }
        });
        self.state.borrow_mut().toast_until = Some(bd_now() + TimeDelta::seconds(30));
    }

    fn hide_toast(&self) {
        self.state.borrow_mut().toast_until = None;
        let _ = self.toast.hide();
    }

    fn set_widget(&self, visible: bool) {
        if visible {
            let pos = self.state.borrow().settings.widget_pos;
            let _ = self.widget.show();
            if let Some((x, y)) = pos {
                self.widget.window().set_position(PhysicalPosition::new(x, y));
            } else {
                // প্রথমবার: স্ক্রিনের নিচে ডান কোণায়
                let weak = self.widget.as_weak();
                Timer::single_shot(std::time::Duration::from_millis(150), move || {
                    if let Some(widget) = weak.upgrade() {
                        place_bottom_right(widget.window(), 250.0, 196.0);
                    }
                });
            }
        } else {
            let _ = self.widget.hide();
        }
        self.state.borrow_mut().widget_styled = false;
    }

    fn show_main(&self) {
        let _ = self.main.show();
        self.main.window().set_minimized(false);
        self.main.window().with_winit_window(|w| w.focus_window());
    }

    fn save_form(&self) {
        let mut s = self.state.borrow().settings.clone();
        let mut problem = false;
        for i in 0..5 {
            let Some(mut row) = self.rows.row_data(i) else { continue };
            let text = row.input.trim().to_string();
            if !text.is_empty() && bangla::parse_time(&text, i).is_none() {
                row.error = "সময়টি বোঝা যায়নি বা এই ওয়াক্তের সাথে মিলছে না".into();
                problem = true;
            } else {
                row.error = match bangla::parse_time(&text, i) {
                    Some(m) if m < schedule::day_times(bd_now().date(), &s).waqt(i) => {
                        "খেয়াল করুন: এটি আজকের আযানের হিসাবের আগের সময়".into()
                    }
                    _ => SharedString::new(),
                };
                s.custom[i] = text;
            }
            s.popup[i] = row.popup;
            self.rows.set_row_data(i, row);
        }

        let jumuah = self.main.get_jumuah().trim().to_string();
        if jumuah.is_empty() || bangla::parse_time(&jumuah, 1).is_some() {
            s.jumuah = jumuah;
        } else {
            problem = true;
        }
        s.district = self.main.get_district().max(0) as usize;
        s.hanafi = self.main.get_hanafi();
        s.remind_before = self.main.get_remind_before().trim().parse().unwrap_or(10).min(60);
        s.sound = self.main.get_sound();
        s.widget_visible = self.main.get_widget_visible();
        s.widget_compact = self.main.get_widget_compact();
        s.hijri_offset = self.main.get_hijri_index().clamp(0, 4) - 2;

        let autostart = self.main.get_autostart();
        let autostart_ok = autostart == platform::autostart_enabled() || platform::set_autostart(autostart);

        let status = if s.save().is_err() {
            "সেটিংস ফাইল লেখা যায়নি"
        } else if problem {
            "কিছু সময় ভুল আছে, সেগুলো সেভ হয়নি"
        } else if !autostart_ok {
            "সেভ হয়েছে, তবে অটো-স্টার্ট সেট করা যায়নি"
        } else {
            "✓ সেভ হয়েছে"
        };
        self.main.set_status(status.into());

        let visible = s.widget_visible;
        self.widget.set_compact(s.widget_compact);
        {
            let mut st = self.state.borrow_mut();
            st.settings = s;
            st.last_check = bd_now();
            st.snooze = None;
        }
        self.set_widget(visible);
        self.refresh();
    }
}

fn main() -> Result<(), slint::PlatformError> {
    if !platform::single_instance() {
        return Ok(());
    }
    let background = std::env::args().any(|a| a == "--background");

    let rows = Rc::new(VecModel::from((0..5).map(|_| WaqtRow::default()).collect::<Vec<_>>()));
    let app = Rc::new(App {
        main: MainWindow::new()?,
        widget: WidgetWindow::new()?,
        alert: AlertWindow::new()?,
        toast: ToastWindow::new()?,
        tray: Tray::new()?,
        rows: rows.clone(),
        chime: Box::leak(platform::make_chime().into_boxed_slice()),
        state: RefCell::new(State {
            settings: Settings::load(),
            last_check: bd_now() - TimeDelta::seconds(60),
            snooze: None,
            alert_waqt: 0,
            alert_open: false,
            toast_until: None,
            tray_label: String::new(),
            quote: bd_now().ordinal() as usize,
            widget_styled: false,
        }),
    });

    app.main.set_rows(ModelRc::from(rows));
    let names: Vec<SharedString> = districts::DISTRICTS.iter().map(|d| d.0.into()).collect();
    app.main.set_districts(ModelRc::new(VecModel::from(names)));
    app.load_form();

    // কলব্যাকগুলোতে Weak রেফারেন্স, যাতে চক্রাকার রেফারেন্স না হয়
    macro_rules! on {
        ($window:ident . $setter:ident, |$a:ident $(, $arg:ident)*| $body:expr) => {{
            let weak = Rc::downgrade(&app);
            app.$window.$setter(move |$($arg),*| {
                if let Some($a) = weak.upgrade() {
                    $body;
                }
            });
        }};
    }

    on!(main.on_save, |a| a.save_form());
    on!(main.on_input_changed, |a, i, text| {
        if let Some(mut row) = a.rows.row_data(i as usize) {
            row.input = text;
            a.rows.set_row_data(i as usize, row);
        }
    });
    on!(main.on_popup_changed, |a, i, value| {
        if let Some(mut row) = a.rows.row_data(i as usize) {
            row.popup = value;
            a.rows.set_row_data(i as usize, row);
        }
    });
    on!(main.on_test_popup, |a| {
        let index = schedule::next(bd_now(), &a.state.borrow().settings).index;
        a.show_alert(index, "পরীক্ষামূলক পপ-আপ");
        if a.main.get_sound() {
            platform::play_sound(a.chime);
        }
    });
    on!(widget.on_drag, |a| a.widget.window().with_winit_window(|w| {
        let _ = w.drag_window();
    }));
    on!(widget.on_open, |a| a.show_main());
    on!(widget.on_close_widget, |a| {
        a.set_widget(false);
        a.main.set_widget_visible(false);
        let mut st = a.state.borrow_mut();
        st.settings.widget_visible = false;
        let _ = st.settings.save();
    });
    on!(alert.on_dismiss, |a| a.close_alert(false));
    on!(alert.on_snooze, |a| a.close_alert(true));
    on!(toast.on_dismiss, |a| a.hide_toast());
    on!(tray.on_open, |a| a.show_main());
    on!(tray.on_toggle_widget, |a| {
        let visible = !a.state.borrow().settings.widget_visible;
        a.state.borrow_mut().settings.widget_visible = visible;
        let _ = a.state.borrow().settings.save();
        a.main.set_widget_visible(visible);
        a.set_widget(visible);
    });
    app.tray.on_quit(|| {
        let _ = slint::quit_event_loop();
    });

    // মূল উইন্ডো বন্ধ করলে অ্যাপ ট্রেতে থেকে যাবে
    app.main.window().on_close_requested(|| CloseRequestResponse::HideWindow);
    // Alt+F4 দিয়ে পপ-আপ বন্ধ হবে না
    app.alert.window().on_close_requested(|| CloseRequestResponse::KeepWindowShown);

    app.refresh();
    app.tray.show()?;
    if !background {
        app.main.show()?;
    }
    // ইভেন্ট লুপ চালু হওয়ার পর উইজেট দেখানো
    let weak = Rc::downgrade(&app);
    Timer::single_shot(std::time::Duration::from_millis(200), move || {
        if let Some(a) = weak.upgrade() {
            let visible = a.state.borrow().settings.widget_visible;
            a.set_widget(visible);
        }
    });

    let timer = Timer::default();
    let weak = Rc::downgrade(&app);
    timer.start(TimerMode::Repeated, std::time::Duration::from_secs(1), move || {
        if let Some(a) = weak.upgrade() {
            a.tick();
        }
    });

    slint::run_event_loop_until_quit()
}
