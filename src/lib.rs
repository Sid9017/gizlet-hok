//! Emerald Gorge (`gizlet-hok` / `riftwatch`) pure simulation and world specification crate.
//!
//! Zero `raylib-sys` dependency so every map invariant, WPE grounding check,
//! tall-grass stealth rule, stride-lock contract, and 50-hero constraint runs
//! headlessly under `cargo test --locked`.

pub mod heroes;
pub mod sim;
pub mod world_spec;
pub mod wpe;
