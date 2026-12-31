#![allow(dead_code)]

use rmgr::compression::deflate;
use rmgr::constants::{
    CLIENT_NAME_WIDTH, GAME_FAMILY_WIDTH, GOOD_NAME_WIDTH, HEADER_SIZE, MAGIC, SMASH_64_FAMILY,
    SMASH_64_FAMILY_VERSION, V5_HEADER_SIZE, V6_FORMAT_VERSION,
};
use rmgr::file_id::{parse_file_id, FileId};
use rmgr::types::{
    Frame, FramePortData, GameEndReason, HandicapMode, InputFrame, ItemUpdate, MatchEnd,
    MatchResult, MatchSettings, MatchStart, PauseFrame, PauseSpan, PausedFrame, PortIndex,
    RemixGameplaySettings, RemixStageSettings, SerializableReplay, SlotType, StateFrame,
    PORT_COUNT,
};

pub(crate) fn test_file_id() -> FileId {
    parse_file_id("123e4567-e89b-42d3-a456-426614174000").unwrap()
}

pub(crate) fn make_match_start() -> MatchStart {
    MatchStart {
        player_names: [
            "Alice".to_string(),
            "Bob".to_string(),
            String::new(),
            String::new(),
        ],
        slot_type: [
            SlotType::Human,
            SlotType::Human,
            SlotType::Empty,
            SlotType::Empty,
        ],
    }
}

pub(crate) fn make_match_settings() -> MatchSettings {
    MatchSettings {
        stage_id: 0x10,
        game_type: 2,
        stock_count_setting: 2,
        time_limit_minutes: 100,
        damage_ratio: 100,
        item_frequency: 0,
        teams_enabled: false,
        handicap_mode: HandicapMode::Off,
        character_id: [0x0b, 0x01, 0, 0],
        costume_id: [0, 0, 0, 0],
        team_color: [0, 0, 0, 0],
        port_team: [0, 0, 0, 0],
        port_handicap: [0, 0, 0, 0],
        port_cpu_level: [0, 0, 0, 0],
        rng_seed: Some(0),
        gameplay_settings: Some(RemixGameplaySettings::default()),
        stage_settings: Some(RemixStageSettings::default()),
        team_attack: Some(false),
        scene_seed: Some(0),
        scene_seed_valid: Some(false),
        scene_seed_draws: Some(0),
        scene_seed_prev: Some(0),
        scene_frame_counter: None,
        item_toggles: None,
        backup_error_flags: None,
    }
}

pub(crate) fn make_item_update(frame: i32) -> ItemUpdate {
    ItemUpdate {
        frame,
        object_address: 0x8010_0000,
        link_id: 5,
        kind: 0x00,
        position_x: 0.0,
        position_y: 0.0,
        position_z: 0.0,
        scale_x: Some(1.0),
        scale_y: Some(1.0),
        holder_port: None,
    }
}

pub(crate) fn make_state_frame(frame: i32, port: PortIndex) -> StateFrame {
    StateFrame {
        frame,
        port,
        character_id: if port == 0 { 0x0b } else { 0x01 },
        action_state_id: 0x00a,
        position_x: 0.0,
        position_y: 0.0,
        facing_direction: 1,
        velocity_x: 0.0,
        velocity_y: 0.0,
        damage_percent: 0,
        stocks_remaining: 2,
        jumps_remaining: 0,
        grounded: true,
        hurtbox_state: 1,
        hitstun_counter: 0,
        action_frame_counter: u32::try_from(frame.max(0)).unwrap_or(0),
        combo_hit_count: 0,
        combo_damage: 0,
        scale_x: Some(1.0),
        scale_y: Some(1.0),
        character_specific: Some(0),
        shield_health: Some(0),
        special_hit_status: Some(1),
        knockback_resist: Some(0.0),
    }
}

pub(crate) fn make_frame(frame: i32, ports: &[PortIndex], family_recognized: bool) -> Frame {
    let mut slots: [Option<FramePortData>; PORT_COUNT] = Default::default();
    for &port in ports {
        slots[usize::from(port)] = Some(FramePortData {
            input: InputFrame {
                frame,
                port,
                buttons: 0,
                stick_x: 0,
                stick_y: 0,
            },
            state: if family_recognized {
                Some(make_state_frame(frame, port))
            } else {
                None
            },
        });
    }
    Frame {
        frame,
        ports: slots,
        items: Vec::new(),
        hazard_flags: 0,
        rng_seed: None,
    }
}

pub(crate) fn make_paused_frame(
    after_frame: i32,
    pause_index: u32,
    pausing_port: PortIndex,
) -> PausedFrame {
    let mut ports: [Option<PauseFrame>; PORT_COUNT] = [None; PORT_COUNT];
    for (idx, slot) in ports.iter_mut().enumerate() {
        *slot = Some(PauseFrame {
            frame: after_frame,
            pause_index,
            port: idx as PortIndex,
            buttons: 0,
            stick_x: 0,
            stick_y: 0,
            pausing_port,
        });
    }
    PausedFrame {
        frame: after_frame,
        pause_index,
        pausing_port,
        ports,
    }
}

pub(crate) fn make_pause_span(after_frame: i32, count: u32, pausing_port: PortIndex) -> PauseSpan {
    let frames = (0..count)
        .map(|i| make_paused_frame(after_frame, i, pausing_port))
        .collect();
    PauseSpan {
        after_frame,
        pausing_port,
        frames,
    }
}

pub(crate) fn make_replay() -> SerializableReplay {
    SerializableReplay {
        game_family: SMASH_64_FAMILY.to_string(),
        good_name: "SmashRemix2.0.1".to_string(),
        client_name: "RMG-K v0.9.16".to_string(),
        recorded_at_epoch_millis: 1_766_000_000_000,
        file_id: Some(test_file_id()),
        match_start: make_match_start(),
        session_settings: None,
        cheat_codes: Vec::new(),
        has_cheat_code_data: None,
        save_data: Vec::new(),
        has_save_data: None,
        rom_patches: Vec::new(),
        has_rom_patch_data: None,
        match_settings: Some(make_match_settings()),
        input_kind: None,
        remix_settings: None,
        has_remix_settings: None,
        frames: vec![
            make_frame(0, &[0, 1], true),
            make_frame(1, &[0, 1], true),
            make_frame(2, &[0, 1], true),
        ],
        countdown_frames: Vec::new(),
        pauses: Vec::new(),
        has_pause_data: None,
        has_item_holder_data: None,
        match_end: MatchEnd {
            final_frame: 2,
            end_reason: GameEndReason::Normal,
        },
        match_result: Some(MatchResult {
            placements: [1, -1, -1, -1],
        }),
    }
}

pub(crate) fn make_core_only_replay() -> SerializableReplay {
    SerializableReplay {
        game_family: String::new(),
        good_name: "SomeOtherGame".to_string(),
        client_name: "RMG-K v0.9.16".to_string(),
        recorded_at_epoch_millis: 1_766_000_000_000,
        file_id: Some(test_file_id()),
        match_start: make_match_start(),
        session_settings: None,
        cheat_codes: Vec::new(),
        has_cheat_code_data: None,
        save_data: Vec::new(),
        has_save_data: None,
        rom_patches: Vec::new(),
        has_rom_patch_data: None,
        match_settings: None,
        input_kind: None,
        remix_settings: None,
        has_remix_settings: None,
        frames: vec![
            make_frame(0, &[0, 1], false),
            make_frame(1, &[0, 1], false),
            make_frame(2, &[0, 1], false),
        ],
        countdown_frames: Vec::new(),
        pauses: Vec::new(),
        has_pause_data: None,
        has_item_holder_data: None,
        match_end: MatchEnd {
            final_frame: 2,
            end_reason: GameEndReason::Normal,
        },
        match_result: None,
    }
}

fn push_fixed_str(buf: &mut Vec<u8>, s: &str, width: usize) {
    let bytes = s.as_bytes();
    let take = bytes.len().min(width);
    buf.extend_from_slice(&bytes[..take]);
    buf.resize(buf.len() + (width - take), 0);
}

pub(crate) fn build_raw_v6_file(
    event_bytes: &[u8],
    game_family: &str,
    family_version: Option<u16>,
    good_name: Option<&str>,
    client_name: Option<&str>,
) -> Vec<u8> {
    let compressed = deflate(event_bytes).unwrap();
    let fv = family_version.unwrap_or(if game_family.is_empty() {
        0
    } else {
        SMASH_64_FAMILY_VERSION
    });
    let mut out = Vec::with_capacity(HEADER_SIZE + compressed.len());
    out.extend_from_slice(MAGIC);
    out.push(V6_FORMAT_VERSION);
    out.extend_from_slice(&fv.to_le_bytes());
    out.push(0); // reserved
    push_fixed_str(&mut out, game_family, GAME_FAMILY_WIDTH);
    push_fixed_str(
        &mut out,
        good_name.unwrap_or("SmashRemix2.0.1"),
        GOOD_NAME_WIDTH,
    );
    push_fixed_str(
        &mut out,
        client_name.unwrap_or("RMG-K v0.9.16"),
        CLIENT_NAME_WIDTH,
    );
    out.extend_from_slice(&1_766_000_000_000u64.to_le_bytes());
    out.extend_from_slice(&(event_bytes.len() as u32).to_le_bytes());
    out.extend_from_slice(&(compressed.len() as u32).to_le_bytes());
    assert_eq!(out.len(), HEADER_SIZE);
    out.extend_from_slice(&compressed);
    out
}

pub(crate) fn build_raw_v5_file(
    event_bytes: &[u8],
    game_family: &str,
    recorder_schema_version: u32,
) -> Vec<u8> {
    let compressed = deflate(event_bytes).unwrap();
    let mut out = Vec::with_capacity(V5_HEADER_SIZE + compressed.len());
    out.extend_from_slice(MAGIC);
    out.push(5);
    out.extend_from_slice(&[0, 0, 0]);
    push_fixed_str(&mut out, game_family, GAME_FAMILY_WIDTH);
    push_fixed_str(&mut out, "SmashRemix2.0.1", GOOD_NAME_WIDTH);
    out.extend_from_slice(&recorder_schema_version.to_le_bytes());
    out.extend_from_slice(&1_766_000_000_000u64.to_le_bytes());
    out.extend_from_slice(&(event_bytes.len() as u32).to_le_bytes());
    out.extend_from_slice(&(compressed.len() as u32).to_le_bytes());
    assert_eq!(out.len(), V5_HEADER_SIZE);
    out.extend_from_slice(&compressed);
    out
}
