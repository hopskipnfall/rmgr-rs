//! Binary `.rmgr` parser supporting container versions 5-7 and `smash64` family versions 1-7.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{ErrorKind, Read};

use flate2::read::ZlibDecoder;

use crate::binary::BinaryReader;
use crate::compression::inflate_exact;
use crate::constants::{
    EventCode, RemixSettingsKind, SaveDataKind, CLIENT_NAME_WIDTH, FORMAT_VERSION,
    GAME_FAMILY_WIDTH, GOOD_NAME_WIDTH, HEADER_SIZE, ITEM_UPDATE_SIZE_FAMILY_V7,
    ITEM_UPDATE_SIZE_WITHOUT_SCALE, MAGIC, MATCH_SETTINGS_SIZE_FAMILY_V1,
    MATCH_SETTINGS_SIZE_FAMILY_V2, MATCH_SETTINGS_SIZE_FAMILY_V3, MATCH_SETTINGS_SIZE_FAMILY_V5,
    MATCH_SETTINGS_SIZE_FAMILY_V6, MIN_READABLE_FORMAT_VERSION, PLAYER_NAME_WIDTH, PLUGIN_ID_WIDTH,
    REMIX_SETTINGS_CHUNK_ELEMENTS, REMIX_SETTINGS_SIZE, ROM_PATCH_ID_WIDTH, ROM_PATCH_PARAM_WIDTH,
    ROM_PATCH_SIZE, SAVE_DATA_CHUNK_BYTES, SAVE_DATA_SIZE, SESSION_SETTINGS_SIZE,
    SESSION_SETTINGS_SIZE_FAMILY_V7, SMASH_64_FAMILY, STATE_FRAME_SIZE_SCHEMA_1, V5_HEADER_SIZE,
    V7_HEADER_SIZE,
};
use crate::error::ReplayError;
use crate::file_id::{FileId, FILE_ID_WIDTH};
use crate::types::{
    CheatCode, Frame, FramePortData, GameEndReason, HandicapMode, InputFrame, ItemUpdate, MatchEnd,
    MatchMetadata, MatchResult, MatchSettings, MatchStart, PauseFrame, PauseSpan, PausedFrame,
    PortIndex, RemixGameplaySettings, RemixSettingsData, RemixStageSettings, Replay, ReplayHeader,
    RomPatch, SaveDataGroup, SessionSettings, SlotType, StateFrame, PORT_COUNT,
};

/// Parses only the fixed-size `.rmgr` header (108 bytes for v5, 136 for v6, 152 for v7)
/// without decompressing the event stream.
pub fn parse_header(data: &[u8]) -> Result<ReplayHeader, ReplayError> {
    if data.len() < 5 {
        return Err(ReplayError::Truncated(format!(
            "expected at least 5 bytes for magic and version, got {}",
            data.len()
        )));
    }

    let magic: [u8; 4] = [data[0], data[1], data[2], data[3]];
    if &magic != MAGIC {
        return Err(ReplayError::BadMagic(magic));
    }

    let version = data[4];
    if !(MIN_READABLE_FORMAT_VERSION..=FORMAT_VERSION).contains(&version) {
        return Err(ReplayError::UnsupportedVersion(version));
    }

    let expected_header_size = match version {
        5 => V5_HEADER_SIZE,
        6 => HEADER_SIZE,
        7 => V7_HEADER_SIZE,
        _ => unreachable!(),
    };

    if data.len() < expected_header_size {
        return Err(ReplayError::Truncated(format!(
            "format version {version} requires a {expected_header_size}-byte header, got {}",
            data.len()
        )));
    }

    let mut reader = BinaryReader::new(&data[..expected_header_size]);
    reader.skip(5)?; // magic (4) + version (1)

    if version == 5 {
        reader.skip(3)?; // reserved
        let game_family = reader.read_fixed_string(GAME_FAMILY_WIDTH)?;
        let good_name = reader.read_fixed_string(GOOD_NAME_WIDTH)?;
        let recorder_schema_version = Some(reader.read_u32()?);
        let recorded_at_epoch_millis = reader.read_u64()?;
        let uncompressed_length = reader.read_u32()?;
        let compressed_length = reader.read_u32()?;

        return Ok(ReplayHeader {
            version,
            file_id: None,
            family_version: 0,
            game_family,
            good_name,
            client_name: String::new(),
            recorder_schema_version,
            recorded_at_epoch_millis,
            uncompressed_length,
            compressed_length,
        });
    }

    let family_version = reader.read_u16()?;
    reader.skip(1)?; // reserved
    let game_family = reader.read_fixed_string(GAME_FAMILY_WIDTH)?;
    let good_name = reader.read_fixed_string(GOOD_NAME_WIDTH)?;
    let client_name = reader.read_fixed_string(CLIENT_NAME_WIDTH)?;
    let recorded_at_epoch_millis = reader.read_u64()?;
    let uncompressed_length = reader.read_u32()?;
    let compressed_length = reader.read_u32()?;
    let file_id = if version >= 7 {
        Some(FileId::from_bytes(reader.read_array::<FILE_ID_WIDTH>()?))
    } else {
        None
    };

    Ok(ReplayHeader {
        version,
        file_id,
        family_version,
        game_family,
        good_name,
        client_name,
        recorder_schema_version: None,
        recorded_at_epoch_millis,
        uncompressed_length,
        compressed_length,
    })
}

/// Reads and parses only the fixed-size `.rmgr` header (108 bytes for v5, 136 for v6,
/// 152 for v7) from a [`Read`] source without decompressing or reading the event stream.
///
/// On success, `reader` is left positioned at the first byte of the compressed event stream.
pub fn parse_header_from_reader<R: Read>(mut reader: R) -> Result<ReplayHeader, ReplayError> {
    let mut buf = [0u8; V7_HEADER_SIZE];
    read_exact_raw(&mut reader, &mut buf[..5], "magic and version (5 bytes)")?;

    let magic = [buf[0], buf[1], buf[2], buf[3]];
    if &magic != MAGIC {
        return Err(ReplayError::BadMagic(magic));
    }

    let version = buf[4];
    if !(MIN_READABLE_FORMAT_VERSION..=FORMAT_VERSION).contains(&version) {
        return Err(ReplayError::UnsupportedVersion(version));
    }

    let expected_header_size = match version {
        5 => V5_HEADER_SIZE,
        6 => HEADER_SIZE,
        7 => V7_HEADER_SIZE,
        _ => unreachable!(),
    };

    read_exact_raw(
        &mut reader,
        &mut buf[5..expected_header_size],
        &format!("format version {version} header ({expected_header_size} bytes)"),
    )?;
    parse_header(&buf[..expected_header_size])
}

/// Parses the `.rmgr` header and match preamble (`MatchStart`, `SessionSettings`,
/// initial `CheatCode`s, initial `SaveData`, `RomPatch`es, `MatchSettings`, and
/// `RemixSettings`), stopping decompression before the first frame event.
///
/// Because decompression stops at the first frame event, `RomPatch` events must
/// appear before frame events (as required by `docs/RMGR_SPEC.md` §4.7).
///
/// Use this (or [`parse_match_metadata_from_reader`]) when indexing or filtering
/// large directories of replays by player, stage, character, or match settings
/// without inflating the full frame stream.
pub fn parse_match_metadata(data: &[u8]) -> Result<MatchMetadata, ReplayError> {
    parse_match_metadata_from_reader(data)
}

/// Streams a `.rmgr` header and match preamble from any [`Read`] source,
/// inflating only up to the first frame or match-end event.
///
/// This avoids reading whole `.rmgr` files into memory or decompressing frame
/// data when scanning large replay directories.
pub fn parse_match_metadata_from_reader<R: Read>(
    mut reader: R,
) -> Result<MatchMetadata, ReplayError> {
    let header = parse_header_from_reader(&mut reader)?;
    if header.uncompressed_length == 0 {
        return Err(ReplayError::EmptyEventStream);
    }

    let compressed_limited = reader.take(u64::from(header.compressed_length));
    let mut stream =
        ZlibDecoder::new(compressed_limited).take(u64::from(header.uncompressed_length));

    let Some(first_code) = read_optional_u8_stream(&mut stream)? else {
        return Err(ReplayError::EmptyEventStream);
    };
    if first_code != EventCode::EventPayloads.as_u8() {
        return Err(ReplayError::MalformedStream(format!(
            "expected EventPayloads (0x{:02x}) as the first event, got 0x{first_code:02x}",
            EventCode::EventPayloads.as_u8()
        )));
    }

    let mut count_byte = [0u8; 1];
    read_exact_stream(&mut stream, &mut count_byte, "EventPayloads entry count")?;
    let count = usize::from(count_byte[0]);
    let mut payloads_buf = vec![0u8; 1 + count * 3];
    payloads_buf[0] = count_byte[0];
    if count > 0 {
        read_exact_stream(&mut stream, &mut payloads_buf[1..], "EventPayloads table")?;
    }
    let mut payloads_reader = BinaryReader::new(&payloads_buf);
    let declared_sizes = parse_event_payloads(&mut payloads_reader)?;

    let is_smash64 = header.game_family == SMASH_64_FAMILY;
    let has_cheat_code_data = declared_sizes[usize::from(EventCode::CheatCode.as_u8())].is_some();
    let has_save_data = declared_sizes[usize::from(EventCode::SaveData.as_u8())].is_some();
    let has_rom_patch_data = declared_sizes[usize::from(EventCode::RomPatch.as_u8())].is_some();
    let has_pause_data =
        is_smash64 && declared_sizes[usize::from(EventCode::PauseFrame.as_u8())].is_some();
    let has_remix_settings =
        is_smash64 && declared_sizes[usize::from(EventCode::RemixSettings.as_u8())].is_some();
    let has_item_holder_data = is_smash64
        && declared_sizes[usize::from(EventCode::ItemUpdate.as_u8())]
            .is_some_and(|s| usize::from(s) >= ITEM_UPDATE_SIZE_FAMILY_V7);

    let mut match_start: Option<MatchStart> = None;
    let mut session_settings: Option<SessionSettings> = None;
    let mut cheat_codes: Vec<CheatCode> = Vec::new();
    let mut rom_patches: Vec<RomPatch> = Vec::new();
    let mut match_settings: Option<MatchSettings> = None;

    let mut save_assembler = SaveDataAssembler::default();
    let mut remix_assembler = RemixSettingsAssembler::default();
    let mut payload_buf: Vec<u8> = Vec::new();

    while let Some(code_byte) = read_optional_u8_stream(&mut stream)? {
        let code = EventCode::from_wire(code_byte);
        let stops_preamble = match code {
            Some(EventCode::InputFrame | EventCode::MatchEnd) => true,
            Some(
                EventCode::StateFrame
                | EventCode::ItemUpdate
                | EventCode::StageHazardUpdate
                | EventCode::MatchResult
                | EventCode::RngSeed
                | EventCode::PauseFrame,
            ) if is_smash64 => true,
            _ => false,
        };
        if stops_preamble {
            break;
        }

        if code_byte != EventCode::SaveData.as_u8() {
            save_assembler.finalize_active();
        }
        if code_byte != EventCode::RemixSettings.as_u8() {
            remix_assembler.finalize_active();
        }

        match code {
            Some(EventCode::MatchStart) => {
                let size =
                    require_declared_size(&declared_sizes, EventCode::MatchStart, "MatchStart")?;
                match_start = Some(read_known_payload_stream(
                    &mut stream,
                    &mut payload_buf,
                    size,
                    parse_match_start,
                )?);
            }
            Some(EventCode::SessionSettings) => {
                let size = require_declared_size(
                    &declared_sizes,
                    EventCode::SessionSettings,
                    "SessionSettings",
                )?;
                session_settings = Some(read_known_payload_stream(
                    &mut stream,
                    &mut payload_buf,
                    size,
                    |r| parse_session_settings(r, has_save_data, size),
                )?);
            }
            Some(EventCode::CheatCode) => {
                let size =
                    require_declared_size(&declared_sizes, EventCode::CheatCode, "CheatCode")?;
                cheat_codes.push(read_known_payload_stream(
                    &mut stream,
                    &mut payload_buf,
                    size,
                    parse_cheat_code,
                )?);
            }
            Some(EventCode::SaveData) => {
                let size = require_declared_size(&declared_sizes, EventCode::SaveData, "SaveData")?;
                let chunk = read_known_payload_stream(
                    &mut stream,
                    &mut payload_buf,
                    size,
                    parse_save_data_chunk,
                )?;
                save_assembler.push_chunk(chunk);
            }
            Some(EventCode::RomPatch) => {
                let size = require_declared_size(&declared_sizes, EventCode::RomPatch, "RomPatch")?;
                rom_patches.push(read_known_payload_stream(
                    &mut stream,
                    &mut payload_buf,
                    size,
                    parse_rom_patch,
                )?);
            }
            Some(EventCode::MatchSettings) if is_smash64 => {
                let size = require_declared_size(
                    &declared_sizes,
                    EventCode::MatchSettings,
                    "MatchSettings",
                )?;
                match_settings = Some(read_known_payload_stream(
                    &mut stream,
                    &mut payload_buf,
                    size,
                    |r| parse_match_settings(r, size),
                )?);
            }
            Some(EventCode::RemixSettings) if is_smash64 => {
                let size = require_declared_size(
                    &declared_sizes,
                    EventCode::RemixSettings,
                    "RemixSettings",
                )?;
                let chunk = read_known_payload_stream(
                    &mut stream,
                    &mut payload_buf,
                    size,
                    parse_remix_settings_chunk,
                )?;
                remix_assembler.push_chunk(chunk);
            }
            _ => {
                let size = declared_sizes[usize::from(code_byte)].ok_or_else(|| {
                    ReplayError::MalformedStream(format!(
                        "unrecognized event code 0x{code_byte:02x} with no declared size in EventPayloads"
                    ))
                })?;
                payload_buf.resize(usize::from(size), 0);
                read_exact_stream(
                    &mut stream,
                    &mut payload_buf,
                    &format!("unknown event 0x{code_byte:02x} payload"),
                )?;
            }
        }
    }

    save_assembler.finalize_active();
    remix_assembler.finalize_active();

    let match_start = match_start
        .ok_or_else(|| ReplayError::MalformedStream("file has no MatchStart event".to_string()))?;
    if is_smash64 && match_settings.is_none() {
        return Err(ReplayError::MalformedStream(
            "file declares a recognized game_family but has no MatchSettings event".to_string(),
        ));
    }

    let (save_data, malformed_save_data_kinds) = save_assembler.finish();
    let remix_settings = remix_assembler.finish();

    Ok(MatchMetadata {
        header,
        match_start,
        session_settings,
        cheat_codes,
        has_cheat_code_data,
        save_data,
        has_save_data,
        malformed_save_data_kinds,
        rom_patches,
        has_rom_patch_data,
        match_settings,
        remix_settings,
        has_remix_settings,
        has_pause_data,
        has_item_holder_data,
    })
}

/// Parses a complete `.rmgr` replay file from any [`Read`] source (container versions 5, 6, and 7).
pub fn parse_replay_from_reader<R: Read>(mut reader: R) -> Result<Replay, ReplayError> {
    let header = parse_header_from_reader(&mut reader)?;
    let compressed_len = usize::try_from(header.compressed_length).map_err(|_| {
        ReplayError::Truncated(format!(
            "compressed_length {} exceeds platform address space",
            header.compressed_length
        ))
    })?;
    let mut compressed = Vec::new();
    let mut limited = reader.take(u64::from(header.compressed_length));
    limited
        .read_to_end(&mut compressed)
        .map_err(|e| ReplayError::Io(e.to_string()))?;
    if compressed.len() < compressed_len {
        return Err(ReplayError::Truncated(format!(
            "header declares compressed_length {}, but only {} bytes remain",
            header.compressed_length,
            compressed.len()
        )));
    }
    parse_replay_body(header, &compressed)
}

/// Parses a complete `.rmgr` replay file from raw bytes (container versions 5, 6, and 7).
pub fn parse_replay(data: &[u8]) -> Result<Replay, ReplayError> {
    let header = parse_header(data)?;
    let header_size = match header.version {
        5 => V5_HEADER_SIZE,
        6 => HEADER_SIZE,
        _ => V7_HEADER_SIZE,
    };

    let compressed_len = usize::try_from(header.compressed_length).map_err(|_| {
        ReplayError::Truncated(format!(
            "compressed_length {} exceeds platform address space",
            header.compressed_length
        ))
    })?;
    let compressed_end = header_size.checked_add(compressed_len).ok_or_else(|| {
        ReplayError::Truncated("header compressed_length overflows buffer size".to_string())
    })?;
    if data.len() < compressed_end {
        return Err(ReplayError::Truncated(format!(
            "header declares compressed_length {} after {header_size}-byte header, but only {} bytes remain",
            header.compressed_length,
            data.len() - header_size
        )));
    }

    let compressed = &data[header_size..compressed_end];
    parse_replay_body(header, compressed)
}

fn parse_replay_body(header: ReplayHeader, compressed: &[u8]) -> Result<Replay, ReplayError> {
    let event_bytes = inflate_exact(compressed, header.uncompressed_length)?;
    if event_bytes.is_empty() {
        return Err(ReplayError::EmptyEventStream);
    }

    let is_smash64 = header.game_family == SMASH_64_FAMILY;
    let mut reader = BinaryReader::new(&event_bytes);

    let first_code = reader.read_u8()?;
    if first_code != EventCode::EventPayloads.as_u8() {
        return Err(ReplayError::MalformedStream(format!(
            "expected EventPayloads (0x{:02x}) as the first event, got 0x{first_code:02x}",
            EventCode::EventPayloads.as_u8()
        )));
    }
    let declared_sizes = parse_event_payloads(&mut reader)?;

    let has_cheat_code_data = declared_sizes[usize::from(EventCode::CheatCode.as_u8())].is_some();
    let has_save_data = declared_sizes[usize::from(EventCode::SaveData.as_u8())].is_some();
    let has_rom_patch_data = declared_sizes[usize::from(EventCode::RomPatch.as_u8())].is_some();
    let has_pause_data =
        is_smash64 && declared_sizes[usize::from(EventCode::PauseFrame.as_u8())].is_some();
    let has_remix_settings =
        is_smash64 && declared_sizes[usize::from(EventCode::RemixSettings.as_u8())].is_some();
    let has_item_holder_data = is_smash64
        && declared_sizes[usize::from(EventCode::ItemUpdate.as_u8())]
            .is_some_and(|s| usize::from(s) >= ITEM_UPDATE_SIZE_FAMILY_V7);

    let mut match_start: Option<MatchStart> = None;
    let mut session_settings: Option<SessionSettings> = None;
    let mut cheat_codes: Vec<CheatCode> = Vec::new();
    let mut rom_patches: Vec<RomPatch> = Vec::new();
    let mut match_settings: Option<MatchSettings> = None;
    let mut match_end: Option<MatchEnd> = None;
    let mut match_result: Option<MatchResult> = None;

    let mut frame_entries: BTreeMap<i32, [Option<MutableFrameEntry>; PORT_COUNT]> = BTreeMap::new();
    let mut items_by_frame: BTreeMap<i32, Vec<ItemUpdate>> = BTreeMap::new();
    let mut hazard_flags_by_frame: BTreeMap<i32, u8> = BTreeMap::new();
    let mut rng_seed_by_frame: BTreeMap<i32, i32> = BTreeMap::new();
    let mut pause_events_by_after_frame: BTreeMap<i32, BTreeMap<u32, Vec<PauseFrame>>> =
        BTreeMap::new();

    let mut save_assembler = SaveDataAssembler::default();
    let mut remix_assembler = RemixSettingsAssembler::default();

    while reader.has_more() {
        let code_byte = reader.read_u8()?;
        if code_byte != EventCode::SaveData.as_u8() {
            save_assembler.finalize_active();
        }
        if code_byte != EventCode::RemixSettings.as_u8() {
            remix_assembler.finalize_active();
        }

        match EventCode::from_wire(code_byte) {
            Some(EventCode::MatchStart) => {
                let size =
                    require_declared_size(&declared_sizes, EventCode::MatchStart, "MatchStart")?;
                match_start = Some(read_known_payload(&mut reader, size, parse_match_start)?);
            }
            Some(EventCode::SessionSettings) => {
                let size = require_declared_size(
                    &declared_sizes,
                    EventCode::SessionSettings,
                    "SessionSettings",
                )?;
                session_settings = Some(read_known_payload(&mut reader, size, |r| {
                    parse_session_settings(r, has_save_data, size)
                })?);
            }
            Some(EventCode::CheatCode) => {
                let size =
                    require_declared_size(&declared_sizes, EventCode::CheatCode, "CheatCode")?;
                cheat_codes.push(read_known_payload(&mut reader, size, parse_cheat_code)?);
            }
            Some(EventCode::SaveData) => {
                let size = require_declared_size(&declared_sizes, EventCode::SaveData, "SaveData")?;
                let chunk = read_known_payload(&mut reader, size, parse_save_data_chunk)?;
                save_assembler.push_chunk(chunk);
            }
            Some(EventCode::RomPatch) => {
                let size = require_declared_size(&declared_sizes, EventCode::RomPatch, "RomPatch")?;
                rom_patches.push(read_known_payload(&mut reader, size, parse_rom_patch)?);
            }
            Some(EventCode::InputFrame) => {
                let size =
                    require_declared_size(&declared_sizes, EventCode::InputFrame, "InputFrame")?;
                let input = read_known_payload(&mut reader, size, parse_input_frame)?;
                let slot = frame_entries.entry(input.frame).or_default();
                let entry = slot[usize::from(input.port)].get_or_insert_with(Default::default);
                entry.input = Some(input);
            }
            Some(EventCode::MatchEnd) => {
                let size = require_declared_size(&declared_sizes, EventCode::MatchEnd, "MatchEnd")?;
                match_end = Some(read_known_payload(&mut reader, size, parse_match_end)?);
            }
            Some(EventCode::MatchSettings) if is_smash64 => {
                let size = require_declared_size(
                    &declared_sizes,
                    EventCode::MatchSettings,
                    "MatchSettings",
                )?;
                match_settings = Some(read_known_payload(&mut reader, size, |r| {
                    parse_match_settings(r, size)
                })?);
            }
            Some(EventCode::StateFrame) if is_smash64 => {
                let size =
                    require_declared_size(&declared_sizes, EventCode::StateFrame, "StateFrame")?;
                let state = read_known_payload(&mut reader, size, |r| parse_state_frame(r, size))?;
                let slot = frame_entries.entry(state.frame).or_default();
                let entry = slot[usize::from(state.port)].get_or_insert_with(Default::default);
                entry.state = Some(state);
            }
            Some(EventCode::MatchResult) if is_smash64 => {
                let size =
                    require_declared_size(&declared_sizes, EventCode::MatchResult, "MatchResult")?;
                match_result = Some(read_known_payload(&mut reader, size, parse_match_result)?);
            }
            Some(EventCode::ItemUpdate) if is_smash64 => {
                let size =
                    require_declared_size(&declared_sizes, EventCode::ItemUpdate, "ItemUpdate")?;
                let item = read_known_payload(&mut reader, size, |r| parse_item_update(r, size))?;
                items_by_frame.entry(item.frame).or_default().push(item);
            }
            Some(EventCode::StageHazardUpdate) if is_smash64 => {
                let size = require_declared_size(
                    &declared_sizes,
                    EventCode::StageHazardUpdate,
                    "StageHazardUpdate",
                )?;
                let (frame, hazard_flags) =
                    read_known_payload(&mut reader, size, parse_stage_hazard_update)?;
                hazard_flags_by_frame.insert(frame, hazard_flags);
            }
            Some(EventCode::RngSeed) if is_smash64 => {
                let size = require_declared_size(&declared_sizes, EventCode::RngSeed, "RngSeed")?;
                let (frame, seed) = read_known_payload(&mut reader, size, parse_rng_seed)?;
                rng_seed_by_frame.insert(frame, seed);
            }
            Some(EventCode::PauseFrame) if is_smash64 => {
                let size =
                    require_declared_size(&declared_sizes, EventCode::PauseFrame, "PauseFrame")?;
                let pf = read_known_payload(&mut reader, size, parse_pause_frame)?;
                pause_events_by_after_frame
                    .entry(pf.frame)
                    .or_default()
                    .entry(pf.pause_index)
                    .or_default()
                    .push(pf);
            }
            Some(EventCode::RemixSettings) if is_smash64 => {
                let size = require_declared_size(
                    &declared_sizes,
                    EventCode::RemixSettings,
                    "RemixSettings",
                )?;
                let chunk = read_known_payload(&mut reader, size, parse_remix_settings_chunk)?;
                remix_assembler.push_chunk(chunk);
            }
            _ => {
                let size = declared_sizes[usize::from(code_byte)].ok_or_else(|| {
                    ReplayError::MalformedStream(format!(
                        "unrecognized event code 0x{code_byte:02x} with no declared size in EventPayloads"
                    ))
                })?;
                reader.skip(usize::from(size))?;
            }
        }
    }

    save_assembler.finalize_active();
    remix_assembler.finalize_active();

    let match_start = match_start
        .ok_or_else(|| ReplayError::MalformedStream("file has no MatchStart event".to_string()))?;
    let match_end = match_end
        .ok_or_else(|| ReplayError::MalformedStream("file has no MatchEnd event".to_string()))?;
    if is_smash64 && match_settings.is_none() {
        return Err(ReplayError::MalformedStream(
            "file declares a recognized game_family but has no MatchSettings event".to_string(),
        ));
    }
    if is_smash64 && match_result.is_none() {
        return Err(ReplayError::MalformedStream(
            "file declares a recognized game_family but has no MatchResult event".to_string(),
        ));
    }

    // Attach RngSeed only to frames that already exist; never let an orphan RngSeed fabricate a frame.
    let mut frame_numbers = BTreeSet::new();
    frame_numbers.extend(frame_entries.keys().copied());
    frame_numbers.extend(items_by_frame.keys().copied());
    frame_numbers.extend(hazard_flags_by_frame.keys().copied());

    let mut countdown_frames = Vec::new();
    let mut frames = Vec::new();
    for frame_number in frame_numbers {
        let mut ports: [Option<FramePortData>; PORT_COUNT] = Default::default();
        if let Some(port_entries) = frame_entries.remove(&frame_number) {
            for (port_idx, maybe_entry) in port_entries.into_iter().enumerate() {
                if let Some(entry) = maybe_entry {
                    let input = entry.input.ok_or_else(|| {
                        ReplayError::MalformedStream(format!(
                            "frame {frame_number} port {port_idx} has a StateFrame but no InputFrame"
                        ))
                    })?;
                    ports[port_idx] = Some(FramePortData {
                        input,
                        state: entry.state,
                    });
                }
            }
        }
        let items = items_by_frame.remove(&frame_number).unwrap_or_default();
        let hazard_flags = hazard_flags_by_frame.remove(&frame_number).unwrap_or(0);
        let rng_seed = rng_seed_by_frame.get(&frame_number).copied();
        let built = Frame {
            frame: frame_number,
            ports,
            items,
            hazard_flags,
            rng_seed,
        };
        if frame_number < 0 {
            countdown_frames.push(built);
        } else {
            frames.push(built);
        }
    }

    let pauses = build_pause_spans(pause_events_by_after_frame)?;
    let (save_data, malformed_save_data_kinds) = save_assembler.finish();
    let remix_settings = remix_assembler.finish();

    Ok(Replay {
        header,
        match_start,
        session_settings,
        cheat_codes,
        has_cheat_code_data,
        save_data,
        has_save_data,
        malformed_save_data_kinds,
        rom_patches,
        has_rom_patch_data,
        match_settings,
        remix_settings,
        has_remix_settings,
        frames,
        countdown_frames,
        pauses,
        has_pause_data,
        has_item_holder_data,
        match_end,
        match_result,
    })
}

fn parse_event_payloads(reader: &mut BinaryReader<'_>) -> Result<[Option<u16>; 256], ReplayError> {
    let count = reader.read_u8()?;
    let mut sizes = [None; 256];
    for _ in 0..count {
        let code = reader.read_u8()?;
        let size = reader.read_u16()?;
        sizes[usize::from(code)] = Some(size);
    }
    Ok(sizes)
}

fn require_declared_size(
    declared_sizes: &[Option<u16>; 256],
    code: EventCode,
    name: &str,
) -> Result<u16, ReplayError> {
    declared_sizes[usize::from(code.as_u8())].ok_or_else(|| {
        ReplayError::MalformedStream(format!("EventPayloads doesn't declare a size for {name}"))
    })
}

fn read_known_payload<T>(
    reader: &mut BinaryReader<'_>,
    declared_size: u16,
    parse_fn: impl FnOnce(&mut BinaryReader<'_>) -> Result<T, ReplayError>,
) -> Result<T, ReplayError> {
    let start = reader.position();
    let payload_bytes = reader.read_bytes(usize::from(declared_size))?;
    let mut payload_reader = BinaryReader::new(payload_bytes);
    parse_fn(&mut payload_reader).map_err(|err| match err {
        ReplayError::MalformedStream(msg) => ReplayError::MalformedStream(format!(
            "failed to parse {declared_size}-byte event payload at offset {start}: {msg}"
        )),
        other => other,
    })
}

fn read_exact_raw<R: Read>(reader: &mut R, buf: &mut [u8], what: &str) -> Result<(), ReplayError> {
    reader.read_exact(buf).map_err(|e| {
        if e.kind() == ErrorKind::UnexpectedEof {
            ReplayError::Truncated(format!("unexpected EOF while reading {what}"))
        } else {
            ReplayError::Io(e.to_string())
        }
    })
}

fn read_optional_u8_stream<R: Read>(stream: &mut R) -> Result<Option<u8>, ReplayError> {
    let mut byte = [0u8; 1];
    loop {
        match stream.read(&mut byte) {
            Ok(0) => return Ok(None),
            Ok(_) => return Ok(Some(byte[0])),
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(e) => return Err(ReplayError::Decompress(e.to_string())),
        }
    }
}

fn read_exact_stream<R: Read>(
    stream: &mut R,
    buf: &mut [u8],
    what: &str,
) -> Result<(), ReplayError> {
    stream.read_exact(buf).map_err(|e| {
        if e.kind() == ErrorKind::UnexpectedEof {
            ReplayError::MalformedStream(format!(
                "unexpected end of event stream while reading {what}"
            ))
        } else {
            ReplayError::Decompress(e.to_string())
        }
    })
}

fn read_known_payload_stream<R: Read, T>(
    stream: &mut R,
    payload_buf: &mut Vec<u8>,
    declared_size: u16,
    parse_fn: impl FnOnce(&mut BinaryReader<'_>) -> Result<T, ReplayError>,
) -> Result<T, ReplayError> {
    payload_buf.resize(usize::from(declared_size), 0);
    read_exact_stream(
        stream,
        payload_buf,
        &format!("{declared_size}-byte event payload"),
    )?;
    let mut payload_reader = BinaryReader::new(payload_buf);
    parse_fn(&mut payload_reader).map_err(|err| match err {
        ReplayError::MalformedStream(msg) => ReplayError::MalformedStream(format!(
            "failed to parse {declared_size}-byte event payload: {msg}"
        )),
        other => other,
    })
}

fn parse_match_start(reader: &mut BinaryReader<'_>) -> Result<MatchStart, ReplayError> {
    let player_names = [
        reader.read_fixed_string(PLAYER_NAME_WIDTH)?,
        reader.read_fixed_string(PLAYER_NAME_WIDTH)?,
        reader.read_fixed_string(PLAYER_NAME_WIDTH)?,
        reader.read_fixed_string(PLAYER_NAME_WIDTH)?,
    ];
    let slot_type = [
        SlotType::from_wire(reader.read_u8()?)?,
        SlotType::from_wire(reader.read_u8()?)?,
        SlotType::from_wire(reader.read_u8()?)?,
        SlotType::from_wire(reader.read_u8()?)?,
    ];
    Ok(MatchStart {
        player_names,
        slot_type,
    })
}

fn parse_session_settings(
    reader: &mut BinaryReader<'_>,
    has_save_data: bool,
    declared_size: u16,
) -> Result<SessionSettings, ReplayError> {
    let count_per_op = reader.read_u32()?;
    let count_per_op_denom_pot = reader.read_u32()?;
    let si_dma_duration = reader.read_i32()?;
    let expansion_pak = reader.read_u8()? != 0;
    let save_type = reader.read_u8()?;
    let randomize_interrupt = reader.read_u8()? != 0;
    let raw_byte_0f = reader.read_u8()?;

    let (save_source, legacy_save_loading_disabled) = if has_save_data {
        (Some(raw_byte_0f), None)
    } else {
        (None, Some(raw_byte_0f != 0))
    };

    let (gfx_plugin, rsp_plugin, frame_buffer_emulation) =
        if usize::from(declared_size) >= SESSION_SETTINGS_SIZE_FAMILY_V7 {
            let gfx = reader.read_fixed_string(PLUGIN_ID_WIDTH)?;
            let rsp = reader.read_fixed_string(PLUGIN_ID_WIDTH)?;
            let fbe = reader.read_u8()?;
            (Some(gfx), Some(rsp), Some(fbe))
        } else {
            // Ensure declared_size is at least base 16 bytes (already satisfied by reading 16 above).
            let _ = SESSION_SETTINGS_SIZE;
            (None, None, None)
        };

    Ok(SessionSettings {
        count_per_op,
        count_per_op_denom_pot,
        si_dma_duration,
        expansion_pak,
        save_type,
        randomize_interrupt,
        save_source,
        legacy_save_loading_disabled,
        gfx_plugin,
        rsp_plugin,
        frame_buffer_emulation,
    })
}

fn parse_cheat_code(reader: &mut BinaryReader<'_>) -> Result<CheatCode, ReplayError> {
    Ok(CheatCode {
        frame: reader.read_i32()?,
        cheat_index: reader.read_u16()?,
        address: reader.read_u32()?,
        value: reader.read_u32()?,
    })
}

fn parse_rom_patch(reader: &mut BinaryReader<'_>) -> Result<RomPatch, ReplayError> {
    let _ = ROM_PATCH_SIZE;
    let kind = reader.read_u8()?;
    let fix_number = reader.read_u8()?;
    reader.skip(2)?; // reserved
    let hash = reader.read_u64()?;
    let id = reader.read_fixed_string(ROM_PATCH_ID_WIDTH)?;
    let param = reader.read_fixed_string(ROM_PATCH_PARAM_WIDTH)?;
    Ok(RomPatch {
        kind,
        fix_number,
        hash,
        id,
        param,
    })
}

struct RawSaveDataChunk {
    frame: i32,
    kind: u8,
    reserved_non_zero: bool,
    total_size: u32,
    offset: u32,
    data: [u8; SAVE_DATA_CHUNK_BYTES],
}

fn parse_save_data_chunk(reader: &mut BinaryReader<'_>) -> Result<RawSaveDataChunk, ReplayError> {
    let _ = SAVE_DATA_SIZE;
    let frame = reader.read_i32()?;
    let kind = reader.read_u8()?;
    let r0 = reader.read_u8()?;
    let r1 = reader.read_u8()?;
    let r2 = reader.read_u8()?;
    let total_size = reader.read_u32()?;
    let offset = reader.read_u32()?;
    let data = reader.read_array::<SAVE_DATA_CHUNK_BYTES>()?;
    Ok(RawSaveDataChunk {
        frame,
        kind,
        reserved_non_zero: r0 != 0 || r1 != 0 || r2 != 0,
        total_size,
        offset,
        data,
    })
}

struct RawRemixSettingsChunk {
    kind: u8,
    capture_source: u8,
    reserved_non_zero: bool,
    total_count: u32,
    offset: u32,
    data: [u32; REMIX_SETTINGS_CHUNK_ELEMENTS],
}

fn parse_remix_settings_chunk(
    reader: &mut BinaryReader<'_>,
) -> Result<RawRemixSettingsChunk, ReplayError> {
    let _ = REMIX_SETTINGS_SIZE;
    let kind = reader.read_u8()?;
    let capture_source = reader.read_u8()?;
    let r0 = reader.read_u8()?;
    let r1 = reader.read_u8()?;
    let total_count = reader.read_u32()?;
    let offset = reader.read_u32()?;
    let mut data = [0u32; REMIX_SETTINGS_CHUNK_ELEMENTS];
    for elem in &mut data {
        *elem = reader.read_u32()?;
    }
    Ok(RawRemixSettingsChunk {
        kind,
        capture_source,
        reserved_non_zero: r0 != 0 || r1 != 0,
        total_count,
        offset,
        data,
    })
}

fn read_u8_port_array(reader: &mut BinaryReader<'_>) -> Result<[u8; PORT_COUNT], ReplayError> {
    reader.read_array::<PORT_COUNT>()
}

fn parse_match_settings(
    reader: &mut BinaryReader<'_>,
    declared_size: u16,
) -> Result<MatchSettings, ReplayError> {
    let size = usize::from(declared_size);
    let mut settings = MatchSettings {
        stage_id: reader.read_u8()?,
        game_type: reader.read_u8()?,
        stock_count_setting: reader.read_u8()?,
        time_limit_minutes: reader.read_u8()?,
        damage_ratio: reader.read_u8()?,
        item_frequency: reader.read_u8()?,
        teams_enabled: reader.read_u8()? != 0,
        handicap_mode: HandicapMode::from_wire(reader.read_u8()?),
        character_id: read_u8_port_array(reader)?,
        costume_id: read_u8_port_array(reader)?,
        team_color: read_u8_port_array(reader)?,
        port_team: read_u8_port_array(reader)?,
        port_handicap: read_u8_port_array(reader)?,
        port_cpu_level: read_u8_port_array(reader)?,
        ..Default::default()
    };

    if size < MATCH_SETTINGS_SIZE_FAMILY_V1 {
        return Ok(settings);
    }

    settings.rng_seed = Some(reader.read_i32()?);
    settings.gameplay_settings = Some(RemixGameplaySettings {
        hitstun: reader.read_u8()?,
        hitlag: reader.read_u8()?,
        di: reader.read_u8()?,
        japanese_sounds: reader.read_u8()?,
        japanese_stun_sleep: reader.read_u8()?,
        momentum_slide: reader.read_u8()?,
        shield_stun: reader.read_u8()?,
        z_cancel: reader.read_u8()?,
        punish_failed_z_cancel: reader.read_u8()?,
        improved_ai: reader.read_u8()?,
        tripping: reader.read_u8()?,
        rage: reader.read_u8()?,
        footstool_jumping: reader.read_u8()?,
        air_dodging: reader.read_u8()?,
        jab_locking: reader.read_u8()?,
        edge_c_jumping: reader.read_u8()?,
        perfect_shielding: reader.read_u8()?,
        parrying: reader.read_u8()?,
        spot_dodging: reader.read_u8()?,
        fast_fall_aerials: reader.read_u8()?,
        ledge_trumping: reader.read_u8()?,
        wall_teching: reader.read_u8()?,
        charge_smashes: reader.read_u8()?,
        item_containers: reader.read_u8()?,
        game_speed: reader.read_u8()?,
        special_zoom: reader.read_u8()?,
        blastzone_warp: reader.read_u8()?,
        single_button_mode: reader.read_u8()?,
        all_items_r_drop_aerial: reader.read_u8()?,
        move_staling: reader.read_u8()?,
        stopwatch_item: reader.read_u8()?,
    });
    settings.stage_settings = Some(RemixStageSettings {
        stage_select_layout: reader.read_u8()?,
        hazard_mode: reader.read_u8()?,
        whispy_mode: reader.read_u8()?,
        saffron_pokemon_rate: reader.read_u8()?,
        pokemon_announcer: reader.read_u8()?,
        dragon_king_hud: reader.read_u8()?,
        camera_mode: reader.read_u8()?,
        yoshi_island_cloud_anims: reader.read_u8()?,
    });

    if size < MATCH_SETTINGS_SIZE_FAMILY_V2 {
        return Ok(settings);
    }

    settings.team_attack = Some(reader.read_u8()? != 0);
    if size < MATCH_SETTINGS_SIZE_FAMILY_V3 {
        return Ok(settings);
    }

    settings.scene_seed = Some(reader.read_i32()?);
    settings.scene_seed_valid = Some(reader.read_u8()? != 0);
    settings.scene_seed_draws = Some(reader.read_u16()?);
    settings.scene_seed_prev = Some(reader.read_i32()?);
    if size < MATCH_SETTINGS_SIZE_FAMILY_V5 {
        return Ok(settings);
    }

    settings.scene_frame_counter = Some(reader.read_u32()?);
    settings.item_toggles = Some(reader.read_u64()?);
    if size < MATCH_SETTINGS_SIZE_FAMILY_V6 {
        return Ok(settings);
    }

    settings.backup_error_flags = Some(reader.read_u8()?);
    Ok(settings)
}

fn parse_input_frame(reader: &mut BinaryReader<'_>) -> Result<InputFrame, ReplayError> {
    let frame = reader.read_i32()?;
    let port = reader.read_u8()?;
    if port > 3 {
        return Err(ReplayError::MalformedStream(format!(
            "invalid InputFrame port {port}: expected 0-3"
        )));
    }
    let buttons = reader.read_u16()?;
    let stick_x = reader.read_i8()?;
    let stick_y = reader.read_i8()?;
    Ok(InputFrame {
        frame,
        port,
        buttons,
        stick_x,
        stick_y,
    })
}

fn parse_state_frame(
    reader: &mut BinaryReader<'_>,
    declared_size: u16,
) -> Result<StateFrame, ReplayError> {
    let frame = reader.read_i32()?;
    let port = reader.read_u8()?;
    if port > 3 {
        return Err(ReplayError::MalformedStream(format!(
            "invalid StateFrame port {port}: expected 0-3"
        )));
    }
    let character_id = reader.read_u8()?;
    let action_state_id = reader.read_u16()?;
    let position_x = reader.read_f32()?;
    let position_y = reader.read_f32()?;
    let facing_direction = reader.read_i32()?;
    let velocity_x = reader.read_f32()?;
    let velocity_y = reader.read_f32()?;
    let damage_percent = reader.read_u32()?;
    let stocks_remaining = reader.read_i8()?;
    let jumps_remaining = reader.read_u8()?;
    let grounded = reader.read_u8()? == 0;
    let hurtbox_state = reader.read_u8()?;
    let hitstun_counter = reader.read_u16()?;
    let action_frame_counter = reader.read_u32()?;
    let combo_hit_count = reader.read_u32()?;
    let combo_damage = reader.read_u32()?;

    let (scale_x, scale_y, character_specific, shield_health, special_hit_status, knockback_resist) =
        if usize::from(declared_size) >= STATE_FRAME_SIZE_SCHEMA_1 + 21 {
            (
                Some(reader.read_f32()?),
                Some(reader.read_f32()?),
                Some(reader.read_i32()?),
                Some(reader.read_i32()?),
                Some(reader.read_u8()?),
                Some(reader.read_f32()?),
            )
        } else {
            (None, None, None, None, None, None)
        };

    Ok(StateFrame {
        frame,
        port,
        character_id,
        action_state_id,
        position_x,
        position_y,
        facing_direction,
        velocity_x,
        velocity_y,
        damage_percent,
        stocks_remaining,
        jumps_remaining,
        grounded,
        hurtbox_state,
        hitstun_counter,
        action_frame_counter,
        combo_hit_count,
        combo_damage,
        scale_x,
        scale_y,
        character_specific,
        shield_health,
        special_hit_status,
        knockback_resist,
    })
}

fn parse_match_end(reader: &mut BinaryReader<'_>) -> Result<MatchEnd, ReplayError> {
    let final_frame = reader.read_i32()?;
    let end_reason = GameEndReason::from_wire(reader.read_u8()?);
    Ok(MatchEnd {
        final_frame,
        end_reason,
    })
}

fn parse_match_result(reader: &mut BinaryReader<'_>) -> Result<MatchResult, ReplayError> {
    let placements = [
        reader.read_i8()?,
        reader.read_i8()?,
        reader.read_i8()?,
        reader.read_i8()?,
    ];
    Ok(MatchResult { placements })
}

fn parse_item_update(
    reader: &mut BinaryReader<'_>,
    declared_size: u16,
) -> Result<ItemUpdate, ReplayError> {
    let size = usize::from(declared_size);
    let frame = reader.read_i32()?;
    let object_address = reader.read_u32()?;
    let link_id = reader.read_u8()?;
    let kind = reader.read_i32()?;
    let position_x = reader.read_f32()?;
    let position_y = reader.read_f32()?;
    let position_z = reader.read_f32()?;

    let (scale_x, scale_y) = if size >= ITEM_UPDATE_SIZE_WITHOUT_SCALE + 8 {
        (Some(reader.read_f32()?), Some(reader.read_f32()?))
    } else {
        (None, None)
    };

    let holder_port = if size >= ITEM_UPDATE_SIZE_FAMILY_V7 {
        Some(reader.read_u8()?)
    } else {
        None
    };

    Ok(ItemUpdate {
        frame,
        object_address,
        link_id,
        kind,
        position_x,
        position_y,
        position_z,
        scale_x,
        scale_y,
        holder_port,
    })
}

fn parse_stage_hazard_update(reader: &mut BinaryReader<'_>) -> Result<(i32, u8), ReplayError> {
    Ok((reader.read_i32()?, reader.read_u8()?))
}

fn parse_rng_seed(reader: &mut BinaryReader<'_>) -> Result<(i32, i32), ReplayError> {
    Ok((reader.read_i32()?, reader.read_i32()?))
}

fn parse_pause_frame(reader: &mut BinaryReader<'_>) -> Result<PauseFrame, ReplayError> {
    let frame = reader.read_i32()?;
    if frame < 0 {
        return Err(ReplayError::MalformedStream(format!(
            "invalid PauseFrame frame {frame}: expected >= 0"
        )));
    }
    let pause_index = reader.read_u32()?;
    let port = reader.read_u8()?;
    if port > 3 {
        return Err(ReplayError::MalformedStream(format!(
            "invalid PauseFrame port {port}: expected 0-3"
        )));
    }
    let buttons = reader.read_u16()?;
    let stick_x = reader.read_i8()?;
    let stick_y = reader.read_i8()?;
    let pausing_port = reader.read_u8()?;
    if pausing_port > 3 {
        return Err(ReplayError::MalformedStream(format!(
            "invalid PauseFrame pausing_port {pausing_port}: expected 0-3"
        )));
    }
    Ok(PauseFrame {
        frame,
        pause_index,
        port,
        buttons,
        stick_x,
        stick_y,
        pausing_port,
    })
}

#[derive(Default)]
struct MutableFrameEntry {
    input: Option<InputFrame>,
    state: Option<StateFrame>,
}

fn build_pause_spans(
    events_by_after_frame: BTreeMap<i32, BTreeMap<u32, Vec<PauseFrame>>>,
) -> Result<Vec<PauseSpan>, ReplayError> {
    let mut spans = Vec::with_capacity(events_by_after_frame.len());
    for (after_frame, by_index) in events_by_after_frame {
        let mut paused_frames = Vec::with_capacity(by_index.len());
        let mut span_pausing_port: Option<PortIndex> = None;

        for (pause_index, events) in by_index {
            let mut ports: [Option<PauseFrame>; PORT_COUNT] = [None; PORT_COUNT];
            for ev in events {
                let port_idx = usize::from(ev.port);
                if ports[port_idx].is_some() {
                    return Err(ReplayError::MalformedStream(format!(
                        "duplicate PauseFrame for frame {after_frame} pauseIndex {pause_index} port {}",
                        ev.port
                    )));
                }
                match span_pausing_port {
                    None => span_pausing_port = Some(ev.pausing_port),
                    Some(expected) if ev.pausing_port != expected => {
                        return Err(ReplayError::MalformedStream(format!(
                            "PauseFrame pausingPort changed within pause after frame {after_frame}: expected {expected}, got {} at pauseIndex {pause_index} port {}",
                            ev.pausing_port, ev.port
                        )));
                    }
                    Some(_) => {}
                }
                ports[port_idx] = Some(ev);
            }
            paused_frames.push(PausedFrame {
                frame: after_frame,
                pause_index,
                pausing_port: span_pausing_port.unwrap_or(0),
                ports,
            });
        }

        if let Some(pausing_port) = span_pausing_port {
            if !paused_frames.is_empty() {
                spans.push(PauseSpan {
                    after_frame,
                    pausing_port,
                    frames: paused_frames,
                });
            }
        }
    }
    Ok(spans)
}

#[derive(Default)]
struct SaveDataAssembler {
    groups: Vec<SaveDataGroup>,
    seen_keys: BTreeSet<(i32, u8)>,
    invalid_kinds: BTreeSet<u8>,
    active: Option<ActiveSaveRun>,
}

struct ActiveSaveRun {
    frame: i32,
    kind: u8,
    total_size: u32,
    expected_chunks: usize,
    chunks: Vec<Vec<u8>>,
    valid: bool,
}

impl SaveDataAssembler {
    fn is_known_kind(kind: u8) -> bool {
        kind <= SaveDataKind::CONTROLLER_PAK_4
    }

    fn has_zero_padding(data: &[u8; SAVE_DATA_CHUNK_BYTES], valid_len: usize) -> bool {
        data[valid_len..].iter().all(|&b| b == 0)
    }

    fn finalize_active(&mut self) {
        let Some(run) = self.active.take() else {
            return;
        };
        if !run.valid
            || run.chunks.len() != run.expected_chunks
            || self.invalid_kinds.contains(&run.kind)
        {
            self.invalid_kinds.insert(run.kind);
            return;
        }
        let Ok(total_len) = usize::try_from(run.total_size) else {
            self.invalid_kinds.insert(run.kind);
            return;
        };
        let mut data = vec![0u8; total_len];
        for (i, chunk) in run.chunks.iter().enumerate() {
            let start = i * SAVE_DATA_CHUNK_BYTES;
            let end = start + chunk.len();
            if end > data.len() {
                self.invalid_kinds.insert(run.kind);
                return;
            }
            data[start..end].copy_from_slice(chunk);
        }
        self.groups.push(SaveDataGroup {
            frame: run.frame,
            kind: run.kind,
            data,
        });
    }

    fn push_chunk(&mut self, chunk: RawSaveDataChunk) {
        if !Self::is_known_kind(chunk.kind) {
            self.finalize_active();
            return;
        }

        if let Some(active) = &self.active {
            if active.frame != chunk.frame || active.kind != chunk.kind {
                self.finalize_active();
            }
        }

        if self.active.is_none() {
            let key = (chunk.frame, chunk.kind);
            if !self.seen_keys.insert(key) {
                self.invalid_kinds.insert(chunk.kind);
                return;
            }
            let expected_chunks_u64 = if chunk.total_size == 0 {
                1
            } else {
                u64::from(chunk.total_size).div_ceil(SAVE_DATA_CHUNK_BYTES as u64)
            };
            let expected_chunks = usize::try_from(expected_chunks_u64).unwrap_or(usize::MAX);
            let valid_len = if chunk.total_size == 0 {
                0
            } else {
                usize::try_from(chunk.total_size)
                    .unwrap_or(usize::MAX)
                    .min(SAVE_DATA_CHUNK_BYTES)
            };
            let valid = !chunk.reserved_non_zero
                && chunk.offset == 0
                && Self::has_zero_padding(&chunk.data, valid_len);
            if !valid {
                self.invalid_kinds.insert(chunk.kind);
            }
            self.active = Some(ActiveSaveRun {
                frame: chunk.frame,
                kind: chunk.kind,
                total_size: chunk.total_size,
                expected_chunks,
                chunks: if valid {
                    vec![chunk.data[..valid_len].to_vec()]
                } else {
                    Vec::new()
                },
                valid,
            });
            return;
        }

        let active = self.active.as_mut().expect("active run checked above");
        if !active.valid {
            return;
        }
        let expected_offset = u64::try_from(active.chunks.len())
            .ok()
            .and_then(|n| n.checked_mul(SAVE_DATA_CHUNK_BYTES as u64));
        let valid_len = if chunk.total_size == 0 {
            0
        } else {
            usize::try_from(u64::from(chunk.total_size).saturating_sub(u64::from(chunk.offset)))
                .unwrap_or(usize::MAX)
                .min(SAVE_DATA_CHUNK_BYTES)
        };
        let valid = !chunk.reserved_non_zero
            && chunk.total_size == active.total_size
            && active.chunks.len() < active.expected_chunks
            && expected_offset == Some(u64::from(chunk.offset))
            && Self::has_zero_padding(&chunk.data, valid_len);
        if valid {
            active.chunks.push(chunk.data[..valid_len].to_vec());
        } else {
            active.valid = false;
            self.invalid_kinds.insert(chunk.kind);
        }
    }

    fn finish(self) -> (Vec<SaveDataGroup>, Vec<u8>) {
        let invalid = self.invalid_kinds;
        let groups = self
            .groups
            .into_iter()
            .filter(|g| !invalid.contains(&g.kind))
            .collect();
        let malformed_kinds = invalid.into_iter().collect();
        (groups, malformed_kinds)
    }
}

#[derive(Default)]
struct RemixSettingsAssembler {
    assembled: BTreeMap<u8, AssembledRemixKind>,
    seen_kinds: BTreeSet<u8>,
    malformed_kinds: BTreeSet<u8>,
    saw_known: bool,
    active: Option<ActiveRemixRun>,
}

struct AssembledRemixKind {
    values: Vec<u32>,
    total_count: u32,
    capture_source: u8,
}

struct ActiveRemixRun {
    kind: u8,
    capture_source: u8,
    total_count: u32,
    expected_chunks: usize,
    chunks: Vec<Vec<u32>>,
    valid: bool,
}

impl RemixSettingsAssembler {
    fn is_known_kind(kind: u8) -> bool {
        matches!(
            kind,
            RemixSettingsKind::TOGGLES
                | RemixSettingsKind::CSS_DEBUG_MENU
                | RemixSettingsKind::MODE_GLOBALS
        )
    }

    fn has_zero_padding(data: &[u32; REMIX_SETTINGS_CHUNK_ELEMENTS], valid_len: usize) -> bool {
        data[valid_len..].iter().all(|&v| v == 0)
    }

    fn finalize_active(&mut self) {
        let Some(run) = self.active.take() else {
            return;
        };
        if !run.valid
            || run.chunks.len() != run.expected_chunks
            || self.malformed_kinds.contains(&run.kind)
        {
            self.malformed_kinds.insert(run.kind);
            self.assembled.remove(&run.kind);
            return;
        }
        let Ok(total_len) = usize::try_from(run.total_count) else {
            self.malformed_kinds.insert(run.kind);
            self.assembled.remove(&run.kind);
            return;
        };
        let mut values = Vec::with_capacity(total_len);
        for chunk in run.chunks {
            values.extend(chunk);
        }
        self.assembled.insert(
            run.kind,
            AssembledRemixKind {
                values,
                total_count: run.total_count,
                capture_source: run.capture_source,
            },
        );
    }

    fn push_chunk(&mut self, chunk: RawRemixSettingsChunk) {
        if !Self::is_known_kind(chunk.kind) {
            self.finalize_active();
            return;
        }
        self.saw_known = true;

        if let Some(active) = &self.active {
            if active.kind != chunk.kind {
                self.finalize_active();
            }
        }

        if self.active.is_none() {
            if !self.seen_kinds.insert(chunk.kind) {
                self.malformed_kinds.insert(chunk.kind);
                self.assembled.remove(&chunk.kind);
                return;
            }
            let expected_chunks_u64 = if chunk.total_count == 0 {
                1
            } else {
                u64::from(chunk.total_count).div_ceil(REMIX_SETTINGS_CHUNK_ELEMENTS as u64)
            };
            let expected_chunks = usize::try_from(expected_chunks_u64).unwrap_or(usize::MAX);
            let valid_len = if chunk.total_count == 0 {
                0
            } else {
                usize::try_from(chunk.total_count)
                    .unwrap_or(usize::MAX)
                    .min(REMIX_SETTINGS_CHUNK_ELEMENTS)
            };
            let valid = !chunk.reserved_non_zero
                && chunk.offset == 0
                && Self::has_zero_padding(&chunk.data, valid_len);
            if !valid {
                self.malformed_kinds.insert(chunk.kind);
            }
            self.active = Some(ActiveRemixRun {
                kind: chunk.kind,
                capture_source: chunk.capture_source,
                total_count: chunk.total_count,
                expected_chunks,
                chunks: if valid {
                    vec![chunk.data[..valid_len].to_vec()]
                } else {
                    Vec::new()
                },
                valid,
            });
            return;
        }

        let active = self.active.as_mut().expect("active run checked above");
        if !active.valid {
            return;
        }
        let expected_offset = u64::try_from(active.chunks.len())
            .ok()
            .and_then(|n| n.checked_mul(REMIX_SETTINGS_CHUNK_ELEMENTS as u64));
        let valid_len = if chunk.total_count == 0 {
            0
        } else {
            usize::try_from(u64::from(chunk.total_count).saturating_sub(u64::from(chunk.offset)))
                .unwrap_or(usize::MAX)
                .min(REMIX_SETTINGS_CHUNK_ELEMENTS)
        };
        let valid = !chunk.reserved_non_zero
            && chunk.total_count == active.total_count
            && chunk.capture_source == active.capture_source
            && active.chunks.len() < active.expected_chunks
            && expected_offset == Some(u64::from(chunk.offset))
            && Self::has_zero_padding(&chunk.data, valid_len);
        if valid {
            active.chunks.push(chunk.data[..valid_len].to_vec());
        } else {
            active.valid = false;
            self.malformed_kinds.insert(chunk.kind);
        }
    }

    fn finish(mut self) -> Option<RemixSettingsData> {
        if !self.saw_known {
            return None;
        }
        let kind0 = self.assembled.remove(&RemixSettingsKind::TOGGLES);
        let kind1 = self.assembled.remove(&RemixSettingsKind::CSS_DEBUG_MENU);
        let kind2 = self.assembled.remove(&RemixSettingsKind::MODE_GLOBALS);

        let (toggles, toggles_capture_source) = match kind0 {
            Some(k) => (
                if k.total_count > 0 {
                    Some(k.values)
                } else {
                    None
                },
                Some(k.capture_source),
            ),
            None => (None, None),
        };
        let (css_debug_menu, css_debug_menu_capture_source) = match kind1 {
            Some(k) => (Some(k.values), Some(k.capture_source)),
            None => (None, None),
        };
        let (mode_globals, mode_globals_capture_source) = match kind2 {
            Some(k) => (Some(k.values), Some(k.capture_source)),
            None => (None, None),
        };

        Some(RemixSettingsData {
            toggles,
            toggles_capture_source,
            css_debug_menu,
            css_debug_menu_capture_source,
            mode_globals,
            mode_globals_capture_source,
            malformed_kinds: self.malformed_kinds.into_iter().collect(),
        })
    }
}
