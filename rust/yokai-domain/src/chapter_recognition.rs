//! Chapter number recognition from a chapter name.
//!
//! `-R>` in the examples below means "regex conversion".

use std::sync::LazyLock;

use regex::{Captures, Regex};

const NUMBER_PATTERN: &str = r"([0-9]+)(\.[0-9]+)?(\.?[a-z]+)?";

/// All cases with `Ch.xx`.
/// `Mokushiroku Alice Vol.1 Ch. 4: Misrepresentation -R> 4`
static BASIC: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!(r"ch\. *{NUMBER_PATTERN}")).expect("valid regex"));

/// `Bleach 567: Down With Snowwhite -R> 567`
static NUMBER: LazyLock<Regex> = LazyLock::new(|| Regex::new(NUMBER_PATTERN).expect("valid regex"));

/// Removes unwanted tags.
/// `Prison School 12 v.1 vol004 version1243 volume64 -R> Prison School 12`
static UNWANTED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b(?:v|ver|vol|version|volume|season|s)[^a-z]?[0-9]+").expect("valid regex")
});

/// Removes whitespace in front of special markers.
/// `One Piece 12 special -R> One Piece 12special`
static UNWANTED_WHITESPACE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\s(?:extra|special|omake)").expect("valid regex"));

/// Parses the chapter number of `chapter_name`.
///
/// `known_number` is returned untouched when it is already valid (`-2` or greater than `-1`).
/// Returns `-1.0` when no number can be found and `known_number` is absent.
#[uniffi::export]
pub fn parse_chapter_number(
    chapter_name: &str,
    manga_title: &str,
    known_number: Option<f32>,
) -> f32 {
    if let Some(number) = known_number
        && (number == -2.0 || number > -1.0)
    {
        return number;
    }

    let lowered = chapter_name.to_lowercase();
    let without_title = lowered.replace(&manga_title.to_lowercase(), "");
    let normalized = without_title.trim().replace([',', '-'], ".");
    let clean_name = strip_whitespace_before_markers(&normalized);

    let mut matches = NUMBER.captures_iter(&clean_name);
    let Some(first) = matches.next() else {
        return known_number.unwrap_or(-1.0);
    };

    if matches.next().is_some() {
        let name = UNWANTED.replace_all(&clean_name, "");
        if let Some(found) = BASIC.captures(&name).or_else(|| NUMBER.captures(&name)) {
            return number_from_match(&found);
        }
    }

    number_from_match(&first)
}

/// Removes the single whitespace character preceding `extra`, `special` or `omake`,
/// keeping the marker itself.
fn strip_whitespace_before_markers(name: &str) -> String {
    let mut result = String::with_capacity(name.len());
    let mut last_end = 0;
    for found in UNWANTED_WHITESPACE.find_iter(name) {
        result.push_str(&name[last_end..found.start()]);
        let marker_start = found.start()
            + name[found.start()..]
                .chars()
                .next()
                .map_or(0, char::len_utf8);
        result.push_str(&name[marker_start..found.end()]);
        last_end = found.end();
    }
    result.push_str(&name[last_end..]);
    result
}

fn number_from_match(found: &Captures<'_>) -> f32 {
    let initial: f32 = found[1].parse().unwrap_or(0.0);
    let decimal = found.get(2).map(|m| m.as_str());
    let alpha = found.get(3).map(|m| m.as_str());
    initial + decimal_part(decimal, alpha)
}

fn decimal_part(decimal: Option<&str>, alpha: Option<&str>) -> f32 {
    if let Some(decimal) = decimal.filter(|d| !d.is_empty()) {
        return decimal.parse().unwrap_or(0.0);
    }

    if let Some(alpha) = alpha.filter(|a| !a.is_empty()) {
        if alpha.contains("extra") {
            return 0.99;
        }
        if alpha.contains("omake") {
            return 0.98;
        }
        if alpha.contains("special") {
            return 0.97;
        }

        let mut letters = alpha.trim_start_matches('.').chars();
        if let (Some(letter), None) = (letters.next(), letters.next()) {
            return alpha_postfix(letter);
        }
    }

    0.0
}

/// `x.a -> x.1`, `x.b -> x.2`, ...
fn alpha_postfix(letter: char) -> f32 {
    let number = u32::from(letter).wrapping_sub(u32::from('a') - 1);
    if number >= 10 {
        0.0
    } else {
        number as f32 / 10.0
    }
}

#[cfg(test)]
mod tests {
    use super::parse_chapter_number;

    fn assert_chapter(manga_title: &str, name: &str, expected: f32) {
        assert_eq!(
            parse_chapter_number(name, manga_title, None),
            expected,
            "{name:?}"
        );
    }

    #[test]
    fn basic_ch_prefix() {
        assert_chapter(
            "Mokushiroku Alice",
            "Mokushiroku Alice Vol.1 Ch.4: Misrepresentation",
            4.0,
        );
    }

    #[test]
    fn basic_ch_prefix_with_space_after_period() {
        assert_chapter(
            "Mokushiroku Alice",
            "Mokushiroku Alice Vol. 1 Ch. 4: Misrepresentation",
            4.0,
        );
    }

    #[test]
    fn basic_ch_prefix_with_decimal() {
        let title = "Mokushiroku Alice";
        assert_chapter(
            title,
            "Mokushiroku Alice Vol.1 Ch.4.1: Misrepresentation",
            4.1,
        );
        assert_chapter(
            title,
            "Mokushiroku Alice Vol.1 Ch.4.4: Misrepresentation",
            4.4,
        );
    }

    #[test]
    fn basic_ch_prefix_with_alpha_postfix() {
        let title = "Mokushiroku Alice";
        assert_chapter(
            title,
            "Mokushiroku Alice Vol.1 Ch.4.a: Misrepresentation",
            4.1,
        );
        assert_chapter(
            title,
            "Mokushiroku Alice Vol.1 Ch.4.b: Misrepresentation",
            4.2,
        );
        assert_chapter(
            title,
            "Mokushiroku Alice Vol.1 Ch.4.extra: Misrepresentation",
            4.99,
        );
    }

    #[test]
    fn name_containing_one_number() {
        assert_chapter("Bleach", "Bleach 567 Down With Snowwhite", 567.0);
    }

    #[test]
    fn name_containing_one_number_and_decimal() {
        assert_chapter("Bleach", "Bleach 567.1 Down With Snowwhite", 567.1);
        assert_chapter("Bleach", "Bleach 567.4 Down With Snowwhite", 567.4);
    }

    #[test]
    fn name_containing_one_number_and_alpha() {
        assert_chapter("Bleach", "Bleach 567.a Down With Snowwhite", 567.1);
        assert_chapter("Bleach", "Bleach 567.b Down With Snowwhite", 567.2);
        assert_chapter("Bleach", "Bleach 567.extra Down With Snowwhite", 567.99);
    }

    #[test]
    fn chapter_containing_manga_title_and_number() {
        assert_chapter("Solanin", "Solanin 028 Vol. 2", 28.0);
    }

    #[test]
    fn chapter_containing_manga_title_and_number_decimal() {
        assert_chapter("Solanin", "Solanin 028.1 Vol. 2", 28.1);
        assert_chapter("Solanin", "Solanin 028.4 Vol. 2", 28.4);
    }

    #[test]
    fn chapter_containing_manga_title_and_number_alpha() {
        assert_chapter("Solanin", "Solanin 028.a Vol. 2", 28.1);
        assert_chapter("Solanin", "Solanin 028.b Vol. 2", 28.2);
        assert_chapter("Solanin", "Solanin 028.extra Vol. 2", 28.99);
    }

    #[test]
    fn extreme_case() {
        assert_chapter("Onepunch-Man", "Onepunch-Man Punch Ver002 028", 28.0);
    }

    #[test]
    fn extreme_case_with_decimal() {
        assert_chapter("Onepunch-Man", "Onepunch-Man Punch Ver002 028.1", 28.1);
        assert_chapter("Onepunch-Man", "Onepunch-Man Punch Ver002 028.4", 28.4);
    }

    #[test]
    fn extreme_case_with_alpha() {
        assert_chapter("Onepunch-Man", "Onepunch-Man Punch Ver002 028.a", 28.1);
        assert_chapter("Onepunch-Man", "Onepunch-Man Punch Ver002 028.b", 28.2);
        assert_chapter("Onepunch-Man", "Onepunch-Man Punch Ver002 028.extra", 28.99);
    }

    #[test]
    fn chapter_containing_dot_v2() {
        assert_chapter("random", "Vol.1 Ch.5v.2: Alones", 5.0);
    }

    #[test]
    fn number_in_manga_title() {
        assert_chapter("Ayame 14", "Ayame 14 1 - The summer of 14", 1.0);
    }

    #[test]
    fn space_between_ch_x() {
        assert_chapter(
            "Mokushiroku Alice",
            "Mokushiroku Alice Vol.1 Ch. 4: Misrepresentation",
            4.0,
        );
    }

    #[test]
    fn chapter_title_with_ch_substring() {
        assert_chapter(
            "Ayame 14",
            "Vol.1 Ch.1: March 25 (First Day Cohabiting)",
            1.0,
        );
    }

    #[test]
    fn chapter_containing_multiple_zeros() {
        assert_chapter("random", "Vol.001 Ch.003: Kaguya Doesn't Know Much", 3.0);
    }

    #[test]
    fn chapter_with_version_before_number() {
        assert_chapter(
            "Onepunch-Man",
            "Onepunch-Man Punch Ver002 086 : Creeping Darkness [3]",
            86.0,
        );
    }

    #[test]
    fn version_attached_to_chapter_number() {
        assert_chapter(
            "Ansatsu Kyoushitsu",
            "Ansatsu Kyoushitsu 011v002: Assembly Time",
            11.0,
        );
    }

    /// The chapter title contains the chapter, but it is not the actual chapter number.
    #[test]
    fn number_after_manga_title_with_chapter_in_chapter_title() {
        assert_chapter("Tokyo ESP", "Tokyo ESP 027: Part 002: Chapter 001", 27.0);
    }

    /// The chapter title contains an unwanted tag followed by the chapter number.
    #[test]
    fn number_after_unwanted_tag() {
        assert_chapter("One-punch Man", "Mag Version 195.5", 195.5);
    }

    #[test]
    fn unparseable_chapter() {
        assert_chapter("random", "Foo", -1.0);
    }

    #[test]
    fn chapter_with_time_in_title() {
        assert_chapter("random", "Fairy Tail 404: 00:00", 404.0);
    }

    #[test]
    fn chapter_with_alpha_without_dot() {
        assert_chapter("random", "Asu No Yoichi 19a", 19.1);
    }

    #[test]
    fn chapter_title_containing_extra_and_vol() {
        assert_chapter("Fairy Tail", "Fairy Tail 404.extravol002", 404.99);
        assert_chapter("Fairy Tail", "Fairy Tail 404 extravol002", 404.99);
    }

    #[test]
    fn chapter_title_containing_omake_and_vol() {
        assert_chapter("Fairy Tail", "Fairy Tail 404.omakevol002", 404.98);
        assert_chapter("Fairy Tail", "Fairy Tail 404 omakevol002", 404.98);
    }

    #[test]
    fn chapter_title_containing_special_and_vol() {
        assert_chapter("Fairy Tail", "Fairy Tail 404.specialvol002", 404.97);
        assert_chapter("Fairy Tail", "Fairy Tail 404 specialvol002", 404.97);
    }

    #[test]
    fn chapter_title_containing_commas() {
        assert_chapter("One Piece", "One Piece 300,a", 300.1);
        assert_chapter("One Piece", "One Piece Ch,123,extra", 123.99);
        assert_chapter(
            "One Piece",
            "One Piece the sunny, goes swimming 024,005",
            24.005,
        );
    }

    #[test]
    fn chapter_title_containing_hyphens() {
        assert_chapter("Solo Leveling", "ch 122-a", 122.1);
        assert_chapter("Solo Leveling", "Solo Leveling Ch.123-extra", 123.99);
        assert_chapter("Solo Leveling", "Solo Leveling, 024-005", 24.005);
        assert_chapter("Solo Leveling", "Ch.191-200 Read Online", 191.200);
    }

    #[test]
    fn chapters_containing_season() {
        assert_chapter("D.I.C.E", "D.I.C.E[Season 001] Ep. 007", 7.0);
    }

    #[test]
    fn chapters_in_format_sx_chapter_xx() {
        assert_chapter("The Gamer", "S3 - Chapter 20", 20.0);
    }

    #[test]
    fn chapters_ending_with_s() {
        assert_chapter("One Outs", "One Outs 001", 1.0);
    }

    #[test]
    fn chapters_containing_ordinals() {
        let title = "The Sister of the Woods with a Thousand Young";
        assert_chapter(title, "The 1st Night", 1.0);
        assert_chapter(title, "The 2nd Night", 2.0);
        assert_chapter(title, "The 3rd Night", 3.0);
        assert_chapter(title, "The 4th Night", 4.0);
    }

    #[test]
    fn known_valid_number_is_returned_untouched() {
        assert_eq!(parse_chapter_number("Foo 12", "Foo", Some(7.5)), 7.5);
        assert_eq!(parse_chapter_number("Foo 12", "Foo", Some(-2.0)), -2.0);
    }

    #[test]
    fn known_invalid_number_is_the_fallback() {
        assert_eq!(parse_chapter_number("Foo", "Foo", Some(-1.0)), -1.0);
        assert_eq!(parse_chapter_number("Foo 12", "Foo", Some(-1.0)), 12.0);
    }
}
