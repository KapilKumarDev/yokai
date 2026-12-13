use crate::TrackError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum Tracker {
    MyAnimeList,
    AniList,
    Kitsu,
    Shikimori,
    Bangumi,
    Komga,
    MangaUpdates,
    Kavita,
    Suwayomi,
}

/// What a tracker does with a status it does not know.
enum Unknown<T: 'static> {
    Fail,
    Fallback(T),
}

struct Spec {
    /// Statuses in the order they are offered to the user.
    statuses: &'static [i32],
    reading: i32,
    planning: i32,
    completed: i32,
    supports_reading_dates: bool,
    /// Names used by the tracker API. A status can be listed after another one that shares its
    /// name (MyAnimeList `reading`), in which case only the first is read back.
    api_names: &'static [(i32, &'static str)],
    /// Statuses that are sent but never read back.
    extra_api_names: &'static [(i32, &'static str)],
    unknown_to_api: Unknown<&'static str>,
    unknown_from_api: Unknown<i32>,
}

/// Komga, Kavita and Suwayomi report reading progress only.
const READ_PROGRESS: Spec = Spec {
    statuses: &[1, 2, 3],
    reading: 2,
    planning: 1,
    completed: 3,
    supports_reading_dates: false,
    api_names: &[],
    extra_api_names: &[],
    unknown_to_api: Unknown::Fail,
    unknown_from_api: Unknown::Fail,
};

impl Tracker {
    fn spec(self) -> Spec {
        match self {
            Self::MyAnimeList => Spec {
                statuses: &[1, 2, 3, 4, 6],
                reading: 1,
                planning: 6,
                completed: 2,
                supports_reading_dates: true,
                api_names: &[
                    (1, "reading"),
                    (2, "completed"),
                    (3, "on_hold"),
                    (4, "dropped"),
                    (6, "plan_to_read"),
                    (7, "reading"),
                ],
                extra_api_names: &[],
                unknown_to_api: Unknown::Fallback("reading"),
                unknown_from_api: Unknown::Fallback(1),
            },
            Self::AniList => Spec {
                statuses: &[1, 5, 2, 6, 3, 4],
                reading: 1,
                planning: 5,
                completed: 2,
                supports_reading_dates: true,
                api_names: &[
                    (1, "CURRENT"),
                    (2, "COMPLETED"),
                    (3, "PAUSED"),
                    (4, "DROPPED"),
                    (5, "PLANNING"),
                    (6, "REPEATING"),
                ],
                extra_api_names: &[],
                unknown_to_api: Unknown::Fallback("CURRENT"),
                unknown_from_api: Unknown::Fail,
            },
            Self::Kitsu => Spec {
                statuses: &[1, 5, 2, 3, 4],
                reading: 1,
                planning: 5,
                completed: 2,
                supports_reading_dates: true,
                api_names: &[
                    (1, "current"),
                    (2, "completed"),
                    (3, "on_hold"),
                    (4, "dropped"),
                    (5, "planned"),
                ],
                extra_api_names: &[],
                unknown_to_api: Unknown::Fail,
                unknown_from_api: Unknown::Fail,
            },
            Self::Shikimori => Spec {
                statuses: &[1, 2, 3, 4, 5, 6],
                reading: 1,
                planning: 5,
                completed: 2,
                supports_reading_dates: false,
                api_names: &[
                    (1, "watching"),
                    (2, "completed"),
                    (3, "on_hold"),
                    (4, "dropped"),
                    (5, "planned"),
                    (6, "rewatching"),
                ],
                extra_api_names: &[],
                unknown_to_api: Unknown::Fail,
                unknown_from_api: Unknown::Fail,
            },
            Self::Bangumi => Spec {
                statuses: &[3, 2, 4, 5, 1],
                reading: 3,
                planning: 1,
                completed: 2,
                supports_reading_dates: false,
                api_names: &[
                    (3, "do"),
                    (2, "collect"),
                    (4, "on_hold"),
                    (5, "dropped"),
                    (1, "wish"),
                ],
                // The status is unset when a manga is tracked for the first time.
                extra_api_names: &[(0, "do")],
                unknown_to_api: Unknown::Fail,
                unknown_from_api: Unknown::Fail,
            },
            Self::MangaUpdates => Spec {
                statuses: &[0, 2, 4, 3, 1],
                reading: 0,
                planning: 1,
                completed: 2,
                supports_reading_dates: false,
                api_names: &[],
                extra_api_names: &[],
                unknown_to_api: Unknown::Fail,
                unknown_from_api: Unknown::Fail,
            },
            Self::Komga | Self::Kavita | Self::Suwayomi => READ_PROGRESS,
        }
    }
}

/// Statuses offered to the user, in display order.
#[uniffi::export]
pub fn status_list(tracker: Tracker) -> Vec<i32> {
    tracker.spec().statuses.to_vec()
}

#[uniffi::export]
pub fn reading_status(tracker: Tracker) -> i32 {
    tracker.spec().reading
}

#[uniffi::export]
pub fn planning_status(tracker: Tracker) -> i32 {
    tracker.spec().planning
}

#[uniffi::export]
pub fn completed_status(tracker: Tracker) -> i32 {
    tracker.spec().completed
}

/// Whether the status at `index` of [`status_list`] is the completed one.
#[uniffi::export]
pub fn is_completed_status(tracker: Tracker, index: i32) -> bool {
    let spec = tracker.spec();
    usize::try_from(index)
        .ok()
        .and_then(|index| spec.statuses.get(index))
        .is_some_and(|status| *status == spec.completed)
}

/// Whether the tracker stores when reading started and finished.
#[uniffi::export]
pub fn supports_reading_dates(tracker: Tracker) -> bool {
    tracker.spec().supports_reading_dates
}

/// Name of `status` in the tracker API.
#[uniffi::export]
pub fn to_api_status(tracker: Tracker, status: i32) -> Result<String, TrackError> {
    let spec = tracker.spec();
    if spec.api_names.is_empty() {
        return Err(TrackError::NoApiStatus);
    }

    spec.api_names
        .iter()
        .chain(spec.extra_api_names)
        .find(|(known, _)| *known == status)
        .map(|(_, name)| (*name).to_owned())
        .or(match spec.unknown_to_api {
            Unknown::Fallback(name) => Some(name.to_owned()),
            Unknown::Fail => None,
        })
        .ok_or(TrackError::UnknownStatus { status })
}

/// Status named `name` in the tracker API.
#[uniffi::export]
pub fn from_api_status(tracker: Tracker, name: &str) -> Result<i32, TrackError> {
    let spec = tracker.spec();
    if spec.api_names.is_empty() {
        return Err(TrackError::NoApiStatus);
    }

    spec.api_names
        .iter()
        .find(|(_, known)| *known == name)
        .map(|(status, _)| *status)
        .or(match spec.unknown_from_api {
            Unknown::Fallback(status) => Some(status),
            Unknown::Fail => None,
        })
        .ok_or_else(|| TrackError::UnknownApiStatus {
            name: name.to_owned(),
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_lists_keep_display_order() {
        assert_eq!(status_list(Tracker::AniList), [1, 5, 2, 6, 3, 4]);
        assert_eq!(status_list(Tracker::MyAnimeList), [1, 2, 3, 4, 6]);
        assert_eq!(status_list(Tracker::Bangumi), [3, 2, 4, 5, 1]);
        assert_eq!(status_list(Tracker::MangaUpdates), [0, 2, 4, 3, 1]);
        assert_eq!(status_list(Tracker::Komga), [1, 2, 3]);
    }

    #[test]
    fn every_listed_status_is_reachable_from_the_special_statuses() {
        for tracker in ALL {
            let statuses = status_list(tracker);
            for status in [
                reading_status(tracker),
                planning_status(tracker),
                completed_status(tracker),
            ] {
                assert!(statuses.contains(&status), "{tracker:?} {status}");
            }
        }
    }

    #[test]
    fn completed_status_is_found_by_index() {
        assert!(is_completed_status(Tracker::AniList, 2));
        assert!(!is_completed_status(Tracker::AniList, 0));
        assert!(!is_completed_status(Tracker::AniList, 99));
        assert!(is_completed_status(Tracker::MangaUpdates, 1));
    }

    #[test]
    fn api_statuses_round_trip() {
        for tracker in [
            Tracker::MyAnimeList,
            Tracker::AniList,
            Tracker::Kitsu,
            Tracker::Shikimori,
            Tracker::Bangumi,
        ] {
            for status in status_list(tracker) {
                let name = to_api_status(tracker, status).unwrap();
                assert_eq!(
                    from_api_status(tracker, &name).unwrap(),
                    status,
                    "{tracker:?}"
                );
            }
        }
    }

    #[test]
    fn rereading_is_sent_with_the_name_of_reading_on_myanimelist() {
        assert_eq!(to_api_status(Tracker::MyAnimeList, 7).unwrap(), "reading");
        assert_eq!(from_api_status(Tracker::MyAnimeList, "reading").unwrap(), 1);
    }

    #[test]
    fn lenient_trackers_fall_back() {
        assert_eq!(to_api_status(Tracker::AniList, 99).unwrap(), "CURRENT");
        assert_eq!(to_api_status(Tracker::MyAnimeList, 99).unwrap(), "reading");
        assert_eq!(from_api_status(Tracker::MyAnimeList, "nope").unwrap(), 1);
    }

    #[test]
    fn strict_trackers_fail() {
        assert_eq!(
            to_api_status(Tracker::Kitsu, 99),
            Err(TrackError::UnknownStatus { status: 99 })
        );
        assert_eq!(
            from_api_status(Tracker::Shikimori, "nope"),
            Err(TrackError::UnknownApiStatus {
                name: "nope".to_owned()
            })
        );
        assert_eq!(
            from_api_status(Tracker::AniList, "nope"),
            Err(TrackError::UnknownApiStatus {
                name: "nope".to_owned()
            })
        );
    }

    #[test]
    fn bangumi_sends_an_unset_status_as_reading() {
        assert_eq!(to_api_status(Tracker::Bangumi, 0).unwrap(), "do");
        assert_eq!(from_api_status(Tracker::Bangumi, "do").unwrap(), 3);
    }

    #[test]
    fn trackers_without_status_names_report_it() {
        assert_eq!(
            to_api_status(Tracker::Komga, 1),
            Err(TrackError::NoApiStatus)
        );
        assert_eq!(
            from_api_status(Tracker::MangaUpdates, "x"),
            Err(TrackError::NoApiStatus)
        );
    }

    #[test]
    fn only_some_trackers_support_reading_dates() {
        let supported: Vec<_> = ALL
            .into_iter()
            .filter(|t| supports_reading_dates(*t))
            .collect();
        assert_eq!(
            supported,
            [Tracker::MyAnimeList, Tracker::AniList, Tracker::Kitsu]
        );
    }

    pub(crate) const ALL: [Tracker; 9] = [
        Tracker::MyAnimeList,
        Tracker::AniList,
        Tracker::Kitsu,
        Tracker::Shikimori,
        Tracker::Bangumi,
        Tracker::Komga,
        Tracker::MangaUpdates,
        Tracker::Kavita,
        Tracker::Suwayomi,
    ];
}
