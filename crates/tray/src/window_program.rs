//! The window program. It gets orders and sends commands, one line of JSON each.

use crate::incoming::Incoming;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Sender};
use std::thread;
use toneflip_core::protocol::{Order, State};
use windows_sys::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow;

pub struct WindowProgram {
    process: Child,
    orders: Sender<String>,
    /// How often it was asked for a window.
    asked: u32,
    /// The state that the pages have. None: no page has loaded yet.
    state: Option<String>,
}

impl WindowProgram {
    /// None: it could not be started.
    pub fn start(file: &Path, program: Sender<Incoming>) -> Option<WindowProgram> {
        let mut process = Command::new(file).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().ok()?;
        let (mut input, output) = (process.stdin.take()?, process.stdout.take()?);
        let (orders, waiting) = mpsc::channel::<String>();
        let number = process.id();
        // Ends when nobody can send orders any more. The input then closes, and that ends the window program.
        thread::spawn(move || waiting.iter().try_for_each(|order| writeln!(input, "{order}")));
        thread::spawn(move || {
            for line in BufReader::new(output).split(b'\n').map_while(Result::ok) {
                if let Ok(command) = serde_json::from_slice(&line) {
                    let _ = program.send(Incoming::Window(number, command));
                }
            }
            let _ = program.send(Incoming::WindowEnded(number));
        });
        Some(WindowProgram { process, orders, asked: 0, state: None })
    }

    pub fn number(&self) -> u32 {
        self.process.id()
    }

    /// The user wants to see a window, so the window program may come to the front.
    pub fn open(&mut self, order: &Order<State>) {
        self.asked += 1;
        // SAFETY: a number that is no process makes this call fail.
        unsafe { AllowSetForegroundWindow(self.process.id()) };
        self.send(line(order));
    }

    /// Whether it had already followed every order when it had followed this many. If not, a window is about to open.
    pub fn has_followed(&self, orders: u32) -> bool {
        self.asked == orders
    }

    /// A page has loaded. It gets the state with the next `show`, even if another page has the same one already.
    pub fn page_loaded(&mut self) {
        self.state = Some(String::new());
    }

    /// Shows the state in the pages, unless they have it already.
    pub fn show(&mut self, state: impl FnOnce() -> State) {
        if self.state.is_some() {
            let new = line(&Order::State { state: state() });
            if self.state.as_ref() != Some(&new) {
                self.send(new.clone());
                self.state = Some(new);
            }
        }
    }

    fn send(&self, line: String) {
        // It fails when the window program has just ended. `Incoming::WindowEnded` is then on its way.
        let _ = self.orders.send(line);
    }
}

fn line(order: &Order<State>) -> String {
    serde_json::to_string(order).expect("an order has nothing that JSON can't hold")
}
