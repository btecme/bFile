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

fn default_color(dark: bool, enabled: bool, contrast: bool) -> Option<u32> {
    (enabled && !contrast).then_some(if dark { 0x22D3EE } else { 0x0E7490 })
}

pub(crate) fn accent(dark: bool) -> Option<u32> {
    default_color(dark, DEFAULT.load(Relaxed), CONTRAST.load(Relaxed))
}

fn bolt(size: Rems, tint: Hsla) -> impl IntoElement {
    svg()
        .path("btec-bolt.svg")
        .size(size)
        .flex_shrink_0()
        .text_color(tint)
}

pub(crate) fn empty_preview(p: &Palette) -> impl IntoElement + use<> {
    let tint = if CONTRAST.load(Relaxed) {
        p.text
    } else {
        Hsla {
            a: 0.36,
            ..p.accent
        }
    };
    bolt(rems(4.), tint)
}

pub(crate) fn status(
    p: &Palette,
    nc: AnyElement,
    open: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let contrast = CONTRAST.load(Relaxed);
    let yellow = if contrast {
        p.text
    } else if p.dark {
        rgb(0xFFF18C).into()
    } else {
        rgb(0x795900).into()
    };
    let about = if contrast { p.text } else { p.accent };
    // The site icon has 385/512 visible height: 1rem matches the bar's .75rem text.
    div()
        .flex()
        .items_center()
        .flex_shrink_0()
        .text_color(yellow)
        .child(
            div()
                .id("bfile-about")
                .role(Role::Button)
                .aria_label("About bFile")
                .tab_index(0)
                .cursor_pointer()
                .flex()
                .items_center()
                .justify_center()
                .size(px(24.))
                .tooltip(|_, cx| rf_ui::tooltip::label("About bFile", cx))
                .hover(|s| s.bg(p.hover))
                .child(bolt(rems(1.), about))
                .on_click(open),
        )
        .child(nc)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::{default_color, use_default};
    #[test]
    fn explicit_windows_custom_and_theme_win_over_branding() {
        let choice = crate::settings::BTEC_ACCENT;
        assert!(use_default(choice, ""));
        assert!(!use_default("", ""));
        assert!(!use_default("#F7630C", ""));
        assert!(!use_default(choice, "Studio"));
    }

    #[test]
    fn default_light_dark_windows_custom_and_contrast() {
        assert_eq!(default_color(false, true, false), Some(0x0E7490));
        assert_eq!(default_color(true, true, false), Some(0x22D3EE));
        for dark in [false, true] {
            assert_eq!(default_color(dark, false, false), None);
            assert_eq!(default_color(dark, true, true), None);
            assert_eq!(default_color(dark, false, true), None);
        }
    }
}
