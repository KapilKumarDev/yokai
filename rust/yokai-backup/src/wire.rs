//! Protobuf messages, field numbers matching `kotlinx.serialization.protobuf` `@ProtoNumber`s.
//!
//! Fields that Kotlin declares without a default value are `required` so they are always written
//! (kotlinx fails on a missing one). Fields whose Kotlin default is not the protobuf zero value
//! are `optional`, so an absent field can be told apart from an explicit zero.

use prost::Message;

use crate::BackupError;
use crate::model::{
    BackupCategory, BackupChapter, BackupHistory, BackupManga, BackupPreference, BackupSource,
    BackupSourcePreferences, BackupTracking, PreferenceValue,
};

/// Serial names of the polymorphic `PreferenceValue` subclasses, i.e. their Kotlin class names.
mod serial_name {
    pub const INT: &str = "eu.kanade.tachiyomi.data.backup.models.IntPreferenceValue";
    pub const LONG: &str = "eu.kanade.tachiyomi.data.backup.models.LongPreferenceValue";
    pub const FLOAT: &str = "eu.kanade.tachiyomi.data.backup.models.FloatPreferenceValue";
    pub const STRING: &str = "eu.kanade.tachiyomi.data.backup.models.StringPreferenceValue";
    pub const BOOLEAN: &str = "eu.kanade.tachiyomi.data.backup.models.BooleanPreferenceValue";
    pub const STRING_SET: &str = "eu.kanade.tachiyomi.data.backup.models.StringSetPreferenceValue";
}

#[derive(Clone, PartialEq, Message)]
pub(crate) struct BackupMessage {
    /// Encoded [`MangaMessage`]s, kept raw so legacy fields can be recovered per manga.
    #[prost(bytes = "vec", repeated, tag = "1")]
    pub manga: Vec<Vec<u8>>,
    #[prost(message, repeated, tag = "2")]
    pub categories: Vec<BackupCategory>,
    #[prost(message, repeated, tag = "101")]
    pub sources: Vec<BackupSource>,
    #[prost(message, repeated, tag = "104")]
    pub preferences: Vec<PreferenceMessage>,
    #[prost(message, repeated, tag = "105")]
    pub source_preferences: Vec<SourcePreferencesMessage>,
}

#[derive(Clone, PartialEq, Message)]
pub(crate) struct MangaMessage {
    #[prost(int64, required, tag = "1")]
    pub source: i64,
    #[prost(string, required, tag = "2")]
    pub url: String,
    #[prost(string, tag = "3")]
    pub title: String,
    #[prost(string, optional, tag = "4")]
    pub artist: Option<String>,
    #[prost(string, optional, tag = "5")]
    pub author: Option<String>,
    #[prost(string, optional, tag = "6")]
    pub description: Option<String>,
    #[prost(string, repeated, tag = "7")]
    pub genre: Vec<String>,
    #[prost(int32, tag = "8")]
    pub status: i32,
    #[prost(string, optional, tag = "9")]
    pub thumbnail_url: Option<String>,
    #[prost(int64, tag = "13")]
    pub date_added: i64,
    #[prost(int32, tag = "14")]
    pub viewer: i32,
    #[prost(message, repeated, tag = "16")]
    pub chapters: Vec<BackupChapter>,
    #[prost(int32, repeated, packed = "false", tag = "17")]
    pub categories: Vec<i32>,
    #[prost(message, repeated, tag = "18")]
    pub tracking: Vec<TrackingMessage>,
    #[prost(bool, optional, tag = "100")]
    pub favorite: Option<bool>,
    #[prost(int32, tag = "101")]
    pub chapter_flags: i32,
    #[prost(int32, optional, tag = "103")]
    pub viewer_flags: Option<i32>,
    #[prost(message, repeated, tag = "104")]
    pub history: Vec<BackupHistory>,
    #[prost(int32, tag = "105")]
    pub update_strategy: i32,
    #[prost(string, repeated, tag = "108")]
    pub excluded_scanlators: Vec<String>,
    #[prost(bytes = "vec", tag = "112")]
    pub memo: Vec<u8>,
    #[prost(int32, tag = "602")]
    pub custom_status: i32,
    #[prost(string, optional, tag = "800")]
    pub custom_title: Option<String>,
    #[prost(string, optional, tag = "801")]
    pub custom_artist: Option<String>,
    #[prost(string, optional, tag = "802")]
    pub custom_author: Option<String>,
    #[prost(string, optional, tag = "804")]
    pub custom_description: Option<String>,
    #[prost(string, repeated, tag = "805")]
    pub custom_genre: Vec<String>,
}

#[derive(Clone, PartialEq, Message)]
pub(crate) struct TrackingMessage {
    #[prost(int32, required, tag = "1")]
    pub sync_id: i32,
    #[prost(int64, required, tag = "2")]
    pub library_id: i64,
    /// Deprecated in favour of `media_id`, still present in old backups.
    #[prost(int32, tag = "3")]
    pub media_id_int: i32,
    #[prost(string, tag = "4")]
    pub tracking_url: String,
    #[prost(string, tag = "5")]
    pub title: String,
    #[prost(float, tag = "6")]
    pub last_chapter_read: f32,
    #[prost(int32, tag = "7")]
    pub total_chapters: i32,
    #[prost(float, tag = "8")]
    pub score: f32,
    #[prost(int32, tag = "9")]
    pub status: i32,
    #[prost(int64, tag = "10")]
    pub started_reading_date: i64,
    #[prost(int64, tag = "11")]
    pub finished_reading_date: i64,
    #[prost(int64, tag = "100")]
    pub media_id: i64,
}

#[derive(Clone, PartialEq, Message)]
pub(crate) struct PreferenceMessage {
    #[prost(string, required, tag = "1")]
    pub key: String,
    #[prost(message, required, tag = "2")]
    pub value: PolymorphicValue,
}

#[derive(Clone, PartialEq, Message)]
pub(crate) struct SourcePreferencesMessage {
    #[prost(string, required, tag = "1")]
    pub source_key: String,
    #[prost(message, repeated, tag = "2")]
    pub prefs: Vec<PreferenceMessage>,
}

/// kotlinx encodes a sealed class as its serial name followed by the subclass message.
#[derive(Clone, PartialEq, Message)]
pub(crate) struct PolymorphicValue {
    #[prost(string, required, tag = "1")]
    pub type_name: String,
    #[prost(bytes = "vec", required, tag = "2")]
    pub value: Vec<u8>,
}

#[derive(Clone, PartialEq, Message)]
struct IntValue {
    #[prost(int32, required, tag = "1")]
    value: i32,
}

#[derive(Clone, PartialEq, Message)]
struct LongValue {
    #[prost(int64, required, tag = "1")]
    value: i64,
}

#[derive(Clone, PartialEq, Message)]
struct FloatValue {
    #[prost(float, required, tag = "1")]
    value: f32,
}

#[derive(Clone, PartialEq, Message)]
struct StringValue {
    #[prost(string, required, tag = "1")]
    value: String,
}

#[derive(Clone, PartialEq, Message)]
struct BooleanValue {
    #[prost(bool, required, tag = "1")]
    value: bool,
}

#[derive(Clone, PartialEq, Message)]
struct StringSetValue {
    #[prost(string, repeated, tag = "1")]
    value: Vec<String>,
}

impl From<MangaMessage> for BackupManga {
    fn from(m: MangaMessage) -> Self {
        Self {
            source: m.source,
            url: m.url,
            title: m.title,
            artist: m.artist,
            author: m.author,
            description: m.description,
            genre: m.genre,
            status: m.status,
            thumbnail_url: m.thumbnail_url,
            date_added: m.date_added,
            viewer: m.viewer,
            chapters: m.chapters,
            categories: m.categories,
            tracking: m.tracking.into_iter().map(Into::into).collect(),
            favorite: m.favorite.unwrap_or(true),
            chapter_flags: m.chapter_flags,
            viewer_flags: m.viewer_flags,
            history: m.history,
            update_strategy: m.update_strategy,
            excluded_scanlators: m.excluded_scanlators,
            memo: m.memo,
            custom_status: m.custom_status,
            custom_title: m.custom_title,
            custom_artist: m.custom_artist,
            custom_author: m.custom_author,
            custom_description: m.custom_description,
            custom_genre: m.custom_genre,
        }
    }
}

impl From<BackupManga> for MangaMessage {
    fn from(m: BackupManga) -> Self {
        Self {
            source: m.source,
            url: m.url,
            title: m.title,
            artist: m.artist,
            author: m.author,
            description: m.description,
            genre: m.genre,
            status: m.status,
            thumbnail_url: m.thumbnail_url,
            date_added: m.date_added,
            viewer: m.viewer,
            chapters: m.chapters,
            categories: m.categories,
            tracking: m.tracking.into_iter().map(Into::into).collect(),
            favorite: Some(m.favorite),
            chapter_flags: m.chapter_flags,
            viewer_flags: m.viewer_flags,
            history: m.history,
            update_strategy: m.update_strategy,
            excluded_scanlators: m.excluded_scanlators,
            memo: m.memo,
            custom_status: m.custom_status,
            custom_title: m.custom_title,
            custom_artist: m.custom_artist,
            custom_author: m.custom_author,
            custom_description: m.custom_description,
            custom_genre: m.custom_genre,
        }
    }
}

impl From<TrackingMessage> for BackupTracking {
    fn from(t: TrackingMessage) -> Self {
        Self {
            sync_id: t.sync_id,
            library_id: t.library_id,
            media_id: if t.media_id_int != 0 {
                i64::from(t.media_id_int)
            } else {
                t.media_id
            },
            tracking_url: t.tracking_url,
            title: t.title,
            last_chapter_read: t.last_chapter_read,
            total_chapters: t.total_chapters,
            score: t.score,
            status: t.status,
            started_reading_date: t.started_reading_date,
            finished_reading_date: t.finished_reading_date,
        }
    }
}

impl From<BackupTracking> for TrackingMessage {
    fn from(t: BackupTracking) -> Self {
        Self {
            sync_id: t.sync_id,
            library_id: t.library_id,
            media_id_int: 0,
            tracking_url: t.tracking_url,
            title: t.title,
            last_chapter_read: t.last_chapter_read,
            total_chapters: t.total_chapters,
            score: t.score,
            status: t.status,
            started_reading_date: t.started_reading_date,
            finished_reading_date: t.finished_reading_date,
            media_id: t.media_id,
        }
    }
}

impl TryFrom<PreferenceMessage> for BackupPreference {
    type Error = BackupError;

    fn try_from(p: PreferenceMessage) -> Result<Self, BackupError> {
        Ok(Self {
            key: p.key,
            value: p.value.try_into()?,
        })
    }
}

impl From<BackupPreference> for PreferenceMessage {
    fn from(p: BackupPreference) -> Self {
        Self {
            key: p.key,
            value: p.value.into(),
        }
    }
}

impl TryFrom<SourcePreferencesMessage> for BackupSourcePreferences {
    type Error = BackupError;

    fn try_from(s: SourcePreferencesMessage) -> Result<Self, BackupError> {
        Ok(Self {
            source_key: s.source_key,
            prefs: s
                .prefs
                .into_iter()
                .map(TryInto::try_into)
                .collect::<Result<_, _>>()?,
        })
    }
}

impl From<BackupSourcePreferences> for SourcePreferencesMessage {
    fn from(s: BackupSourcePreferences) -> Self {
        Self {
            source_key: s.source_key,
            prefs: s.prefs.into_iter().map(Into::into).collect(),
        }
    }
}

impl TryFrom<PolymorphicValue> for PreferenceValue {
    type Error = BackupError;

    fn try_from(p: PolymorphicValue) -> Result<Self, BackupError> {
        let bytes = p.value.as_slice();
        Ok(match p.type_name.as_str() {
            serial_name::INT => Self::Int {
                value: IntValue::decode(bytes)?.value,
            },
            serial_name::LONG => Self::Long {
                value: LongValue::decode(bytes)?.value,
            },
            serial_name::FLOAT => Self::Float {
                value: FloatValue::decode(bytes)?.value,
            },
            serial_name::STRING => Self::String {
                value: StringValue::decode(bytes)?.value,
            },
            serial_name::BOOLEAN => Self::Boolean {
                value: BooleanValue::decode(bytes)?.value,
            },
            serial_name::STRING_SET => Self::StringSet {
                value: StringSetValue::decode(bytes)?.value,
            },
            _ => return Err(BackupError::UnknownPreferenceType { name: p.type_name }),
        })
    }
}

impl From<PreferenceValue> for PolymorphicValue {
    fn from(value: PreferenceValue) -> Self {
        let (type_name, value) = match value {
            PreferenceValue::Int { value } => {
                (serial_name::INT, IntValue { value }.encode_to_vec())
            }
            PreferenceValue::Long { value } => {
                (serial_name::LONG, LongValue { value }.encode_to_vec())
            }
            PreferenceValue::Float { value } => {
                (serial_name::FLOAT, FloatValue { value }.encode_to_vec())
            }
            PreferenceValue::String { value } => {
                (serial_name::STRING, StringValue { value }.encode_to_vec())
            }
            PreferenceValue::Boolean { value } => {
                (serial_name::BOOLEAN, BooleanValue { value }.encode_to_vec())
            }
            PreferenceValue::StringSet { value } => (
                serial_name::STRING_SET,
                StringSetValue { value }.encode_to_vec(),
            ),
        };
        Self {
            type_name: type_name.to_owned(),
            value,
        }
    }
}
