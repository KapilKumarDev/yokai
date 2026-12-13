use crate::{Tracker, completed_status, planning_status, reading_status, supports_reading_dates};

/// What is stored about a tracked manga.
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Record)]
pub struct TrackState {
    pub status: i32,
    pub last_chapter_read: f32,
    pub total_chapters: i64,
    pub started_reading_date: i64,
    pub finished_reading_date: i64,
}

/// A chapter of the tracked manga.
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Record)]
pub struct ChapterState {
    pub read: bool,
    pub source_order: i32,
    pub chapter_number: f32,
}

/// Status to store after reading progress changed.
#[uniffi::export]
pub fn next_status(
    tracker: Tracker,
    track: TrackState,
    set_to_read_status: bool,
    set_to_complete: bool,
    must_read_to_complete: bool,
) -> i32 {
    let mut status = track.status;

    if set_to_read_status && status == planning_status(tracker) && track.last_chapter_read != 0.0 {
        status = reading_status(tracker);
    }

    if set_to_complete
        && (!must_read_to_complete || status == reading_status(tracker))
        && track.total_chapters != 0
        && track.last_chapter_read as i64 == track.total_chapters
    {
        status = completed_status(tracker);
    }

    status
}

/// State of a manga that has just been added to a tracker.
///
/// * `chapters` - every chapter of the manga
/// * `history_last_read` - `last_read` timestamps of the manga's reading history
/// * `is_one_shot_or_completed` - whether the manga is a one shot or is finished
#[uniffi::export]
pub fn new_track_state(
    tracker: Tracker,
    track: TrackState,
    chapters: Vec<ChapterState>,
    history_last_read: Vec<i64>,
    is_one_shot_or_completed: bool,
) -> TrackState {
    let all_read = is_one_shot_or_completed && chapters.iter().all(|chapter| chapter.read);
    let mut state = track;

    if supports_reading_dates(tracker) {
        state.started_reading_date = if chapters.iter().any(|chapter| chapter.read) {
            history_last_read
                .iter()
                .copied()
                .filter(|date| *date > 0)
                .min()
                .unwrap_or(0)
        } else {
            0
        };
        state.finished_reading_date = if all_read {
            history_last_read
                .iter()
                .copied()
                .max()
                .filter(|date| *date > 0)
                .unwrap_or(0)
        } else {
            0
        };
    }

    let last_chapter_read = last_chapter_read(&chapters);
    state.last_chapter_read = if last_chapter_read == 0.0 && all_read {
        1.0
    } else {
        last_chapter_read
    };

    if state.last_chapter_read == 0.0 {
        state.status = planning_status(tracker);
    }
    if all_read {
        state.status = completed_status(tracker);
    }

    state
}

/// Number of the read chapter that comes first in the source, if it has a recognised number.
fn last_chapter_read(chapters: &[ChapterState]) -> f32 {
    chapters
        .iter()
        .filter(|chapter| chapter.read)
        .min_by_key(|chapter| chapter.source_order)
        .filter(|chapter| chapter.chapter_number >= 0.0)
        .map_or(0.0, |chapter| chapter.chapter_number)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ANILIST: Tracker = Tracker::AniList;
    const PLANNING: i32 = 5;
    const READING: i32 = 1;
    const COMPLETED: i32 = 2;

    fn track(status: i32, last_chapter_read: f32, total_chapters: i64) -> TrackState {
        TrackState {
            status,
            last_chapter_read,
            total_chapters,
            started_reading_date: 11,
            finished_reading_date: 22,
        }
    }

    fn chapter(read: bool, source_order: i32, chapter_number: f32) -> ChapterState {
        ChapterState {
            read,
            source_order,
            chapter_number,
        }
    }

    #[test]
    fn planned_manga_becomes_reading_once_progress_is_made() {
        assert_eq!(
            next_status(ANILIST, track(PLANNING, 3.0, 0), true, false, false),
            READING
        );
        assert_eq!(
            next_status(ANILIST, track(PLANNING, 0.0, 0), true, false, false),
            PLANNING
        );
        assert_eq!(
            next_status(ANILIST, track(PLANNING, 3.0, 0), false, false, false),
            PLANNING
        );
        assert_eq!(
            next_status(ANILIST, track(COMPLETED, 3.0, 0), true, false, false),
            COMPLETED
        );
    }

    #[test]
    fn manga_is_completed_when_the_last_chapter_is_read() {
        assert_eq!(
            next_status(ANILIST, track(READING, 10.0, 10), false, true, false),
            COMPLETED
        );
        assert_eq!(
            next_status(ANILIST, track(READING, 10.9, 10), false, true, false),
            COMPLETED
        );
        assert_eq!(
            next_status(ANILIST, track(READING, 9.0, 10), false, true, false),
            READING
        );
        assert_eq!(
            next_status(ANILIST, track(READING, 0.0, 0), false, true, false),
            READING
        );
        assert_eq!(
            next_status(ANILIST, track(READING, 10.0, 10), false, false, false),
            READING
        );
    }

    #[test]
    fn completion_can_require_the_reading_status() {
        assert_eq!(
            next_status(ANILIST, track(PLANNING, 10.0, 10), false, true, true),
            PLANNING
        );
        assert_eq!(
            next_status(ANILIST, track(READING, 10.0, 10), false, true, true),
            COMPLETED
        );
    }

    #[test]
    fn reading_then_completing_happen_in_one_update() {
        assert_eq!(
            next_status(ANILIST, track(PLANNING, 10.0, 10), true, true, true),
            COMPLETED
        );
    }

    #[test]
    fn new_entry_takes_the_progress_of_the_first_read_chapter_in_the_source() {
        let chapters = [
            chapter(true, 5, 1.0),
            chapter(true, 2, 4.0),
            chapter(false, 0, 6.0),
        ];

        let state = new_track_state(
            ANILIST,
            track(READING, 0.0, 0),
            chapters.to_vec(),
            vec![],
            false,
        );

        assert_eq!(state.last_chapter_read, 4.0);
        assert_eq!(state.status, READING);
    }

    #[test]
    fn new_entry_without_progress_is_planned() {
        let chapters = [chapter(false, 0, 1.0)];

        let state = new_track_state(
            ANILIST,
            track(READING, 0.0, 0),
            chapters.to_vec(),
            vec![],
            false,
        );

        assert_eq!(state.last_chapter_read, 0.0);
        assert_eq!(state.status, PLANNING);
    }

    #[test]
    fn unrecognised_chapter_numbers_give_no_progress() {
        let chapters = [chapter(true, 0, -1.0)];

        let state = new_track_state(
            ANILIST,
            track(READING, 7.0, 0),
            chapters.to_vec(),
            vec![],
            false,
        );

        assert_eq!(state.last_chapter_read, 0.0);
        assert_eq!(state.status, PLANNING);
    }

    #[test]
    fn fully_read_finished_manga_is_completed_with_dates() {
        let chapters = [chapter(true, 0, 1.0), chapter(true, 1, 2.0)];

        let state = new_track_state(
            ANILIST,
            track(READING, 0.0, 0),
            chapters.to_vec(),
            vec![300, 0, 100, 200],
            true,
        );

        assert_eq!(state.status, COMPLETED);
        assert_eq!(state.started_reading_date, 100);
        assert_eq!(state.finished_reading_date, 300);
    }

    #[test]
    fn fully_read_one_shot_without_recognised_number_counts_as_chapter_one() {
        let chapters = [chapter(true, 0, -1.0)];

        let state = new_track_state(
            ANILIST,
            track(READING, 0.0, 0),
            chapters.to_vec(),
            vec![],
            true,
        );

        assert_eq!(state.last_chapter_read, 1.0);
        assert_eq!(state.status, COMPLETED);
    }

    #[test]
    fn unfinished_manga_has_no_finish_date() {
        let chapters = [chapter(true, 0, 1.0), chapter(false, 1, 2.0)];

        let state = new_track_state(
            ANILIST,
            track(READING, 0.0, 0),
            chapters.to_vec(),
            vec![100],
            true,
        );

        assert_eq!(state.started_reading_date, 100);
        assert_eq!(state.finished_reading_date, 0);
        assert_eq!(state.status, READING);
    }

    #[test]
    fn nothing_read_has_no_dates() {
        let chapters = [chapter(false, 0, 1.0)];

        let state = new_track_state(
            ANILIST,
            track(READING, 0.0, 0),
            chapters.to_vec(),
            vec![100],
            false,
        );

        assert_eq!(state.started_reading_date, 0);
        assert_eq!(state.finished_reading_date, 0);
    }

    #[test]
    fn dates_are_left_alone_for_trackers_without_reading_dates() {
        let chapters = [chapter(true, 0, 1.0)];

        let state = new_track_state(
            Tracker::Shikimori,
            track(1, 0.0, 0),
            chapters.to_vec(),
            vec![100],
            true,
        );

        assert_eq!(state.started_reading_date, 11);
        assert_eq!(state.finished_reading_date, 22);
    }

    #[test]
    fn a_manga_without_chapters_counts_as_fully_read_when_finished() {
        let state = new_track_state(ANILIST, track(READING, 0.0, 0), vec![], vec![], true);

        assert_eq!(state.status, COMPLETED);
        assert_eq!(state.last_chapter_read, 1.0);
    }
}
