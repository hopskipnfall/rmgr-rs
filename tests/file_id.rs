mod common;

use std::collections::HashSet;

use rmgr::compression::{deflate, inflate};
use rmgr::constants::{
    FORMAT_VERSION, GAME_FAMILY_WIDTH, GOOD_NAME_WIDTH, HEADER_SIZE, MAGIC, SMASH_64_FAMILY,
    V6_FORMAT_VERSION, V7_HEADER_SIZE,
};
use rmgr::file_id::{
    FILE_ID_WIDTH, FileId, format_file_id, generate_file_id, parse_file_id,
};
use rmgr::{ReplayError, SerializableReplay, parse_header, parse_replay, serialize_replay};

use common::{make_core_only_replay, make_replay, test_file_id};

const ID_STR: &str = "123e4567-e89b-42d3-a456-426614174000";

fn is_canonical_v4_uuid(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() != 36 {
        return false;
    }
    if b[8] != b'-' || b[13] != b'-' || b[18] != b'-' || b[23] != b'-' {
        return false;
    }
    if b[14] != b'4' {
        return false;
    }
    if !matches!(b[19], b'8' | b'9' | b'a' | b'b') {
        return false;
    }
    b.iter()
        .enumerate()
        .all(|(i, &c)| matches!(i, 8 | 13 | 18 | 23) || c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}

#[test]
fn generate_file_id_produces_unique_canonical_v4_uuids() {
    let mut seen = HashSet::new();
    for _ in 0..50 {
        let id = generate_file_id().unwrap();
        let s = format_file_id(id);
        assert!(is_canonical_v4_uuid(&s), "unexpected uuid format: {s}");
        assert!(seen.insert(id));
    }
}

#[test]
fn format_and_parse_file_id_round_trip_in_canonical_byte_order() {
    let id = parse_file_id(ID_STR).unwrap();
    assert_eq!(
        id.as_bytes(),
        &[
            0x12, 0x3e, 0x45, 0x67, 0xe8, 0x9b, 0x42, 0xd3, 0xa4, 0x56, 0x42, 0x66, 0x14, 0x17,
            0x40, 0x00,
        ]
    );
    assert_eq!(format_file_id(id), ID_STR);
    assert_eq!(id.to_string(), ID_STR);
    assert_eq!(parse_file_id(&ID_STR.to_uppercase()).unwrap(), id);
    assert_eq!(ID_STR.parse::<FileId>().unwrap(), id);
    assert_eq!(format_file_id(*id.as_bytes()), ID_STR);
}

#[test]
fn rejects_malformed_file_ids_and_wrong_slice_lengths() {
    assert!(matches!(
        parse_file_id("not-a-uuid"),
        Err(ReplayError::InvalidFileId(_))
    ));
    assert!(matches!(
        parse_file_id(&ID_STR.replace('-', "")),
        Err(ReplayError::InvalidFileId(_))
    ));
    assert!(matches!(
        parse_file_id(&ID_STR.replacen('0', "g", 1)),
        Err(ReplayError::InvalidFileId(_))
    ));
    assert!(matches!(
        FileId::from_slice(&[0u8; FILE_ID_WIDTH - 1]),
        Err(ReplayError::InvalidFileId(_))
    ));
}

#[test]
fn serializes_v7_header_with_file_id_at_0x88() {
    let bytes = serialize_replay(&make_replay()).unwrap();
    assert_eq!(bytes[4], FORMAT_VERSION);
    assert_eq!(FORMAT_VERSION, 7);
    let compressed_len = u32::from_le_bytes(bytes[0x84..0x88].try_into().unwrap()) as usize;
    assert_eq!(compressed_len, bytes.len() - V7_HEADER_SIZE);
    assert_eq!(
        FileId::from_slice(&bytes[0x88..0x98]).unwrap(),
        test_file_id()
    );

    let parsed = parse_replay(&bytes).unwrap();
    assert_eq!(parsed.header.version, 7);
    assert_eq!(parsed.header.file_id, Some(test_file_id()));
    assert_eq!(parsed.frames, make_replay().frames);
}

#[test]
fn parses_hand_assembled_v7_header_independently_of_serializer() {
    let v6_bytes = serialize_replay(&SerializableReplay {
        file_id: None,
        ..make_replay()
    })
    .unwrap();
    let comp_len = u32::from_le_bytes(v6_bytes[0x84..0x88].try_into().unwrap()) as usize;
    let event_bytes = inflate(&v6_bytes[HEADER_SIZE..HEADER_SIZE + comp_len]).unwrap();
    let compressed = deflate(&event_bytes).unwrap();

    let mut header = vec![0u8; V7_HEADER_SIZE];
    header[0..4].copy_from_slice(MAGIC);
    header[4] = 7;
    header[5..7].copy_from_slice(&3u16.to_le_bytes());
    header[0x08..0x08 + SMASH_64_FAMILY.len()].copy_from_slice(SMASH_64_FAMILY.as_bytes());
    let good_name = b"SmashRemix2.0.1";
    header[0x18..0x18 + good_name.len()].copy_from_slice(good_name);
    header[0x58..0x5c].copy_from_slice(b"test");
    header[0x78..0x80].copy_from_slice(&1_766_000_000_000u64.to_le_bytes());
    header[0x80..0x84].copy_from_slice(&(event_bytes.len() as u32).to_le_bytes());
    header[0x84..0x88].copy_from_slice(&(compressed.len() as u32).to_le_bytes());
    header[0x88..0x98].copy_from_slice(&[
        0xa1, 0xb2, 0xc3, 0xd4, 0xe5, 0xf6, 0x47, 0x08, 0x89, 0x9a, 0xab, 0xbc, 0xcd, 0xde, 0xef,
        0xf0,
    ]);

    let _ = (GAME_FAMILY_WIDTH, GOOD_NAME_WIDTH);
    // Test parse_header on header-only slice
    let hdr_only = parse_header(&header).unwrap();
    assert_eq!(hdr_only.version, 7);
    assert_eq!(
        hdr_only.file_id.map(format_file_id).as_deref(),
        Some("a1b2c3d4-e5f6-4708-899a-abbccddeeff0")
    );

    let mut file = header;
    file.extend_from_slice(&compressed);
    let parsed = parse_replay(&file).unwrap();
    assert_eq!(parsed.header, hdr_only);
    assert_eq!(parsed.header.good_name, "SmashRemix2.0.1");
    assert_eq!(parsed.header.client_name, "test");
}

#[test]
fn preserves_file_id_on_metadata_edits_and_supports_v6_when_none() {
    let original_v7 = serialize_replay(&make_replay()).unwrap();
    let parsed_v7 = parse_replay(&original_v7).unwrap();
    let mut edited = parsed_v7.to_serializable();
    edited.match_start.player_names[0] = "Renamed".to_string();
    let rewritten = parse_replay(&serialize_replay(&edited).unwrap()).unwrap();
    assert_eq!(rewritten.header.version, 7);
    assert_eq!(rewritten.header.file_id, Some(test_file_id()));
    assert_eq!(rewritten.match_start.player_names[0], "Renamed");

    // Unedited round-trip is byte-identical
    assert_eq!(
        serialize_replay(&parsed_v7.to_serializable()).unwrap(),
        original_v7
    );

    // Core-only with file_id
    let core_parsed = parse_replay(&serialize_replay(&make_core_only_replay()).unwrap()).unwrap();
    assert_eq!(core_parsed.header.file_id, Some(test_file_id()));
    assert_eq!(core_parsed.header.game_family, "");

    // file_id: None writes v6 and round-trips byte-identical
    let mut v6_src = make_replay();
    v6_src.file_id = None;
    let v6_bytes = serialize_replay(&v6_src).unwrap();
    assert_eq!(v6_bytes[4], V6_FORMAT_VERSION);
    let parsed_v6 = parse_replay(&v6_bytes).unwrap();
    assert_eq!(parsed_v6.header.version, 6);
    assert_eq!(parsed_v6.header.file_id, None);
    assert_eq!(
        serialize_replay(&parsed_v6.to_serializable()).unwrap(),
        v6_bytes
    );
}
