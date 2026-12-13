use std::str::FromStr;

use crate::{TrackError, Tracker};

/// How an AniList account expresses scores (the `anilist_score_type` preference).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AnilistScoreType {
    Point10,
    Point100,
    Point5,
    Point3,
    Point10Decimal,
}

impl FromStr for AnilistScoreType {
    type Err = TrackError;

    fn from_str(value: &str) -> Result<Self, TrackError> {
        match value {
            "POINT_10" => Ok(Self::Point10),
            "POINT_100" => Ok(Self::Point100),
            "POINT_5" => Ok(Self::Point5),
            "POINT_3" => Ok(Self::Point3),
            "POINT_10_DECIMAL" => Ok(Self::Point10Decimal),
            _ => Err(TrackError::UnknownScoreType),
        }
    }
}

const SMILEYS: [&str; 3] = ["😦", "😐", "😊"];

fn anilist_type(score_type: Option<&str>) -> Result<AnilistScoreType, TrackError> {
    score_type.ok_or(TrackError::UnknownScoreType)?.parse()
}

/// Scores the user can pick from, in display order. `anilist_score_type` is only read for AniList.
#[uniffi::export]
pub fn score_list(
    tracker: Tracker,
    anilist_score_type: Option<String>,
) -> Result<Vec<String>, TrackError> {
    Ok(match tracker {
        Tracker::AniList => match anilist_type(anilist_score_type.as_deref())? {
            AnilistScoreType::Point10 => (0..=10).map(|n| n.to_string()).collect(),
            AnilistScoreType::Point100 => (0..=100).map(|n| n.to_string()).collect(),
            AnilistScoreType::Point5 => (0..=5).map(|n| format!("{n} ★")).collect(),
            AnilistScoreType::Point3 => ["-"]
                .into_iter()
                .chain(SMILEYS)
                .map(str::to_owned)
                .collect(),
            AnilistScoreType::Point10Decimal => (0..=100)
                .map(|n| format!("{:?}", n as f32 / 10.0))
                .collect(),
        },
        Tracker::Kitsu => ["0".to_owned()]
            .into_iter()
            .chain((2..=20).map(|n| format_up_to_one_decimal(n as f32 / 2.0)))
            .collect(),
        Tracker::MangaUpdates => manga_updates_scores(),
        Tracker::MyAnimeList | Tracker::Shikimori | Tracker::Bangumi => {
            (0..=10).map(|n| n.to_string()).collect()
        }
        Tracker::Komga | Tracker::Kavita | Tracker::Suwayomi => Vec::new(),
    })
}

/// Score stored for the entry at `index` of [`score_list`].
#[uniffi::export]
pub fn index_to_score(
    tracker: Tracker,
    index: i32,
    anilist_score_type: Option<String>,
) -> Result<f32, TrackError> {
    let position = index as f32;
    Ok(match tracker {
        Tracker::AniList => match anilist_type(anilist_score_type.as_deref())? {
            AnilistScoreType::Point10 => position * 10.0,
            AnilistScoreType::Point100 | AnilistScoreType::Point10Decimal => position,
            AnilistScoreType::Point5 if index == 0 => 0.0,
            AnilistScoreType::Point5 => position * 20.0 - 10.0,
            AnilistScoreType::Point3 if index == 0 => 0.0,
            AnilistScoreType::Point3 => position * 25.0 + 10.0,
        },
        Tracker::Kitsu if index > 0 => (position + 1.0) / 2.0,
        Tracker::Kitsu => 0.0,
        Tracker::MangaUpdates if index == 0 => 0.0,
        Tracker::MangaUpdates => usize::try_from(index)
            .ok()
            .and_then(|index| {
                manga_updates_scores()
                    .get(index)
                    .and_then(|s| s.parse().ok())
            })
            .ok_or(TrackError::UnknownScoreType)?,
        _ => position,
    })
}

/// Score on a 10 point scale.
#[uniffi::export]
pub fn ten_point_score(tracker: Tracker, score: f32) -> f32 {
    match tracker {
        Tracker::AniList => score / 10.0,
        _ => score,
    }
}

/// Text shown for a stored score.
#[uniffi::export]
pub fn display_score(
    tracker: Tracker,
    score: f32,
    anilist_score_type: Option<String>,
) -> Result<String, TrackError> {
    Ok(match tracker {
        Tracker::AniList => match anilist_type(anilist_score_type.as_deref())? {
            AnilistScoreType::Point5 if score == 0.0 => "0 ★".to_owned(),
            AnilistScoreType::Point5 => format!("{} ★", ((score + 10.0) / 20.0) as i32),
            AnilistScoreType::Point3 => smiley(score).to_owned(),
            score_type => anilist_score(score_type, score),
        },
        Tracker::Kitsu => format_up_to_one_decimal(score),
        Tracker::MyAnimeList | Tracker::Shikimori | Tracker::Bangumi => (score as i32).to_string(),
        Tracker::MangaUpdates => format!("{score:?}"),
        Tracker::Komga | Tracker::Kavita | Tracker::Suwayomi => String::new(),
    })
}

/// Score as sent to the AniList API.
#[uniffi::export]
pub fn anilist_api_score(score: f32, anilist_score_type: &str) -> Result<String, TrackError> {
    Ok(anilist_score(anilist_score_type.parse()?, score))
}

/// Score as sent to the Kitsu API, or `None` when the entry is not rated.
#[uniffi::export]
pub fn kitsu_api_score(score: f32) -> Option<String> {
    (score > 0.0).then(|| ((score * 2.0) as i32).to_string())
}

fn anilist_score(score_type: AnilistScoreType, score: f32) -> String {
    match score_type {
        AnilistScoreType::Point10 => (score as i32 / 10).to_string(),
        AnilistScoreType::Point100 => (score as i32).to_string(),
        AnilistScoreType::Point5 => match score {
            0.0 => "0",
            s if s < 30.0 => "1",
            s if s < 50.0 => "2",
            s if s < 70.0 => "3",
            s if s < 90.0 => "4",
            _ => "5",
        }
        .to_owned(),
        AnilistScoreType::Point3 if score == 0.0 => "0".to_owned(),
        AnilistScoreType::Point3 => [":(", ":|", ":)"][smiley_index(score)].to_owned(),
        AnilistScoreType::Point10Decimal => format!("{:?}", score / 10.0),
    }
}

fn smiley_index(score: f32) -> usize {
    match score {
        s if s <= 35.0 => 0,
        s if s <= 60.0 => 1,
        _ => 2,
    }
}

fn smiley(score: f32) -> &'static str {
    if score == 0.0 {
        "0"
    } else {
        SMILEYS[smiley_index(score)]
    }
}

/// `0` is shown as `-`, then `1.0` to `9.9` by steps of `0.1`, then `10.0`.
fn manga_updates_scores() -> Vec<String> {
    ["-".to_owned()]
        .into_iter()
        .chain((1..=9).flat_map(|whole| (0..=9).map(move |tenth| format!("{whole}.{tenth}"))))
        .chain(["10.0".to_owned()])
        .collect()
}

/// Rounds half to even to one decimal and drops a trailing `.0` (Java's `DecimalFormat("0.#")`).
fn format_up_to_one_decimal(value: f32) -> String {
    let tenths = (f64::from(value) * 10.0).round_ties_even() as i64;
    let sign = if tenths < 0 { "-" } else { "" };
    let (whole, tenth) = (tenths.abs() / 10, tenths.abs() % 10);
    if tenth == 0 {
        format!("{sign}{whole}")
    } else {
        format!("{sign}{whole}.{tenth}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(value: &str) -> Option<String> {
        Some(value.to_owned())
    }

    #[test]
    fn anilist_score_lists() {
        let list = |t: &str| score_list(Tracker::AniList, s(t)).unwrap();

        assert_eq!(list("POINT_10").len(), 11);
        assert_eq!(list("POINT_100").last().unwrap(), "100");
        assert_eq!(list("POINT_5"), ["0 ★", "1 ★", "2 ★", "3 ★", "4 ★", "5 ★"]);
        assert_eq!(list("POINT_3"), ["-", "😦", "😐", "😊"]);
        let decimal = list("POINT_10_DECIMAL");
        assert_eq!(decimal.len(), 101);
        assert_eq!(&decimal[..4], ["0.0", "0.1", "0.2", "0.3"]);
        assert_eq!(decimal[7], "0.7");
        assert_eq!(decimal[100], "10.0");
    }

    #[test]
    fn anilist_requires_a_known_score_type() {
        assert_eq!(
            score_list(Tracker::AniList, None),
            Err(TrackError::UnknownScoreType)
        );
        assert_eq!(
            score_list(Tracker::AniList, s("nope")),
            Err(TrackError::UnknownScoreType)
        );
        assert_eq!(
            anilist_api_score(1.0, "nope"),
            Err(TrackError::UnknownScoreType)
        );
    }

    #[test]
    fn anilist_index_to_score() {
        let score = |t: &str, i| index_to_score(Tracker::AniList, i, s(t)).unwrap();

        assert_eq!(score("POINT_10", 7), 70.0);
        assert_eq!(score("POINT_100", 42), 42.0);
        assert_eq!(score("POINT_5", 0), 0.0);
        assert_eq!(score("POINT_5", 3), 50.0);
        assert_eq!(score("POINT_3", 0), 0.0);
        assert_eq!(score("POINT_3", 2), 60.0);
        assert_eq!(score("POINT_10_DECIMAL", 55), 55.0);
    }

    #[test]
    fn anilist_display_and_api_scores() {
        let display = |t: &str, v| display_score(Tracker::AniList, v, s(t)).unwrap();
        let api = |t: &str, v| anilist_api_score(v, t).unwrap();

        assert_eq!(display("POINT_5", 0.0), "0 ★");
        assert_eq!(display("POINT_5", 50.0), "3 ★");
        assert_eq!(display("POINT_3", 0.0), "0");
        assert_eq!(display("POINT_3", 35.0), "😦");
        assert_eq!(display("POINT_3", 60.0), "😐");
        assert_eq!(display("POINT_3", 61.0), "😊");
        assert_eq!(display("POINT_10", 85.0), "8");
        assert_eq!(display("POINT_100", 85.0), "85");
        assert_eq!(display("POINT_10_DECIMAL", 85.0), "8.5");

        assert_eq!(api("POINT_5", 0.0), "0");
        assert_eq!(api("POINT_5", 29.0), "1");
        assert_eq!(api("POINT_5", 30.0), "2");
        assert_eq!(api("POINT_5", 89.0), "4");
        assert_eq!(api("POINT_5", 90.0), "5");
        assert_eq!(api("POINT_3", 0.0), "0");
        assert_eq!(api("POINT_3", 20.0), ":(");
        assert_eq!(api("POINT_3", 50.0), ":|");
        assert_eq!(api("POINT_3", 90.0), ":)");
        assert_eq!(api("POINT_10_DECIMAL", 70.0), "7.0");
    }

    #[test]
    fn kitsu_scores_use_half_points() {
        let list = score_list(Tracker::Kitsu, None).unwrap();

        assert_eq!(list.len(), 20);
        assert_eq!(&list[..4], ["0", "1", "1.5", "2"]);
        assert_eq!(list[19], "10");
        assert_eq!(index_to_score(Tracker::Kitsu, 0, None).unwrap(), 0.0);
        assert_eq!(index_to_score(Tracker::Kitsu, 1, None).unwrap(), 1.0);
        assert_eq!(index_to_score(Tracker::Kitsu, 2, None).unwrap(), 1.5);
        assert_eq!(display_score(Tracker::Kitsu, 4.5, None).unwrap(), "4.5");
        assert_eq!(display_score(Tracker::Kitsu, 4.0, None).unwrap(), "4");
        assert_eq!(kitsu_api_score(0.0), None);
        assert_eq!(kitsu_api_score(4.5), s("9"));
    }

    #[test]
    fn one_decimal_formatting_rounds_half_to_even() {
        assert_eq!(format_up_to_one_decimal(0.25), "0.2");
        assert_eq!(format_up_to_one_decimal(0.35), "0.3");
        assert_eq!(format_up_to_one_decimal(1.0), "1");
        assert_eq!(format_up_to_one_decimal(-1.5), "-1.5");
        assert_eq!(format_up_to_one_decimal(-0.04), "0");
    }

    #[test]
    fn manga_updates_scores_cover_the_whole_range() {
        let list = score_list(Tracker::MangaUpdates, None).unwrap();

        assert_eq!(list.len(), 92);
        assert_eq!(&list[..3], ["-", "1.0", "1.1"]);
        assert_eq!(list[91], "10.0");
        assert_eq!(index_to_score(Tracker::MangaUpdates, 0, None).unwrap(), 0.0);
        assert_eq!(
            index_to_score(Tracker::MangaUpdates, 12, None).unwrap(),
            2.1
        );
        assert_eq!(
            index_to_score(Tracker::MangaUpdates, 92, None),
            Err(TrackError::UnknownScoreType)
        );
        assert_eq!(
            display_score(Tracker::MangaUpdates, 8.0, None).unwrap(),
            "8.0"
        );
    }

    #[test]
    fn integer_scores() {
        for tracker in [Tracker::MyAnimeList, Tracker::Shikimori, Tracker::Bangumi] {
            assert_eq!(score_list(tracker, None).unwrap().len(), 11);
            assert_eq!(index_to_score(tracker, 7, None).unwrap(), 7.0);
            assert_eq!(display_score(tracker, 7.9, None).unwrap(), "7");
        }
    }

    #[test]
    fn progress_only_trackers_have_no_scores() {
        for tracker in [Tracker::Komga, Tracker::Kavita, Tracker::Suwayomi] {
            assert!(score_list(tracker, None).unwrap().is_empty());
            assert_eq!(display_score(tracker, 5.0, None).unwrap(), "");
        }
    }

    #[test]
    fn ten_point_scores() {
        assert_eq!(ten_point_score(Tracker::AniList, 85.0), 8.5);
        assert_eq!(ten_point_score(Tracker::Kitsu, 8.5), 8.5);
    }
}
