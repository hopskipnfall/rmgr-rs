mod common;

use rmgr::constants::{RemixCssDebugMenuItem, RemixModeGlobalIndex, SaveDataKind, ITEM_NOT_HELD};
use rmgr::query::{
    get_all_frames, get_frame, get_pause_after_frame, get_pause_frames, get_port_color,
    get_port_timeline, get_save_data, get_seated_ports, is_item_held,
};
use rmgr::remix_settings::{
    get_remix_201_toggle, get_remix_css_debug_menu, get_remix_css_debug_menu_value,
    get_remix_mode_globals, Remix201ToggleKey, REMIX_2_0_1_SRAM_REVISION, REMIX_2_0_1_TOGGLE_COUNT,
    REMIX_2_0_1_TOGGLE_INDEX,
};
use rmgr::types::{MatchEnd, RemixSettingsData, SaveDataGroup, SlotType};
use rmgr::{parse_replay, serialize_replay};

use common::{
    make_frame, make_item_update, make_match_settings, make_match_start, make_pause_span,
    make_replay,
};

#[test]
fn frame_and_pause_queries_work_with_countdown_and_pauses() {
    let mut r = make_replay();
    r.countdown_frames = vec![make_frame(-2, &[0, 2], true), make_frame(-1, &[0, 2], true)];
    r.frames = vec![make_frame(0, &[0, 1], true), make_frame(1, &[0, 1], true)];
    r.pauses = vec![make_pause_span(0, 2, 1), make_pause_span(1, 1, 3)];
    r.match_end.final_frame = 1;

    let parsed = parse_replay(&serialize_replay(&r).unwrap()).unwrap();

    assert_eq!(get_frame(&parsed, -2).unwrap().frame, -2);
    assert_eq!(get_frame(&parsed, -1).unwrap().frame, -1);
    assert_eq!(get_frame(&parsed, 0).unwrap().frame, 0);
    assert_eq!(get_frame(&parsed, 1).unwrap().frame, 1);
    assert!(get_frame(&parsed, -3).is_none());
    assert!(get_frame(&parsed, 2).is_none());

    let all_frames: Vec<i32> = get_all_frames(&parsed).iter().map(|f| f.frame).collect();
    assert_eq!(all_frames, [-2, -1, 0, 1]);

    // get_port_timeline excludes countdown frames
    let p0_frames: Vec<i32> = get_port_timeline(&parsed, 0)
        .iter()
        .map(|p| p.frame)
        .collect();
    assert_eq!(p0_frames, [0, 1]);
    assert!(get_port_timeline(&parsed, 4).is_empty());

    // Seated ports includes countdown frames
    assert_eq!(get_seated_ports(&parsed), vec![0, 1, 2]);

    assert_eq!(get_pause_after_frame(&parsed, 0).unwrap().pausing_port, 1);
    assert!(get_pause_after_frame(&parsed, 2).is_none());

    let flat = get_pause_frames(&parsed);
    assert_eq!(flat.len(), 12);
    let coords: Vec<(i32, u32, u8)> = flat
        .iter()
        .map(|e| (e.frame, e.pause_index, e.port))
        .collect();
    assert_eq!(
        coords,
        vec![
            (0, 0, 0),
            (0, 0, 1),
            (0, 0, 2),
            (0, 0, 3),
            (0, 1, 0),
            (0, 1, 1),
            (0, 1, 2),
            (0, 1, 3),
            (1, 0, 0),
            (1, 0, 1),
            (1, 0, 2),
            (1, 0, 3),
        ]
    );
}

#[test]
fn seated_ports_works_on_pre_go_abort_with_no_ongoing_frames() {
    let mut r = make_replay();
    r.countdown_frames = vec![make_frame(-2, &[0, 2], true), make_frame(-1, &[0, 2], true)];
    r.frames.clear();
    r.match_end = MatchEnd {
        final_frame: -1,
        end_reason: rmgr::GameEndReason::Aborted,
    };
    let parsed = parse_replay(&serialize_replay(&r).unwrap()).unwrap();
    assert!(parsed.frames.is_empty());
    assert_eq!(get_seated_ports(&parsed), vec![0, 2]);
}

#[test]
fn get_port_color_handles_fv1_and_fv2_plus() {
    let mut r = make_replay();
    r.match_start = make_match_start();
    r.match_start.slot_type = [
        SlotType::Human,
        SlotType::Human,
        SlotType::Human,
        SlotType::Human,
    ];
    let mut ms = make_match_settings();
    ms.teams_enabled = true;
    ms.team_color = [0, 0, 3, 3];
    ms.port_team = [1, 0, 2, 3];
    r.match_settings = Some(ms);

    let mut parsed = parse_replay(&serialize_replay(&r).unwrap()).unwrap();
    assert_eq!(
        [0, 1, 2, 3].map(|p| get_port_color(&parsed, p)),
        [Some(0), Some(0), Some(3), Some(3)]
    );

    // fv1 team battle computes colors from port_team
    parsed.header.family_version = 1;
    assert_eq!(
        [0, 1, 2, 3].map(|p| get_port_color(&parsed, p)),
        [Some(1), Some(0), Some(3), Some(2)]
    );

    // fv1 FFA gives humans their port color and CPUs grey (4)
    parsed.match_settings.as_mut().unwrap().teams_enabled = false;
    parsed.match_start.slot_type = [
        SlotType::Human,
        SlotType::Empty,
        SlotType::Human,
        SlotType::Cpu,
    ];
    assert_eq!(
        [0, 1, 2, 3].map(|p| get_port_color(&parsed, p)),
        [Some(0), None, Some(2), Some(4)]
    );
    assert_eq!(get_port_color(&parsed, 4), None);
}

#[test]
fn get_save_data_selects_expected_group_for_target_frame() {
    let mut r = make_replay();
    r.save_data = vec![
        SaveDataGroup {
            frame: -10,
            kind: SaveDataKind::SRAM,
            data: vec![0],
        },
        SaveDataGroup {
            frame: 0,
            kind: SaveDataKind::SRAM,
            data: vec![1, 2, 3, 4],
        },
        SaveDataGroup {
            frame: 50,
            kind: SaveDataKind::SRAM,
            data: vec![9, 8, 7, 6],
        },
        SaveDataGroup {
            frame: 20,
            kind: SaveDataKind::EEPROM,
            data: vec![0xaa, 0xbb],
        },
        SaveDataGroup {
            frame: 0,
            kind: SaveDataKind::FLASH_RAM,
            data: Vec::new(),
        },
    ];
    let parsed = parse_replay(&serialize_replay(&r).unwrap()).unwrap();

    assert_eq!(
        get_save_data(&parsed, SaveDataKind::SRAM, 0),
        Some([1, 2, 3, 4].as_slice())
    );
    assert_eq!(
        get_save_data(&parsed, SaveDataKind::SRAM, 60),
        Some([9, 8, 7, 6].as_slice())
    );
    assert_eq!(
        get_save_data(&parsed, SaveDataKind::SRAM, -10),
        Some([0].as_slice())
    );
    assert_eq!(
        get_save_data(&parsed, SaveDataKind::EEPROM, 0),
        Some([0xaa, 0xbb].as_slice())
    );
    assert_eq!(
        get_save_data(&parsed, SaveDataKind::FLASH_RAM, 0),
        Some([].as_slice())
    );
    assert_eq!(
        get_save_data(&parsed, SaveDataKind::CONTROLLER_PAK_1, 0),
        None
    );
}

#[test]
fn is_item_held_only_true_for_ports_0_to_3() {
    let mut item = make_item_update(0);
    assert!(!is_item_held(&item));
    for (hp, expected) in [
        (0, true),
        (3, true),
        (4, false),
        (0x80, false),
        (ITEM_NOT_HELD, false),
    ] {
        item.holder_port = Some(hp);
        assert_eq!(is_item_held(&item), expected);
    }
}

fn make_full_remix_settings() -> RemixSettingsData {
    let mut toggles = vec![0u32; REMIX_2_0_1_TOGGLE_COUNT];
    toggles[REMIX_2_0_1_TOGGLE_INDEX.hold_to_pause] = 1;
    toggles[REMIX_2_0_1_TOGGLE_INDEX.hitstun] = 1;
    toggles[REMIX_2_0_1_TOGGLE_INDEX.stopwatch_item] = 4;
    toggles[REMIX_2_0_1_TOGGLE_INDEX.play_music] = 1;
    toggles[REMIX_2_0_1_TOGGLE_INDEX.stage_select_layout] = 1;
    toggles[REMIX_2_0_1_TOGGLE_INDEX.mew] = 1;

    let mut css = vec![0u32; 19 * 4];
    css[RemixCssDebugMenuItem::SHIELD * 4] = 7;
    css[RemixCssDebugMenuItem::SIZE * 4 + 1] = 2;
    css[RemixCssDebugMenuItem::DAMAGE * 4 + 2] = 999;
    css[RemixCssDebugMenuItem::POISON_DMG * 4 + 3] = 4;

    let mut globals = vec![0u32; 22];
    globals[RemixModeGlobalIndex::SRAM_REVISION] = REMIX_2_0_1_SRAM_REVISION;
    globals[RemixModeGlobalIndex::VS_MODE_FLAG] = 3;
    globals[RemixModeGlobalIndex::KOTH_TIME] = 45;
    globals[RemixModeGlobalIndex::STAMINA_TOTAL_HP] = 199;
    globals[RemixModeGlobalIndex::STOCK_MODE_STOCK_COUNT_P1] = 0xff;
    globals[RemixModeGlobalIndex::STOCK_MODE_STOCK_COUNT_P2] = 5;
    globals[RemixModeGlobalIndex::STOCK_MODE_STOCK_COUNT_P3] = 3;
    globals[RemixModeGlobalIndex::STOCK_MODE_STOCK_COUNT_P4] = 0xff;
    globals[RemixModeGlobalIndex::STOCK_MODE_PREVIOUS_STOCK_COUNT_P1] = 4;
    globals[RemixModeGlobalIndex::STOCK_MODE_PREVIOUS_STOCK_COUNT_P2] = 0xff;
    globals[RemixModeGlobalIndex::STOCK_MODE_PREVIOUS_STOCK_COUNT_P3] = 2;
    globals[RemixModeGlobalIndex::STOCK_MODE_PREVIOUS_STOCK_COUNT_P4] = 1;
    globals[RemixModeGlobalIndex::TAG_TEAM_STOCKS] = 4;
    globals[RemixModeGlobalIndex::SMASHKETBALL_TYPE] = 1;
    globals[RemixModeGlobalIndex::SMASHKETBALL_WINNING_SCORE] = 15;
    globals[RemixModeGlobalIndex::TUG_OF_WAR_STOCKS] = 3;
    globals[RemixModeGlobalIndex::IS_SALTY_RUNBACK] = 1;

    RemixSettingsData {
        toggles: Some(toggles),
        toggles_capture_source: Some(0),
        css_debug_menu: Some(css),
        css_debug_menu_capture_source: Some(0),
        mode_globals: Some(globals),
        mode_globals_capture_source: Some(0),
        malformed_kinds: Vec::new(),
    }
}

#[test]
fn remix_settings_typed_accessors_work_and_validate() {
    let rs = make_full_remix_settings();

    let menu = get_remix_css_debug_menu(&rs).unwrap();
    assert_eq!(menu.shield, [7, 0, 0, 0]);
    assert_eq!(menu.size, [0, 2, 0, 0]);
    assert_eq!(menu.damage, [0, 0, 999, 0]);
    assert_eq!(menu.poison_dmg, [0, 0, 0, 4]);
    assert_eq!(
        get_remix_css_debug_menu_value(&rs, RemixCssDebugMenuItem::DAMAGE, 2),
        Some(999)
    );
    assert_eq!(get_remix_css_debug_menu_value(&rs, 19, 0), None);
    assert_eq!(
        get_remix_css_debug_menu_value(&rs, RemixCssDebugMenuItem::SHIELD, 4),
        None
    );

    let short_css = RemixSettingsData {
        css_debug_menu: Some(vec![1, 2, 3]),
        ..rs.clone()
    };
    assert!(get_remix_css_debug_menu(&short_css).is_none());

    let globals = get_remix_mode_globals(&rs).unwrap();
    assert_eq!(globals.sram_revision, REMIX_2_0_1_SRAM_REVISION);
    assert_eq!(globals.stamina_total_hp, 199);
    assert_eq!(globals.stamina_hp, 200);
    assert_eq!(globals.stock_mode_stock_count, [0xff, 5, 3, 0xff]);
    assert_eq!(globals.stock_mode_previous_stock_count, [4, 0xff, 2, 1]);
    assert_eq!(globals.is_salty_runback, 1);

    let short_globals = RemixSettingsData {
        mode_globals: Some(vec![REMIX_2_0_1_SRAM_REVISION]),
        ..rs.clone()
    };
    assert!(get_remix_mode_globals(&short_globals).is_none());

    assert_eq!(
        get_remix_201_toggle(&rs, Remix201ToggleKey::HoldToPause),
        Some(1)
    );
    assert_eq!(
        get_remix_201_toggle(&rs, Remix201ToggleKey::StopwatchItem),
        Some(4)
    );
    assert_eq!(get_remix_201_toggle(&rs, Remix201ToggleKey::Mew), Some(1));

    // Wrong length or wrong sram_revision returns None
    let mut wrong_len = rs.clone();
    wrong_len.toggles.as_mut().unwrap().pop();
    assert_eq!(
        get_remix_201_toggle(&wrong_len, Remix201ToggleKey::HoldToPause),
        None
    );

    let mut bad_rev = rs.clone();
    bad_rev.mode_globals.as_mut().unwrap()[0] = 0x00f8;
    assert_eq!(
        get_remix_201_toggle(&bad_rev, Remix201ToggleKey::HoldToPause),
        None
    );

    // Via Replay: checks good_name == "SmashRemix2.0.1"
    let mut r = make_replay();
    r.remix_settings = Some(rs.clone());
    let parsed_remix = parse_replay(&serialize_replay(&r).unwrap()).unwrap();
    assert_eq!(
        get_remix_201_toggle(&parsed_remix, Remix201ToggleKey::HoldToPause),
        Some(1)
    );

    r.good_name = "SmashRemix2.0.2".to_string();
    let parsed_other = parse_replay(&serialize_replay(&r).unwrap()).unwrap();
    assert_eq!(
        get_remix_201_toggle(&parsed_other, Remix201ToggleKey::HoldToPause),
        None
    );
}
