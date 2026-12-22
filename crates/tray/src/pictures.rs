//! The pictures of the tray icon. They come from `scripts/build-icons.mjs`.

use toneflip_core::state::Icon;

/// The colour of the taskbar, and the folder with the pictures for it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Taskbar {
    Dark,
    Light,
}

impl Taskbar {
    /// `SystemUsesLightTheme` is Windows' own value for it.
    pub fn new(uses_light_theme: Option<u32>) -> Taskbar {
        if uses_light_theme == Some(0) { Taskbar::Dark } else { Taskbar::Light }
    }
}

/// One picture in each size, the smallest first.
macro_rules! sizes {
    ($name:literal) => {
        [
            (16, include_bytes!(concat!("../../../assets/icons/tray/", $name, "-16.png")).as_slice()),
            (20, include_bytes!(concat!("../../../assets/icons/tray/", $name, "-20.png")).as_slice()),
            (24, include_bytes!(concat!("../../../assets/icons/tray/", $name, "-24.png")).as_slice()),
            (32, include_bytes!(concat!("../../../assets/icons/tray/", $name, "-32.png")).as_slice()),
            (48, include_bytes!(concat!("../../../assets/icons/tray/", $name, "-48.png")).as_slice()),
        ]
    };
}

/// The PNG file that fills this many pixels without being enlarged, or else the largest one.
pub fn png(icon: Icon, taskbar: Taskbar, pixels: i32) -> &'static [u8] {
    let sizes = match (taskbar, icon) {
        (Taskbar::Dark, Icon::Desktop) => sizes!("dark/desktop"),
        (Taskbar::Dark, Icon::Game) => sizes!("dark/game"),
        (Taskbar::Dark, Icon::Paused) => sizes!("dark/paused"),
        (Taskbar::Dark, Icon::Attention) => sizes!("dark/problem"),
        (Taskbar::Light, Icon::Desktop) => sizes!("light/desktop"),
        (Taskbar::Light, Icon::Game) => sizes!("light/game"),
        (Taskbar::Light, Icon::Paused) => sizes!("light/paused"),
        (Taskbar::Light, Icon::Attention) => sizes!("light/problem"),
    };
    sizes.iter().find(|(size, _)| *size >= pixels).unwrap_or(&sizes[4]).1
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::collections::BTreeSet;

    pub fn every_png() -> BTreeSet<&'static [u8]> {
        let icons = [Icon::Desktop, Icon::Game, Icon::Paused, Icon::Attention];
        let kinds = icons.into_iter().flat_map(|icon| [(icon, Taskbar::Dark), (icon, Taskbar::Light)]);
        kinds.flat_map(|(icon, taskbar)| [16, 20, 24, 32, 48].map(|size| png(icon, taskbar, size))).collect()
    }

    #[test]
    fn a_picture_is_only_enlarged_when_there_is_no_larger_one() {
        // A PNG file says its width in these bytes.
        let width = |pixels| u32::from_be_bytes(png(Icon::Game, Taskbar::Dark, pixels)[16..20].try_into().unwrap());
        assert_eq!([0, 16, 17, 20, 24, 28, 32, 40, 48, 64].map(width), [16, 16, 20, 20, 24, 32, 32, 48, 48, 48]);
    }

    #[test]
    fn every_state_looks_different_on_both_taskbars() {
        assert_eq!(every_png().len(), 4 * 2 * 5);
    }

    #[test]
    fn the_taskbar_is_light_unless_windows_says_that_it_is_dark() {
        assert_eq!([None, Some(0), Some(1)].map(Taskbar::new), [Taskbar::Light, Taskbar::Dark, Taskbar::Light]);
    }
}
