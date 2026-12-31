mod common;

use common::{
    build_raw_v5_file, build_raw_v6_file, make_core_only_replay, make_frame, make_item_update,
    make_match_settings, make_match_start, make_pause_span, make_paused_frame, make_replay,
    make_state_frame, test_file_id,
};
use rmgr::compression::{deflate, inflate};
use rmgr::constants::{
    RemixSettingsCaptureSource, RemixSettingsKind, SaveDataKind, SaveSource,
    BACKUP_ERROR_HALF_STICK_RANGE, CHEAT_INDEX_NONE, FORMAT_VERSION,
    FRAME_BUFFER_EMULATION_UNKNOWN, HEADER_SIZE, ITEM_NOT_HELD, MAGIC, SMASH_64_FAMILY,
    SMASH_64_FAMILY_VERSION, V5_HEADER_SIZE, V6_FORMAT_VERSION, V7_HEADER_SIZE,
};
use rmgr::error::ReplayError;
use rmgr::input::InputKind;
use rmgr::parse::{parse_header, parse_replay};
use rmgr::query::{get_pause_after_frame, get_pause_frames, get_save_data};
use rmgr::remix_settings::{
    get_remix_201_toggle, get_remix_css_debug_menu, get_remix_css_debug_menu_value,
    get_remix_mode_globals, Remix201ToggleKey, REMIX_2_0_1_SRAM_REVISION, REMIX_2_0_1_TOGGLE_COUNT,
};
use rmgr::serialize::serialize_replay;
use rmgr::types::{
    CheatCode, Frame, FramePortData, GameEndReason, HandicapMode, InputFrame, MatchEnd,
    MatchResult, RemixSettingsData, SaveDataGroup, SessionSettings, SlotType,
};

struct RawSpecWriter {
    buf: Vec<u8>,
}

impl RawSpecWriter {
    fn new() -> Self {
        Self { buf: Vec::new() }
    }

    fn u8(&mut self, v: u8) {
        self.buf.push(v);
    }

    fn i8(&mut self, v: i8) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    fn u16(&mut self, v: u16) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    fn i32(&mut self, v: i32) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    fn u32(&mut self, v: u32) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    fn u64(&mut self, v: u64) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    fn f32(&mut self, v: f32) {
        self.buf.extend_from_slice(&v.to_le_bytes());
    }

    fn bytes(&mut self, data: &[u8]) {
        self.buf.extend_from_slice(data);
    }

    fn zeros(&mut self, count: usize) {
        self.buf.resize(self.buf.len() + count, 0);
    }

    fn fixed_ascii(&mut self, s: &str, width: usize) {
        let b = s.as_bytes();
        let take = b.len().min(width);
        self.buf.extend_from_slice(&b[..take]);
        self.zeros(width - take);
    }
}

fn minimal_match_start_event_bytes() -> Vec<u8> {
    let mut w = RawSpecWriter::new();
    w.u8(0x02);
    w.fixed_ascii("Alice", 32);
    w.fixed_ascii("Bob", 32);
    w.zeros(32);
    w.zeros(32);
    w.u8(0);
    w.u8(0);
    w.u8(2);
    w.u8(2);
    w.buf
}

fn extract_decompressed_stream(file: &[u8]) -> Vec<u8> {
    let header = parse_header(file).unwrap();
    let header_size = match header.version {
        5 => V5_HEADER_SIZE,
        6 => HEADER_SIZE,
        7 => V7_HEADER_SIZE,
        _ => unreachable!(),
    };
    let compressed =
        &file[header_size..header_size + usize::try_from(header.compressed_length).unwrap()];
    inflate(compressed).unwrap()
}

#[test]
fn byte_for_byte_spec_cross_check_fv4_with_countdown_and_pauses() {
    let mut replay = make_replay();
    replay.match_settings.as_mut().unwrap().teams_enabled = true;
    replay.match_settings.as_mut().unwrap().handicap_mode = HandicapMode::On;
    replay.match_settings.as_mut().unwrap().port_team = [1, 2, 0, 0];
    replay.match_settings.as_mut().unwrap().port_handicap = [10, 20, 0, 0];
    replay.match_settings.as_mut().unwrap().rng_seed = Some(0x1234_5678);
    {
        let gp = replay
            .match_settings
            .as_mut()
            .unwrap()
            .gameplay_settings
            .as_mut()
            .unwrap();
        gp.hitstun = 1;
        gp.hitlag = 2;
        gp.z_cancel = 3;
        gp.stopwatch_item = 4;
    }
    {
        let st = replay
            .match_settings
            .as_mut()
            .unwrap()
            .stage_settings
            .as_mut()
            .unwrap();
        st.stage_select_layout = 1;
        st.yoshi_island_cloud_anims = 1;
    }
    {
        let ms = replay.match_settings.as_mut().unwrap();
        ms.team_attack = Some(true);
        ms.scene_seed = Some(0x1122_3344);
        ms.scene_seed_valid = Some(true);
        ms.scene_seed_draws = Some(12);
        ms.scene_seed_prev = Some(0x1122_3344);
    }

    let mut countdown = make_frame(-1, &[0], true);
    countdown.ports[0].as_mut().unwrap().input = InputFrame {
        frame: -1,
        port: 0,
        buttons: 0x1000,
        stick_x: 80,
        stick_y: -80,
    };
    countdown.ports[0].as_mut().unwrap().state = Some({
        let mut s = make_state_frame(-1, 0);
        s.action_state_id = 0x0005;
        s.shield_health = Some(55);
        s
    });
    countdown.rng_seed = Some(0x5555_5555);
    replay.countdown_frames = vec![countdown];

    let mut frame0 = make_frame(0, &[0], true);
    frame0.ports[0].as_mut().unwrap().input = InputFrame {
        frame: 0,
        port: 0,
        buttons: 0x8000,
        stick_x: 75,
        stick_y: -40,
    };
    frame0.ports[0].as_mut().unwrap().state = Some({
        let mut s = make_state_frame(0, 0);
        s.character_id = 0x0b;
        s.action_state_id = 0x0014;
        s.position_x = 123.5;
        s.position_y = -45.25;
        s.facing_direction = -1;
        s.velocity_x = 4.5;
        s.velocity_y = -2.25;
        s.damage_percent = 42;
        s.stocks_remaining = 3;
        s.jumps_remaining = 1;
        s.grounded = false;
        s.hurtbox_state = 2;
        s.hitstun_counter = 17;
        s.action_frame_counter = 9;
        s.combo_hit_count = 3;
        s.combo_damage = 28;
        s.scale_x = Some(1.0);
        s.scale_y = Some(1.0);
        s.character_specific = Some(7);
        s.shield_health = Some(55);
        s.special_hit_status = Some(1);
        s.knockback_resist = Some(0.0);
        s
    });
    frame0.rng_seed = Some(-0x7000_0001);
    frame0.hazard_flags = 0x03;
    frame0.items = vec![{
        let mut item = make_item_update(0);
        item.object_address = 0x8020_1234;
        item.link_id = 4;
        item.kind = 0x10;
        item.position_x = 10.5;
        item.position_y = 20.25;
        item.position_z = -0.5;
        item
    }];
    replay.frames = vec![frame0];
    replay.pauses = vec![make_pause_span(0, 1, 0)];
    replay.match_end = MatchEnd {
        final_frame: 0,
        end_reason: GameEndReason::Normal,
    };
    replay.match_result = Some(MatchResult {
        placements: [3, 0, -1, -1],
    });

    let encoded = serialize_replay(&replay).unwrap();

    // Independent spec event-stream construction
    let mut w = RawSpecWriter::new();
    // EventPayloads (10 entries: 3 core + 7 smash64)
    w.u8(0x01);
    w.u8(10);
    w.u8(0x02);
    w.u16(132);
    w.u8(0x03);
    w.u16(9);
    w.u8(0x05);
    w.u16(5);
    w.u8(0x04);
    w.u16(71);
    w.u8(0x06);
    w.u16(33);
    w.u8(0x07);
    w.u16(5);
    w.u8(0x08);
    w.u16(87);
    w.u8(0x09);
    w.u16(4);
    w.u8(0x0c);
    w.u16(8);
    w.u8(0x0d);
    w.u16(14);

    // MatchStart
    w.bytes(&minimal_match_start_event_bytes());

    // MatchSettings (87 bytes)
    w.u8(0x08);
    w.u8(0x10);
    w.u8(2);
    w.u8(2);
    w.u8(100);
    w.u8(100);
    w.u8(0);
    w.u8(1); // teamsEnabled
    w.u8(1); // handicap on
    w.bytes(&[0x0b, 0x01, 0, 0]);
    w.bytes(&[0, 0, 0, 0]);
    w.bytes(&[0, 0, 0, 0]);
    w.bytes(&[1, 2, 0, 0]);
    w.bytes(&[10, 20, 0, 0]);
    w.bytes(&[0, 0, 0, 0]);
    w.i32(0x1234_5678);
    // 31 gameplay settings
    w.u8(1); // hitstun
    w.u8(2); // hitlag
    w.zeros(5);
    w.u8(3); // z_cancel
    w.zeros(22);
    w.u8(4); // stopwatch_item
             // 8 stage settings
    w.u8(1); // stage_select_layout
    w.zeros(6);
    w.u8(1); // yoshi_island_cloud_anims
             // v2+
    w.u8(1); // team_attack
             // v3+
    w.i32(0x1122_3344);
    w.u8(1);
    w.u16(12);
    w.i32(0x1122_3344);

    // Countdown frame -1: Input, State, RngSeed
    w.u8(0x03);
    w.i32(-1);
    w.u8(0);
    w.u16(0x1000);
    w.i8(80);
    w.i8(-80);

    w.u8(0x04);
    w.i32(-1);
    w.u8(0);
    w.u8(0x0b);
    w.u16(0x0005);
    w.f32(0.0);
    w.f32(0.0);
    w.i32(1);
    w.f32(0.0);
    w.f32(0.0);
    w.u32(0);
    w.i8(2);
    w.u8(0);
    w.u8(0); // grounded
    w.u8(1);
    w.u16(0);
    w.u32(0);
    w.u32(0);
    w.u32(0);
    w.f32(1.0);
    w.f32(1.0);
    w.i32(0);
    w.i32(55);
    w.u8(1);
    w.f32(0.0);

    w.u8(0x0c);
    w.i32(-1);
    w.i32(0x5555_5555);

    // Ongoing frame 0: Input, State, RngSeed, ItemUpdate, StageHazardUpdate, PauseFrame x4
    w.u8(0x03);
    w.i32(0);
    w.u8(0);
    w.u16(0x8000);
    w.i8(75);
    w.i8(-40);

    w.u8(0x04);
    w.i32(0);
    w.u8(0);
    w.u8(0x0b);
    w.u16(0x0014);
    w.f32(123.5);
    w.f32(-45.25);
    w.i32(-1);
    w.f32(4.5);
    w.f32(-2.25);
    w.u32(42);
    w.i8(3);
    w.u8(1);
    w.u8(1); // airborne = !grounded
    w.u8(2);
    w.u16(17);
    w.u32(9);
    w.u32(3);
    w.u32(28);
    w.f32(1.0);
    w.f32(1.0);
    w.i32(7);
    w.i32(55);
    w.u8(1);
    w.f32(0.0);

    w.u8(0x0c);
    w.i32(0);
    w.i32(-0x7000_0001);

    w.u8(0x06);
    w.i32(0);
    w.u32(0x8020_1234);
    w.u8(4);
    w.i32(0x10);
    w.f32(10.5);
    w.f32(20.25);
    w.f32(-0.5);
    w.f32(1.0);
    w.f32(1.0);

    w.u8(0x07);
    w.i32(0);
    w.u8(0x03);

    for port in 0u8..4 {
        w.u8(0x0d);
        w.i32(0);
        w.u32(0);
        w.u8(port);
        w.u16(0);
        w.i8(0);
        w.i8(0);
        w.u8(0);
    }

    w.u8(0x05);
    w.i32(0);
    w.u8(1);

    w.u8(0x09);
    w.i8(3);
    w.i8(0);
    w.i8(-1);
    w.i8(-1);

    // Check 152-byte v7 header
    assert_eq!(&encoded[0..4], MAGIC);
    assert_eq!(encoded[4], FORMAT_VERSION);
    assert_eq!(u16::from_le_bytes([encoded[5], encoded[6]]), 4);
    assert_eq!(&encoded[136..152], test_file_id().as_bytes());

    let actual_stream = extract_decompressed_stream(&encoded);
    assert_eq!(actual_stream, w.buf);
}

#[test]
fn byte_for_byte_spec_cross_check_fv7_with_session_plugins_and_held_items() {
    let mut replay = make_replay();
    replay.input_kind = Some(InputKind::Raw);
    replay.session_settings = Some(SessionSettings {
        count_per_op: 2,
        count_per_op_denom_pot: 0,
        si_dma_duration: 1000,
        expansion_pak: true,
        save_type: 2,
        randomize_interrupt: false,
        save_source: Some(SaveSource::OWN),
        legacy_save_loading_disabled: None,
        gfx_plugin: Some("mupen64plus-video-GLideN64".to_string()),
        rsp_plugin: Some("mupen64plus-rsp-hle".to_string()),
        frame_buffer_emulation: Some(1),
    });
    replay.match_settings.as_mut().unwrap().scene_frame_counter = Some(420);
    replay.match_settings.as_mut().unwrap().item_toggles = Some(0xDEAD_BEEF_CAFE_BABE);
    replay.match_settings.as_mut().unwrap().backup_error_flags =
        Some(BACKUP_ERROR_HALF_STICK_RANGE);

    let mut frame0 = make_frame(0, &[0], true);
    let mut item0 = make_item_update(0);
    item0.link_id = 4;
    item0.kind = 0x15; // Link's bomb
    item0.holder_port = Some(0);
    let mut item1 = make_item_update(0);
    item1.link_id = 4;
    item1.kind = 0x06;
    item1.holder_port = Some(ITEM_NOT_HELD);
    frame0.items = vec![item0, item1];
    replay.frames = vec![frame0];
    replay.match_end.final_frame = 0;

    let encoded = serialize_replay(&replay).unwrap();
    let header = parse_header(&encoded).unwrap();
    assert_eq!(header.version, 7);
    assert_eq!(header.family_version, SMASH_64_FAMILY_VERSION);

    let stream = extract_decompressed_stream(&encoded);

    // Build expected fv7 event stream independently from spec bytes
    let mut exp = RawSpecWriter::new();
    // EventPayloads: 3 core + SessionSettings(81) + SaveData(272) + 8 smash64 (fv7 ItemUpdate=34, MatchSettings=100, RemixSettings=268)
    exp.u8(0x01);
    exp.u8(13);
    exp.u8(0x02);
    exp.u16(132);
    exp.u8(0x03);
    exp.u16(9);
    exp.u8(0x05);
    exp.u16(5);
    exp.u8(0x0a);
    exp.u16(81);
    exp.u8(0x0e);
    exp.u16(272);
    exp.u8(0x04);
    exp.u16(71);
    exp.u8(0x06);
    exp.u16(34);
    exp.u8(0x07);
    exp.u16(5);
    exp.u8(0x08);
    exp.u16(100);
    exp.u8(0x09);
    exp.u16(4);
    exp.u8(0x0c);
    exp.u16(8);
    exp.u8(0x0d);
    exp.u16(14);
    exp.u8(0x0f);
    exp.u16(268);

    exp.bytes(&minimal_match_start_event_bytes());

    // SessionSettings (81 bytes)
    exp.u8(0x0a);
    exp.u32(2);
    exp.u32(0);
    exp.i32(1000);
    exp.u8(1); // expansion_pak
    exp.u8(2); // save_type
    exp.u8(0); // randomize_interrupt
    exp.u8(SaveSource::OWN);
    exp.fixed_ascii("mupen64plus-video-GLideN64", 32);
    exp.fixed_ascii("mupen64plus-rsp-hle", 32);
    exp.u8(1); // frame_buffer_emulation

    // MatchSettings (100 bytes)
    exp.u8(0x08);
    exp.u8(0x10);
    exp.u8(2);
    exp.u8(2);
    exp.u8(100);
    exp.u8(100);
    exp.u8(0);
    exp.u8(0);
    exp.u8(0);
    exp.bytes(&[0x0b, 0x01, 0, 0]);
    exp.zeros(20); // costume..cpu_level
    exp.i32(0); // rng_seed
    exp.zeros(31); // gameplay_settings
    exp.zeros(8); // stage_settings
    exp.u8(0); // team_attack
    exp.i32(0); // scene_seed
    exp.u8(0); // scene_seed_valid
    exp.u16(0); // scene_seed_draws
    exp.i32(0); // scene_seed_prev
    exp.u32(420); // scene_frame_counter
    exp.u64(0xDEAD_BEEF_CAFE_BABE); // item_toggles
    exp.u8(BACKUP_ERROR_HALF_STICK_RANGE); // backup_error_flags

    // Frame 0: InputFrame port 0 + StateFrame port 0 + 2 ItemUpdates (34 bytes each)
    exp.u8(0x03);
    exp.i32(0);
    exp.u8(0);
    exp.u16(0);
    exp.i8(0);
    exp.i8(0);

    exp.u8(0x04);
    exp.i32(0);
    exp.u8(0);
    exp.u8(0x0b);
    exp.u16(0x00a);
    exp.f32(0.0);
    exp.f32(0.0);
    exp.i32(1);
    exp.f32(0.0);
    exp.f32(0.0);
    exp.u32(0);
    exp.i8(2);
    exp.u8(0);
    exp.u8(0);
    exp.u8(1);
    exp.u16(0);
    exp.u32(0);
    exp.u32(0);
    exp.u32(0);
    exp.f32(1.0);
    exp.f32(1.0);
    exp.i32(0);
    exp.i32(0);
    exp.u8(1);
    exp.f32(0.0);

    for (kind, holder) in [(0x15i32, 0u8), (0x06i32, ITEM_NOT_HELD)] {
        exp.u8(0x06);
        exp.i32(0);
        exp.u32(0x8010_0000);
        exp.u8(4);
        exp.i32(kind);
        exp.f32(0.0);
        exp.f32(0.0);
        exp.f32(0.0);
        exp.f32(1.0);
        exp.f32(1.0);
        exp.u8(holder);
    }

    // MatchEnd + MatchResult
    exp.u8(0x05);
    exp.i32(0);
    exp.u8(1);
    exp.u8(0x09);
    exp.bytes(&[1, -1i8 as u8, -1i8 as u8, -1i8 as u8]);

    assert_eq!(stream, exp.buf);

    let parsed = parse_replay(&encoded).unwrap();
    assert!(parsed.has_item_holder_data);
    assert!(parsed.has_save_data);
    assert!(parsed.has_pause_data);
    assert!(parsed.has_remix_settings);
    let ss = parsed.session_settings.as_ref().unwrap();
    assert_eq!(ss.gfx_plugin.as_deref(), Some("mupen64plus-video-GLideN64"));
    assert_eq!(ss.rsp_plugin.as_deref(), Some("mupen64plus-rsp-hle"));
    assert_eq!(ss.frame_buffer_emulation, Some(1));
    assert_eq!(
        parsed.match_settings.as_ref().unwrap().backup_error_flags,
        Some(BACKUP_ERROR_HALF_STICK_RANGE)
    );
    assert_eq!(parsed.frames[0].items[0].holder_port, Some(0));
    assert_eq!(parsed.frames[0].items[1].holder_port, Some(ITEM_NOT_HELD));
}

#[test]
fn round_trips_fv3_fv4_fv5_fv6_fv7_and_core_only() {
    // 1. fv3 minimal (no v4/v5/v6/v7 fields)
    let fv3 = make_replay();
    let fv3_bytes = serialize_replay(&fv3).unwrap();
    let fv3_parsed = parse_replay(&fv3_bytes).unwrap();
    assert_eq!(fv3_parsed.header.version, 7);
    assert_eq!(fv3_parsed.header.family_version, 3);
    assert!(!fv3_parsed.has_pause_data);
    assert!(!fv3_parsed.has_remix_settings);
    assert!(!fv3_parsed.has_item_holder_data);
    let fv3_re = serialize_replay(&fv3_parsed.to_serializable()).unwrap();
    assert_eq!(parse_replay(&fv3_re).unwrap(), fv3_parsed);

    // 2. fv4 pre-GO abort + pauses
    let mut fv4 = make_replay();
    fv4.countdown_frames = vec![make_frame(-3, &[0, 1], true)];
    fv4.frames = Vec::new();
    fv4.match_end = MatchEnd {
        final_frame: -1,
        end_reason: GameEndReason::Aborted,
    };
    let fv4_parsed = parse_replay(&serialize_replay(&fv4).unwrap()).unwrap();
    assert_eq!(fv4_parsed.header.family_version, 4);
    assert!(fv4_parsed.has_pause_data);
    assert_eq!(fv4_parsed.countdown_frames.len(), 1);
    assert!(fv4_parsed.frames.is_empty());

    // 3. fv5 with multi-chunk RemixSettings (531 + 76 + 22 elements)
    let mut toggles = vec![0u32; REMIX_2_0_1_TOGGLE_COUNT];
    toggles[2] = 1;
    toggles[64] = 99;
    toggles[530] = 7;
    let mut css = vec![0u32; 76];
    css[0] = 2; // P1 shield
    css[75] = 5; // P4 poison dmg
    let mut globals = vec![0u32; 22];
    globals[0] = REMIX_2_0_1_SRAM_REVISION;
    globals[5] = 199; // stamina HP 200
    globals[21] = 1;

    let mut fv5 = make_replay();
    fv5.match_settings.as_mut().unwrap().scene_frame_counter = Some(12345);
    fv5.match_settings.as_mut().unwrap().item_toggles = Some(0x1122_3344_5566_7788);
    fv5.remix_settings = Some(RemixSettingsData {
        toggles: Some(toggles.clone()),
        toggles_capture_source: Some(RemixSettingsCaptureSource::SCENE_SWITCH),
        css_debug_menu: Some(css),
        css_debug_menu_capture_source: Some(RemixSettingsCaptureSource::SCENE_SWITCH),
        mode_globals: Some(globals),
        mode_globals_capture_source: Some(RemixSettingsCaptureSource::FILE_OPEN_FALLBACK),
        malformed_kinds: Vec::new(),
    });
    let fv5_parsed = parse_replay(&serialize_replay(&fv5).unwrap()).unwrap();
    assert_eq!(fv5_parsed.header.family_version, 5);
    assert!(fv5_parsed.has_remix_settings);
    let fv5_rs = fv5_parsed.remix_settings.as_ref().unwrap();
    assert_eq!(
        get_remix_201_toggle(&fv5_parsed, Remix201ToggleKey::CssPanelMenu),
        Some(1)
    );
    assert_eq!(
        get_remix_201_toggle(&fv5_parsed, Remix201ToggleKey::Mew),
        Some(7)
    );
    assert_eq!(get_remix_css_debug_menu_value(fv5_rs, 0, 0), Some(2));
    assert_eq!(get_remix_css_debug_menu(fv5_rs).unwrap().poison_dmg[3], 5);
    assert_eq!(get_remix_mode_globals(fv5_rs).unwrap().stamina_hp, 200);
    let fv5_re_parsed =
        parse_replay(&serialize_replay(&fv5_parsed.to_serializable()).unwrap()).unwrap();
    assert_eq!(fv5_re_parsed, fv5_parsed);

    // 4. fv5 vanilla declared with no events + pauses
    let mut vanilla = make_replay();
    vanilla.has_remix_settings = Some(true);
    vanilla.pauses = vec![make_pause_span(1, 2, 1)];
    let vanilla_parsed = parse_replay(&serialize_replay(&vanilla).unwrap()).unwrap();
    assert_eq!(vanilla_parsed.header.family_version, 5);
    assert!(vanilla_parsed.has_remix_settings);
    assert!(vanilla_parsed.remix_settings.is_none());
    assert_eq!(get_pause_frames(&vanilla_parsed).len(), 8);
    assert_eq!(
        get_pause_after_frame(&vanilla_parsed, 1)
            .unwrap()
            .frames
            .len(),
        2
    );

    // 5. fv6 raw input + backup_error_flags + file_id: None (writes v6 header 136B)
    let mut fv6 = make_replay();
    fv6.file_id = None;
    fv6.input_kind = Some(InputKind::Raw);
    fv6.match_settings.as_mut().unwrap().backup_error_flags = Some(0x0f);
    let fv6_bytes = serialize_replay(&fv6).unwrap();
    let fv6_parsed = parse_replay(&fv6_bytes).unwrap();
    assert_eq!(fv6_parsed.header.version, V6_FORMAT_VERSION);
    assert_eq!(fv6_parsed.header.file_id, None);
    assert_eq!(fv6_parsed.header.family_version, 6);
    assert!(!fv6_parsed.has_item_holder_data);
    assert_eq!(
        fv6_parsed.to_serializable().input_kind,
        Some(InputKind::Raw)
    );

    // 6. fv7 with has_item_holder_data: true and zero items (preserves fv7 across round-trip)
    let mut fv7_empty_items = make_replay();
    fv7_empty_items.input_kind = Some(InputKind::Raw);
    fv7_empty_items.has_item_holder_data = Some(true);
    let fv7_empty_parsed = parse_replay(&serialize_replay(&fv7_empty_items).unwrap()).unwrap();
    assert_eq!(fv7_empty_parsed.header.family_version, 7);
    assert!(fv7_empty_parsed.has_item_holder_data);
    let fv7_re =
        parse_replay(&serialize_replay(&fv7_empty_parsed.to_serializable()).unwrap()).unwrap();
    assert_eq!(fv7_re, fv7_empty_parsed);

    // 7. Core-only with SessionSettings, CheatCodes, and multi-chunk + 0-byte SaveData
    let mut core = make_core_only_replay();
    core.session_settings = Some(SessionSettings {
        count_per_op: 2,
        count_per_op_denom_pot: 1,
        si_dma_duration: 1280,
        expansion_pak: true,
        save_type: 2,
        randomize_interrupt: true,
        save_source: Some(SaveSource::SESSION_SUPPLIED),
        legacy_save_loading_disabled: None,
        gfx_plugin: Some("glide".to_string()),
        rsp_plugin: Some("hle".to_string()),
        frame_buffer_emulation: Some(FRAME_BUFFER_EMULATION_UNKNOWN),
    });
    core.cheat_codes = vec![CheatCode {
        frame: 0,
        cheat_index: CHEAT_INDEX_NONE,
        address: 0,
        value: 0,
    }];
    let large_sram: Vec<u8> = (0..600).map(|i| (i % 251) as u8).collect();
    core.save_data = vec![
        SaveDataGroup {
            frame: 0,
            kind: SaveDataKind::SRAM,
            data: large_sram.clone(),
        },
        SaveDataGroup {
            frame: 0,
            kind: SaveDataKind::EEPROM,
            data: Vec::new(),
        },
    ];
    let core_parsed = parse_replay(&serialize_replay(&core).unwrap()).unwrap();
    assert_eq!(core_parsed.header.family_version, 0);
    assert!(core_parsed.has_cheat_code_data);
    assert!(core_parsed.has_save_data);
    assert_eq!(
        get_save_data(&core_parsed, SaveDataKind::SRAM, 0),
        Some(large_sram.as_slice())
    );
    assert_eq!(
        get_save_data(&core_parsed, SaveDataKind::EEPROM, 0),
        Some(&[][..])
    );
    assert_eq!(
        parse_replay(&serialize_replay(&core_parsed.to_serializable()).unwrap()).unwrap(),
        core_parsed
    );
}

#[test]
fn round_trips_remix_settings_kind0_total_count_zero_and_empty_save_data() {
    let mut r = make_replay();
    r.remix_settings = Some(RemixSettingsData {
        toggles: None,
        toggles_capture_source: Some(RemixSettingsCaptureSource::FILE_OPEN_FALLBACK),
        css_debug_menu: None,
        css_debug_menu_capture_source: None,
        mode_globals: None,
        mode_globals_capture_source: None,
        malformed_kinds: Vec::new(),
    });
    let parsed = parse_replay(&serialize_replay(&r).unwrap()).unwrap();
    let rs = parsed.remix_settings.as_ref().unwrap();
    assert_eq!(rs.toggles, None);
    assert_eq!(
        rs.toggles_capture_source,
        Some(RemixSettingsCaptureSource::FILE_OPEN_FALLBACK)
    );
    assert!(rs.malformed_kinds.is_empty());

    // malformed_kinds: [0] writes totalCount = 0 with captureSource, clearing malformed on re-parse
    let mut r_mal = make_replay();
    r_mal.remix_settings = Some(RemixSettingsData {
        toggles: Some(vec![1, 2, 3]),
        toggles_capture_source: Some(1),
        css_debug_menu: None,
        css_debug_menu_capture_source: None,
        mode_globals: None,
        mode_globals_capture_source: None,
        malformed_kinds: vec![RemixSettingsKind::TOGGLES],
    });
    let parsed_mal = parse_replay(&serialize_replay(&r_mal).unwrap()).unwrap();
    assert_eq!(parsed_mal.remix_settings.as_ref().unwrap().toggles, None);
}

#[test]
fn parses_legacy_v5_container_and_schema1_partial_payloads() {
    let mut w = RawSpecWriter::new();
    w.u8(0x01);
    w.u8(7);
    w.u8(0x02);
    w.u16(132);
    w.u8(0x03);
    w.u16(9);
    w.u8(0x04);
    w.u16(50); // schema-1 StateFrame (no scale/charSpecific/shield/knockback)
    w.u8(0x05);
    w.u16(5);
    w.u8(0x06);
    w.u16(25); // schema-1 ItemUpdate (no scaleX/scaleY/holderPort)
    w.u8(0x08);
    w.u16(32); // schema-1 MatchSettings (no rngSeed/gameplaySettings/stageSettings)
    w.u8(0x09);
    w.u16(4);

    w.bytes(&minimal_match_start_event_bytes());
    w.u8(0x08);
    w.u8(0x04); // stage_id
    w.u8(2);
    w.u8(2);
    w.u8(100);
    w.u8(100);
    w.u8(0);
    w.u8(0);
    w.u8(0);
    w.bytes(&[0x00, 0x05, 0, 0]);
    w.zeros(20); // costume..cpu_level

    w.u8(0x03);
    w.i32(0);
    w.u8(0);
    w.u16(0);
    w.i8(0);
    w.i8(0);

    // 50-byte StateFrame
    w.u8(0x04);
    w.i32(0);
    w.u8(0);
    w.u8(0x00);
    w.u16(0x00a);
    w.f32(1.0);
    w.f32(2.0);
    w.i32(1);
    w.f32(0.0);
    w.f32(0.0);
    w.u32(12);
    w.i8(2);
    w.u8(1);
    w.u8(0); // grounded
    w.u8(1);
    w.u16(0);
    w.u32(5);
    w.u32(0);
    w.u32(0);

    // 25-byte ItemUpdate
    w.u8(0x06);
    w.i32(0);
    w.u32(0x8010_0000);
    w.u8(4);
    w.i32(0x02);
    w.f32(5.0);
    w.f32(6.0);
    w.f32(7.0);

    w.u8(0x05);
    w.i32(0);
    w.u8(1);
    w.u8(0x09);
    w.bytes(&[2, 1, -1i8 as u8, -1i8 as u8]);

    let file = build_raw_v5_file(&w.buf, SMASH_64_FAMILY, 1);
    // Notice compact v5 file can even be shorter than V6 HEADER_SIZE (136)!
    let header = parse_header(&file).unwrap();
    assert_eq!(header.version, 5);
    assert_eq!(header.recorder_schema_version, Some(1));
    assert_eq!(header.file_id, None);
    assert_eq!(header.client_name, "");

    let replay = parse_replay(&file).unwrap();
    assert_eq!(replay.match_settings.as_ref().unwrap().rng_seed, None);
    let st = replay.frames[0].ports[0]
        .as_ref()
        .unwrap()
        .state
        .as_ref()
        .unwrap();
    assert_eq!(st.scale_x, None);
    assert_eq!(replay.frames[0].items[0].scale_x, None);
    assert_eq!(replay.frames[0].items[0].holder_port, None);
}

#[test]
fn parses_forward_compat_unknown_events_unknown_family_and_trailing_bytes() {
    // Unknown event code + trailing bytes on MatchEnd (8 bytes instead of 5) + unknown game_family
    let mut w = RawSpecWriter::new();
    w.u8(0x01);
    w.u8(4);
    w.u8(0x42);
    w.u16(6);
    w.u8(0x02);
    w.u16(132);
    w.u8(0x03);
    w.u16(12); // future InputFrame with 3 extra trailing bytes
    w.u8(0x05);
    w.u16(8); // future MatchEnd with 3 extra trailing bytes

    w.u8(0x42);
    w.bytes(&[1, 2, 3, 4, 5, 6]);
    w.bytes(&minimal_match_start_event_bytes());
    w.u8(0x03);
    w.i32(0);
    w.u8(0);
    w.u16(0x8000);
    w.i8(10);
    w.i8(-20);
    w.bytes(&[0xaa, 0xbb, 0xcc]);
    w.u8(0x05);
    w.i32(0);
    w.u8(1);
    w.bytes(&[1, 2, 3]);

    let file = build_raw_v6_file(&w.buf, "fzero_x", Some(2), None, None);
    let replay = parse_replay(&file).unwrap();
    assert_eq!(replay.header.game_family, "fzero_x");
    assert_eq!(replay.header.family_version, 2);
    assert_eq!(replay.frames.len(), 1);
    assert_eq!(
        replay.frames[0].ports[0].as_ref().unwrap().input.buttons,
        0x8000
    );
}

#[test]
fn parses_intermediate_match_settings_sizes_and_ignores_orphan_rng_seed() {
    // 75B MatchSettings (family v1) + orphan RngSeed at frame 99
    let mut w = RawSpecWriter::new();
    w.u8(0x01);
    w.u8(6);
    w.u8(0x02);
    w.u16(132);
    w.u8(0x05);
    w.u16(5);
    w.u8(0x08);
    w.u16(75);
    w.u8(0x09);
    w.u16(4);
    w.u8(0x0c);
    w.u16(8);
    w.u8(0x03);
    w.u16(9);

    w.bytes(&minimal_match_start_event_bytes());
    w.u8(0x08);
    w.zeros(75);
    w.u8(0x03);
    w.i32(0);
    w.u8(0);
    w.u16(0);
    w.i8(0);
    w.i8(0);
    w.u8(0x0c);
    w.i32(0);
    w.i32(111);
    w.u8(0x0c);
    w.i32(99);
    w.i32(222); // orphan RngSeed!
    w.u8(0x05);
    w.i32(0);
    w.u8(1);
    w.u8(0x09);
    w.bytes(&[2, 0, -1i8 as u8, -1i8 as u8]);

    let file = build_raw_v6_file(&w.buf, SMASH_64_FAMILY, Some(1), None, None);
    let replay = parse_replay(&file).unwrap();
    let ms = replay.match_settings.as_ref().unwrap();
    assert!(ms.gameplay_settings.is_some());
    assert_eq!(ms.team_attack, None);
    assert_eq!(ms.scene_seed, None);
    assert_eq!(replay.frames.len(), 1);
    assert_eq!(replay.frames[0].rng_seed, Some(111));
}

#[test]
fn rejects_malformed_headers_and_streams_without_panicking_or_oom() {
    let valid = serialize_replay(&make_replay()).unwrap();

    // Wrong magic
    let mut bad_magic = valid.clone();
    bad_magic[0..4].copy_from_slice(b"NOPE");
    assert!(matches!(
        parse_replay(&bad_magic),
        Err(ReplayError::BadMagic(_))
    ));

    // Unsupported versions
    let mut too_old = valid.clone();
    too_old[4] = 4;
    assert!(matches!(
        parse_replay(&too_old),
        Err(ReplayError::UnsupportedVersion(4))
    ));
    let mut too_new = valid.clone();
    too_new[4] = 8;
    assert!(matches!(
        parse_replay(&too_new),
        Err(ReplayError::UnsupportedVersion(8))
    ));

    // Truncated headers
    assert!(matches!(
        parse_replay(b"RM"),
        Err(ReplayError::Truncated(_))
    ));
    assert!(matches!(
        parse_replay(&valid[..V7_HEADER_SIZE - 1]),
        Err(ReplayError::Truncated(_))
    ));
    let v5_trunc = vec![b'R', b'M', b'G', b'R', 5, 0, 0, 0];
    assert!(matches!(
        parse_replay(&v5_trunc),
        Err(ReplayError::Truncated(_))
    ));

    // Truncated compressed data
    assert!(matches!(
        parse_replay(&valid[..valid.len() - 3]),
        Err(ReplayError::Truncated(_))
    ));

    // Corrupt compressed stream
    let mut corrupt_z = valid.clone();
    let last = corrupt_z.len() - 1;
    corrupt_z[last] ^= 0xff;
    corrupt_z[V7_HEADER_SIZE] ^= 0xff;
    assert!(matches!(
        parse_replay(&corrupt_z),
        Err(ReplayError::Decompress(_))
    ));

    // Empty event stream (uncompressed == 0)
    let empty_file = build_raw_v6_file(&[], "", Some(0), None, None);
    assert!(matches!(
        parse_replay(&empty_file),
        Err(ReplayError::EmptyEventStream)
    ));

    // Forged huge uncompressed_length (u32::MAX) with small valid compressed stream must error without OOM
    let mut forged_len = valid.clone();
    forged_len[128..132].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(matches!(
        parse_replay(&forged_len),
        Err(ReplayError::UncompressedLengthMismatch {
            declared: u32::MAX,
            ..
        })
    ));

    // Compressed bomb > declared uncompressed_length stops at declared + 1
    let big_zero = vec![0u8; 4096];
    let big_compressed = deflate(&big_zero).unwrap();
    let mut bomb = vec![0u8; HEADER_SIZE + big_compressed.len()];
    bomb[0..4].copy_from_slice(MAGIC);
    bomb[4] = V6_FORMAT_VERSION;
    bomb[128..132].copy_from_slice(&100u32.to_le_bytes());
    bomb[132..136].copy_from_slice(&(big_compressed.len() as u32).to_le_bytes());
    bomb[HEADER_SIZE..].copy_from_slice(&big_compressed);
    assert!(matches!(
        parse_replay(&bomb),
        Err(ReplayError::UncompressedLengthMismatch {
            declared: 100,
            actual: 101,
        })
    ));
}

#[test]
fn rejects_malformed_events_and_chunk_tampering_safely() {
    // 1. StateFrame without InputFrame
    let mut w = RawSpecWriter::new();
    w.u8(0x01);
    w.u8(5);
    w.u8(0x02);
    w.u16(132);
    w.u8(0x04);
    w.u16(50);
    w.u8(0x05);
    w.u16(5);
    w.u8(0x08);
    w.u16(32);
    w.u8(0x09);
    w.u16(4);
    w.bytes(&minimal_match_start_event_bytes());
    w.u8(0x08);
    w.zeros(32);
    w.u8(0x04);
    w.zeros(50);
    w.u8(0x05);
    w.i32(0);
    w.u8(1);
    w.u8(0x09);
    w.zeros(4);
    assert!(matches!(
        parse_replay(&build_raw_v6_file(
            &w.buf,
            SMASH_64_FAMILY,
            Some(1),
            None,
            None
        )),
        Err(ReplayError::MalformedStream(_))
    ));

    // 2. Bogus huge total_size in SaveData must mark kind malformed without OOM
    let mut sd = RawSpecWriter::new();
    sd.u8(0x01);
    sd.u8(4);
    sd.u8(0x02);
    sd.u16(132);
    sd.u8(0x05);
    sd.u16(5);
    sd.u8(0x0e);
    sd.u16(272);
    sd.u8(0x03);
    sd.u16(9);
    sd.bytes(&minimal_match_start_event_bytes());
    sd.u8(0x0e);
    sd.i32(0); // frame
    sd.u8(SaveDataKind::SRAM);
    sd.zeros(3);
    sd.u32(u32::MAX); // bogus 4 GiB total_size, only 1 chunk emitted!
    sd.u32(0);
    sd.zeros(256);
    sd.u8(0x03);
    sd.zeros(9);
    sd.u8(0x05);
    sd.i32(0);
    sd.u8(1);
    let sd_parsed = parse_replay(&build_raw_v6_file(&sd.buf, "", Some(0), None, None)).unwrap();
    assert!(sd_parsed.save_data.is_empty());
    assert_eq!(
        sd_parsed.malformed_save_data_kinds,
        vec![SaveDataKind::SRAM]
    );

    // 3. PauseFrame invalid pausing_port > 3
    let mut pf = RawSpecWriter::new();
    pf.u8(0x01);
    pf.u8(6);
    pf.u8(0x02);
    pf.u16(132);
    pf.u8(0x05);
    pf.u16(5);
    pf.u8(0x08);
    pf.u16(32);
    pf.u8(0x09);
    pf.u16(4);
    pf.u8(0x0d);
    pf.u16(14);
    pf.u8(0x03);
    pf.u16(9);
    pf.bytes(&minimal_match_start_event_bytes());
    pf.u8(0x08);
    pf.zeros(32);
    pf.u8(0x0d);
    pf.i32(0);
    pf.u32(0);
    pf.u8(0);
    pf.u16(0);
    pf.i8(0);
    pf.i8(0);
    pf.u8(4); // invalid pausing_port
    pf.u8(0x05);
    pf.i32(0);
    pf.u8(1);
    pf.u8(0x09);
    pf.zeros(4);
    assert!(matches!(
        parse_replay(&build_raw_v6_file(
            &pf.buf,
            SMASH_64_FAMILY,
            Some(4),
            None,
            None
        )),
        Err(ReplayError::MalformedStream(_))
    ));
}

#[test]
fn serializer_validation_rejects_conflicting_inputs() {
    // Unknown game_family
    let mut r = make_replay();
    r.game_family = "fzero_x".to_string();
    assert!(matches!(
        serialize_replay(&r),
        Err(ReplayError::Serialization(_))
    ));

    // Missing match_settings for smash64
    let mut r = make_replay();
    r.match_settings = None;
    assert!(matches!(
        serialize_replay(&r),
        Err(ReplayError::Serialization(_))
    ));

    // MatchSettings provided for core-only
    let mut c = make_core_only_replay();
    c.match_settings = Some(make_match_settings());
    assert!(matches!(
        serialize_replay(&c),
        Err(ReplayError::Serialization(_))
    ));

    // Negative frame in frames
    let mut r = make_replay();
    r.frames[0].frame = -1;
    assert!(matches!(
        serialize_replay(&r),
        Err(ReplayError::Serialization(_))
    ));

    // Non-negative frame in countdown_frames
    let mut r = make_replay();
    r.countdown_frames.push(make_frame(0, &[0], true));
    assert!(matches!(
        serialize_replay(&r),
        Err(ReplayError::Serialization(_))
    ));

    // has_cheat_code_data: Some(false) with cheats
    let mut r = make_replay();
    r.has_cheat_code_data = Some(false);
    r.cheat_codes.push(CheatCode::default());
    assert!(matches!(
        serialize_replay(&r),
        Err(ReplayError::Serialization(_))
    ));

    // save_source + legacy_save_loading_disabled conflict
    let mut r = make_replay();
    r.session_settings = Some(SessionSettings {
        save_source: Some(0),
        legacy_save_loading_disabled: Some(false),
        ..Default::default()
    });
    assert!(matches!(
        serialize_replay(&r),
        Err(ReplayError::Serialization(_))
    ));

    // input_kind Processed conflicts with backup_error_flags
    let mut r = make_replay();
    r.input_kind = Some(InputKind::Processed);
    r.match_settings.as_mut().unwrap().backup_error_flags = Some(1);
    assert!(matches!(
        serialize_replay(&r),
        Err(ReplayError::Serialization(_))
    ));

    // holder_port without InputKind::Raw
    let mut r = make_replay();
    let mut item = make_item_update(0);
    item.holder_port = Some(0);
    r.frames[0].items.push(item);
    assert!(matches!(
        serialize_replay(&r),
        Err(ReplayError::Serialization(_))
    ));

    // v7 triggers (plugin fields) require every item to have holder_port
    let mut r = make_replay();
    r.input_kind = Some(InputKind::Raw);
    r.session_settings = Some(SessionSettings {
        gfx_plugin: Some("gliden64".to_string()),
        ..Default::default()
    });
    r.frames[0].items.push(make_item_update(0)); // holder_port == None
    assert!(matches!(
        serialize_replay(&r),
        Err(ReplayError::Serialization(_))
    ));

    // Invalid holder_port value (e.g., 4)
    let mut r = make_replay();
    r.input_kind = Some(InputKind::Raw);
    let mut item = make_item_update(0);
    item.holder_port = Some(4);
    r.frames[0].items.push(item);
    assert!(matches!(
        serialize_replay(&r),
        Err(ReplayError::Serialization(_))
    ));

    // NUL byte inside gfx_plugin
    let mut r = make_replay();
    r.input_kind = Some(InputKind::Raw);
    r.session_settings = Some(SessionSettings {
        gfx_plugin: Some("bad\0id".to_string()),
        ..Default::default()
    });
    assert!(matches!(
        serialize_replay(&r),
        Err(ReplayError::Serialization(_))
    ));

    // Invalid SaveDataGroup.kind
    let mut c = make_core_only_replay();
    c.save_data.push(SaveDataGroup {
        frame: 0,
        kind: 99,
        data: vec![1, 2, 3],
    });
    assert!(matches!(
        serialize_replay(&c),
        Err(ReplayError::Serialization(_))
    ));

    // Refuses malformed RemixSettings kind 1 or 2
    let mut r = make_replay();
    r.remix_settings = Some(RemixSettingsData {
        malformed_kinds: vec![RemixSettingsKind::MODE_GLOBALS],
        ..Default::default()
    });
    assert!(matches!(
        serialize_replay(&r),
        Err(ReplayError::Serialization(_))
    ));

    // Duplicate PauseSpan after_frame or mismatched PausedFrame
    let mut r = make_replay();
    r.pauses = vec![make_pause_span(0, 1, 0), make_pause_span(0, 1, 0)];
    assert!(matches!(
        serialize_replay(&r),
        Err(ReplayError::Serialization(_))
    ));

    let mut r = make_replay();
    let mut span = make_pause_span(0, 1, 0);
    span.frames[0].frame = 1;
    r.pauses = vec![span];
    assert!(matches!(
        serialize_replay(&r),
        Err(ReplayError::Serialization(_))
    ));

    let mut r = make_replay();
    let mut pf = make_paused_frame(0, 0, 0);
    pf.ports[0].as_mut().unwrap().port = 1;
    let mut span = make_pause_span(0, 0, 0);
    span.frames.push(pf);
    r.pauses = vec![span];
    assert!(matches!(
        serialize_replay(&r),
        Err(ReplayError::Serialization(_))
    ));

    // UTF-8 multi-byte player name truncation preserves valid UTF-8 on round-trip
    let mut c = make_core_only_replay();
    c.match_start = make_match_start();
    c.match_start.player_names[0] = "あ".repeat(15); // 45 bytes > 32
    let parsed = parse_replay(&serialize_replay(&c).unwrap()).unwrap();
    assert_eq!(parsed.match_start.player_names[0], "あ".repeat(10));
    let _ = Frame {
        frame: 0,
        ports: [
            Some(FramePortData {
                input: InputFrame::default(),
                state: None,
            }),
            None,
            None,
            None,
        ],
        items: Vec::new(),
        hazard_flags: 0,
        rng_seed: None,
    };
    let _ = SlotType::Cpu;
}

#[cfg(feature = "serde")]
#[test]
fn serde_json_round_trip_preserves_replay_and_file_id_string() {
    let mut serializable = make_replay();
    serializable.input_kind = Some(InputKind::Raw);
    let mut held = make_item_update(0);
    held.holder_port = Some(1);
    serializable.frames[0].items.push(held);

    let encoded = serialize_replay(&serializable).unwrap();
    let parsed = parse_replay(&encoded).unwrap();

    let json = serde_json::to_string(&parsed).unwrap();
    assert!(json.contains("\"123e4567-e89b-42d3-a456-426614174000\""));
    let restored: rmgr::types::Replay = serde_json::from_str(&json).unwrap();
    assert_eq!(restored, parsed);

    let ser_json = serde_json::to_string(&serializable).unwrap();
    let ser_restored: rmgr::types::SerializableReplay = serde_json::from_str(&ser_json).unwrap();
    assert_eq!(ser_restored, serializable);
}

struct CountingReader<R> {
    inner: R,
    bytes_read: usize,
}

impl<R> CountingReader<R> {
    fn new(inner: R) -> Self {
        Self {
            inner,
            bytes_read: 0,
        }
    }
}

impl<R: std::io::Read> std::io::Read for CountingReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let n = self.inner.read(buf)?;
        self.bytes_read += n;
        Ok(n)
    }
}

#[test]
fn parse_match_metadata_and_readers_match_full_parse_and_stop_early() {
    use rmgr::{
        parse_header_from_reader, parse_match_metadata, parse_match_metadata_from_reader,
        parse_replay_from_reader,
    };

    let mut serializable = make_replay();
    serializable.input_kind = Some(InputKind::Raw);
    serializable.session_settings = Some(SessionSettings {
        count_per_op: 2,
        count_per_op_denom_pot: 0,
        si_dma_duration: 2304,
        expansion_pak: true,
        save_type: 2,
        randomize_interrupt: false,
        save_source: Some(SaveSource::OWN),
        legacy_save_loading_disabled: None,
        gfx_plugin: Some("RMG-Video-Null".to_string()),
        rsp_plugin: Some("mupen64plus-rsp-hle".to_string()),
        frame_buffer_emulation: Some(FRAME_BUFFER_EMULATION_UNKNOWN),
    });
    serializable.cheat_codes = vec![CheatCode {
        frame: 0,
        cheat_index: 0,
        address: 0x800A_4AC0,
        value: 0x0001,
    }];
    serializable.save_data = vec![SaveDataGroup {
        frame: 0,
        kind: SaveDataKind::SRAM,
        data: vec![0x5A; 1500],
    }];
    serializable.rom_patches = vec![
        rmgr::RomPatch {
            kind: rmgr::RomPatchKind::GAME_FIX,
            fix_number: rmgr::GameFixNumber::CSS_CONTROLLER_SEARCH,
            hash: rmgr::GAME_FIX_0_HASH_DEFAULT,
            id: String::new(),
            param: String::new(),
        },
        rmgr::RomPatch {
            kind: rmgr::RomPatchKind::GAME_OPTION,
            fix_number: 0,
            hash: 0x1122_3344_5566_7788,
            id: "j-gameplay".to_string(),
            param: "share-code-123".to_string(),
        },
    ];
    serializable.has_rom_patch_data = Some(true);
    serializable.remix_settings = Some(RemixSettingsData {
        toggles: Some(vec![1, 2, 3, 4]),
        toggles_capture_source: Some(1),
        css_debug_menu: Some(vec![10, 20]),
        css_debug_menu_capture_source: Some(1),
        mode_globals: Some(vec![7, 8, 9]),
        mode_globals_capture_source: Some(1),
        malformed_kinds: Vec::new(),
    });
    serializable.countdown_frames =
        vec![make_frame(-2, &[0, 1], true), make_frame(-1, &[0, 1], true)];

    // Generate enough high-entropy frames so the compressed payload is > 64 KiB.
    serializable.frames.clear();
    let mut state: u32 = 0x1234_5678;
    for f in 0..4000 {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let mut frame = make_frame(f, &[0, 1], true);
        let p0 = frame.ports[0].as_mut().unwrap();
        p0.input.buttons = (state >> 16) as u16;
        p0.input.stick_x = (state & 0x7f) as i8;
        p0.input.stick_y = ((state >> 8) & 0x7f) as i8;
        if let Some(st) = p0.state.as_mut() {
            st.position_x = f as f32 * 0.25 + (state & 0xff) as f32;
            st.position_y = -(((state >> 12) & 0xff) as f32);
            st.damage_percent = state % 300;
            st.action_state_id = (state % 250) as u16;
        }
        serializable.frames.push(frame);
    }
    serializable.match_end.final_frame = 3999;

    let encoded = serialize_replay(&serializable).unwrap();
    assert!(
        encoded.len() > 32 * 1024,
        "expected large compressed replay for early-stop test, got {} bytes",
        encoded.len()
    );

    let full = parse_replay(&encoded).unwrap();

    // 1. parse_header_from_reader reads only the exact 152-byte v7 header.
    let mut header_reader = CountingReader::new(encoded.as_slice());
    let header = parse_header_from_reader(&mut header_reader).unwrap();
    assert_eq!(header, full.header);
    assert_eq!(header_reader.bytes_read, V7_HEADER_SIZE);

    // 2. parse_match_metadata_from_reader stops before Frame 0 and reads far less than the whole file.
    let mut meta_reader = CountingReader::new(encoded.as_slice());
    let meta = parse_match_metadata_from_reader(&mut meta_reader).unwrap();
    assert!(
        meta_reader.bytes_read < encoded.len() / 2,
        "expected metadata reader to stop early, read {} of {} bytes",
        meta_reader.bytes_read,
        encoded.len()
    );

    assert_eq!(meta.header, full.header);
    assert_eq!(meta.match_start, full.match_start);
    assert_eq!(meta.session_settings, full.session_settings);
    assert_eq!(meta.cheat_codes, full.cheat_codes);
    assert_eq!(meta.has_cheat_code_data, full.has_cheat_code_data);
    assert_eq!(meta.save_data, full.save_data);
    assert_eq!(meta.has_save_data, full.has_save_data);
    assert_eq!(
        meta.malformed_save_data_kinds,
        full.malformed_save_data_kinds
    );
    assert_eq!(meta.rom_patches, full.rom_patches);
    assert_eq!(meta.has_rom_patch_data, full.has_rom_patch_data);
    assert_eq!(meta.rom_patches.len(), 2);
    assert!(meta.has_rom_patch_data);
    assert_eq!(meta.match_settings, full.match_settings);
    assert_eq!(meta.remix_settings, full.remix_settings);
    assert_eq!(meta.has_remix_settings, full.has_remix_settings);
    assert_eq!(meta.has_pause_data, full.has_pause_data);
    assert_eq!(meta.has_item_holder_data, full.has_item_holder_data);

    // 3. Slice-based parse_match_metadata matches reader-based result.
    assert_eq!(parse_match_metadata(&encoded).unwrap(), meta);

    // 4. parse_replay_from_reader matches parse_replay.
    let from_reader = parse_replay_from_reader(encoded.as_slice()).unwrap();
    assert_eq!(from_reader, full);

    // 5. Also verify v6 header (136 bytes) and core-only replay.
    let mut core = make_core_only_replay();
    core.file_id = None;
    let core_bytes = serialize_replay(&core).unwrap();
    let mut core_hdr_reader = CountingReader::new(core_bytes.as_slice());
    let core_hdr = parse_header_from_reader(&mut core_hdr_reader).unwrap();
    assert_eq!(core_hdr.version, 6);
    assert_eq!(core_hdr_reader.bytes_read, HEADER_SIZE);
    let core_meta = parse_match_metadata_from_reader(core_bytes.as_slice()).unwrap();
    assert_eq!(core_meta.match_start, core.match_start);
    assert!(core_meta.match_settings.is_none());
}

#[test]
fn reader_parsers_reject_truncated_and_malformed_inputs() {
    use rmgr::{
        parse_header_from_reader, parse_match_metadata_from_reader, parse_replay_from_reader,
    };

    assert!(matches!(
        parse_header_from_reader(&b"RM"[..]),
        Err(ReplayError::Truncated(_))
    ));
    assert!(matches!(
        parse_header_from_reader(&b"NOPE\x07"[..]),
        Err(ReplayError::BadMagic(_))
    ));
    assert!(matches!(
        parse_header_from_reader(&b"RMGR\x04"[..]),
        Err(ReplayError::UnsupportedVersion(4))
    ));
    let mut short_v7 = vec![0u8; 40];
    short_v7[..4].copy_from_slice(MAGIC);
    short_v7[4] = 7;
    assert!(matches!(
        parse_header_from_reader(short_v7.as_slice()),
        Err(ReplayError::Truncated(_))
    ));

    // Truncated compressed body rejected by parse_replay_from_reader
    let full_bytes = serialize_replay(&make_core_only_replay()).unwrap();
    let truncated_body = &full_bytes[..full_bytes.len() - 4];
    assert!(matches!(
        parse_replay_from_reader(truncated_body),
        Err(ReplayError::Truncated(_))
    ));

    // Empty event stream rejected by parse_match_metadata_from_reader
    let empty_stream_file = build_raw_v6_file(&[], "", Some(0), Some("Core"), Some("RMG-K"));
    assert!(matches!(
        parse_match_metadata_from_reader(empty_stream_file.as_slice()),
        Err(ReplayError::EmptyEventStream)
    ));
}

#[test]
fn rom_patch_wire_layout_round_trip_and_validation() {
    use rmgr::{
        inflate, parse_match_metadata, EventCode, GameFixNumber, RomPatch, RomPatchKind,
        GAME_FIX_0_HASH_DEFAULT, GAME_FIX_1_HASH_REMIX_2_0_1, ROM_PATCH_ID_WIDTH,
        ROM_PATCH_PARAM_WIDTH, ROM_PATCH_SIZE, V7_HEADER_SIZE,
    };

    // 1. Exact spec §4.7 wire layout (300-byte payload, placed after SaveData and before MatchSettings)
    let fix0 = RomPatch {
        kind: RomPatchKind::GAME_FIX,
        fix_number: GameFixNumber::CSS_CONTROLLER_SEARCH,
        hash: GAME_FIX_0_HASH_DEFAULT,
        id: String::new(),
        param: String::new(),
    };
    let fix1 = RomPatch {
        kind: RomPatchKind::GAME_FIX,
        fix_number: GameFixNumber::REMIX_CARGO_PICKUP_DAMAGE,
        hash: GAME_FIX_1_HASH_REMIX_2_0_1,
        id: String::new(),
        param: String::new(),
    };
    let full_id = "a".repeat(ROM_PATCH_ID_WIDTH);
    let full_param = "p".repeat(ROM_PATCH_PARAM_WIDTH);
    let option_patch = RomPatch {
        kind: RomPatchKind::GAME_OPTION,
        fix_number: 0,
        hash: 0x0123_4567_89ab_cdef,
        id: full_id.clone(),
        param: full_param.clone(),
    };
    let reserved_patch = RomPatch {
        kind: 99,
        fix_number: 7,
        hash: 0xfedc_ba98_7654_3210,
        id: "future-日本語".to_string(),
        param: "v1".to_string(),
    };

    let mut r = make_replay();
    r.save_data = vec![SaveDataGroup {
        frame: 0,
        kind: SaveDataKind::SRAM,
        data: vec![0xaa; 16],
    }];
    r.rom_patches = vec![
        fix0.clone(),
        fix1.clone(),
        option_patch.clone(),
        reserved_patch.clone(),
    ];
    r.has_rom_patch_data = Some(true);

    let encoded = serialize_replay(&r).unwrap();
    let parsed = parse_replay(&encoded).unwrap();
    assert!(parsed.has_rom_patch_data);
    assert_eq!(parsed.rom_patches, r.rom_patches);

    // Check exact wire bytes inside the decompressed event stream:
    // EventPayloads declares 0x10 = 300, and RomPatch events come after SaveData (0x0E)
    // and before MatchSettings (0x08).
    let raw_stream = inflate(&encoded[V7_HEADER_SIZE..]).unwrap();
    assert_eq!(raw_stream[0], EventCode::EventPayloads.as_u8());
    let ep_count = usize::from(raw_stream[1]);
    let mut pos = 2usize;
    let mut sizes = std::collections::BTreeMap::new();
    for _ in 0..ep_count {
        let code = raw_stream[pos];
        let size = u16::from_le_bytes([raw_stream[pos + 1], raw_stream[pos + 2]]);
        sizes.insert(code, size);
        pos += 3;
    }
    assert_eq!(
        sizes.get(&EventCode::RomPatch.as_u8()),
        Some(&ROM_PATCH_SIZE)
    );

    // Walk preamble events to verify exact placement and byte-for-byte payload of option_patch.
    let mut event_order = Vec::new();
    let mut rom_patch_payloads = Vec::new();
    while pos < raw_stream.len() {
        let code = raw_stream[pos];
        pos += 1;
        let size = usize::from(*sizes.get(&code).unwrap());
        let payload = &raw_stream[pos..pos + size];
        pos += size;
        if code == EventCode::InputFrame.as_u8() {
            break;
        }
        event_order.push(code);
        if code == EventCode::RomPatch.as_u8() {
            rom_patch_payloads.push(payload);
        }
    }
    assert_eq!(
        event_order,
        vec![
            EventCode::MatchStart.as_u8(),
            EventCode::SaveData.as_u8(),
            EventCode::RomPatch.as_u8(),
            EventCode::RomPatch.as_u8(),
            EventCode::RomPatch.as_u8(),
            EventCode::RomPatch.as_u8(),
            EventCode::MatchSettings.as_u8(),
        ]
    );
    assert_eq!(rom_patch_payloads.len(), 4);
    let opt_wire = rom_patch_payloads[2];
    assert_eq!(opt_wire.len(), 300);
    assert_eq!(opt_wire[0], RomPatchKind::GAME_OPTION);
    assert_eq!(opt_wire[1], 0);
    assert_eq!(&opt_wire[2..4], &[0, 0]);
    assert_eq!(&opt_wire[4..12], &0x0123_4567_89ab_cdefu64.to_le_bytes());
    assert_eq!(&opt_wire[12..44], full_id.as_bytes());
    assert_eq!(&opt_wire[44..300], full_param.as_bytes());

    // Round-trip through to_serializable() preserves rom_patches and has_rom_patch_data.
    let resaved = serialize_replay(&parsed.to_serializable()).unwrap();
    let reparsed = parse_replay(&resaved).unwrap();
    assert!(reparsed.has_rom_patch_data);
    assert_eq!(reparsed.rom_patches, r.rom_patches);

    // Declared 0x10 with zero events ("not patched") vs undeclared ("unknown").
    let mut unpatched = make_core_only_replay();
    unpatched.has_rom_patch_data = Some(true);
    let unpatched_bytes = serialize_replay(&unpatched).unwrap();
    let unpatched_parsed = parse_replay(&unpatched_bytes).unwrap();
    assert!(unpatched_parsed.has_rom_patch_data);
    assert!(unpatched_parsed.rom_patches.is_empty());
    let unpatched_meta = parse_match_metadata(&unpatched_bytes).unwrap();
    assert!(unpatched_meta.has_rom_patch_data);
    assert!(unpatched_meta.rom_patches.is_empty());

    let core_no_0x10 = make_core_only_replay();
    let core_no_0x10_bytes = serialize_replay(&core_no_0x10).unwrap();
    let core_no_0x10_parsed = parse_replay(&core_no_0x10_bytes).unwrap();
    assert!(!core_no_0x10_parsed.has_rom_patch_data);
    assert!(core_no_0x10_parsed.rom_patches.is_empty());

    // Core-only replay with RomPatch round-trips cleanly.
    let mut core_patched = make_core_only_replay();
    core_patched.rom_patches = vec![fix0.clone()];
    let core_patched_bytes = serialize_replay(&core_patched).unwrap();
    let core_patched_parsed = parse_replay(&core_patched_bytes).unwrap();
    assert!(core_patched_parsed.has_rom_patch_data);
    assert_eq!(core_patched_parsed.rom_patches, vec![fix0.clone()]);
    assert_eq!(
        parse_match_metadata(&core_patched_bytes)
            .unwrap()
            .rom_patches,
        vec![fix0.clone()]
    );

    // Forward-compat (> 300B) succeeds and skips trailing bytes; truncated (< 300B) fails.
    let mut oversized = RawSpecWriter::new();
    oversized.u8(0x01);
    oversized.u8(4);
    oversized.u8(0x02);
    oversized.u16(132);
    oversized.u8(0x10);
    oversized.u16(308);
    oversized.u8(0x03);
    oversized.u16(9);
    oversized.u8(0x05);
    oversized.u16(5);
    oversized.bytes(&minimal_match_start_event_bytes());
    oversized.u8(0x10);
    oversized.u8(RomPatchKind::GAME_FIX);
    oversized.u8(GameFixNumber::CSS_CONTROLLER_SEARCH);
    oversized.zeros(2);
    oversized.u64(GAME_FIX_0_HASH_DEFAULT);
    oversized.zeros(32);
    oversized.zeros(256);
    oversized.bytes(&[0xde, 0xad, 0xbe, 0xef, 1, 2, 3, 4]); // 8 future bytes
    oversized.u8(0x05);
    oversized.i32(0);
    oversized.u8(1);
    let oversized_file = build_raw_v6_file(&oversized.buf, "", Some(0), Some("Core"), None);
    let oversized_parsed = parse_replay(&oversized_file).unwrap();
    assert!(oversized_parsed.has_rom_patch_data);
    assert_eq!(oversized_parsed.rom_patches, vec![fix0.clone()]);
    assert_eq!(
        parse_match_metadata(&oversized_file).unwrap().rom_patches,
        vec![fix0.clone()]
    );

    let mut truncated = RawSpecWriter::new();
    truncated.u8(0x01);
    truncated.u8(3);
    truncated.u8(0x02);
    truncated.u16(132);
    truncated.u8(0x10);
    truncated.u16(299); // 1 byte too short
    truncated.u8(0x05);
    truncated.u16(5);
    truncated.bytes(&minimal_match_start_event_bytes());
    truncated.u8(0x10);
    truncated.zeros(299);
    truncated.u8(0x05);
    truncated.i32(0);
    truncated.u8(1);
    let truncated_file = build_raw_v6_file(&truncated.buf, "", Some(0), Some("Core"), None);
    assert!(matches!(
        parse_replay(&truncated_file),
        Err(ReplayError::MalformedStream(_))
    ));
    assert!(matches!(
        parse_match_metadata(&truncated_file),
        Err(ReplayError::MalformedStream(_))
    ));

    // Serializer validation errors
    let mut bad_flag = make_core_only_replay();
    bad_flag.has_rom_patch_data = Some(false);
    bad_flag.rom_patches = vec![fix0];
    assert!(matches!(
        serialize_replay(&bad_flag),
        Err(ReplayError::Serialization(_))
    ));

    let mut overlong_id = make_core_only_replay();
    overlong_id.rom_patches = vec![RomPatch {
        kind: RomPatchKind::GAME_OPTION,
        fix_number: 0,
        hash: 1,
        id: "x".repeat(ROM_PATCH_ID_WIDTH + 1),
        param: String::new(),
    }];
    assert!(matches!(
        serialize_replay(&overlong_id),
        Err(ReplayError::Serialization(_))
    ));

    let mut overlong_param = make_core_only_replay();
    overlong_param.rom_patches = vec![RomPatch {
        kind: RomPatchKind::GAME_OPTION,
        fix_number: 0,
        hash: 1,
        id: "opt".to_string(),
        param: "x".repeat(ROM_PATCH_PARAM_WIDTH + 1),
    }];
    assert!(matches!(
        serialize_replay(&overlong_param),
        Err(ReplayError::Serialization(_))
    ));

    // Multi-byte UTF-8 byte-length overflow (11 chars = 33 UTF-8 bytes > 32; 86 chars = 258 bytes > 256)
    let mut multibyte_id = make_core_only_replay();
    multibyte_id.rom_patches = vec![RomPatch {
        kind: RomPatchKind::GAME_OPTION,
        fix_number: 0,
        hash: 1,
        id: "あ".repeat(11),
        param: String::new(),
    }];
    assert!(matches!(
        serialize_replay(&multibyte_id),
        Err(ReplayError::Serialization(_))
    ));

    let mut multibyte_param = make_core_only_replay();
    multibyte_param.rom_patches = vec![RomPatch {
        kind: RomPatchKind::GAME_OPTION,
        fix_number: 0,
        hash: 1,
        id: "opt".to_string(),
        param: "あ".repeat(86),
    }];
    assert!(matches!(
        serialize_replay(&multibyte_param),
        Err(ReplayError::Serialization(_))
    ));

    let mut nul_id = make_core_only_replay();
    nul_id.rom_patches = vec![RomPatch {
        kind: RomPatchKind::GAME_OPTION,
        fix_number: 0,
        hash: 1,
        id: "bad\0id".to_string(),
        param: String::new(),
    }];
    assert!(matches!(
        serialize_replay(&nul_id),
        Err(ReplayError::Serialization(_))
    ));

    let mut nul_param = make_core_only_replay();
    nul_param.rom_patches = vec![RomPatch {
        kind: RomPatchKind::GAME_OPTION,
        fix_number: 0,
        hash: 1,
        id: "opt".to_string(),
        param: "bad\0param".to_string(),
    }];
    assert!(matches!(
        serialize_replay(&nul_param),
        Err(ReplayError::Serialization(_))
    ));

    // Spec §4.7 / §5.8 literal value cross-check (catches constant typos independently)
    assert_eq!(ROM_PATCH_SIZE, 300);
    assert_eq!(ROM_PATCH_ID_WIDTH, 32);
    assert_eq!(ROM_PATCH_PARAM_WIDTH, 256);
    assert_eq!(rmgr::GAME_FIX_0_HASH_DEFAULT, 0x9e71_5e6b_e0cb_a88c);
    assert_eq!(rmgr::GAME_FIX_0_HASH_VANILLA_JP, 0xfeac_955e_ed35_27f7);
    assert_eq!(rmgr::GAME_FIX_1_HASH_REMIX_2_0_1, 0xb88d_4079_c743_78cb);
    assert_eq!(rmgr::GAME_FIX_2_HASH_REMIX_2_0_1, 0x5033_ac26_e99b_921c);
    assert_eq!(rmgr::REMIX_2_0_1_TOGGLE_COUNT, 531);
    assert_eq!(rmgr::REMIX_2_0_1_SRAM_REVISION, 0x00f7);
    assert_eq!(rmgr::REMIX_2_0_0_TOGGLE_COUNT, 525);
    assert_eq!(rmgr::REMIX_2_0_0_SRAM_REVISION, 0x00f5);
    assert_eq!(rmgr::REMIX_1_5_2_TOGGLE_COUNT, 464);
    assert_eq!(rmgr::REMIX_1_5_2_SRAM_REVISION, 0x00c2);
}

#[cfg(feature = "serde")]
#[test]
fn serde_deserializes_pre_rom_patch_json_using_defaults() {
    let bytes = serialize_replay(&make_core_only_replay()).unwrap();
    let replay = parse_replay(&bytes).unwrap();
    let mut val = serde_json::to_value(&replay).unwrap();
    let obj = val.as_object_mut().unwrap();
    obj.remove("rom_patches");
    obj.remove("has_rom_patch_data");
    let loaded: rmgr::Replay = serde_json::from_value(val).unwrap();
    assert!(!loaded.has_rom_patch_data);
    assert!(loaded.rom_patches.is_empty());

    let meta = rmgr::parse_match_metadata(&bytes).unwrap();
    let mut meta_val = serde_json::to_value(&meta).unwrap();
    let meta_obj = meta_val.as_object_mut().unwrap();
    meta_obj.remove("rom_patches");
    meta_obj.remove("has_rom_patch_data");
    let loaded_meta: rmgr::MatchMetadata = serde_json::from_value(meta_val).unwrap();
    assert!(!loaded_meta.has_rom_patch_data);
    assert!(loaded_meta.rom_patches.is_empty());

    let report = rmgr::assess_emulator_replayability(&replay);
    let mut rep_val = serde_json::to_value(&report).unwrap();
    rep_val
        .as_object_mut()
        .unwrap()
        .remove("required_rom_patches");
    let loaded_rep: rmgr::ReplayabilityReport = serde_json::from_value(rep_val).unwrap();
    assert!(loaded_rep.required_rom_patches.is_empty());
}
