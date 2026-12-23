//! Which program is at the front of each monitor.

use crate::names::{ProgramName, ScreenId};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Windows' number for a window.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(transparent)]
pub struct WindowId(pub isize);

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct Window {
    pub id: WindowId,
    pub screen: ScreenId,
    /// The window's kind, as its program registered it.
    pub class: String,
    pub title: String,
    pub program: ProgramName,
}

/// What Windows says about the open windows. Asking never opens the programs that they belong to.
pub trait Windows {
    /// The window that the user works in.
    fn front(&mut self) -> Option<Window>;
    /// The monitor that shows a window. None when it is closed, hidden, minimised, under the desktop (Win+D) or on
    /// another virtual desktop.
    fn shown_on(&mut self, window: WindowId) -> Option<ScreenId>;
    /// All visible windows that the Alt-Tab view would show, front to back.
    fn open(&mut self) -> Vec<Window>;
    /// Every running program, also those without a window.
    fn running(&mut self) -> Vec<ProgramName>;
}

/// Parts of Windows that come to the front without taking a game's place: the desktop, the taskbar, its hidden icons,
/// the Alt-Tab view.
const SHELL_CLASSES: [&str; 10] = [
    "Progman",
    "WorkerW",
    "Shell_TrayWnd",
    "Shell_SecondaryTrayWnd",
    "NotifyIconOverflowWindow",
    "TopLevelWindowForOverflowXamlIsland",
    "XamlExplorerHostIslandWindow",
    "MultitaskingViewFrame",
    "TaskSwitcherWnd",
    "ForegroundStaging",
];
/// The Start menu, search, quick settings, the NVIDIA overlay and Toneflip itself.
const SHELL_PROGRAMS: [&str; 8] = [
    "StartMenuExperienceHost.exe",
    "SearchHost.exe",
    "ShellExperienceHost.exe",
    "ShellHost.exe",
    "NVIDIA Overlay.exe",
    "NVIDIA Share.exe",
    "toneflip.exe",
    "toneflip-window.exe",
];

impl Window {
    /// Whether this window can decide which profile is on.
    pub fn counts(&self) -> bool {
        !SHELL_CLASSES.contains(&self.class.as_str())
            && !SHELL_PROGRAMS.iter().any(|program| self.program.as_str().eq_ignore_ascii_case(program))
    }
}

/// Remembers the last window that was in front on each monitor.
#[derive(Default)]
pub struct Front(BTreeMap<ScreenId, (WindowId, ProgramName)>);

impl Front {
    /// The program in front on each monitor. A window counts whenever its monitor shows it, until another one comes to
    /// the front there. So a click on another monitor changes nothing.
    pub fn look(&mut self, windows: &mut dyn Windows) -> BTreeMap<ScreenId, ProgramName> {
        if let Some(window) = windows.front().filter(Window::counts) {
            self.0.insert(window.screen, (window.id, window.program));
        }
        let shown = |(screen, (window, program)): (&ScreenId, &(WindowId, ProgramName))| {
            (windows.shown_on(*window).as_ref() == Some(screen)).then(|| (screen.clone(), program.clone()))
        };
        self.0.iter().filter_map(shown).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::{Fake, window};

    fn seen(front: &mut Front, windows: &mut Fake) -> Vec<String> {
        let programs = front.look(windows);
        programs
            .iter()
            .map(|(screen, program)| format!("{screen:?} {}", program.as_str()).replace("ScreenId", ""))
            .collect()
    }

    #[test]
    fn a_click_on_another_monitor_changes_nothing_while_the_game_is_visible() {
        let (mut front, mut windows) = (Front::default(), Fake::default());
        windows.to_front(window(1, "a", "game.exe"));
        assert_eq!(seen(&mut front, &mut windows), [r#"("a") game.exe"#]);
        windows.to_front(window(2, "b", "chrome.exe"));
        assert_eq!(seen(&mut front, &mut windows), [r#"("a") game.exe"#, r#"("b") chrome.exe"#]);
        windows.to_front(window(3, "a", "notepad.exe"));
        assert_eq!(seen(&mut front, &mut windows), [r#"("a") notepad.exe"#, r#"("b") chrome.exe"#]);
    }

    #[test]
    fn a_window_that_is_closed_hidden_or_moved_no_longer_counts() {
        let (mut front, mut windows) = (Front::default(), Fake::default());
        windows.to_front(window(1, "a", "game.exe"));
        windows.to_front(window(1, "b", "game.exe"));
        assert_eq!(seen(&mut front, &mut windows), [r#"("b") game.exe"#], "moved");
        windows.hide(WindowId(1));
        assert_eq!(seen(&mut front, &mut windows), [""; 0], "hidden");
        windows.to_front(window(1, "b", "game.exe"));
        assert_eq!(seen(&mut front, &mut windows), [r#"("b") game.exe"#], "shown again");
        windows.close(WindowId(1));
        assert_eq!(seen(&mut front, &mut windows), [""; 0], "closed");
    }

    #[test]
    fn a_window_that_becomes_visible_again_counts_without_a_click() {
        let (mut front, mut windows) = (Front::default(), Fake::default());
        windows.to_front(window(1, "a", "game.exe"));
        front.look(&mut windows);
        windows.to_front(window(2, "b", "chrome.exe"));
        windows.hide(WindowId(1));
        assert_eq!(seen(&mut front, &mut windows), [r#"("b") chrome.exe"#], "Win+D, or another virtual desktop");
        windows.show_again(WindowId(1));
        assert_eq!(seen(&mut front, &mut windows), [r#"("a") game.exe"#, r#"("b") chrome.exe"#]);
        windows.hide(WindowId(1));
        windows.to_front(window(3, "a", "notepad.exe"));
        front.look(&mut windows);
        windows.show_again(WindowId(1));
        assert_eq!(seen(&mut front, &mut windows), [r#"("a") notepad.exe"#, r#"("b") chrome.exe"#], "another came");
    }

    #[test]
    fn parts_of_windows_the_overlay_and_toneflip_do_not_count() {
        let (mut front, mut windows) = (Front::default(), Fake::default());
        windows.to_front(window(1, "a", "game.exe"));
        front.look(&mut windows);
        for (id, program) in (10..).zip(SHELL_PROGRAMS) {
            windows.to_front(window(id, "a", &program.to_uppercase()));
            assert_eq!(seen(&mut front, &mut windows), [r#"("a") game.exe"#], "{program}");
        }
        for (id, class) in (20..).zip(SHELL_CLASSES) {
            windows.to_front(Window { class: class.into(), ..window(id, "a", "explorer.exe") });
            assert_eq!(seen(&mut front, &mut windows), [r#"("a") game.exe"#], "{class}");
        }
        windows.to_front(Window { class: "CabinetWClass".into(), ..window(30, "a", "explorer.exe") });
        assert_eq!(seen(&mut front, &mut windows), [r#"("a") explorer.exe"#], "a folder window is a program");
    }
}
