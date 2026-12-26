//! Core backend library for Pebble — a beginner-friendly Linux care center.
//!
//! Kept strictly independent from any GUI toolkit so every module can be tested
//! and reused from desktop UI, CLI, or background helpers.

pub mod apps;
pub mod autostart;
pub mod caffeine;
pub mod cleaner;
pub mod compat;
pub mod doctor;
pub mod feedback;
pub mod guide;
pub mod i18n;
pub mod privacy;
pub mod settings;
pub mod snapshots;
pub mod sys;
pub mod tools;
pub mod updater;
pub mod webapps;

use thiserror::Error;

/// Unified error type for Pebble core operations.
#[derive(Debug, Error)]
pub enum PebbleError {
    #[error("System command failed: {0}")]
    CommandFailed(String),

    #[error("Unsupported package or file format: {0}")]
    UnsupportedFormat(String),

    #[error("Invalid input: {0}")]
    InvalidInput(String),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, PebbleError>;
