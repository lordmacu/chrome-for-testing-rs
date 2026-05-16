//! Pure-Rust manager for Google's
//! [chrome-for-testing](https://googlechromelabs.github.io/chrome-for-testing/)
//! binaries.
//!
//! ## What this crate does
//!
//! - Detects the current platform (linux64 / mac-x64 / mac-arm64 /
//!   win64 / win32).
//! - Fetches the [`last-known-good-versions-with-downloads.json`](https://googlechromelabs.github.io/chrome-for-testing/last-known-good-versions-with-downloads.json)
//!   manifest, picks the Stable channel.
//! - Downloads `chrome-headless-shell` for the platform, unzips
//!   it under `$NEXO_BROWSER_CACHE` (or `~/.cache/chrome-for-testing/`
//!   when unset), chmod +x on Unix.
//! - Returns a path to the extracted binary the caller can spawn.
//!
//! See `src/bin/smoke.rs` for the full end-to-end flow: download
//! → spawn → connect CDP → navigate → screenshot.

pub mod manager;
pub mod platform;

pub use manager::{ensure_chrome_headless_shell, ChromeForTesting, Manager};
pub use platform::Platform;
