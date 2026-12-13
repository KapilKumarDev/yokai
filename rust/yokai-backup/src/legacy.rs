//! Recovery of the history written by early versions into `BackupManga` field 102.
//!
//! That message numbers its fields from 0, which protobuf forbids, so it cannot be decoded with a
//! regular message definition.

use prost::bytes::Buf;
use prost::encoding::{WireType, decode_varint};

use crate::BackupError;
use crate::model::BackupHistory;

const BROKEN_HISTORY_FIELD: u64 = 102;

/// Returns the legacy history entries found in an encoded manga message.
pub(crate) fn broken_history(manga: &[u8]) -> Result<Vec<BackupHistory>, BackupError> {
    let mut history = Vec::new();
    let mut buf = manga;
    while buf.has_remaining() {
        let (tag, wire_type) = split_key(decode_varint(&mut buf)?)?;
        if tag == BROKEN_HISTORY_FIELD && wire_type == WireType::LengthDelimited {
            history.push(parse_entry(take_bytes(&mut buf)?)?);
        } else {
            skip(wire_type, &mut buf)?;
        }
    }
    Ok(history)
}

fn parse_entry(mut buf: &[u8]) -> Result<BackupHistory, BackupError> {
    let mut entry = BackupHistory {
        url: String::new(),
        last_read: 0,
        read_duration: 0,
    };
    while buf.has_remaining() {
        let (tag, wire_type) = split_key(decode_varint(&mut buf)?)?;
        match (tag, wire_type) {
            (0, WireType::LengthDelimited) => {
                entry.url = String::from_utf8(take_bytes(&mut buf)?.to_vec())
                    .map_err(|_| BackupError::Corrupt)?;
            }
            (1, WireType::Varint) => entry.last_read = decode_varint(&mut buf)? as i64,
            (2, WireType::Varint) => entry.read_duration = decode_varint(&mut buf)? as i64,
            _ => skip(wire_type, &mut buf)?,
        }
    }
    Ok(entry)
}

fn split_key(key: u64) -> Result<(u64, WireType), BackupError> {
    let wire_type = WireType::try_from(key & 0b111).map_err(|_| BackupError::Corrupt)?;
    Ok((key >> 3, wire_type))
}

fn take_bytes<'a>(buf: &mut &'a [u8]) -> Result<&'a [u8], BackupError> {
    let len = usize::try_from(decode_varint(buf)?).map_err(|_| BackupError::Corrupt)?;
    if len > buf.remaining() {
        return Err(BackupError::Corrupt);
    }
    let (bytes, rest) = buf.split_at(len);
    *buf = rest;
    Ok(bytes)
}

fn skip(wire_type: WireType, buf: &mut &[u8]) -> Result<(), BackupError> {
    let len = match wire_type {
        WireType::Varint => {
            decode_varint(buf)?;
            return Ok(());
        }
        WireType::SixtyFourBit => 8,
        WireType::ThirtyTwoBit => 4,
        WireType::LengthDelimited => {
            take_bytes(buf)?;
            return Ok(());
        }
        WireType::StartGroup | WireType::EndGroup => return Err(BackupError::Corrupt),
    };
    if len > buf.remaining() {
        return Err(BackupError::Corrupt);
    }
    buf.advance(len);
    Ok(())
}
