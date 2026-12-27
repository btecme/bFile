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

fn columns(name: String, size: String, date: String, time: String, c: Colors) -> Div {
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
        .child(cell(98., date))
        .child(cell(58., time))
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
            .font_family("JetBrains Mono")
            .text_size(px(14.))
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
                let (date, time) = chrono::DateTime::from_timestamp_millis(e.modified_ms)
                    .filter(|_| e.modified_ms != 0)
                    .map(|t| {
                        let local = t.with_timezone(&chrono::Local);
                        (
                            local.format("%Y-%m-%d").to_string(),
                            local.format("%H:%M").to_string(),
                        )
                    })
                    .unwrap_or_default();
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
                    .child(columns(name, size, date, time, c))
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
