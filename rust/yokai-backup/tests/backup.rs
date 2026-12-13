use std::io::{Read, Write};

use flate2::Compression;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use yokai_backup::{
    Backup, BackupCategory, BackupChapter, BackupError, BackupHistory, BackupManga,
    BackupPreference, BackupSource, BackupSourcePreferences, BackupTracking, PreferenceValue,
    decode_backup, encode_backup, is_backup_filename,
};

const INT_PREFERENCE: &str = "eu.kanade.tachiyomi.data.backup.models.IntPreferenceValue";

fn manga(url: &str) -> BackupManga {
    BackupManga {
        source: 2_499_283_573_021_220_255,
        url: url.to_owned(),
        title: "Title".to_owned(),
        artist: Some("Artist".to_owned()),
        author: None,
        description: Some("Description".to_owned()),
        genre: vec!["Action".to_owned(), "Drama".to_owned()],
        status: 2,
        thumbnail_url: Some("https://example.org/cover.png".to_owned()),
        date_added: 1_700_000_000_000,
        viewer: 3,
        chapters: vec![BackupChapter {
            url: "/chapter/1".to_owned(),
            name: "Chapter 1".to_owned(),
            scanlator: Some("Group".to_owned()),
            read: true,
            bookmark: false,
            last_page_read: 12,
            date_fetch: 1,
            date_upload: 2,
            chapter_number: 1.5,
            source_order: 4,
            memo: vec![1, 2, 3],
            pages_left: 7,
        }],
        categories: vec![0, 1, 300],
        tracking: vec![BackupTracking {
            sync_id: 2,
            library_id: 99,
            media_id: 123_456_789_012,
            tracking_url: "https://anilist.co/manga/1".to_owned(),
            title: "Tracked".to_owned(),
            last_chapter_read: 10.5,
            total_chapters: 100,
            score: 85.0,
            status: 1,
            started_reading_date: 5,
            finished_reading_date: 6,
        }],
        favorite: false,
        chapter_flags: 9,
        viewer_flags: Some(-1),
        history: vec![BackupHistory {
            url: "/chapter/1".to_owned(),
            last_read: 1_700_000_001_000,
            read_duration: 42,
        }],
        update_strategy: 1,
        excluded_scanlators: vec!["Bad Group".to_owned()],
        memo: vec![9, 8, 7],
        custom_status: 3,
        custom_title: Some("Custom".to_owned()),
        custom_artist: None,
        custom_author: Some("Custom Author".to_owned()),
        custom_description: None,
        custom_genre: vec!["Custom Genre".to_owned()],
    }
}

fn full_backup() -> Backup {
    Backup {
        backup_manga: vec![manga("/manga/1"), manga("/manga/2")],
        backup_categories: vec![
            BackupCategory {
                name: "Reading".to_owned(),
                order: 1,
                flags: 4,
                manga_sort: Some(97),
            },
            BackupCategory {
                name: "Other".to_owned(),
                order: 2,
                flags: 0,
                manga_sort: None,
            },
        ],
        backup_sources: vec![BackupSource {
            name: "Source".to_owned(),
            source_id: -5,
        }],
        backup_preferences: vec![
            pref("int", PreferenceValue::Int { value: -7 }),
            pref("long", PreferenceValue::Long { value: i64::MIN }),
            pref("float", PreferenceValue::Float { value: 0.25 }),
            pref(
                "string",
                PreferenceValue::String {
                    value: "text".to_owned(),
                },
            ),
            pref("bool", PreferenceValue::Boolean { value: false }),
            pref(
                "set",
                PreferenceValue::StringSet {
                    value: vec!["b".to_owned(), "a".to_owned()],
                },
            ),
        ],
        backup_source_preferences: vec![BackupSourcePreferences {
            source_key: "source_1".to_owned(),
            prefs: vec![pref("nested", PreferenceValue::Boolean { value: true })],
        }],
    }
}

fn pref(key: &str, value: PreferenceValue) -> BackupPreference {
    BackupPreference {
        key: key.to_owned(),
        value,
    }
}

fn gunzip(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    GzDecoder::new(data).read_to_end(&mut out).unwrap();
    out
}

fn gzip(data: &[u8]) -> Vec<u8> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(data).unwrap();
    encoder.finish().unwrap()
}

/// Hand-written protobuf, independent from the crate's own encoder.
mod raw {
    pub fn varint(mut value: u64) -> Vec<u8> {
        let mut out = Vec::new();
        loop {
            let byte = (value & 0x7f) as u8;
            value >>= 7;
            if value == 0 {
                out.push(byte);
                return out;
            }
            out.push(byte | 0x80);
        }
    }

    pub fn key(tag: u64, wire_type: u64) -> Vec<u8> {
        varint(tag << 3 | wire_type)
    }

    pub fn int(tag: u64, value: u64) -> Vec<u8> {
        [key(tag, 0), varint(value)].concat()
    }

    pub fn bytes(tag: u64, value: &[u8]) -> Vec<u8> {
        [key(tag, 2), varint(value.len() as u64), value.to_vec()].concat()
    }

    pub fn string(tag: u64, value: &str) -> Vec<u8> {
        bytes(tag, value.as_bytes())
    }

    pub fn backup_with_manga(manga: &[u8]) -> Vec<u8> {
        bytes(1, manga)
    }
}

#[test]
fn round_trips_every_field() {
    let backup = full_backup();

    let decoded = decode_backup(encode_backup(backup.clone()).unwrap()).unwrap();

    assert_eq!(decoded, backup);
}

#[test]
fn encoded_backup_is_gzip_compressed() {
    let encoded = encode_backup(full_backup()).unwrap();

    assert_eq!(&encoded[..2], &[0x1f, 0x8b]);
    assert_eq!(decode_backup(gunzip(&encoded)).unwrap(), full_backup());
}

#[test]
fn decodes_uncompressed_backups() {
    let plain = raw::backup_with_manga(&[raw::int(1, 5), raw::string(2, "/m")].concat());

    let backup = decode_backup(plain).unwrap();

    assert_eq!(backup.backup_manga[0].source, 5);
    assert_eq!(backup.backup_manga[0].url, "/m");
}

#[test]
fn absent_favorite_defaults_to_true() {
    let plain = raw::backup_with_manga(&[raw::int(1, 5), raw::string(2, "/m")].concat());

    assert!(decode_backup(plain).unwrap().backup_manga[0].favorite);
}

#[test]
fn explicit_false_favorite_is_kept() {
    let manga = [raw::int(1, 5), raw::string(2, "/m"), raw::int(100, 0)].concat();

    assert!(
        !decode_backup(raw::backup_with_manga(&manga))
            .unwrap()
            .backup_manga[0]
            .favorite
    );
}

#[test]
fn favorite_is_always_written() {
    let mut backup = full_backup();
    backup.backup_manga.truncate(1);
    backup.backup_manga[0].favorite = false;

    let encoded = gunzip(&encode_backup(backup).unwrap());

    // field 100, varint, value 0
    let explicit_false = [raw::key(100, 0), vec![0]].concat();
    assert!(
        encoded
            .windows(explicit_false.len())
            .any(|w| w == explicit_false)
    );
}

#[test]
fn fields_without_a_kotlin_default_are_always_written() {
    let backup = Backup {
        backup_manga: vec![BackupManga {
            url: String::new(),
            source: 0,
            ..manga("")
        }],
        ..Backup::default()
    };

    let encoded = gunzip(&encode_backup(backup).unwrap());

    // source (1) and url (2) both present although zero / empty
    let source = [raw::key(1, 0), vec![0]].concat();
    let url = [raw::key(2, 2), vec![0]].concat();
    assert!(encoded.windows(source.len()).any(|w| w == source));
    assert!(encoded.windows(url.len()).any(|w| w == url));
}

#[test]
fn manga_categories_are_not_packed() {
    let mut backup = full_backup();
    backup.backup_manga.truncate(1);
    backup.backup_manga[0].categories = vec![1, 2];

    let encoded = gunzip(&encode_backup(backup).unwrap());

    let unpacked = [raw::int(17, 1), raw::int(17, 2)].concat();
    assert!(encoded.windows(unpacked.len()).any(|w| w == unpacked));
}

#[test]
fn decodes_packed_categories() {
    let manga = [
        raw::int(1, 5),
        raw::string(2, "/m"),
        raw::bytes(17, &[1, 2, 3]),
    ]
    .concat();

    let backup = decode_backup(raw::backup_with_manga(&manga)).unwrap();

    assert_eq!(backup.backup_manga[0].categories, vec![1, 2, 3]);
}

#[test]
fn tracking_prefers_the_deprecated_media_id_when_present() {
    let tracking = [
        raw::int(1, 2),
        raw::int(2, 9),
        raw::int(3, 77),
        raw::int(100, 88),
    ]
    .concat();
    let manga = [
        raw::int(1, 5),
        raw::string(2, "/m"),
        raw::bytes(18, &tracking),
    ]
    .concat();

    let backup = decode_backup(raw::backup_with_manga(&manga)).unwrap();

    assert_eq!(backup.backup_manga[0].tracking[0].media_id, 77);
}

#[test]
fn tracking_uses_the_current_media_id_otherwise() {
    let tracking = [raw::int(1, 2), raw::int(2, 9), raw::int(100, 88)].concat();
    let manga = [
        raw::int(1, 5),
        raw::string(2, "/m"),
        raw::bytes(18, &tracking),
    ]
    .concat();

    let backup = decode_backup(raw::backup_with_manga(&manga)).unwrap();

    assert_eq!(backup.backup_manga[0].tracking[0].media_id, 88);
}

#[test]
fn legacy_history_comes_before_current_history() {
    // BrokenBackupHistory numbers its fields from 0: url = 0, lastRead = 1, readDuration = 2
    let legacy = [raw::string(0, "/old"), raw::int(1, 1000), raw::int(2, 30)].concat();
    let current = [raw::string(1, "/new"), raw::int(2, 2000), raw::int(3, 60)].concat();
    let manga = [
        raw::int(1, 5),
        raw::string(2, "/m"),
        raw::bytes(102, &legacy),
        raw::bytes(104, &current),
    ]
    .concat();

    let history = decode_backup(raw::backup_with_manga(&manga))
        .unwrap()
        .backup_manga[0]
        .history
        .clone();

    assert_eq!(
        history,
        vec![
            BackupHistory {
                url: "/old".to_owned(),
                last_read: 1000,
                read_duration: 30
            },
            BackupHistory {
                url: "/new".to_owned(),
                last_read: 2000,
                read_duration: 60
            },
        ]
    );
}

#[test]
fn decodes_polymorphic_preferences() {
    let value = [
        raw::string(1, INT_PREFERENCE),
        raw::bytes(2, &raw::int(1, 42)),
    ]
    .concat();
    let preference = [raw::string(1, "key"), raw::bytes(2, &value)].concat();
    let plain = [
        raw::backup_with_manga(&[raw::int(1, 5), raw::string(2, "/m")].concat()),
        raw::bytes(104, &preference),
    ]
    .concat();

    let backup = decode_backup(plain).unwrap();

    assert_eq!(
        backup.backup_preferences,
        vec![pref("key", PreferenceValue::Int { value: 42 })]
    );
}

#[test]
fn unknown_preference_type_is_rejected() {
    let value = [raw::string(1, "some.Unknown"), raw::bytes(2, &[])].concat();
    let preference = [raw::string(1, "key"), raw::bytes(2, &value)].concat();

    let error = decode_backup(raw::bytes(104, &preference)).unwrap_err();

    assert!(matches!(error, BackupError::UnknownPreferenceType { name } if name == "some.Unknown"));
}

#[test]
fn empty_input_is_rejected() {
    assert!(matches!(decode_backup(Vec::new()), Err(BackupError::Empty)));
}

#[test]
fn empty_backup_is_not_encoded() {
    assert!(matches!(
        encode_backup(Backup::default()),
        Err(BackupError::Empty)
    ));
}

#[test]
fn truncated_input_is_rejected() {
    let encoded = encode_backup(full_backup()).unwrap();

    assert!(decode_backup(encoded[..encoded.len() / 2].to_vec()).is_err());
}

#[test]
fn garbage_is_rejected() {
    assert!(decode_backup(vec![0xff; 32]).is_err());
}

#[test]
fn decompression_bombs_are_rejected() {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::best());
    let chunk = vec![0u8; 1024 * 1024];
    for _ in 0..257 {
        encoder.write_all(&chunk).unwrap();
    }

    assert!(matches!(
        decode_backup(encoder.finish().unwrap()),
        Err(BackupError::TooLarge)
    ));
}

#[test]
fn gzip_helper_matches_codec() {
    let plain = raw::backup_with_manga(&[raw::int(1, 5), raw::string(2, "/m")].concat());

    assert_eq!(
        decode_backup(gzip(&plain)).unwrap(),
        decode_backup(plain).unwrap()
    );
}

#[test]
fn recognises_backup_file_names() {
    let id = "eu.kanade.tachiyomi.yokai";

    for name in [
        "eu.kanade.tachiyomi.yokai_2024-01-31_23-59.tachibk",
        "tachiyomi_2024-01-31_23-59.tachibk",
        "_2024-1-3_9-5.proto.gz",
        "eu.kanade.tachiyomi.yokai_2024-01-31_23-59.proto.gz",
    ] {
        assert!(is_backup_filename(id, name), "{name}");
    }

    for name in [
        "eu.kanade.tachiyomi.yokai_2024-01-31_23-59.tachibk.tmp",
        "other.app_2024-01-31_23-59.tachibk",
        "eu_kanade_tachiyomi_yokai_2024-01-31_23-59.tachibk",
        "eu.kanade.tachiyomi.yokai_2024-01-31.tachibk",
        "backup.tachibk",
        "x_eu.kanade.tachiyomi.yokai_2024-01-31_23-59.tachibk",
    ] {
        assert!(!is_backup_filename(id, name), "{name}");
    }
}
