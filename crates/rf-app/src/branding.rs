//! bFile: a default, not a rewrite of user settings or the Windows accent.
use crate::theme::Palette;
use gpui::*;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

static DEFAULT: AtomicBool = AtomicBool::new(true);
static CONTRAST: AtomicBool = AtomicBool::new(false);

fn use_default(choice: &str, theme: &str) -> bool {
    choice == crate::settings::BTEC_ACCENT && theme.is_empty()
}

pub(crate) fn sync(settings: &crate::settings::Settings) {
    DEFAULT.store(
        use_default(&settings.accent_color, &settings.theme_folder),
        Relaxed,
    );
    refresh_contrast();
}

pub(crate) fn refresh_contrast() -> bool {
    let now = high_contrast();
    CONTRAST.swap(now, Relaxed) != now
}

pub(crate) fn high_contrast() -> bool {
    #[cfg(windows)]
    {
        use windows::Win32::UI::{
            Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW},
            WindowsAndMessaging::{
                SPI_GETHIGHCONTRAST, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
            },
        };
        let mut hc = HIGHCONTRASTW {
            cbSize: std::mem::size_of::<HIGHCONTRASTW>() as u32,
            ..Default::default()
        };
        // SAFETY: initialized structure lives across the synchronous call.
        unsafe {
            SystemParametersInfoW(
                SPI_GETHIGHCONTRAST,
                hc.cbSize,
                Some(std::ptr::addr_of_mut!(hc).cast()),
                SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
            )
        }
        .is_ok()
            && hc.dwFlags.0 & HCF_HIGHCONTRASTON.0 != 0
    }
    #[cfg(not(windows))]
    false
}

// BDF's accent_text is ink on a neutral surface. bFile's Palette::accent_text
// is the opposite (ink on a filled button); never substitute one for the other.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
struct Blue {
    fill: u32,
    text: u32,
    soft: u32,
}

fn colors(dark: bool, enabled: bool, contrast: bool) -> Option<Blue> {
    (enabled && !contrast).then_some(if dark {
        Blue {
            fill: 0x4B8BF5,
            text: 0x8CB6FA,
            soft: 0x243657,
        }
    } else {
        Blue {
            fill: 0x1B63E0,
            text: 0x1755C4,
            soft: 0xE3ECFD,
        }
    })
}

fn blue(dark: bool) -> Option<Blue> {
    colors(dark, DEFAULT.load(Relaxed), CONTRAST.load(Relaxed))
}

pub(crate) fn accent(dark: bool) -> Option<u32> {
    blue(dark).map(|b| b.fill)
}

pub(crate) fn text(p: &Palette) -> Hsla {
    blue(p.dark).map_or(p.accent, |b| rgb(b.text).into())
}

pub(crate) fn selection(dark: bool, original: Hsla) -> Hsla {
    blue(dark).map_or(original, |b| rgb(b.soft).into())
}

const NAME: &str = "BFILE_NAME";
const BUILT: &str = "BFILE_BUILT";
const SITE: &str = "BFILE_WEB";
pub(crate) fn activate() {
    if SITE.starts_with("https://") {
        crate::settings_view::open_url(SITE);
    }
}
const ICON: f32 = 18.;
const GAP: f32 = 7.;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Caption {
    pub lead: f32,
    pub link: f32,
    name: bool,
}

impl Caption {
    // Keep the icon even at the compact minimum. Give the strip priority
    // over both labels and leave an unoccluded drag lane beside the plus.
    pub(crate) fn fit(room: f32, name_w: f32, link_w: f32) -> Self {
        let icon = ICON + GAP;
        let full = icon + name_w + GAP;
        let name = room >= full + 260.;
        let link = if name && room >= full + link_w + 460. {
            link_w
        } else {
            0.
        };
        Self {
            lead: if name { full } else { icon },
            link,
            name,
        }
    }

    pub fn new(room: f32, window: &Window) -> Self {
        let width = |s: &str, size: f32| {
            let mut run = window.text_style().to_run(s.len());
            run.font.weight = FontWeight::MEDIUM;
            f32::from(
                window
                    .text_system()
                    .layout_line(s, rems(size).to_pixels(window.rem_size()), &[run], None)
                    .width,
            )
            .ceil()
        };
        Self::fit(room, width(NAME, 0.875), width(BUILT, 0.75) + 14.)
    }

    pub fn identity(self, p: &Palette) -> AnyElement {
        use std::sync::{Arc, OnceLock};
        static MARK: OnceLock<Option<Arc<RenderImage>>> = OnceLock::new();
        // No click handlers or occlusion: this remains part of the native drag surface.
        let mark = MARK
            .get_or_init(|| crate::brand::small_logo_image(48))
            .clone();
        div()
            .flex()
            .flex_shrink_0()
            .h_full()
            .w(px(self.lead))
            .items_center()
            .gap(px(GAP))
            .whitespace_nowrap()
            .text_sm()
            .font_weight(FontWeight::MEDIUM)
            .text_color(p.text)
            .children(mark.map(|im| img(im).size(px(ICON)).flex_shrink_0()))
            .children(self.name.then_some(NAME))
            .into_any_element()
    }

    pub fn built(self, p: &Palette, focus: &FocusHandle) -> Option<AnyElement> {
        let high = CONTRAST.load(Relaxed);
        let hover = if high { p.text } else { p.accent };
        let ink = if high { p.text } else { text(p) };
        (self.link > 0.).then(|| {
            div()
                .flex()
                .h_full()
                .items_center()
                .flex_shrink_0()
                .w(px(self.link))
                .child(
                    div()
                        .id("bfile-built")
                        .role(Role::Link)
                        .aria_label(BUILT)
                        .track_focus(focus)
                        .occlude()
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .justify_center()
                        .w_full()
                        .h(px(24.))
                        .whitespace_nowrap()
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(if high { p.text } else { p.text_secondary })
                        .border_1()
                        .border_color(transparent_black())
                        .focus_visible(|s| s.border_color(ink).text_color(ink).underline())
                        .hover(|s| s.text_color(hover).underline())
                        .tooltip(|_, cx| rf_ui::tooltip::label(SITE, cx))
                        .on_mouse_down(MouseButton::Left, |_, window, cx| {
                            window.prevent_default();
                            cx.stop_propagation();
                        })
                        .on_click(|_, _, cx| {
                            cx.stop_propagation();
                            activate();
                        }),
                )
                .into_any_element()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Blue, Caption, colors, use_default};
    #[test]
    fn respect_existing_preferences() {
        let choice = crate::settings::BTEC_ACCENT;
        assert!(use_default(choice, ""));
        assert!(!use_default("", ""));
        assert!(!use_default("#F7630C", ""));
        assert!(!use_default(choice, "Studio"));
    }

    #[test]
    fn match_bdf_and_defer_to_high_contrast() {
        assert_eq!(
            colors(true, true, false),
            Some(Blue {
                fill: 0x4B8BF5,
                text: 0x8CB6FA,
                soft: 0x243657
            })
        );
        assert_eq!(
            colors(false, true, false),
            Some(Blue {
                fill: 0x1B63E0,
                text: 0x1755C4,
                soft: 0xE3ECFD
            })
        );
        for dark in [false, true] {
            assert_eq!(colors(dark, false, false), None);
            assert_eq!(colors(dark, true, true), None);
        }
    }

    #[test]
    fn shed_link_then_name_but_never_icon() {
        for scale in [1., 1.5, 2.] {
            let fit = |w| Caption::fit(w, 32. * scale, 76. * scale);
            assert!(fit(900.).link > 0.);
            assert!(fit(450.).name && fit(450.).link == 0.);
            assert!(!fit(150.).name && fit(150.).lead >= super::ICON);
            for w in 0..1200 {
                let caption = fit(w as f32);
                assert!(caption.name || caption.link == 0.);
            }
        }
    }
}
