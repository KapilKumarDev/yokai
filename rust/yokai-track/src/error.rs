#[derive(Debug, PartialEq, thiserror::Error, uniffi::Error)]
#[uniffi(flat_error)]
pub enum TrackError {
    #[error("unknown status {status}")]
    UnknownStatus { status: i32 },
    #[error("unknown status {name:?} sent by the tracker")]
    UnknownApiStatus { name: String },
    #[error("the tracker has no status names")]
    NoApiStatus,
    #[error("unknown AniList score type")]
    UnknownScoreType,
    #[error("invalid date {value:?}")]
    InvalidDate { value: String },
}
