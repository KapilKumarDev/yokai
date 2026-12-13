use std::io::{self, Read, Write};

use flate2::Compression;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use prost::Message;
use regex::Regex;

use crate::legacy;
use crate::model::{Backup, BackupManga};
use crate::wire::{BackupMessage, MangaMessage};

const GZIP_MAGIC: [u8; 2] = [0x1f, 0x8b];

/// Upper bound for a decompressed backup; protects against decompression bombs.
const MAX_DECODED_SIZE: u64 = 256 * 1024 * 1024;

/// Legacy application id that old Tachiyomi backups are named after.
const LEGACY_APPLICATION_ID: &str = "tachiyomi";

#[derive(Debug, thiserror::Error, uniffi::Error)]
#[uniffi(flat_error)]
pub enum BackupError {
    #[error("the backup is empty")]
    Empty,
    #[error("the backup is corrupt")]
    Corrupt,
    #[error("the backup is larger than {MAX_DECODED_SIZE} bytes once decompressed")]
    TooLarge,
    #[error("unknown preference type {name}")]
    UnknownPreferenceType { name: String },
    #[error("unable to decode the backup: {message}")]
    Decode { message: String },
}

impl From<prost::DecodeError> for BackupError {
    fn from(error: prost::DecodeError) -> Self {
        Self::Decode {
            message: error.to_string(),
        }
    }
}

impl From<io::Error> for BackupError {
    fn from(error: io::Error) -> Self {
        Self::Decode {
            message: error.to_string(),
        }
    }
}

/// Decodes a backup file, which may or may not be gzip-compressed.
#[uniffi::export]
pub fn decode_backup(data: Vec<u8>) -> Result<Backup, BackupError> {
    if data.is_empty() {
        return Err(BackupError::Empty);
    }

    let message = if data.starts_with(&GZIP_MAGIC) {
        let mut decoded = Vec::new();
        let read = GzDecoder::new(data.as_slice())
            .take(MAX_DECODED_SIZE + 1)
            .read_to_end(&mut decoded)?;
        if read as u64 > MAX_DECODED_SIZE {
            return Err(BackupError::TooLarge);
        }
        BackupMessage::decode(decoded.as_slice())?
    } else {
        BackupMessage::decode(data.as_slice())?
    };

    Ok(Backup {
        backup_manga: message
            .manga
            .iter()
            .map(|bytes| decode_manga(bytes))
            .collect::<Result<_, _>>()?,
        backup_categories: message.categories,
        backup_sources: message.sources,
        backup_preferences: message
            .preferences
            .into_iter()
            .map(TryInto::try_into)
            .collect::<Result<_, _>>()?,
        backup_source_preferences: message
            .source_preferences
            .into_iter()
            .map(TryInto::try_into)
            .collect::<Result<_, _>>()?,
    })
}

/// Encodes a backup into the gzip-compressed file content.
#[uniffi::export]
pub fn encode_backup(backup: Backup) -> Result<Vec<u8>, BackupError> {
    let message = BackupMessage {
        manga: backup
            .backup_manga
            .into_iter()
            .map(|manga| MangaMessage::from(manga).encode_to_vec())
            .collect(),
        categories: backup.backup_categories,
        sources: backup.backup_sources,
        preferences: backup
            .backup_preferences
            .into_iter()
            .map(Into::into)
            .collect(),
        source_preferences: backup
            .backup_source_preferences
            .into_iter()
            .map(Into::into)
            .collect(),
    }
    .encode_to_vec();

    if message.is_empty() {
        return Err(BackupError::Empty);
    }

    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(&message)?;
    Ok(encoder.finish()?)
}

/// Whether `file_name` is named like a backup of the application `application_id`
/// (`<application id>_2024-01-31_23-59.tachibk`).
#[uniffi::export]
pub fn is_backup_filename(application_id: &str, file_name: &str) -> bool {
    // The pattern is rebuilt on each call as the application id is the only variable part and
    // callers check a handful of files at most.
    Regex::new(&format!(
        r"^(?:{}|{LEGACY_APPLICATION_ID})?_[0-9]+-[0-9]+-[0-9]+_[0-9]+-[0-9]+\.(?:tachibk|proto\.gz)$",
        regex::escape(application_id),
    ))
    .is_ok_and(|pattern| pattern.is_match(file_name))
}

fn decode_manga(bytes: &[u8]) -> Result<BackupManga, BackupError> {
    let mut manga = BackupManga::from(MangaMessage::decode(bytes)?);
    let mut history = legacy::broken_history(bytes)?;
    history.append(&mut manga.history);
    manga.history = history;
    Ok(manga)
}
