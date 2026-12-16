//! Local Rocket Stats: a match-by-match Rocket League stats and MMR tracker that reads only
//! local data from the game (the official Stats API socket and the game log).

pub mod logging;

/// Project page on GitHub, shown in the tray menu and in the dashboard's About section.
pub const REPOSITORY_URL: &str = env!("CARGO_PKG_REPOSITORY");
/// Page that opens a new issue on GitHub.
pub const NEW_ISSUE_URL: &str = concat!(env!("CARGO_PKG_REPOSITORY"), "/issues/new");

pub mod collector;
pub mod db;
pub mod gamedata;
pub mod i18n;
pub mod logwatch;
pub mod paths;
pub mod platform;
pub mod runtime;
pub mod server;
pub mod settings;
pub mod setup;
pub mod simulator;
#[cfg(any(target_os = "linux", windows))]
pub mod tray;
