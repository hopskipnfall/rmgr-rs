//! `.rmgr` replay serializer writing container v7 (or v6 when `file_id` is `None`)
//! and `smash64` family versions 3-7.

use std::collections::BTreeSet;

use crate::binary::BinaryWriter;
use crate::compression::deflate;
use crate::constants::{
    EventCode, RemixSettingsKind, SaveDataKind, SaveSource, CHEAT_CODE_SIZE, CLIENT_NAME_WIDTH,
    FORMAT_VERSION, FRAME_BUFFER_EMULATION_UNKNOWN, GAME_FAMILY_WIDTH, GOOD_NAME_WIDTH,
    HEADER_SIZE, INPUT_FRAME_SIZE, ITEM_NOT_HELD, ITEM_UPDATE_SIZE, ITEM_UPDATE_SIZE_FAMILY_V7,
    MAGIC, MATCH_END_SIZE, MATCH_RESULT_SIZE, MATCH_SETTINGS_SIZE_FAMILY_V4,
    MATCH_SETTINGS_SIZE_FAMILY_V5, MATCH_SETTINGS_SIZE_FAMILY_V6, MATCH_START_SIZE,
    PAUSE_FRAME_SIZE, PLAYER_NAME_WIDTH, PLUGIN_ID_WIDTH, REMIX_SETTINGS_CHUNK_ELEMENTS,
    REMIX_SETTINGS_SIZE, RNG_SEED_SIZE, ROM_PATCH_ID_WIDTH, ROM_PATCH_PARAM_WIDTH, ROM_PATCH_SIZE,
    SAVE_DATA_CHUNK_BYTES, SAVE_DATA_SIZE, SESSION_SETTINGS_SIZE, SESSION_SETTINGS_SIZE_FAMILY_V7,
    SMASH_64_FAMILY, SMASH_64_FAMILY_VERSION, STAGE_HAZARD_UPDATE_SIZE, STATE_FRAME_SIZE,
    V6_FORMAT_VERSION, V7_HEADER_SIZE,
};
use crate::error::ReplayError;
use crate::input::{ControllerInput, InputKind};
use crate::types::{
    CheatCode, Frame, ItemUpdate, MatchEnd, MatchResult, MatchSettings, MatchStart, PauseFrame,
    PauseSpan, PortIndex, RemixSettingsData, RomPatch, SaveDataGroup, SerializableReplay,
    SessionSettings, StateFrame,
};

/// Serializes a [`SerializableReplay`] into a complete `.rmgr` binary buffer.
///
/// Writes container format version 7 (152-byte header) when `file_id` is `Some`,
/// or container format version 6 (136-byte header) when `file_id` is `None`.
///
/// For `game_family == "smash64"`, the highest needed `family_version` (`3..=7`)
/// is inferred from the replay fields and `input_kind`.
pub fn serialize_replay(replay: &SerializableReplay) -> Result<Vec<u8>, ReplayError> {
    let game_family = replay.game_family.as_str();
    if !game_family.is_empty() && game_family != SMASH_64_FAMILY {
        return Err(ReplayError::Serialization(format!(
            "unsupported game_family {game_family:?}: serialize_replay only supports \"\" (core-only) or \"{SMASH_64_FAMILY}\""
        )));
    }
    let is_smash64 = game_family == SMASH_64_FAMILY;

    if is_smash64 && (replay.match_settings.is_none() || replay.match_result.is_none()) {
        return Err(ReplayError::Serialization(format!(
            "game_family is \"{game_family}\" but match_settings/match_result was not provided"
        )));
    }
    if !is_smash64 && (replay.match_settings.is_some() || replay.match_result.is_some()) {
        return Err(ReplayError::Serialization(
            "match_settings/match_result was provided but game_family is empty".to_string(),
        ));
    }

    for frame in &replay.frames {
        if frame.frame < 0 {
            return Err(ReplayError::Serialization(format!(
                "frames must only contain non-negative frame numbers (frame >= 0), got frame {}; pass negative countdown frames in countdown_frames",
                frame.frame
            )));
        }
    }
    for frame in &replay.countdown_frames {
        if frame.frame >= 0 {
            return Err(ReplayError::Serialization(format!(
                "countdown_frames must only contain negative frame numbers (frame < 0), got frame {}",
                frame.frame
            )));
        }
    }

    let has_countdown = !replay.countdown_frames.is_empty();
    let has_pauses = !replay.pauses.is_empty();
    let is_pre_go_abort = replay.match_end.final_frame < 0;

    let has_cheats = !replay.cheat_codes.is_empty();
    if replay.has_cheat_code_data == Some(false) && has_cheats {
        return Err(ReplayError::Serialization(
            "cannot set has_cheat_code_data to false when cheat_codes is non-empty".to_string(),
        ));
    }
    let include_cheat_code = replay.has_cheat_code_data == Some(true) || has_cheats;

    let has_save_data_groups = !replay.save_data.is_empty();
    if replay.has_save_data == Some(false) && has_save_data_groups {
        return Err(ReplayError::Serialization(
            "cannot set has_save_data to false when save_data is non-empty".to_string(),
        ));
    }

    let session_settings = replay.session_settings.as_ref();
    let is_legacy_session_settings =
        session_settings.is_some_and(|s| s.legacy_save_loading_disabled.is_some());
    if let Some(ss) = session_settings {
        if ss.save_source.is_some() && ss.legacy_save_loading_disabled.is_some() {
            return Err(ReplayError::Serialization(
                "SessionSettings cannot specify both save_source and legacy_save_loading_disabled"
                    .to_string(),
            ));
        }
    }
    if is_legacy_session_settings && (replay.has_save_data == Some(true) || has_save_data_groups) {
        return Err(ReplayError::Serialization(
            "SessionSettings.legacy_save_loading_disabled cannot be combined with SaveData (0x0E) — use save_source instead".to_string(),
        ));
    }
    if session_settings.is_some()
        && !is_legacy_session_settings
        && replay.has_save_data == Some(false)
    {
        return Err(ReplayError::Serialization(
            "cannot set has_save_data to false when writing non-legacy SessionSettings (spec §4.4 requires declaring 0x0E for save_source)".to_string(),
        ));
    }
    let include_save_data = replay.has_save_data == Some(true)
        || has_save_data_groups
        || (session_settings.is_some() && !is_legacy_session_settings);

    let has_rom_patches = !replay.rom_patches.is_empty();
    if replay.has_rom_patch_data == Some(false) && has_rom_patches {
        return Err(ReplayError::Serialization(
            "cannot set has_rom_patch_data to false when rom_patches is non-empty".to_string(),
        ));
    }
    let include_rom_patch = replay.has_rom_patch_data == Some(true) || has_rom_patches;

    let has_remix_settings_obj = replay.remix_settings.is_some();

    if is_smash64
        && replay.input_kind == Some(InputKind::Processed)
        && replay
            .match_settings
            .as_ref()
            .is_some_and(|ms| ms.backup_error_flags.is_some())
    {
        return Err(ReplayError::Serialization(
            "input_kind \"processed\" conflicts with match_settings.backup_error_flags: that byte exists only in raw-input (family_version 6+) files".to_string(),
        ));
    }

    let all_items: Vec<&ItemUpdate> = if is_smash64 {
        replay
            .countdown_frames
            .iter()
            .chain(replay.frames.iter())
            .flat_map(|f| f.items.iter())
            .collect()
    } else {
        Vec::new()
    };
    let has_holder_port_item = all_items.iter().any(|item| item.holder_port.is_some());
    let session_has_plugin_fields = has_plugin_fields(session_settings);

    let v7_trigger = if !is_smash64 {
        None
    } else if has_holder_port_item {
        Some("ItemUpdate.holder_port")
    } else if session_has_plugin_fields {
        Some("SessionSettings gfx_plugin/rsp_plugin/frame_buffer_emulation")
    } else if replay.has_item_holder_data == Some(true) {
        Some("has_item_holder_data: true")
    } else {
        None
    };

    if is_smash64
        && replay.has_item_holder_data == Some(false)
        && (has_holder_port_item || session_has_plugin_fields)
    {
        let trigger = v7_trigger.unwrap_or("v7 data");
        return Err(ReplayError::Serialization(format!(
            "cannot set has_item_holder_data to false when v7 data is present ({trigger})"
        )));
    }

    let has_v7_data = v7_trigger.is_some();
    if let Some(trigger) = v7_trigger {
        if replay.input_kind != Some(InputKind::Raw) {
            return Err(ReplayError::Serialization(format!(
                "{trigger} requires family_version 7, which holds raw input: pass input_kind = Some(InputKind::Raw)"
            )));
        }
        for (idx, item) in all_items.iter().enumerate() {
            if item.holder_port.is_none() {
                return Err(ReplayError::Serialization(format!(
                    "family_version 7 requires every ItemUpdate to set holder_port (0-3, or {ITEM_NOT_HELD} for not held); item {idx} has None"
                )));
            }
        }
    }

    let has_v6_data = is_smash64
        && (has_v7_data
            || replay.input_kind == Some(InputKind::Raw)
            || replay
                .match_settings
                .as_ref()
                .is_some_and(|ms| ms.backup_error_flags.is_some()));

    let has_v5_match_settings = replay
        .match_settings
        .as_ref()
        .is_some_and(|ms| ms.scene_frame_counter.is_some() || ms.item_toggles.is_some())
        || has_v6_data;

    if is_smash64
        && replay.has_remix_settings == Some(false)
        && (has_remix_settings_obj || has_v5_match_settings)
    {
        return Err(ReplayError::Serialization(
            "cannot set has_remix_settings to false when v5+ data (remix_settings, scene_frame_counter, item_toggles, backup_error_flags, holder_port, plugin fields, or input_kind Raw) is present".to_string(),
        ));
    }

    let has_v5_data = is_smash64
        && (replay.has_remix_settings == Some(true)
            || has_remix_settings_obj
            || has_v5_match_settings);

    if is_smash64
        && replay.has_pause_data == Some(false)
        && (has_countdown || has_pauses || is_pre_go_abort || has_v5_data)
    {
        return Err(ReplayError::Serialization(
            "cannot set has_pause_data to false when v4/v5 data (countdown_frames, pauses, final_frame < 0, or v5 fields) is present".to_string(),
        ));
    }

    let has_v4_data = is_smash64
        && (has_v5_data
            || replay.has_pause_data == Some(true)
            || has_countdown
            || has_pauses
            || is_pre_go_abort);

    let family_version: u16 = if !is_smash64 {
        0
    } else if has_v7_data {
        SMASH_64_FAMILY_VERSION
    } else if has_v6_data {
        6
    } else if has_v5_data {
        5
    } else if has_v4_data {
        4
    } else {
        3
    };

    if is_smash64 {
        let mut seen_after_frames = BTreeSet::new();
        for span in &replay.pauses {
            if !seen_after_frames.insert(span.after_frame) {
                return Err(ReplayError::Serialization(format!(
                    "duplicate PauseSpan for after_frame {}",
                    span.after_frame
                )));
            }
        }
    }

    let extended_session_settings = session_settings.is_some()
        && if is_smash64 {
            family_version >= 7
        } else {
            session_has_plugin_fields
        };

    let mut event_stream = BinaryWriter::new();
    write_event_payloads(
        &mut event_stream,
        EventPayloadsOptions {
            is_smash64,
            family_version,
            include_session_settings: session_settings.is_some(),
            extended_session_settings,
            include_cheat_code,
            include_save_data,
            include_rom_patch,
        },
    );
    write_match_start(&mut event_stream, &replay.match_start);

    if let Some(ss) = session_settings {
        write_session_settings(&mut event_stream, ss, extended_session_settings)?;
    }
    for cheat in &replay.cheat_codes {
        write_cheat_code(&mut event_stream, cheat);
    }
    for group in &replay.save_data {
        write_save_data_group(&mut event_stream, group)?;
    }
    for patch in &replay.rom_patches {
        write_rom_patch(&mut event_stream, patch)?;
    }
    if is_smash64 {
        if let Some(ms) = &replay.match_settings {
            write_match_settings(
                &mut event_stream,
                ms,
                family_version >= 5,
                family_version >= 6,
            );
        }
        if let Some(rs) = &replay.remix_settings {
            write_remix_settings(&mut event_stream, rs)?;
        }
    }

    let mut sorted_frames: Vec<&Frame> = if is_smash64 {
        replay
            .countdown_frames
            .iter()
            .chain(replay.frames.iter())
            .collect()
    } else {
        replay.frames.iter().collect()
    };
    sorted_frames.sort_by_key(|f| f.frame);

    let mut sorted_pauses: Vec<&PauseSpan> = if is_smash64 {
        replay.pauses.iter().collect()
    } else {
        Vec::new()
    };
    sorted_pauses.sort_by_key(|p| p.after_frame);

    let mut pause_cursor = 0usize;
    for frame in sorted_frames {
        while pause_cursor < sorted_pauses.len()
            && sorted_pauses[pause_cursor].after_frame < frame.frame
        {
            write_pause_span(&mut event_stream, sorted_pauses[pause_cursor])?;
            pause_cursor += 1;
        }

        for (port_idx, slot) in frame.ports.iter().enumerate() {
            let Some(port_data) = slot else {
                continue;
            };
            let port = port_idx as PortIndex;
            let ctrl = ControllerInput::from(&port_data.input);
            write_input_frame(&mut event_stream, frame.frame, port, ctrl);
            if is_smash64 {
                if let Some(state) = &port_data.state {
                    write_state_frame(&mut event_stream, state)?;
                }
            }
        }

        if is_smash64 {
            if let Some(seed) = frame.rng_seed {
                write_rng_seed(&mut event_stream, frame.frame, seed);
            }
            for item in &frame.items {
                write_item_update(&mut event_stream, item, family_version >= 7)?;
            }
            if frame.hazard_flags != 0 {
                write_stage_hazard_update(&mut event_stream, frame.frame, frame.hazard_flags);
            }
            while pause_cursor < sorted_pauses.len()
                && sorted_pauses[pause_cursor].after_frame == frame.frame
            {
                write_pause_span(&mut event_stream, sorted_pauses[pause_cursor])?;
                pause_cursor += 1;
            }
        }
    }

    while pause_cursor < sorted_pauses.len() {
        write_pause_span(&mut event_stream, sorted_pauses[pause_cursor])?;
        pause_cursor += 1;
    }

    write_match_end(&mut event_stream, &replay.match_end);
    if is_smash64 {
        if let Some(result) = &replay.match_result {
            write_match_result(&mut event_stream, result);
        }
    }

    let event_bytes = event_stream.into_vec();
    let uncompressed_len = u32::try_from(event_bytes.len()).map_err(|_| {
        ReplayError::Serialization("uncompressed event stream exceeds 4 GiB".to_string())
    })?;
    let compressed = deflate(&event_bytes)?;
    let compressed_len = u32::try_from(compressed.len()).map_err(|_| {
        ReplayError::Serialization("compressed event stream exceeds 4 GiB".to_string())
    })?;

    let header_size = if replay.file_id.is_some() {
        V7_HEADER_SIZE
    } else {
        HEADER_SIZE
    };
    let mut out = BinaryWriter::with_capacity(header_size + compressed.len());
    out.write_bytes(MAGIC);
    out.write_u8(if replay.file_id.is_some() {
        FORMAT_VERSION
    } else {
        V6_FORMAT_VERSION
    });
    out.write_u16(family_version);
    out.write_u8(0); // reserved
    out.write_fixed_string(game_family, GAME_FAMILY_WIDTH);
    out.write_fixed_string(&replay.good_name, GOOD_NAME_WIDTH);
    out.write_fixed_string(&replay.client_name, CLIENT_NAME_WIDTH);
    out.write_u64(replay.recorded_at_epoch_millis);
    out.write_u32(uncompressed_len);
    out.write_u32(compressed_len);
    if let Some(file_id) = replay.file_id {
        out.write_bytes(file_id.as_bytes());
    }
    debug_assert_eq!(out.len(), header_size);
    out.write_bytes(&compressed);

    Ok(out.into_vec())
}

struct EventPayloadsOptions {
    is_smash64: bool,
    family_version: u16,
    include_session_settings: bool,
    extended_session_settings: bool,
    include_cheat_code: bool,
    include_save_data: bool,
    include_rom_patch: bool,
}

fn write_event_payloads(w: &mut BinaryWriter, options: EventPayloadsOptions) {
    let mut entries: Vec<(EventCode, u16)> = vec![
        (EventCode::MatchStart, MATCH_START_SIZE),
        (EventCode::InputFrame, INPUT_FRAME_SIZE),
        (EventCode::MatchEnd, MATCH_END_SIZE),
    ];
    if options.include_session_settings {
        let size = if options.extended_session_settings {
            SESSION_SETTINGS_SIZE_FAMILY_V7 as u16
        } else {
            SESSION_SETTINGS_SIZE as u16
        };
        entries.push((EventCode::SessionSettings, size));
    }
    if options.include_cheat_code {
        entries.push((EventCode::CheatCode, CHEAT_CODE_SIZE));
    }
    if options.include_save_data {
        entries.push((EventCode::SaveData, SAVE_DATA_SIZE));
    }
    if options.include_rom_patch {
        entries.push((EventCode::RomPatch, ROM_PATCH_SIZE));
    }
    if options.is_smash64 {
        let item_size = if options.family_version >= 7 {
            ITEM_UPDATE_SIZE_FAMILY_V7 as u16
        } else {
            ITEM_UPDATE_SIZE
        };
        let match_settings_size = if options.family_version >= 6 {
            MATCH_SETTINGS_SIZE_FAMILY_V6 as u16
        } else if options.family_version >= 5 {
            MATCH_SETTINGS_SIZE_FAMILY_V5 as u16
        } else {
            MATCH_SETTINGS_SIZE_FAMILY_V4 as u16
        };
        entries.push((EventCode::StateFrame, STATE_FRAME_SIZE));
        entries.push((EventCode::ItemUpdate, item_size));
        entries.push((EventCode::StageHazardUpdate, STAGE_HAZARD_UPDATE_SIZE));
        entries.push((EventCode::MatchSettings, match_settings_size));
        entries.push((EventCode::MatchResult, MATCH_RESULT_SIZE));
        entries.push((EventCode::RngSeed, RNG_SEED_SIZE));
        if options.family_version >= 4 {
            entries.push((EventCode::PauseFrame, PAUSE_FRAME_SIZE));
        }
        if options.family_version >= 5 {
            entries.push((EventCode::RemixSettings, REMIX_SETTINGS_SIZE));
        }
    }

    w.write_u8(EventCode::EventPayloads.as_u8());
    w.write_u8(entries.len() as u8);
    for (code, size) in entries {
        w.write_u8(code.as_u8());
        w.write_u16(size);
    }
}

fn write_match_start(w: &mut BinaryWriter, match_start: &MatchStart) {
    w.write_u8(EventCode::MatchStart.as_u8());
    for name in &match_start.player_names {
        w.write_fixed_string(name, PLAYER_NAME_WIDTH);
    }
    for &slot in &match_start.slot_type {
        w.write_u8(slot.to_wire());
    }
}

fn has_plugin_fields(settings: Option<&SessionSettings>) -> bool {
    settings.is_some_and(|s| {
        s.gfx_plugin.is_some() || s.rsp_plugin.is_some() || s.frame_buffer_emulation.is_some()
    })
}

fn check_plugin_id<'a>(name: &str, value: Option<&'a str>) -> Result<&'a str, ReplayError> {
    let id = value.unwrap_or("");
    if id.contains('\0') {
        return Err(ReplayError::Serialization(format!(
            "invalid SessionSettings.{name} ({id:?}): must not contain NUL"
        )));
    }
    Ok(id)
}

fn write_session_settings(
    w: &mut BinaryWriter,
    settings: &SessionSettings,
    extended: bool,
) -> Result<(), ReplayError> {
    if !extended && has_plugin_fields(Some(settings)) {
        return Err(ReplayError::Serialization(
            "SessionSettings plugin fields cannot be written below family_version 7".to_string(),
        ));
    }

    let (gfx_plugin, rsp_plugin, frame_buffer_emulation) = if extended {
        (
            check_plugin_id("gfx_plugin", settings.gfx_plugin.as_deref())?,
            check_plugin_id("rsp_plugin", settings.rsp_plugin.as_deref())?,
            settings
                .frame_buffer_emulation
                .unwrap_or(FRAME_BUFFER_EMULATION_UNKNOWN),
        )
    } else {
        ("", "", FRAME_BUFFER_EMULATION_UNKNOWN)
    };

    let byte_0f = match settings.legacy_save_loading_disabled {
        Some(disabled) => u8::from(disabled),
        None => settings.save_source.unwrap_or(SaveSource::OWN),
    };

    w.write_u8(EventCode::SessionSettings.as_u8());
    w.write_u32(settings.count_per_op);
    w.write_u32(settings.count_per_op_denom_pot);
    w.write_i32(settings.si_dma_duration);
    w.write_u8(u8::from(settings.expansion_pak));
    w.write_u8(settings.save_type);
    w.write_u8(u8::from(settings.randomize_interrupt));
    w.write_u8(byte_0f);
    if extended {
        w.write_fixed_string(gfx_plugin, PLUGIN_ID_WIDTH);
        w.write_fixed_string(rsp_plugin, PLUGIN_ID_WIDTH);
        w.write_u8(frame_buffer_emulation);
    }
    Ok(())
}

fn write_cheat_code(w: &mut BinaryWriter, cheat: &CheatCode) {
    w.write_u8(EventCode::CheatCode.as_u8());
    w.write_i32(cheat.frame);
    w.write_u16(cheat.cheat_index);
    w.write_u32(cheat.address);
    w.write_u32(cheat.value);
}

fn write_save_data_group(w: &mut BinaryWriter, group: &SaveDataGroup) -> Result<(), ReplayError> {
    if group.kind > SaveDataKind::CONTROLLER_PAK_4 {
        return Err(ReplayError::Serialization(format!(
            "invalid SaveDataGroup.kind ({}): must be in {}..={}",
            group.kind,
            SaveDataKind::EEPROM,
            SaveDataKind::CONTROLLER_PAK_4
        )));
    }
    let total_size = u32::try_from(group.data.len()).map_err(|_| {
        ReplayError::Serialization("SaveDataGroup.data length exceeds u32::MAX".to_string())
    })?;

    if total_size == 0 {
        w.write_u8(EventCode::SaveData.as_u8());
        w.write_i32(group.frame);
        w.write_u8(group.kind);
        w.write_zeros(3);
        w.write_u32(0);
        w.write_u32(0);
        w.write_zeros(SAVE_DATA_CHUNK_BYTES);
        return Ok(());
    }

    for (chunk_idx, slice) in group.data.chunks(SAVE_DATA_CHUNK_BYTES).enumerate() {
        let offset = u32::try_from(chunk_idx * SAVE_DATA_CHUNK_BYTES).map_err(|_| {
            ReplayError::Serialization("SaveDataGroup offset exceeds u32::MAX".to_string())
        })?;
        w.write_u8(EventCode::SaveData.as_u8());
        w.write_i32(group.frame);
        w.write_u8(group.kind);
        w.write_zeros(3);
        w.write_u32(total_size);
        w.write_u32(offset);
        w.write_bytes(slice);
        w.write_zeros(SAVE_DATA_CHUNK_BYTES - slice.len());
    }
    Ok(())
}

fn write_rom_patch(w: &mut BinaryWriter, patch: &RomPatch) -> Result<(), ReplayError> {
    if patch.id.contains('\0') {
        return Err(ReplayError::Serialization(format!(
            "invalid RomPatch.id ({:?}): must not contain NUL",
            patch.id
        )));
    }
    if patch.id.len() > ROM_PATCH_ID_WIDTH {
        return Err(ReplayError::Serialization(format!(
            "invalid RomPatch.id ({:?}): {} UTF-8 bytes exceeds {ROM_PATCH_ID_WIDTH}-byte limit",
            patch.id,
            patch.id.len()
        )));
    }
    if patch.param.contains('\0') {
        return Err(ReplayError::Serialization(format!(
            "invalid RomPatch.param ({:?}): must not contain NUL",
            patch.param
        )));
    }
    if patch.param.len() > ROM_PATCH_PARAM_WIDTH {
        return Err(ReplayError::Serialization(format!(
            "invalid RomPatch.param: {} UTF-8 bytes exceeds {ROM_PATCH_PARAM_WIDTH}-byte limit",
            patch.param.len()
        )));
    }
    w.write_u8(EventCode::RomPatch.as_u8());
    w.write_u8(patch.kind);
    w.write_u8(patch.fix_number);
    w.write_zeros(2);
    w.write_u64(patch.hash);
    w.write_fixed_string(&patch.id, ROM_PATCH_ID_WIDTH);
    w.write_fixed_string(&patch.param, ROM_PATCH_PARAM_WIDTH);
    Ok(())
}

fn write_remix_settings_kind(
    w: &mut BinaryWriter,
    kind: u8,
    capture_source: u8,
    values: &[u32],
) -> Result<(), ReplayError> {
    let total_count = u32::try_from(values.len()).map_err(|_| {
        ReplayError::Serialization(format!("RemixSettings kind {kind} length exceeds u32::MAX"))
    })?;

    if total_count == 0 {
        w.write_u8(EventCode::RemixSettings.as_u8());
        w.write_u8(kind);
        w.write_u8(capture_source);
        w.write_zeros(2);
        w.write_u32(0);
        w.write_u32(0);
        for _ in 0..REMIX_SETTINGS_CHUNK_ELEMENTS {
            w.write_u32(0);
        }
        return Ok(());
    }

    for (chunk_idx, slice) in values.chunks(REMIX_SETTINGS_CHUNK_ELEMENTS).enumerate() {
        let offset = u32::try_from(chunk_idx * REMIX_SETTINGS_CHUNK_ELEMENTS).map_err(|_| {
            ReplayError::Serialization(format!("RemixSettings kind {kind} offset exceeds u32::MAX"))
        })?;
        w.write_u8(EventCode::RemixSettings.as_u8());
        w.write_u8(kind);
        w.write_u8(capture_source);
        w.write_zeros(2);
        w.write_u32(total_count);
        w.write_u32(offset);
        for &val in slice {
            w.write_u32(val);
        }
        for _ in slice.len()..REMIX_SETTINGS_CHUNK_ELEMENTS {
            w.write_u32(0);
        }
    }
    Ok(())
}

fn write_remix_settings(w: &mut BinaryWriter, rs: &RemixSettingsData) -> Result<(), ReplayError> {
    let malformed: BTreeSet<u8> = rs.malformed_kinds.iter().copied().collect();
    if malformed.contains(&RemixSettingsKind::CSS_DEBUG_MENU)
        || malformed.contains(&RemixSettingsKind::MODE_GLOBALS)
    {
        let mut blocked = Vec::new();
        if malformed.contains(&RemixSettingsKind::CSS_DEBUG_MENU) {
            blocked.push("1");
        }
        if malformed.contains(&RemixSettingsKind::MODE_GLOBALS) {
            blocked.push("2");
        }
        return Err(ReplayError::Serialization(format!(
            "refusing to serialize RemixSettings with malformed kind(s) [{}]: kind 1 and kind 2 have no on-wire invalid marker and cannot be silently dropped",
            blocked.join(", ")
        )));
    }

    if malformed.contains(&RemixSettingsKind::TOGGLES) {
        write_remix_settings_kind(
            w,
            RemixSettingsKind::TOGGLES,
            rs.toggles_capture_source.unwrap_or(0),
            &[],
        )?;
    } else if let Some(toggles) = &rs.toggles {
        write_remix_settings_kind(
            w,
            RemixSettingsKind::TOGGLES,
            rs.toggles_capture_source.unwrap_or(0),
            toggles,
        )?;
    } else if let Some(cs) = rs.toggles_capture_source {
        write_remix_settings_kind(w, RemixSettingsKind::TOGGLES, cs, &[])?;
    }

    if let Some(css) = &rs.css_debug_menu {
        write_remix_settings_kind(
            w,
            RemixSettingsKind::CSS_DEBUG_MENU,
            rs.css_debug_menu_capture_source.unwrap_or(0),
            css,
        )?;
    }

    if let Some(globals) = &rs.mode_globals {
        write_remix_settings_kind(
            w,
            RemixSettingsKind::MODE_GLOBALS,
            rs.mode_globals_capture_source.unwrap_or(0),
            globals,
        )?;
    }

    Ok(())
}

fn write_match_settings(
    w: &mut BinaryWriter,
    settings: &MatchSettings,
    include_v5_fields: bool,
    include_v6_fields: bool,
) {
    w.write_u8(EventCode::MatchSettings.as_u8());
    w.write_u8(settings.stage_id);
    w.write_u8(settings.game_type);
    w.write_u8(settings.stock_count_setting);
    w.write_u8(settings.time_limit_minutes);
    w.write_u8(settings.damage_ratio);
    w.write_u8(settings.item_frequency);
    w.write_u8(u8::from(settings.teams_enabled));
    w.write_u8(settings.handicap_mode.to_wire());
    w.write_bytes(&settings.character_id);
    w.write_bytes(&settings.costume_id);
    w.write_bytes(&settings.team_color);
    w.write_bytes(&settings.port_team);
    w.write_bytes(&settings.port_handicap);
    w.write_bytes(&settings.port_cpu_level);

    w.write_i32(settings.rng_seed.unwrap_or(0));
    let gp = settings.gameplay_settings.unwrap_or_default();
    w.write_u8(gp.hitstun);
    w.write_u8(gp.hitlag);
    w.write_u8(gp.di);
    w.write_u8(gp.japanese_sounds);
    w.write_u8(gp.japanese_stun_sleep);
    w.write_u8(gp.momentum_slide);
    w.write_u8(gp.shield_stun);
    w.write_u8(gp.z_cancel);
    w.write_u8(gp.punish_failed_z_cancel);
    w.write_u8(gp.improved_ai);
    w.write_u8(gp.tripping);
    w.write_u8(gp.rage);
    w.write_u8(gp.footstool_jumping);
    w.write_u8(gp.air_dodging);
    w.write_u8(gp.jab_locking);
    w.write_u8(gp.edge_c_jumping);
    w.write_u8(gp.perfect_shielding);
    w.write_u8(gp.parrying);
    w.write_u8(gp.spot_dodging);
    w.write_u8(gp.fast_fall_aerials);
    w.write_u8(gp.ledge_trumping);
    w.write_u8(gp.wall_teching);
    w.write_u8(gp.charge_smashes);
    w.write_u8(gp.item_containers);
    w.write_u8(gp.game_speed);
    w.write_u8(gp.special_zoom);
    w.write_u8(gp.blastzone_warp);
    w.write_u8(gp.single_button_mode);
    w.write_u8(gp.all_items_r_drop_aerial);
    w.write_u8(gp.move_staling);
    w.write_u8(gp.stopwatch_item);

    let sp = settings.stage_settings.unwrap_or_default();
    w.write_u8(sp.stage_select_layout);
    w.write_u8(sp.hazard_mode);
    w.write_u8(sp.whispy_mode);
    w.write_u8(sp.saffron_pokemon_rate);
    w.write_u8(sp.pokemon_announcer);
    w.write_u8(sp.dragon_king_hud);
    w.write_u8(sp.camera_mode);
    w.write_u8(sp.yoshi_island_cloud_anims);

    w.write_u8(u8::from(settings.team_attack.unwrap_or(false)));
    w.write_i32(settings.scene_seed.unwrap_or(0));
    w.write_u8(u8::from(settings.scene_seed_valid.unwrap_or(false)));
    w.write_u16(settings.scene_seed_draws.unwrap_or(0));
    w.write_i32(settings.scene_seed_prev.unwrap_or(0));

    if include_v5_fields {
        w.write_u32(settings.scene_frame_counter.unwrap_or(0));
        w.write_u64(settings.item_toggles.unwrap_or(0));
    }
    if include_v6_fields {
        w.write_u8(settings.backup_error_flags.unwrap_or(0));
    }
}

fn write_input_frame(w: &mut BinaryWriter, frame: i32, port: PortIndex, input: ControllerInput) {
    w.write_u8(EventCode::InputFrame.as_u8());
    w.write_i32(frame);
    w.write_u8(port);
    w.write_u16(input.buttons);
    w.write_i8(input.stick_x);
    w.write_i8(input.stick_y);
}

fn write_state_frame(w: &mut BinaryWriter, state: &StateFrame) -> Result<(), ReplayError> {
    if state.port > 3 {
        return Err(ReplayError::Serialization(format!(
            "invalid StateFrame.port ({}): must be 0-3",
            state.port
        )));
    }
    w.write_u8(EventCode::StateFrame.as_u8());
    w.write_i32(state.frame);
    w.write_u8(state.port);
    w.write_u8(state.character_id);
    w.write_u16(state.action_state_id);
    w.write_f32(state.position_x);
    w.write_f32(state.position_y);
    w.write_i32(state.facing_direction);
    w.write_f32(state.velocity_x);
    w.write_f32(state.velocity_y);
    w.write_u32(state.damage_percent);
    w.write_i8(state.stocks_remaining);
    w.write_u8(state.jumps_remaining);
    w.write_u8(u8::from(!state.grounded));
    w.write_u8(state.hurtbox_state);
    w.write_u16(state.hitstun_counter);
    w.write_u32(state.action_frame_counter);
    w.write_u32(state.combo_hit_count);
    w.write_u32(state.combo_damage);
    w.write_f32(state.scale_x.unwrap_or(0.0));
    w.write_f32(state.scale_y.unwrap_or(0.0));
    w.write_i32(state.character_specific.unwrap_or(0));
    w.write_i32(state.shield_health.unwrap_or(0));
    w.write_u8(state.special_hit_status.unwrap_or(0));
    w.write_f32(state.knockback_resist.unwrap_or(0.0));
    Ok(())
}

fn write_item_update(
    w: &mut BinaryWriter,
    item: &ItemUpdate,
    with_holder_port: bool,
) -> Result<(), ReplayError> {
    if with_holder_port {
        let holder_port = item.holder_port.unwrap_or(ITEM_NOT_HELD);
        if holder_port > 3 && holder_port != ITEM_NOT_HELD {
            return Err(ReplayError::Serialization(format!(
                "invalid ItemUpdate.holder_port ({holder_port}): must be 0-3 or {ITEM_NOT_HELD} (not held)"
            )));
        }
    }
    w.write_u8(EventCode::ItemUpdate.as_u8());
    w.write_i32(item.frame);
    w.write_u32(item.object_address);
    w.write_u8(item.link_id);
    w.write_i32(item.kind);
    w.write_f32(item.position_x);
    w.write_f32(item.position_y);
    w.write_f32(item.position_z);
    w.write_f32(item.scale_x.unwrap_or(0.0));
    w.write_f32(item.scale_y.unwrap_or(0.0));
    if with_holder_port {
        w.write_u8(item.holder_port.unwrap_or(ITEM_NOT_HELD));
    }
    Ok(())
}

fn write_stage_hazard_update(w: &mut BinaryWriter, frame: i32, hazard_flags: u8) {
    w.write_u8(EventCode::StageHazardUpdate.as_u8());
    w.write_i32(frame);
    w.write_u8(hazard_flags);
}

fn write_rng_seed(w: &mut BinaryWriter, frame: i32, seed: i32) {
    w.write_u8(EventCode::RngSeed.as_u8());
    w.write_i32(frame);
    w.write_i32(seed);
}

fn write_pause_frame(w: &mut BinaryWriter, pf: &PauseFrame) {
    w.write_u8(EventCode::PauseFrame.as_u8());
    w.write_i32(pf.frame);
    w.write_u32(pf.pause_index);
    w.write_u8(pf.port);
    w.write_u16(pf.buttons);
    w.write_i8(pf.stick_x);
    w.write_i8(pf.stick_y);
    w.write_u8(pf.pausing_port);
}

fn write_pause_span(w: &mut BinaryWriter, span: &PauseSpan) -> Result<(), ReplayError> {
    if span.after_frame < 0 {
        return Err(ReplayError::Serialization(format!(
            "invalid PauseSpan.after_frame ({}): must be >= 0",
            span.after_frame
        )));
    }
    if span.pausing_port > 3 {
        return Err(ReplayError::Serialization(format!(
            "invalid PauseSpan.pausing_port ({}): must be 0-3",
            span.pausing_port
        )));
    }

    let mut sorted_frames: Vec<_> = span.frames.iter().collect();
    sorted_frames.sort_by_key(|pf| pf.pause_index);
    let mut seen_pause_indices = BTreeSet::new();

    for pf in sorted_frames {
        if pf.frame != span.after_frame {
            return Err(ReplayError::Serialization(format!(
                "PauseSpan mismatch: PausedFrame.frame ({}) does not match PauseSpan.after_frame ({})",
                pf.frame, span.after_frame
            )));
        }
        if pf.pausing_port != span.pausing_port {
            return Err(ReplayError::Serialization(format!(
                "PauseSpan mismatch at frame {} pause_index {}: PausedFrame.pausing_port ({}) does not match PauseSpan.pausing_port ({})",
                span.after_frame, pf.pause_index, pf.pausing_port, span.pausing_port
            )));
        }
        if !seen_pause_indices.insert(pf.pause_index) {
            return Err(ReplayError::Serialization(format!(
                "duplicate PausedFrame pause_index {} in PauseSpan at after_frame {}",
                pf.pause_index, span.after_frame
            )));
        }

        for (port_idx, maybe_ev) in pf.ports.iter().enumerate() {
            let Some(port_event) = maybe_ev else {
                continue;
            };
            let port = port_idx as PortIndex;
            if port_event.frame != span.after_frame {
                return Err(ReplayError::Serialization(format!(
                    "PauseFrame mismatch at frame {} pause_index {} port {port}: PauseFrame.frame ({}) does not match PauseSpan.after_frame ({})",
                    span.after_frame, pf.pause_index, port_event.frame, span.after_frame
                )));
            }
            if port_event.pause_index != pf.pause_index {
                return Err(ReplayError::Serialization(format!(
                    "PauseFrame mismatch at frame {} pause_index {} port {port}: PauseFrame.pause_index ({}) does not match PausedFrame.pause_index ({})",
                    span.after_frame, pf.pause_index, port_event.pause_index, pf.pause_index
                )));
            }
            if port_event.port != port {
                return Err(ReplayError::Serialization(format!(
                    "PauseFrame mismatch at frame {} pause_index {} port {port}: PauseFrame.port ({}) does not match port index ({port})",
                    span.after_frame, pf.pause_index, port_event.port
                )));
            }
            if port_event.pausing_port != span.pausing_port {
                return Err(ReplayError::Serialization(format!(
                    "PauseFrame mismatch at frame {} pause_index {} port {port}: PauseFrame.pausing_port ({}) does not match PauseSpan.pausing_port ({})",
                    span.after_frame, pf.pause_index, port_event.pausing_port, span.pausing_port
                )));
            }
            write_pause_frame(w, port_event);
        }
    }

    Ok(())
}

fn write_match_end(w: &mut BinaryWriter, match_end: &MatchEnd) {
    w.write_u8(EventCode::MatchEnd.as_u8());
    w.write_i32(match_end.final_frame);
    w.write_u8(match_end.end_reason.to_wire());
}

fn write_match_result(w: &mut BinaryWriter, result: &MatchResult) {
    w.write_u8(EventCode::MatchResult.as_u8());
    for &placement in &result.placements {
        w.write_i8(placement);
    }
}
