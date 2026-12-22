//! What the tray program says, one line for each order.

use crate::windows;
use std::sync::atomic::{AtomicU32, Ordering};
use tauri::{AppHandle, Emitter};
use toneflip_core::protocol::Order;

/// How many orders for a window have been followed.
static FOLLOWED: AtomicU32 = AtomicU32::new(0);

pub fn followed() -> u32 {
    FOLLOWED.load(Ordering::SeqCst)
}

/// Follows the orders until the input ends. Then the tray program has ended, or it does not need this program any more.
pub fn follow(app: AppHandle) {
    std::thread::spawn(move || {
        for line in std::io::stdin().lines().map_while(Result::ok) {
            let Ok(order) = serde_json::from_str::<Order<serde_json::Value>>(&line) else { continue };
            match order {
                Order::Open => windows::open_main(&app),
                Order::Panel { x, y } => windows::open_panel(&app, x, y),
                Order::State { state } => {
                    let _ = app.emit("state", state);
                    continue;
                }
            }
            FOLLOWED.fetch_add(1, Ordering::SeqCst);
        }
        app.exit(0);
    });
}
