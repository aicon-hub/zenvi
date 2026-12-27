//! Zenvi shared core. Every platform uses this crate; platform crates only
//! expose device capabilities (secrets, sensors, notifications, files).

pub mod diagnostics;
pub mod download;
pub mod i18n;
pub mod items;
pub mod ledger;
pub mod log;
pub mod models;
pub mod library;
pub mod onboarding;
pub mod strings;
pub mod net;
pub mod startup;
pub mod store;
