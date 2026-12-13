use time::format_description::well_known::Rfc3339;
use time::macros::format_description;
use time::{OffsetDateTime, UtcOffset};

use crate::TrackError;

const NANOS_PER_MILLI: i128 = 1_000_000;

/// Formats a timestamp in milliseconds as Kitsu expects it (UTC, `2024-01-31T23:59:58.123Z`).
/// Timestamps that are not positive mean "not set" and give `None`.
#[uniffi::export]
pub fn kitsu_date_from_millis(millis: i64) -> Result<Option<String>, TrackError> {
    if millis <= 0 {
        return Ok(None);
    }

    let invalid = || TrackError::InvalidDate {
        value: millis.to_string(),
    };
    OffsetDateTime::from_unix_timestamp_nanos(i128::from(millis) * NANOS_PER_MILLI)
        .map_err(|_| invalid())?
        .to_offset(UtcOffset::UTC)
        .format(format_description!(
            "[year]-[month]-[day]T[hour]:[minute]:[second].[subsecond digits:3]Z"
        ))
        .map(Some)
        .map_err(|_| invalid())
}

/// Parses a date sent by Kitsu into milliseconds; an absent date gives `0`.
#[uniffi::export]
pub fn kitsu_date_to_millis(date: Option<String>) -> Result<i64, TrackError> {
    let Some(date) = date else {
        return Ok(0);
    };

    let invalid = || TrackError::InvalidDate {
        value: date.clone(),
    };
    let parsed = OffsetDateTime::parse(&date, &Rfc3339).map_err(|_| invalid())?;
    i64::try_from(parsed.unix_timestamp_nanos() / NANOS_PER_MILLI).map_err(|_| invalid())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_in_utc_with_milliseconds() {
        assert_eq!(
            kitsu_date_from_millis(1_706_745_598_123)
                .unwrap()
                .as_deref(),
            Some("2024-01-31T23:59:58.123Z")
        );
        assert_eq!(
            kitsu_date_from_millis(1_000).unwrap().as_deref(),
            Some("1970-01-01T00:00:01.000Z")
        );
    }

    #[test]
    fn unset_dates_are_not_formatted() {
        assert_eq!(kitsu_date_from_millis(0).unwrap(), None);
        assert_eq!(kitsu_date_from_millis(-5).unwrap(), None);
    }

    #[test]
    fn unrepresentable_dates_are_rejected() {
        assert!(kitsu_date_from_millis(i64::MAX).is_err());
    }

    #[test]
    fn parses_what_it_formats() {
        let millis = 1_706_745_598_123;
        let text = kitsu_date_from_millis(millis).unwrap();

        assert_eq!(kitsu_date_to_millis(text).unwrap(), millis);
    }

    #[test]
    fn parses_kitsu_timestamps() {
        assert_eq!(
            kitsu_date_to_millis(Some("2024-01-31T23:59:58.123Z".to_owned())).unwrap(),
            1_706_745_598_123
        );
        assert_eq!(
            kitsu_date_to_millis(Some("2024-01-31T23:59:58Z".to_owned())).unwrap(),
            1_706_745_598_000
        );
    }

    #[test]
    fn absent_dates_are_zero() {
        assert_eq!(kitsu_date_to_millis(None).unwrap(), 0);
    }

    #[test]
    fn invalid_dates_are_rejected() {
        assert_eq!(
            kitsu_date_to_millis(Some("yesterday".to_owned())),
            Err(TrackError::InvalidDate {
                value: "yesterday".to_owned()
            })
        );
    }
}
