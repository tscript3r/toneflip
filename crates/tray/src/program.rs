//! The program itself: it hears what happens, asks `App` what to do about it, and does it.

use crate::incoming::Incoming;
use crate::pc;
use crate::place::Place;
use crate::tray_icon::TrayIcon;
use crate::window_program::WindowProgram;
use std::fs;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};
use toneflip_core::app::{App, Ask};
use toneflip_core::front::{WindowId, Windows};
use toneflip_core::inbox::Inbox;
use toneflip_core::library;
use toneflip_core::measured::MeasuredModels;
use toneflip_core::names::{ModelId, ScreenId};
use toneflip_core::protocol::{Command, Order, State};
use toneflip_core::store::Store;
use toneflip_core::worker::{Targets, Worker};

/// Windows gives a program five seconds when the user signs out.
const LONGEST_END: Duration = Duration::from_secs(4);

pub struct Program {
    place: Place,
    app: App,
    store: Store,
    measured: MeasuredModels,
    windows: Box<dyn Windows>,
    hardware: Arc<Inbox>,
    /// What the hardware thread was told last.
    targets: Targets,
    icon: TrayIcon,
    window: Option<WindowProgram>,
    sender: Sender<Incoming>,
    incoming: Receiver<Incoming>,
}

impl Program {
    pub fn start(
        place: Place,
        window: WindowId,
        sender: Sender<Incoming>,
        incoming: Receiver<Incoming>,
        in_background: bool,
    ) -> Program {
        let is_first_start = !place.folder.join("profiles.toml").exists();
        let mut store = Store::new(&place.folder);
        let loaded = store.load();
        if is_first_start || place.autostart.is_on() {
            place.autostart.set(true);
        }
        let mut app = App::new(loaded.config.clone(), loaded.broken.as_deref());
        if is_first_start || loaded.broken.is_some() {
            // Without a file, the next start would look like the first one again.
            app.saved(store.save(&loaded.config).map_err(|error| error.to_string()));
        }
        let mut windows = pc::windows();
        // A change must hold for two looks. This way, a game that is visible already gets its profile at once.
        app.tick(&mut windows);
        app.tick(&mut windows);
        let hardware = start_hardware(&app, MeasuredModels::new(&place.folder), sender.clone());
        let mut program = Program {
            measured: MeasuredModels::new(&place.folder),
            place,
            app,
            store,
            windows: Box::new(windows),
            hardware,
            targets: Targets::new(),
            icon: TrayIcon::new(window),
            window: None,
            sender,
            incoming,
        };
        program.look_at_settings();
        if !in_background {
            program.open(&Order::Open);
        }
        program
    }

    /// Works until the user quits or signs out.
    pub fn run(mut self) {
        let mut next_look = Instant::now() + self.place.between_looks;
        loop {
            self.settle();
            let left = next_look.saturating_duration_since(Instant::now());
            if let Ok(incoming) = self.incoming.recv_timeout(left)
                && !self.handle(incoming)
            {
                return self.end();
            }
            // Many messages in a row must not keep it from looking.
            if Instant::now() >= next_look {
                self.app.tick(&mut *self.windows);
                self.save();
                next_look = Instant::now() + self.place.between_looks;
            }
        }
    }

    /// False: it is time to end.
    fn handle(&mut self, incoming: Incoming) -> bool {
        let current = self.window.as_ref().map(WindowProgram::number);
        match incoming {
            Incoming::Icon { x, y } => {
                if self.icon.is_first_click() {
                    self.open(&Order::Panel { x, y });
                }
            }
            Incoming::IconDoubleClicked => {
                self.icon.double_clicked();
                self.open(&Order::Open);
            }
            Incoming::StartedAgain => self.open(&Order::Open),
            Incoming::DisplaysChanged => self.app.displays_changed(),
            Incoming::WokeUp => self.app.compare_monitors(),
            // `settle` looks at the taskbar after everything that happens.
            Incoming::TaskbarChanged => {}
            Incoming::TaskbarCreated => self.icon.forget(),
            Incoming::Hardware(event) => self.app.event(event),
            // A window program can still say something at its end, when the next one is already running.
            Incoming::Window(from, _) | Incoming::WindowEnded(from) if current != Some(from) => {}
            Incoming::Window(_, Command::Closed { orders }) => {
                if self.window.as_ref().is_some_and(|window| window.has_followed(orders)) {
                    self.end_window();
                }
            }
            Incoming::Window(_, command) => {
                if let Some(window) = self.window.as_mut().filter(|_| command == Command::Ready) {
                    window.page_loaded();
                }
                self.app.command(command, &mut *self.windows);
            }
            Incoming::WindowEnded(_) => self.end_window(),
            // The hardware thread never ends before it is told to.
            Incoming::Quit | Incoming::HardwareEnded => return false,
        }
        true
    }

    /// Does what `App` wants after something has happened.
    fn settle(&mut self) {
        for ask in self.app.take_asks() {
            match ask {
                Ask::Hardware(job) => self.hardware.send(job),
                Ask::Autostart(on) => {
                    self.place.autostart.set(on);
                    self.look_at_settings();
                }
                Ask::SaveReport(screen, model, text) => self.save_report(screen, &model, &text),
                Ask::SaveDescription(description) => {
                    // If it can't be saved, the window still shows the names, and the user can try again.
                    if self.measured.save(&description).is_ok() {
                        self.app.description_saved();
                    }
                }
                Ask::OpenWindow => self.open(&Order::Open),
                Ask::Quit => drop(self.sender.send(Incoming::Quit)),
            }
        }
        self.aim();
        let (icon, text) = self.app.icon();
        self.icon.show(icon, text);
        if let Some(window) = &mut self.window {
            window.show(|| self.app.state());
        }
    }

    fn aim(&mut self) {
        let targets = self.app.targets();
        if targets != self.targets {
            self.hardware.aim(targets.clone());
            self.targets = targets;
        }
    }

    /// Passes an order on to the window program. If it isn't running, it is started.
    fn open(&mut self, order: &Order<State>) {
        self.look_at_settings();
        if self.window.is_none() {
            self.window = WindowProgram::start(&self.place.window_program, self.sender.clone());
        }
        if let Some(window) = &mut self.window {
            window.open(order);
        }
    }

    /// Without this, nobody can give the window program orders any more, so it ends.
    fn end_window(&mut self) {
        self.window = None;
        self.app.window_closed();
    }

    /// The user can change these outside of Toneflip.
    fn look_at_settings(&mut self) {
        self.app.set_autostart(self.place.autostart.is_on());
        self.app.set_nvidia(pc::sliders());
    }

    fn save(&mut self) {
        if let Some(config) = self.app.unsaved() {
            let result = self.store.save(config).map_err(|error| error.to_string());
            self.app.saved(result);
        }
    }

    fn save_report(&mut self, screen: ScreenId, model: &ModelId, text: &str) {
        let (folder, file) = (self.place.folder.join("reports"), format!("{}.txt", model.as_str()));
        if fs::create_dir_all(&folder).and_then(|()| fs::write(folder.join(&file), text)).is_ok() {
            self.app.report_saved(screen, file);
        }
    }

    /// Brings the Desktop profile back, and waits for the hardware thread and the window program.
    fn end(mut self) {
        self.app.leave();
        self.settle();
        self.hardware.stop();
        let mut running = 1 + usize::from(self.window.take().is_some());
        let latest = Instant::now() + LONGEST_END;
        while running > 0
            && let Ok(incoming) = self.incoming.recv_timeout(latest.saturating_duration_since(Instant::now()))
        {
            match incoming {
                Incoming::Hardware(event) => self.app.event(event),
                Incoming::HardwareEnded | Incoming::WindowEnded(_) => running -= 1,
                _ => {}
            }
        }
        self.save();
    }
}

/// Everything that talks to the monitors and the graphics card runs in a thread of its own, because it takes long.
fn start_hardware(app: &App, measured: MeasuredModels, program: Sender<Incoming>) -> Arc<Inbox> {
    let (inbox, before) = (Arc::new(Inbox::default()), app.before());
    let work = inbox.clone();
    thread::spawn(move || {
        let worker =
            Worker::new(pc::hardware(), library::find, before).with_measured(move |model| measured.find(model));
        worker.run(&work, |event| drop(program.send(Incoming::Hardware(event))));
        let _ = program.send(Incoming::HardwareEnded);
    });
    inbox
}
