//! Backup data as seen by the application.
//!
//! Defaults of the wire format are already applied here, so callers never deal with absent values.

#[derive(Debug, Clone, Default, PartialEq, uniffi::Record)]
pub struct Backup {
    pub backup_manga: Vec<BackupManga>,
    pub backup_categories: Vec<BackupCategory>,
    pub backup_sources: Vec<BackupSource>,
    pub backup_preferences: Vec<BackupPreference>,
    pub backup_source_preferences: Vec<BackupSourcePreferences>,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BackupManga {
    pub source: i64,
    pub url: String,
    pub title: String,
    pub artist: Option<String>,
    pub author: Option<String>,
    pub description: Option<String>,
    pub genre: Vec<String>,
    pub status: i32,
    pub thumbnail_url: Option<String>,
    pub date_added: i64,
    /// Replaced by `viewer_flags`, kept for backups made by older versions.
    pub viewer: i32,
    pub chapters: Vec<BackupChapter>,
    pub categories: Vec<i32>,
    pub tracking: Vec<BackupTracking>,
    pub favorite: bool,
    pub chapter_flags: i32,
    pub viewer_flags: Option<i32>,
    /// Includes the history stored by legacy versions, which comes first.
    pub history: Vec<BackupHistory>,
    /// Ordinal of `UpdateStrategy`.
    pub update_strategy: i32,
    pub excluded_scanlators: Vec<String>,
    pub memo: Vec<u8>,
    pub custom_status: i32,
    pub custom_title: Option<String>,
    pub custom_artist: Option<String>,
    pub custom_author: Option<String>,
    pub custom_description: Option<String>,
    /// Empty when the manga has no custom genres.
    pub custom_genre: Vec<String>,
}

#[derive(Clone, PartialEq, uniffi::Record, prost::Message)]
pub struct BackupChapter {
    #[prost(string, required, tag = "1")]
    pub url: String,
    #[prost(string, required, tag = "2")]
    pub name: String,
    #[prost(string, optional, tag = "3")]
    pub scanlator: Option<String>,
    #[prost(bool, tag = "4")]
    pub read: bool,
    #[prost(bool, tag = "5")]
    pub bookmark: bool,
    #[prost(int32, tag = "6")]
    pub last_page_read: i32,
    #[prost(int64, tag = "7")]
    pub date_fetch: i64,
    #[prost(int64, tag = "8")]
    pub date_upload: i64,
    #[prost(float, tag = "9")]
    pub chapter_number: f32,
    #[prost(int32, tag = "10")]
    pub source_order: i32,
    #[prost(bytes = "vec", tag = "13")]
    pub memo: Vec<u8>,
    #[prost(int32, tag = "800")]
    pub pages_left: i32,
}

#[derive(Clone, PartialEq, uniffi::Record, prost::Message)]
pub struct BackupCategory {
    #[prost(string, required, tag = "1")]
    pub name: String,
    #[prost(int32, tag = "2")]
    pub order: i32,
    #[prost(int32, tag = "100")]
    pub flags: i32,
    /// UTF-16 code unit of the manga sort character.
    #[prost(int32, optional, tag = "800")]
    pub manga_sort: Option<i32>,
}

#[derive(Clone, PartialEq, uniffi::Record, prost::Message)]
pub struct BackupHistory {
    #[prost(string, required, tag = "1")]
    pub url: String,
    #[prost(int64, required, tag = "2")]
    pub last_read: i64,
    #[prost(int64, tag = "3")]
    pub read_duration: i64,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BackupTracking {
    pub sync_id: i32,
    pub library_id: i64,
    /// Already resolved between the current and the deprecated media id field.
    pub media_id: i64,
    pub tracking_url: String,
    pub title: String,
    pub last_chapter_read: f32,
    pub total_chapters: i32,
    pub score: f32,
    pub status: i32,
    pub started_reading_date: i64,
    pub finished_reading_date: i64,
}

#[derive(Clone, PartialEq, uniffi::Record, prost::Message)]
pub struct BackupSource {
    #[prost(string, tag = "1")]
    pub name: String,
    #[prost(int64, required, tag = "2")]
    pub source_id: i64,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BackupPreference {
    pub key: String,
    pub value: PreferenceValue,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BackupSourcePreferences {
    pub source_key: String,
    pub prefs: Vec<BackupPreference>,
}

#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum PreferenceValue {
    Int { value: i32 },
    Long { value: i64 },
    Float { value: f32 },
    String { value: String },
    Boolean { value: bool },
    StringSet { value: Vec<String> },
}
