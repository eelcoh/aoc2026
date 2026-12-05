//! Advent of Code 2026, compiled from Punk by build.rs.

use ambit_caps::Clock;
use ambit_caps_dir::Dir;

pub fn init(folder: impl Dir, clock: impl Clock) -> punk_tui::App {
    punk_tui::App::new(folder, clock)
}
