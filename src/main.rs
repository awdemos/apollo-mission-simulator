//! Binary entry point.
//!
//! The entire game — intro included — lives in the library (`apollo_mission_simulator::run`),
//! so the binary and any library consumer run the identical app. This file used to duplicate
//! ~470 lines of lib.rs; the copies had already diverged (the lib copy had no intro).

fn main() {
    apollo_mission_simulator::run();
}