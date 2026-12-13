//! Platform-independent domain logic shared by the Yokai Android app.

mod chapter_recognition;

pub use chapter_recognition::parse_chapter_number;

uniffi::setup_scaffolding!();
