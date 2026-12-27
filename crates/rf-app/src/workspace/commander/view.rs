use super::*;
use gpui::prelude::FluentBuilder as _;

#[derive(Clone, Copy)]
struct Colors {
    bg: Rgba,
    fg: Rgba,
    mark: Rgba,
    bar: Rgba,
    ink: Rgba,
}
fn colors() -> Colors {
    #[cfg(windows)]
    {
        use windows::Win32::{
            Graphics::Gdi::*,
            UI::{
                Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW},
                WindowsAndMessaging::{
                    SPI_GETHIGHCONTRAST, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
                },
            },
        };
        let mut hc = HIGHCONTRASTW {
            cbSize: std::mem::size_of::<HIGHCONTRASTW>() as u32,
            ..Default::default()
        };
        // SAFETY: initialized, correctly sized structure lives across the synchronous call.
        if unsafe {
            SystemParametersInfoW(
                SPI_GETHIGHCONTRAST,
                hc.cbSize,
                Some(std::ptr::addr_of_mut!(hc).cast()),
                SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
            )
        }
        .is_ok()
            && hc.dwFlags.0 & HCF_HIGHCONTRASTON.0 != 0
        {
            let sys = |id| {
                // SAFETY: read-only system color query. COLORREF is BGR.
                let bgr = unsafe { GetSysColor(id) };
                rgb(bgr.swap_bytes() >> 8)
            };
            return Colors {
                bg: sys(COLOR_WINDOW),
                fg: sys(COLOR_WINDOWTEXT),
                mark: sys(COLOR_WINDOWTEXT),
                bar: sys(COLOR_HIGHLIGHT),
                ink: sys(COLOR_HIGHLIGHTTEXT),
            };
        }
    }
    Colors {
        bg: rgb(0x00008b),
        fg: rgb(0x55ffff),
        mark: rgb(0xffff55),
        bar: rgb(0x55ffff),
        ink: rgb(0x000044),
    }
}

pub(super) fn register(cx: &App) {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let font: &'static [u8] = include_bytes!("../../../assets/fonts/JetBrainsMono-Regular.ttf");
        if let Err(e) = cx
            .text_system()
            .add_fonts(vec![std::borrow::Cow::Borrowed(font)])
        {
            log::warn!("Commander font: {e:#}");
        }
    })
}

const FACE: &str = "JetBrains Mono";
const FONT_SIZE: f32 = 14.;
const GUTTER: f32 = 12.;

pub(super) struct DateColumns {
    #[cfg(windows)]
    formats: rf_win::dock::clock::ClockFormats,
    date_text: fn(i64) -> String,
    date: f32,
    time: f32,
}

impl DateColumns {
    pub(super) fn new(window: &Window) -> Self {
        let mut cols = Self {
            #[cfg(windows)]
            formats: rf_win::dock::clock::system_formats(),
            date_text: format::date,
            date: 0.,
            time: 0.,
        };
        let font = gpui::font(FACE);
        cols.measure(|s| {
            let run = TextRun {
                len: s.len(),
                font: font.clone(),
                color: Hsla::default(),
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            f32::from(
                window
                    .text_system()
                    .layout_line(s, px(FONT_SIZE), &[run], None)
                    .width,
            )
        });
        cols
    }

    // Once on entry, not per folder or scroll. A full week of two-digit days
    // in each month covers named dates too. Both halves of the day can have
    // different-length designators. Keep a gutter between right-aligned cells.
    fn measure(&mut self, width: impl Fn(&str) -> f32) {
        use chrono::TimeZone;
        let mut d = width("Date");
        let mut t = width("Time");
        for month in 1..=12 {
            for day in 21..=27 {
                if let Some(dt) = chrono::Local
                    .with_ymd_and_hms(2026, month, day, 10, 22, 0)
                    .earliest()
                {
                    d = d.max(width(&(self.date_text)(dt.timestamp_millis())));
                }
            }
        }
        for hour in 0..24 {
            if let Some(dt) = chrono::Local
                .with_ymd_and_hms(2026, 12, 27, hour, 22, 0)
                .earliest()
            {
                t = t.max(width(&self.time_text(&dt)));
            }
        }
        self.date = d.ceil() + GUTTER;
        self.time = t.ceil() + GUTTER;
    }

    #[cfg(windows)]
    fn time_text(&self, dt: &chrono::DateTime<chrono::Local>) -> String {
        use chrono::Timelike;
        use rf_win::dock::clock::{ClockTime, format_pattern};
        let clock = ClockTime {
            year: 2000,
            month: 1,
            day: 1,
            hour: dt.hour() as u8,
            minute: dt.minute() as u8,
            second: 0,
            millisecond: 0,
        };
        let f = &self.formats;
        format_pattern(&f.time, &clock, &f.am, &f.pm)
    }

    #[cfg(not(windows))]
    fn time_text(&self, dt: &chrono::DateTime<chrono::Local>) -> String {
        let ms = dt.timestamp_millis();
        let full = format::datetime_full(ms);
        full.strip_prefix(&format::date(ms))
            .unwrap_or("")
            .trim_start()
            .to_owned()
    }

    fn cells(&self, ms: i64) -> (String, String) {
        use chrono::TimeZone;
        let date = (self.date_text)(ms);
        if date.is_empty() {
            return Default::default();
        }
        let time = chrono::Local
            .timestamp_millis_opt(ms)
            .single()
            .map(|dt| self.time_text(&dt))
            .unwrap_or_default();
        (date, time)
    }
}

fn columns(
    name: String,
    size: String,
    date: String,
    time: String,
    dates: &DateColumns,
    c: Colors,
) -> Div {
    let cell = |width, txt: String| {
        div()
            .w(px(width))
            .flex_shrink_0()
            .text_right()
            .overflow_hidden()
            .child(txt)
    };
    h_flex()
        .w_full()
        .h(px(22.))
        .whitespace_nowrap()
        .overflow_hidden()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .text_ellipsis()
                .child(name),
        )
        .child(cell(92., size))
        .child(cell(dates.date, date))
        .child(cell(dates.time, time))
        .child(div().w(px(2.)).bg(c.bg))
}

impl Workspace {
    pub(in crate::workspace) fn commander_button(&self, cx: &Context<Self>) -> AnyElement {
        div()
            .id("commander-mode")
            .role(Role::Button)
            .aria_label("Commander mode")
            .when(self.commander.is_none(), |d| d.tab_index(0))
            .tooltip(|_, cx| rf_ui::tooltip::label("Commander mode", cx))
            .cursor_pointer()
            .flex_shrink_0()
            .px_2()
            .child("NC")
            .on_click(cx.listener(|ws, _, w, cx| ws.toggle_commander(w, cx)))
            .into_any_element()
    }

    pub(in crate::workspace) fn commander_view(
        &mut self,
        p: &Palette,
        handle: AnyWindowHandle,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let c = colors();
        let mut panels = h_flex()
            .flex_1()
            .min_h_0()
            .items_stretch()
            .gap_1()
            .px_1()
            .pt_3()
            .pb_1();
        for i in 0..2 {
            let mode = self.commander.as_mut().unwrap();
            let stamp = mode.live(i, cx);
            let v = mode.views[i].read(cx);
            let root = v
                .location()
                .path()
                .map(|p| p.display().to_string())
                .unwrap_or_default();
            let active = mode.side == i;
            let n = v.visible.len();
            let list = &mut mode.lists[i];
            list.paint(stamp, n);
            let foot = if let Some(error) = &v.error {
                error.clone()
            } else if stamp.is_none() {
                "Loading…".into()
            } else if !list.marks.is_empty() {
                format!("{} marked", list.marks.len())
            } else if list.changed {
                "List changed · choose a row".into()
            } else if let Some(row) = list.cursor.and_then(|j| v.visible.get(j)) {
                v.entries[*row as usize].name.to_string()
            } else {
                "Empty folder".into()
            };
            let side = if i == 0 { "Left" } else { "Right" };
            let path = h_flex()
                .absolute()
                .left_0()
                .right_0()
                .top(px(-12.))
                .justify_center()
                .child(
                    div()
                        .max_w_full()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .bg(if active { c.bar } else { c.bg })
                        .text_color(if active { c.ink } else { c.fg })
                        .child(format!(" {root} ")),
                );
            let body = if stamp.is_some() && n != 0 {
                uniform_list(
                    ("commander-list", i),
                    n,
                    cx.processor(move |ws, range, _, cx| ws.commander_rows(i, stamp, range, c, cx)),
                )
                .track_scroll(&mode.scroll[i])
                .flex_1()
                .min_h_0()
                .into_any_element()
            } else {
                div().flex_1().child(foot.clone()).into_any_element()
            };
            let inner = v_flex()
                .size_full()
                .min_h_0()
                .border_1()
                .border_color(c.fg)
                .pt_2()
                .px_1()
                .child(columns(
                    "Name".into(),
                    "Size".into(),
                    "Date".into(),
                    "Time".into(),
                    &mode.dates,
                    c,
                ))
                .child(div().h(px(1.)).bg(c.fg))
                .child(body)
                .child(
                    div()
                        .h(px(24.))
                        .flex_shrink_0()
                        .border_t_1()
                        .border_color(c.fg)
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_ellipsis()
                        .child(foot),
                );
            let pane = div()
                .id(("commander-pane", i))
                .role(Role::ListBox)
                .aria_label(format!("{side} pane: {root}"))
                .relative()
                .flex_1()
                .min_w_0()
                .min_h_0()
                .border_1()
                .border_color(c.fg)
                .p(px(2.))
                .child(inner)
                .child(path)
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |ws, _, w, cx| {
                        if let Some(m) = &mut ws.commander {
                            w.focus(&m.focus, cx);
                            if m.side != i {
                                m.side = i;
                                m.action += 1;
                                m.search.0.clear();
                                cx.notify();
                            }
                        }
                    }),
                );
            panels = panels.child(pane);
        }
        let mode = self.commander.as_ref().unwrap();
        let mut strip = h_flex().w_full().flex_wrap().gap(px(2.)).bg(c.ink);
        for (index, (key, label)) in BAR.into_iter().enumerate() {
            let (num, word) = label.split_once(' ').unwrap();
            let shown = (mode.session, mode.action, mode.side);
            strip = strip.child(
                h_flex()
                    .id(("commander-key", index))
                    .role(Role::Button)
                    .aria_label(format!("F{label}"))
                    .flex_grow(1.)
                    .h(px(24.))
                    .cursor_pointer()
                    .text_color(c.bar)
                    .child(format!(" {num} "))
                    .child(
                        div()
                            .flex_1()
                            .bg(c.bar)
                            .text_color(c.ink)
                            .child(format!(" {word} ")),
                    )
                    .on_click(cx.listener(move |ws, _, w, cx| {
                        if let Some(m) = &ws.commander
                            && (m.session, m.action, m.side) == shown
                        {
                            w.focus(&m.focus, cx);
                            ws.command(key, w, cx);
                        }
                    })),
            );
        }
        strip = strip.child(
            div()
                .bg(c.mark)
                .text_color(c.bg)
                .child(self.commander_button(cx)),
        );
        v_flex()
            .id("commander")
            .track_focus(&mode.focus)
            .relative()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .font_family(FACE)
            .text_size(px(FONT_SIZE))
            .line_height(px(21.))
            .bg(c.bg)
            .text_color(c.fg)
            .child(panels)
            .child(strip)
            .children(crate::transfer_view::cards(&self.ops, p, 32., handle, cx))
            .into_any_element()
    }

    fn commander_rows(
        &self,
        i: usize,
        stamp: Option<Stamp>,
        range: std::ops::Range<usize>,
        c: Colors,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let Some(m) = &self.commander else {
            return Vec::new();
        };
        let v = m.views[i].read(cx);
        let list = &m.lists[i];
        let session = m.session;
        range
            .map(|j| {
                let Some(e) = v.visible.get(j).and_then(|&ei| v.entries.get(ei as usize)) else {
                    return div().h(px(22.)).into_any_element();
                };
                let marked = list.marks.contains(&j);
                let cursor = m.side == i && list.cursor == Some(j);
                let size = if e.is_dir() {
                    "<DIR>".into()
                } else {
                    format::size(e.size)
                };
                let (date, time) = m.dates.cells(e.modified_ms);
                let name = format!("{}{}", if marked { "* " } else { "  " }, e.name);
                div()
                    .id((if i == 0 { "nc-left" } else { "nc-right" }, j))
                    .h(px(22.))
                    .role(Role::ListBoxOption)
                    .aria_selected(marked)
                    .aria_label(format!("{} {size} {date} {time}", e.name))
                    .when(cursor, |d| d.aria_active_descendant())
                    .bg(if cursor { c.bar } else { c.bg })
                    .text_color(if cursor {
                        c.ink
                    } else if marked {
                        c.mark
                    } else {
                        c.fg
                    })
                    .child(columns(name, size, date, time, &m.dates, c))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |ws, ev: &MouseDownEvent, w, cx| {
                            let Some(m) = &mut ws.commander else { return };
                            if m.session != session
                                || stamp.is_none()
                                || stamp != m.live(i, cx)
                                || m.lists[i].stamp != stamp
                            {
                                return;
                            }
                            w.focus(&m.focus, cx);
                            m.side = i;
                            m.search.0.clear();
                            m.action += 1;
                            m.lists[i].point(j, m.views[i].read(cx).visible.len());
                            if ev.click_count == 2 {
                                ws.command(Key::Enter, w, cx);
                            }
                            cx.notify();
                        }),
                    )
                    .into_any_element()
            })
            .collect()
    }
}

#[cfg(all(test, windows))]
mod date_tests {
    use super::{DateColumns, GUTTER};
    use chrono::{Local, TimeZone};
    use rf_win::dock::clock::ClockFormats;

    // Substitute the Windows date callback without changing the process-wide
    // regional settings. Count monospace cells instead of opening a GPUI window.
    fn fixture(date_text: fn(i64) -> String, pattern: &str, pm: &str) -> DateColumns {
        let mut cols = DateColumns {
            formats: ClockFormats {
                time: pattern.into(),
                pm: pm.into(),
                ..Default::default()
            },
            date_text,
            date: 0.,
            time: 0.,
        };
        cols.measure(|text| text.chars().count() as f32);
        cols
    }

    #[test]
    fn us_short_date_and_time_fit_double_digits_and_both_designators() {
        let cols = fixture(
            |ms| {
                Local
                    .timestamp_millis_opt(ms)
                    .unwrap()
                    .format("%-m/%-d/%Y")
                    .to_string()
            },
            "h:mm tt",
            "PM",
        );
        let morning = Local.with_ymd_and_hms(2026, 12, 27, 10, 22, 0).unwrap();
        let evening = Local.with_ymd_and_hms(2026, 1, 3, 21, 5, 0).unwrap();
        assert_eq!(
            cols.cells(morning.timestamp_millis()),
            ("12/27/2026".into(), "10:22 AM".into())
        );
        assert_eq!(
            cols.cells(evening.timestamp_millis()),
            ("1/3/2026".into(), "9:05 PM".into())
        );
        assert_eq!((cols.date, cols.time), (10. + GUTTER, 8. + GUTTER));
    }

    #[test]
    fn day_first_and_24_hour_time_keep_leading_zero_and_no_suffix() {
        let cols = fixture(
            |ms| {
                Local
                    .timestamp_millis_opt(ms)
                    .unwrap()
                    .format("%d.%m.%Y")
                    .to_string()
            },
            "HH:mm",
            "PM",
        );
        for (hour, shown) in [(0, "00:05"), (22, "22:05")] {
            let dt = Local.with_ymd_and_hms(2026, 12, 27, hour, 5, 0).unwrap();
            assert_eq!(
                cols.cells(dt.timestamp_millis()),
                ("27.12.2026".into(), shown.into())
            );
        }
        assert_eq!((cols.date, cols.time), (10. + GUTTER, 5. + GUTTER));
    }

    #[test]
    fn wider_pm_label_and_missing_timestamps() {
        let cols = fixture(rf_core::format::date, "tt hh.mm", "p.m.");
        assert_eq!(cols.time, 10. + GUTTER);
        assert_eq!(cols.cells(0), (String::new(), String::new()));
    }
}
