//! A PC with fake monitors, a fake graphics card and fake windows. Test builds only.

use crate::code::{Code, Level};
use crate::front::{Window, WindowId, Windows};
use crate::graphics::{Hue, Vibrance};
use crate::hardware::{Clock, Colours, Connected, Displays, Hardware, Monitors, Ramps, Reading};
use crate::names::{ProgramName, ScreenId};
use crate::ramp::Ramp;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

/// One answer or command takes this long, like on the two real monitors.
const CALL: Duration = Duration::from_millis(60);

/// Every copy is the same PC.
#[derive(Clone, Default)]
pub struct Fake(Arc<Mutex<World>>);

#[derive(Default, Deserialize, Serialize)]
#[serde(default)]
pub struct World {
    pub monitors: Vec<FakeMonitor>,
    /// Front to back. A window that is not shown is hidden or minimised.
    pub windows: Vec<(Window, bool)>,
    /// Running programs that have no window.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub programs: Vec<ProgramName>,
    #[serde(skip)]
    writes: Vec<String>,
    #[serde(skip)]
    now: Duration,
    /// How often the graphics card was asked or told something.
    #[serde(skip)]
    pub card_calls: u32,
    /// How often somebody asked for the running programs.
    #[serde(skip)]
    pub listed: u32,
}

#[derive(Clone, Deserialize, Serialize)]
pub struct FakeMonitor {
    pub connected: Connected,
    pub capabilities: String,
    pub mode_code: Option<u8>,
    pub mode: u16,
    /// Each picture mode's own levels by code. A monitor without modes has only mode 0.
    pub levels: BTreeMap<u16, BTreeMap<u8, u16>>,
    /// Codes that never change their level.
    #[serde(default)]
    pub refuses: Vec<u8>,
    /// A change of the first code also sets the second one to this level.
    #[serde(default)]
    pub disturbs: Vec<(u8, u8, u16)>,
    /// While the first code has the first level, the second one is fixed at the second level.
    #[serde(default)]
    pub holds: Vec<((u8, u16), (u8, u16))>,
    /// Codes that can't be changed in a picture mode.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub locks: BTreeMap<u16, Vec<u8>>,
    /// The picture modes that it takes. Empty: every one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub modes: Vec<u16>,
    /// Codes with a level that they never take.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub refuses_levels: Vec<(u8, u16)>,
    /// Codes that belong to one picture mode: a change of them switches the monitor to it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub belongs: Vec<(u8, u16)>,
    /// How many more answers it gives before it goes silent. Without a number, it always answers.
    #[serde(default)]
    pub answers: Option<u32>,
    /// How many of the next questions it misses.
    #[serde(default)]
    pub busy: u32,
    /// How many questions it misses after each command that it takes.
    #[serde(default)]
    pub busy_after_write: u32,
    /// How many of the next commands it misses.
    #[serde(default)]
    pub loses: u32,
    pub vibrance: Option<Vibrance>,
    pub hue: Option<Hue>,
    #[serde(default = "Ramp::linear")]
    pub ramp: Ramp,
    /// The graphics card keeps its colours, whatever it is told.
    #[serde(default)]
    pub stuck_card: bool,
}

impl FakeMonitor {
    /// Changes a level without Toneflip, as with the monitor's own buttons.
    pub fn set(&mut self, code: u8, level: u16) {
        if self.mode_code == Some(code) {
            self.mode = level;
        } else {
            let levels = self.levels.entry(self.mode).or_default();
            levels.insert(code, level);
            let disturbed = self.disturbs.iter().filter(|(by, ..)| *by == code);
            levels.extend(disturbed.map(|(_, other, level)| (*other, *level)));
        }
    }

    fn held(&self, code: u8) -> Option<u16> {
        let own = |code: u8| self.levels.get(&self.mode)?.get(&code).copied();
        let on = |((by, level), (held, _)): &&((u8, u16), (u8, u16))| *held == code && own(*by) == Some(*level);
        self.holds.iter().find(on).map(|(_, (_, level))| *level)
    }

    fn get(&self, code: u8) -> Option<u16> {
        if self.mode_code == Some(code) {
            return Some(self.mode);
        }
        self.held(code).or_else(|| self.levels.get(&self.mode)?.get(&code).copied())
    }

    fn answer(&mut self, code: u8) -> Option<u16> {
        if self.busy > 0 {
            self.busy -= 1;
            return None;
        }
        if let Some(left) = &mut self.answers {
            *left = left.checked_sub(1)?;
        }
        self.get(code)
    }

    fn takes(&self, code: u8, level: u16) -> bool {
        let is_locked = self.locks.get(&self.mode).is_some_and(|locks| locks.contains(&code));
        let is_no_mode = self.mode_code == Some(code) && !self.modes.is_empty() && !self.modes.contains(&level);
        !is_locked
            && !is_no_mode
            && !self.refuses.contains(&code)
            && !self.refuses_levels.contains(&(code, level))
            && self.held(code).is_none()
    }

    fn obey(&mut self, code: u8, level: u16) {
        if self.loses > 0 {
            self.loses -= 1;
        } else if self.answers != Some(0) && self.takes(code, level) {
            if let Some((_, mode)) = self.belongs.iter().find(|(own, _)| *own == code) {
                self.mode = *mode;
            }
            self.set(code, level);
            self.busy = self.busy_after_write;
        }
    }
}

impl Fake {
    pub fn new(world: World) -> Fake {
        Fake(Arc::new(Mutex::new(world)))
    }

    pub fn world(&self) -> MutexGuard<'_, World> {
        self.0.lock().expect("no test panics while it holds the fake PC")
    }

    pub fn hardware(&self) -> Hardware {
        Hardware {
            displays: Box::new(self.clone()),
            monitors: Box::new(self.clone()),
            colours: Box::new(self.clone()),
            ramps: Box::new(self.clone()),
            clock: Box::new(self.clone()),
        }
    }

    /// Everything that was sent since the last call, such as `1 DC=7` for picture mode 7 on monitor 1.
    pub fn take_writes(&self) -> Vec<String> {
        std::mem::take(&mut self.world().writes)
    }

    /// One call to a monitor's cable. None: this monitor is not connected.
    fn call<T>(&self, screen: &ScreenId, write: Option<String>, act: impl FnOnce(&mut FakeMonitor) -> T) -> Option<T> {
        let mut world = self.world();
        world.now += CALL;
        let monitor = world.monitors.iter_mut().find(|monitor| monitor.connected.screen == *screen)?;
        let (number, result) = (monitor.connected.number, act(monitor));
        world.writes.extend(write.map(|write| format!("{number} {write}")));
        Some(result)
    }

    fn card<T>(&self, screen: &ScreenId, read: impl FnOnce(&mut FakeMonitor) -> T) -> Option<T> {
        self.world().card_calls += 1;
        self.call(screen, None, read)
    }

    fn colour(&self, screen: &ScreenId, write: String, change: impl FnOnce(&mut FakeMonitor)) {
        self.world().card_calls += 1;
        self.call(screen, Some(write), |monitor| {
            if !monitor.stuck_card {
                change(monitor);
            }
        });
    }
}

impl Displays for Fake {
    fn connected(&mut self) -> Vec<Connected> {
        self.world().monitors.iter().map(|monitor| monitor.connected.clone()).collect()
    }
}

impl Monitors for Fake {
    fn capabilities(&mut self, screen: &ScreenId) -> Option<String> {
        self.call(screen, None, |monitor| (monitor.answers != Some(0)).then(|| monitor.capabilities.clone()))?
    }

    fn read(&mut self, screen: &ScreenId, code: Code) -> Option<Reading> {
        let level = self.call(screen, None, |monitor| monitor.answer(code.get()))??;
        Some(Reading { level: Level(level), highest: Level(100) })
    }

    fn write(&mut self, screen: &ScreenId, code: Code, level: Level) {
        let write = format!("{:02X}={}", code.get(), level.0);
        self.call(screen, Some(write), |monitor| monitor.obey(code.get(), level.0));
    }
}

impl Colours for Fake {
    fn vibrance(&mut self, screen: &ScreenId) -> Option<Vibrance> {
        self.card(screen, |monitor| monitor.vibrance)?
    }

    fn set_vibrance(&mut self, screen: &ScreenId, value: Vibrance) {
        self.colour(screen, format!("vibrance={}", value.get()), |monitor| monitor.vibrance = Some(value));
    }

    fn hue(&mut self, screen: &ScreenId) -> Option<Hue> {
        self.card(screen, |monitor| monitor.hue)?
    }

    fn set_hue(&mut self, screen: &ScreenId, value: Hue) {
        self.colour(screen, format!("hue={}", value.get()), |monitor| monitor.hue = Some(value));
    }
}

impl Ramps for Fake {
    fn ramp(&mut self, screen: &ScreenId) -> Option<Ramp> {
        self.card(screen, |monitor| monitor.ramp.clone())
    }

    fn set_ramp(&mut self, screen: &ScreenId, ramp: &Ramp) {
        let middle = ramp.steps()[0][128] / 257;
        self.colour(screen, format!("ramp={middle}"), |monitor| monitor.ramp = ramp.clone());
    }
}

impl Clock for Fake {
    fn now(&self) -> Duration {
        self.world().now
    }

    fn pause(&mut self, time: Duration) {
        self.world().now += time;
    }
}

impl Windows for Fake {
    fn front(&mut self) -> Option<Window> {
        self.open().first().cloned()
    }

    fn shown_on(&mut self, window: WindowId) -> Option<ScreenId> {
        self.open().into_iter().find(|open| open.id == window).map(|open| open.screen)
    }

    fn open(&mut self) -> Vec<Window> {
        self.world().windows.iter().filter(|(_, shown)| *shown).map(|(window, _)| window.clone()).collect()
    }

    fn running(&mut self) -> Vec<ProgramName> {
        let mut world = self.world();
        world.listed += 1;
        let with_window = world.windows.iter().map(|(window, _)| &window.program);
        with_window.chain(&world.programs).cloned().collect()
    }
}

#[cfg(test)]
pub use for_unit_tests::*;

#[cfg(test)]
mod for_unit_tests {
    use super::*;
    use crate::capabilities::Capabilities;
    use crate::description::Description;
    use crate::look::Levels;
    use crate::names::{ModelId, SettingId};

    pub const ASUS: &str = r"\\?\DISPLAY#AUS1B5E#5&1a2b&0&UID1#{e6f0}";
    pub const LENOVO: &str = r"\\?\DISPLAY#LEN61F0#5&1a2b&0&UID2#{e6f0}";
    const LENOVO_ANSWER: &str = include_str!("../../../monitors/captured/lenovo-t24h-20.txt");

    pub fn asus() -> Description {
        Description::parse(include_str!("fake/asus.toml")).unwrap()
    }

    /// The description that Toneflip makes for a model it does not know.
    pub fn lenovo() -> Description {
        let (model, answer) = (ModelId::new("LEN61F0").unwrap(), Capabilities::parse(LENOVO_ANSWER));
        Description::standard(model, "Lenovo ThinkVision T24h-20".into(), "T24h-20".into(), &answer, |_| {
            Some(Level(100))
        })
    }

    pub fn id(setting: &str) -> SettingId {
        SettingId::new(setting).unwrap()
    }

    pub fn model(screen: &str) -> ModelId {
        ScreenId::new(screen).model().unwrap()
    }

    pub fn levels(list: &[(&str, u16)]) -> Levels {
        list.iter().map(|(setting, level)| (id(setting), Level(*level))).collect()
    }

    pub fn window(id: isize, screen: &str, program: &str) -> Window {
        Window {
            id: WindowId(id),
            screen: ScreenId::new(screen),
            class: "Game".into(),
            title: program.trim_end_matches(".exe").into(),
            program: ProgramName::new(program).unwrap(),
        }
    }

    impl Fake {
        /// The desk that the design shows: an ASUS in sRGB Cal and a Lenovo without a description.
        pub fn two_monitors() -> Fake {
            Fake::desk(&asus())
        }

        /// The real ASUS as it was found: with its own answer, and with the modes and locks that its file describes.
        pub fn real_asus() -> Fake {
            let real = crate::library::find(&model(ASUS)).unwrap();
            let fake = Fake::desk(&real);
            let code = |id: &SettingId| real.setting(id).unwrap().code.get();
            fake.monitor(ASUS, |monitor| {
                let modes = &real.picture_mode.as_ref().unwrap().modes;
                monitor.locks =
                    modes.iter().map(|mode| (mode.level.0, mode.locks.iter().map(code).collect())).collect();
                monitor.modes = modes.iter().map(|mode| mode.level.0).collect();
                monitor.capabilities = include_str!("../../../monitors/captured/asus-xg27acmg.txt").into();
            });
            fake
        }

        pub fn desk(description: &Description) -> Fake {
            let picture = description.picture_mode.as_ref().unwrap();
            let by_code = |levels: &Levels| {
                let one = |(id, level): (&SettingId, &Level)| (description.setting(id).unwrap().code.get(), level.0);
                levels.iter().map(one).collect()
            };
            let connected = |screen, number, name: &str| {
                let screen = ScreenId::new(screen);
                Connected { model: screen.model().unwrap(), screen, number, name: name.into(), hdr: false }
            };
            let first = FakeMonitor {
                connected: connected(ASUS, 1, "XG27ACMG"),
                capabilities: String::new(),
                mode_code: Some(picture.code.get()),
                mode: 10,
                levels: picture.modes.iter().map(|mode| (mode.level.0, by_code(&mode.levels))).collect(),
                refuses: Vec::new(),
                locks: BTreeMap::new(),
                modes: Vec::new(),
                refuses_levels: Vec::new(),
                belongs: Vec::new(),
                disturbs: vec![(0xE6, 0x14, 11)],
                holds: vec![((0xE6, 4), (0x10, 20))],
                answers: None,
                busy: 0,
                busy_after_write: 0,
                loses: 0,
                vibrance: Some(Vibrance::default()),
                hue: Some(Hue::default()),
                ramp: Ramp::linear(),
                stuck_card: false,
            };
            let second = FakeMonitor {
                connected: connected(LENOVO, 2, "T24h-20"),
                capabilities: LENOVO_ANSWER.into(),
                mode_code: None,
                mode: 0,
                levels: [(0, [(0x14, 5), (0x16, 100), (0x18, 100), (0x1A, 100), (0x10, 75), (0x12, 75)].into())].into(),
                disturbs: Vec::new(),
                holds: Vec::new(),
                ..first.clone()
            };
            Fake::new(World { monitors: vec![first, second], ..World::default() })
        }

        pub fn monitor<T>(&self, screen: &str, act: impl FnOnce(&mut FakeMonitor) -> T) -> T {
            let mut world = self.world();
            act(world.monitors.iter_mut().find(|monitor| monitor.connected.screen == ScreenId::new(screen)).unwrap())
        }

        pub fn writes(&self) -> Vec<String> {
            self.world().writes.clone()
        }

        /// Opens a window, or brings it to the front, or moves it to another monitor.
        pub fn to_front(&self, window: Window) {
            self.close(window.id);
            self.world().windows.insert(0, (window, true));
        }

        pub fn close(&self, id: WindowId) {
            self.world().windows.retain(|(window, _)| window.id != id);
        }

        /// Hides or minimises a window. Windows then gives the front to the next one.
        pub fn hide(&self, id: WindowId) {
            self.set_shown(id, false);
        }

        /// Shows a window again, but does not bring it to the front.
        pub fn show_again(&self, id: WindowId) {
            self.set_shown(id, true);
        }

        fn set_shown(&self, id: WindowId, now: bool) {
            self.world().windows.iter_mut().filter(|(window, _)| window.id == id).for_each(|(_, shown)| *shown = now);
        }
    }
}
