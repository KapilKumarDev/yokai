//! Reading and writing of Yokai / Tachiyomi / Mihon backup files (`.tachibk`).
//!
//! A backup is a protobuf message, usually gzip-compressed. The field numbers in [`wire`] must
//! never change: they are shared with every other Tachiyomi fork.

mod codec;
mod legacy;
mod model;
mod wire;

pub use codec::{BackupError, decode_backup, encode_backup, is_backup_filename};
pub use model::*;

uniffi::setup_scaffolding!();
