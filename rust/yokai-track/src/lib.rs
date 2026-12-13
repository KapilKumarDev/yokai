//! Tracker (AniList, MyAnimeList, Kitsu, ...) logic that does not depend on the network or on
//! Android: statuses, scores, dates and reading progress rules.

mod date;
mod error;
mod progress;
mod score;
mod tracker;

pub use date::{kitsu_date_from_millis, kitsu_date_to_millis};
pub use error::TrackError;
pub use progress::{ChapterState, TrackState, new_track_state, next_status};
pub use score::{
    anilist_api_score, display_score, index_to_score, kitsu_api_score, score_list, ten_point_score,
};
pub use tracker::{
    Tracker, completed_status, from_api_status, is_completed_status, planning_status,
    reading_status, status_list, supports_reading_dates, to_api_status,
};

uniffi::setup_scaffolding!();
