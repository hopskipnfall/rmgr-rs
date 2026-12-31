use rmgr::{
    assess_emulator_replayability, assess_metadata_replayability, parse_replay, serialize_replay,
    CharacterId, CheatCode, Frame, FramePortData, GameEndReason, GameFixNumber, GoodName,
    HandicapMode, InputFrame, MatchEnd, MatchMetadata, MatchResult, MatchSettings, MatchStart,
    PauseFrame, PauseSpan, PausedFrame, RemixModeGlobalIndex, RemixSettingsCaptureSource,
    RemixSettingsData, RemixSettingsKind, Replay, ReplayHeader, ReplayabilityReasonCode,
    ReplayabilityReasonTier, ReplayabilityStatus, RomPatch, RomPatchKind, SaveDataGroup,
    SaveDataKind, SaveSource, SessionSettings, SlotType, StageId, BACKUP_ERROR_HALF_STICK_RANGE,
    FORMAT_VERSION, GAME_FIX_0_HASH_DEFAULT, GAME_FIX_0_HASH_VANILLA_JP,
    GAME_FIX_1_HASH_REMIX_2_0_1, GAME_FIX_2_HASH_REMIX_2_0_1, REMIX_1_5_2_SRAM_REVISION,
    REMIX_1_5_2_TOGGLE_COUNT, REMIX_2_0_0_SRAM_REVISION, REMIX_2_0_0_TOGGLE_COUNT,
    REMIX_2_0_1_SRAM_REVISION, REMIX_2_0_1_TOGGLE_COUNT, REMIX_2_0_1_TOGGLE_INDEX, SMASH_64_FAMILY,
    SMASH_64_FAMILY_VERSION,
};

fn step_lcg(seed: i32, draws: u16) -> i32 {
    let mut s = seed as u32;
    for _ in 0..draws {
        s = s.wrapping_mul(214_013).wrapping_add(2_531_011);
    }
    s as i32
}

fn make_remix_settings() -> RemixSettingsData {
    let toggles = vec![0u32; REMIX_2_0_1_TOGGLE_COUNT];
    let css_debug_menu = vec![0u32; 76];
    let mut mode_globals = vec![0u32; 22];
    mode_globals[RemixModeGlobalIndex::SRAM_REVISION] = REMIX_2_0_1_SRAM_REVISION;
    mode_globals[RemixModeGlobalIndex::KOTH_TIME] = 30;
    mode_globals[RemixModeGlobalIndex::STAMINA_TOTAL_HP] = 199;
    mode_globals[RemixModeGlobalIndex::STOCK_MODE_STOCK_COUNT_P1] = 0xff;
    mode_globals[RemixModeGlobalIndex::STOCK_MODE_STOCK_COUNT_P2] = 0xff;
    mode_globals[RemixModeGlobalIndex::STOCK_MODE_STOCK_COUNT_P3] = 0xff;
    mode_globals[RemixModeGlobalIndex::STOCK_MODE_STOCK_COUNT_P4] = 0xff;
    mode_globals[RemixModeGlobalIndex::STOCK_MODE_PREVIOUS_STOCK_COUNT_P1] = 0xff;
    mode_globals[RemixModeGlobalIndex::STOCK_MODE_PREVIOUS_STOCK_COUNT_P2] = 0xff;
    mode_globals[RemixModeGlobalIndex::STOCK_MODE_PREVIOUS_STOCK_COUNT_P3] = 0xff;
    mode_globals[RemixModeGlobalIndex::STOCK_MODE_PREVIOUS_STOCK_COUNT_P4] = 0xff;
    mode_globals[RemixModeGlobalIndex::TAG_TEAM_STOCKS] = 3;
    mode_globals[RemixModeGlobalIndex::SMASHKETBALL_WINNING_SCORE] = 10;
    mode_globals[RemixModeGlobalIndex::TUG_OF_WAR_STOCKS] = 3;

    RemixSettingsData {
        toggles: Some(toggles),
        toggles_capture_source: Some(RemixSettingsCaptureSource::SCENE_SWITCH),
        css_debug_menu: Some(css_debug_menu),
        css_debug_menu_capture_source: Some(RemixSettingsCaptureSource::SCENE_SWITCH),
        mode_globals: Some(mode_globals),
        mode_globals_capture_source: Some(RemixSettingsCaptureSource::SCENE_SWITCH),
        malformed_kinds: Vec::new(),
    }
}

fn make_frame(frame: i32) -> Frame {
    Frame {
        frame,
        ports: [
            Some(FramePortData {
                input: InputFrame {
                    frame,
                    port: 0,
                    buttons: 0,
                    stick_x: 0,
                    stick_y: 0,
                },
                state: None,
            }),
            Some(FramePortData {
                input: InputFrame {
                    frame,
                    port: 1,
                    buttons: 0,
                    stick_x: 0,
                    stick_y: 0,
                },
                state: None,
            }),
            None,
            None,
        ],
        items: Vec::new(),
        hazard_flags: 0,
        rng_seed: None,
    }
}

fn make_frames(count: i32) -> Vec<Frame> {
    (0..count).map(make_frame).collect()
}

fn make_pause_span(after_frame: i32, length: u32, pausing_port: u8) -> PauseSpan {
    PauseSpan {
        after_frame,
        pausing_port,
        frames: (0..length)
            .map(|pause_index| PausedFrame {
                frame: after_frame,
                pause_index,
                pausing_port,
                ports: [0, 1, 2, 3].map(|port| {
                    Some(PauseFrame {
                        frame: after_frame,
                        pause_index,
                        port,
                        buttons: 0,
                        stick_x: 0,
                        stick_y: 0,
                        pausing_port,
                    })
                }),
            })
            .collect(),
    }
}

fn make_session_settings() -> SessionSettings {
    SessionSettings {
        count_per_op: 2,
        count_per_op_denom_pot: 0,
        si_dma_duration: 2304,
        expansion_pak: true,
        save_type: 2,
        randomize_interrupt: false,
        save_source: Some(SaveSource::BLANK),
        legacy_save_loading_disabled: None,
        gfx_plugin: Some("mupen64plus-video-GLideN64".into()),
        rsp_plugin: Some("mupen64plus-rsp-hle".into()),
        frame_buffer_emulation: Some(1),
    }
}

fn make_replayable_vanilla() -> Replay {
    let scene_seed = 123_456_789i32;
    let draws = 3u16;
    let rng_seed = step_lcg(scene_seed, draws);

    Replay {
        header: ReplayHeader {
            version: FORMAT_VERSION,
            file_id: Some([1u8; 16].into()),
            family_version: SMASH_64_FAMILY_VERSION,
            game_family: SMASH_64_FAMILY.into(),
            good_name: GoodName::SUPER_SMASH_BROS_J.into(),
            client_name: "RMG-K v0.9.16".into(),
            recorder_schema_version: None,
            recorded_at_epoch_millis: 1_700_000_000_000,
            uncompressed_length: 1000,
            compressed_length: 500,
        },
        match_start: MatchStart {
            player_names: ["Alice".into(), "Bob".into(), String::new(), String::new()],
            slot_type: [
                SlotType::Human,
                SlotType::Human,
                SlotType::Empty,
                SlotType::Empty,
            ],
        },
        session_settings: Some(make_session_settings()),
        cheat_codes: Vec::new(),
        has_cheat_code_data: true,
        save_data: Vec::new(),
        has_save_data: true,
        malformed_save_data_kinds: Vec::new(),
        rom_patches: Vec::new(),
        has_rom_patch_data: false,
        match_settings: Some(MatchSettings {
            stage_id: StageId::DREAM_LAND,
            game_type: 2,
            stock_count_setting: 3,
            time_limit_minutes: 100,
            damage_ratio: 100,
            item_frequency: 0,
            teams_enabled: false,
            handicap_mode: HandicapMode::Off,
            character_id: [CharacterId::FOX, CharacterId::PIKACHU, 0x1c, 0x1c],
            costume_id: [0, 0, 0, 0],
            team_color: [0, 1, 4, 4],
            port_team: [0, 1, 2, 3],
            port_handicap: [9, 9, 0, 0],
            port_cpu_level: [3, 3, 0, 0],
            rng_seed: Some(rng_seed),
            gameplay_settings: None,
            stage_settings: None,
            team_attack: Some(false),
            scene_seed: Some(scene_seed),
            scene_seed_valid: Some(true),
            scene_seed_draws: Some(draws),
            scene_seed_prev: Some(scene_seed),
            scene_frame_counter: Some(0),
            item_toggles: Some(0xffff_ffff),
            backup_error_flags: Some(0),
        }),
        remix_settings: None,
        has_remix_settings: true,
        frames: make_frames(5),
        countdown_frames: vec![make_frame(-2), make_frame(-1)],
        pauses: Vec::new(),
        has_pause_data: true,
        has_item_holder_data: true,
        match_end: MatchEnd {
            final_frame: 4,
            end_reason: GameEndReason::Normal,
        },
        match_result: Some(MatchResult {
            placements: [2, 0, -1, -1],
        }),
    }
}

fn make_replayable_remix() -> Replay {
    let mut r = make_replayable_vanilla();
    r.header.good_name = GoodName::SMASH_REMIX_2_0_1.into();
    let ms = r.match_settings.as_mut().unwrap();
    ms.game_type = 3; // Timed Stock (verified on Smash Remix 2.0.1)
    ms.scene_frame_counter = Some(1639);
    r.remix_settings = Some(make_remix_settings());
    r.has_remix_settings = true;
    r
}

fn to_metadata(r: &Replay) -> MatchMetadata {
    MatchMetadata {
        header: r.header.clone(),
        match_start: r.match_start.clone(),
        session_settings: r.session_settings.clone(),
        cheat_codes: r.cheat_codes.clone(),
        has_cheat_code_data: r.has_cheat_code_data,
        save_data: r.save_data.clone(),
        has_save_data: r.has_save_data,
        malformed_save_data_kinds: r.malformed_save_data_kinds.clone(),
        rom_patches: r.rom_patches.clone(),
        has_rom_patch_data: r.has_rom_patch_data,
        match_settings: r.match_settings.clone(),
        remix_settings: r.remix_settings.clone(),
        has_remix_settings: r.has_remix_settings,
        has_pause_data: r.has_pause_data,
        has_item_holder_data: r.has_item_holder_data,
    }
}

fn codes(report: &rmgr::ReplayabilityReport) -> Vec<ReplayabilityReasonCode> {
    report.reasons.iter().map(|r| r.code).collect()
}

#[test]
fn replayable_verified_configs() {
    let vanilla_j = make_replayable_vanilla();
    let report = assess_emulator_replayability(&vanilla_j);
    assert_eq!(report.status, ReplayabilityStatus::Replayable);
    assert!(report.complete);
    assert!(report.reasons.is_empty());

    let meta_report = assess_metadata_replayability(&to_metadata(&vanilla_j));
    assert_eq!(meta_report.status, ReplayabilityStatus::Replayable);
    assert!(!meta_report.complete);

    for client_name in ["RMG-K v0.9.16", "RMG-K vdev-2503-661f2eaa", "RMG-K 0.9.16"] {
        let mut vanilla_na = make_replayable_vanilla();
        vanilla_na.header.good_name = GoodName::SUPER_SMASH_BROS_U.into();
        vanilla_na.header.client_name = client_name.into();
        vanilla_na.cheat_codes = vec![CheatCode {
            frame: 0,
            cheat_index: 0,
            address: 0x800a_4937,
            value: 0x00ff,
        }];
        vanilla_na.pauses = vec![make_pause_span(2, 3, 0)];
        assert_eq!(
            assess_emulator_replayability(&vanilla_na).status,
            ReplayabilityStatus::Replayable,
            "{client_name}"
        );
    }

    let remix = make_replayable_remix();
    assert_eq!(
        assess_emulator_replayability(&remix).status,
        ReplayabilityStatus::Replayable
    );

    let mut own_with_save = make_replayable_vanilla();
    own_with_save.session_settings.as_mut().unwrap().save_source = Some(SaveSource::OWN);
    own_with_save.save_data = vec![SaveDataGroup {
        frame: 0,
        kind: SaveDataKind::SRAM,
        data: vec![0u8; 32],
    }];
    assert_eq!(
        assess_emulator_replayability(&own_with_save).status,
        ReplayabilityStatus::Replayable
    );

    let mut cd_abort = make_replayable_vanilla();
    cd_abort.frames.clear();
    cd_abort.countdown_frames = vec![make_frame(-2), make_frame(-1)];
    cd_abort.match_end = MatchEnd {
        final_frame: -1,
        end_reason: GameEndReason::Aborted,
    };
    assert_eq!(
        assess_emulator_replayability(&cd_abort).status,
        ReplayabilityStatus::Replayable
    );
}

#[test]
fn unsupported_structural_seed_and_session_checks() {
    let mut core_only = make_replayable_vanilla();
    core_only.header.game_family = String::new();
    core_only.header.good_name = "Mario Kart 64 (U) [!]".into();
    core_only.match_start.slot_type = [SlotType::Empty; 4];
    core_only.match_settings = None;
    let report = assess_emulator_replayability(&core_only);
    assert_eq!(report.status, ReplayabilityStatus::Unsupported);
    let c = codes(&report);
    assert!(c.contains(&ReplayabilityReasonCode::NotSmash64Family));
    assert!(c.contains(&ReplayabilityReasonCode::NoSeatedPorts));
    assert!(c.contains(&ReplayabilityReasonCode::MissingMatchSettings));
    assert_eq!(
        report
            .reasons
            .iter()
            .find(|r| r.code == ReplayabilityReasonCode::UnrecognizedRom)
            .unwrap()
            .tier,
        ReplayabilityReasonTier::Unknown
    );

    let mut old_fv = make_replayable_vanilla();
    old_fv.header.family_version = 2;
    old_fv.has_pause_data = false;
    let ms = old_fv.match_settings.as_mut().unwrap();
    ms.scene_seed = None;
    ms.scene_seed_valid = None;
    let report = assess_emulator_replayability(&old_fv);
    assert_eq!(report.status, ReplayabilityStatus::Unsupported);
    assert_eq!(
        report
            .reasons
            .iter()
            .find(|r| r.code == ReplayabilityReasonCode::NonRawInputs)
            .unwrap()
            .tier,
        ReplayabilityReasonTier::Unknown
    );
    assert_eq!(
        report
            .reasons
            .iter()
            .find(|r| r.code == ReplayabilityReasonCode::MissingPauseData)
            .unwrap()
            .tier,
        ReplayabilityReasonTier::Unknown
    );
    assert!(codes(&report).contains(&ReplayabilityReasonCode::MissingSceneSeed));

    let mut invalid_seed = make_replayable_vanilla();
    invalid_seed
        .match_settings
        .as_mut()
        .unwrap()
        .scene_seed_valid = Some(false);
    assert!(codes(&assess_emulator_replayability(&invalid_seed))
        .contains(&ReplayabilityReasonCode::InvalidSceneSeed));

    let mut missing_draws = make_replayable_vanilla();
    missing_draws
        .match_settings
        .as_mut()
        .unwrap()
        .scene_seed_draws = None;
    assert!(codes(&assess_emulator_replayability(&missing_draws))
        .contains(&ReplayabilityReasonCode::InvalidSceneSeed));

    let mut bad_lcg = make_replayable_vanilla();
    bad_lcg.match_settings.as_mut().unwrap().rng_seed =
        Some(bad_lcg.match_settings.as_ref().unwrap().rng_seed.unwrap() ^ 1);
    assert!(codes(&assess_emulator_replayability(&bad_lcg))
        .contains(&ReplayabilityReasonCode::SceneSeedLcgMismatch));

    // Match 1 opens on the 0x16 switch before stage init runs, so draws == 0 is valid.
    let mut match1 = make_replayable_vanilla();
    let ms = match1.match_settings.as_mut().unwrap();
    ms.scene_seed = Some(1);
    ms.scene_seed_prev = Some(1);
    ms.scene_seed_draws = Some(0);
    ms.rng_seed = Some(1);
    assert_eq!(
        assess_emulator_replayability(&match1).status,
        ReplayabilityStatus::Replayable
    );

    let mut missing_ss = make_replayable_vanilla();
    missing_ss.session_settings = None;
    assert!(codes(&assess_emulator_replayability(&missing_ss))
        .contains(&ReplayabilityReasonCode::MissingSessionSettings));

    let mut multi = make_replayable_vanilla();
    multi.match_start.slot_type = [
        SlotType::Human,
        SlotType::Cpu,
        SlotType::Empty,
        SlotType::Empty,
    ];
    multi.malformed_save_data_kinds = vec![SaveDataKind::SRAM];
    let ms = multi.match_settings.as_mut().unwrap();
    ms.item_frequency = 2;
    ms.item_toggles = None;
    ms.teams_enabled = true;
    ms.team_attack = None;
    ms.port_cpu_level = [0, 0, 0, 0];
    let c = codes(&assess_emulator_replayability(&multi));
    assert!(c.contains(&ReplayabilityReasonCode::MalformedSaveData));
    assert!(c.contains(&ReplayabilityReasonCode::MissingItemToggles));
    assert!(c.contains(&ReplayabilityReasonCode::UnverifiedItemsEnabled));
    assert!(c.contains(&ReplayabilityReasonCode::MissingTeamAttack));
    assert!(c.contains(&ReplayabilityReasonCode::MissingCpuLevel));
}

#[test]
fn unsupported_remix_modes_capture_and_tables() {
    for (label, patch) in [
        (
            "KOTH",
            (|g: &mut [u32]| g[RemixModeGlobalIndex::VS_MODE_FLAG] = 3) as fn(&mut [u32]),
        ),
        ("12CB", |g| {
            g[RemixModeGlobalIndex::VS_MODE_FLAG] = 1;
            g[RemixModeGlobalIndex::TWELVE_CB_FLAG] = 1;
        }),
        ("TagTeam", |g| g[RemixModeGlobalIndex::VS_MODE_FLAG] = 2),
        ("SaltyRunback", |g| {
            g[RemixModeGlobalIndex::IS_SALTY_RUNBACK] = 1
        }),
    ] {
        let mut r = make_replayable_remix();
        patch(
            r.remix_settings
                .as_mut()
                .unwrap()
                .mode_globals
                .as_mut()
                .unwrap(),
        );
        let report = assess_emulator_replayability(&r);
        assert_eq!(report.status, ReplayabilityStatus::Unsupported, "{label}");
        assert!(
            codes(&report).contains(&ReplayabilityReasonCode::UnsupportedRemixMode),
            "{label}"
        );
    }

    let mut partial = make_replayable_remix();
    let rs = partial.remix_settings.as_mut().unwrap();
    rs.toggles = None;
    rs.toggles_capture_source = Some(RemixSettingsCaptureSource::FILE_OPEN_FALLBACK);
    rs.css_debug_menu = None;
    rs.css_debug_menu_capture_source = None;
    rs.malformed_kinds = vec![RemixSettingsKind::CSS_DEBUG_MENU];
    rs.mode_globals.as_mut().unwrap()[RemixModeGlobalIndex::VS_MODE_FLAG] = 3;
    let c = codes(&assess_emulator_replayability(&partial));
    assert!(c.contains(&ReplayabilityReasonCode::MissingRemixSettings));
    assert!(c.contains(&ReplayabilityReasonCode::MalformedRemixSettings));
    assert!(c.contains(&ReplayabilityReasonCode::RemixSettingsFallbackCapture));
    assert!(c.contains(&ReplayabilityReasonCode::UnsupportedRemixMode));

    let mut missing_all = make_replayable_remix();
    missing_all.has_remix_settings = false;
    missing_all.remix_settings = None;
    missing_all
        .match_settings
        .as_mut()
        .unwrap()
        .scene_frame_counter = None;
    let c = codes(&assess_emulator_replayability(&missing_all));
    assert!(c.contains(&ReplayabilityReasonCode::MissingRemixSettings));
    assert!(c.contains(&ReplayabilityReasonCode::MissingSceneFrameCounter));
}

#[test]
fn unsupported_frame_countdown_and_pause_gaps() {
    let mut no_frames = make_replayable_vanilla();
    no_frames.frames.clear();
    no_frames.countdown_frames.clear();
    assert!(codes(&assess_emulator_replayability(&no_frames))
        .contains(&ReplayabilityReasonCode::NoFrames));

    let mut gap = make_replayable_vanilla();
    gap.frames.retain(|f| f.frame != 2);
    assert!(codes(&assess_emulator_replayability(&gap))
        .contains(&ReplayabilityReasonCode::MissingFrameData));
    let meta_gap = assess_metadata_replayability(&to_metadata(&gap));
    assert_eq!(meta_gap.status, ReplayabilityStatus::Replayable);
    assert!(!meta_gap.complete);

    let mut cd_gap = make_replayable_vanilla();
    cd_gap.countdown_frames = vec![make_frame(-3), make_frame(-1)];
    assert!(codes(&assess_emulator_replayability(&cd_gap))
        .contains(&ReplayabilityReasonCode::MissingFrameData));

    // Overflow safety: i32::MAX in countdown_frames must not panic in debug builds
    let mut overflow_cd = make_replayable_vanilla();
    overflow_cd.frames.clear();
    overflow_cd.countdown_frames = vec![make_frame(i32::MAX), make_frame(-1)];
    overflow_cd.match_end = MatchEnd {
        final_frame: -1,
        end_reason: GameEndReason::Aborted,
    };
    assert!(codes(&assess_emulator_replayability(&overflow_cd))
        .contains(&ReplayabilityReasonCode::MissingFrameData));

    let mut bad_abort = make_replayable_vanilla();
    bad_abort.frames.clear();
    bad_abort.countdown_frames = vec![make_frame(-3), make_frame(-2)];
    bad_abort.match_end = MatchEnd {
        final_frame: -2,
        end_reason: GameEndReason::Aborted,
    };
    assert!(codes(&assess_emulator_replayability(&bad_abort))
        .contains(&ReplayabilityReasonCode::MissingFrameData));

    let mut bad_pause_after = make_replayable_vanilla();
    bad_pause_after.pauses = vec![make_pause_span(99, 2, 0)];
    assert!(codes(&assess_emulator_replayability(&bad_pause_after))
        .contains(&ReplayabilityReasonCode::MissingFrameData));

    let mut bad_pause_idx = make_replayable_vanilla();
    let mut span = make_pause_span(2, 2, 0);
    span.frames[1].pause_index = 2;
    bad_pause_idx.pauses = vec![span];
    assert!(codes(&assess_emulator_replayability(&bad_pause_idx))
        .contains(&ReplayabilityReasonCode::MissingFrameData));

    let mut pause_in_cd = make_replayable_vanilla();
    pause_in_cd.frames.clear();
    pause_in_cd.countdown_frames = vec![make_frame(-1)];
    pause_in_cd.pauses = vec![make_pause_span(0, 1, 0)];
    pause_in_cd.match_end = MatchEnd {
        final_frame: -1,
        end_reason: GameEndReason::Aborted,
    };
    assert!(codes(&assess_emulator_replayability(&pause_in_cd))
        .contains(&ReplayabilityReasonCode::MissingFrameData));
}

#[test]
fn unknown_review_edge_cases_and_unverified_setups() {
    // randomize_interrupt == true -> Unknown (not Unsupported)
    let mut jitter = make_replayable_vanilla();
    jitter
        .session_settings
        .as_mut()
        .unwrap()
        .randomize_interrupt = true;
    let report = assess_emulator_replayability(&jitter);
    assert_eq!(report.status, ReplayabilityStatus::Unknown);
    assert_eq!(
        codes(&report),
        vec![ReplayabilityReasonCode::RandomizedInterrupts]
    );

    // fv5 processed inputs and missing pauseData -> Unknown (not Unsupported)
    let mut fv5 = make_replayable_vanilla();
    fv5.header.family_version = 5;
    fv5.has_pause_data = false;
    let report = assess_emulator_replayability(&fv5);
    assert_eq!(report.status, ReplayabilityStatus::Unknown);
    assert_eq!(
        codes(&report),
        vec![
            ReplayabilityReasonCode::NonRawInputs,
            ReplayabilityReasonCode::MissingPauseData,
        ]
    );

    // No countdown with final_frame >= 0 -> Unknown
    let mut no_cd = make_replayable_vanilla();
    no_cd.countdown_frames.clear();
    let report = assess_emulator_replayability(&no_cd);
    assert_eq!(report.status, ReplayabilityStatus::Unknown);
    assert_eq!(
        codes(&report),
        vec![ReplayabilityReasonCode::MissingCountdownFrames]
    );

    // SaveSource::EMULATOR_STATE -> Unknown even with embedded SRAM
    let mut emu_state = make_replayable_vanilla();
    emu_state.session_settings.as_mut().unwrap().save_source = Some(SaveSource::EMULATOR_STATE);
    emu_state.save_data = vec![SaveDataGroup {
        frame: 0,
        kind: SaveDataKind::SRAM,
        data: vec![0u8; 32],
    }];
    let report = assess_emulator_replayability(&emu_state);
    assert_eq!(report.status, ReplayabilityStatus::Unknown);
    assert_eq!(
        codes(&report),
        vec![ReplayabilityReasonCode::EmulatorStateSaveSource]
    );

    // Unseated or CPU pausing port -> Unknown
    let mut unseated_pause = make_replayable_vanilla();
    unseated_pause.pauses = vec![make_pause_span(2, 2, 2)];
    let report = assess_emulator_replayability(&unseated_pause);
    assert_eq!(report.status, ReplayabilityStatus::Unknown);
    assert_eq!(
        codes(&report),
        vec![ReplayabilityReasonCode::UnverifiedPausePort]
    );

    // Per-ROM game_type and non-100% damage_ratio
    let mut vanilla_timed = make_replayable_vanilla();
    vanilla_timed.match_settings.as_mut().unwrap().game_type = 3;
    assert_eq!(
        codes(&assess_emulator_replayability(&vanilla_timed)),
        vec![ReplayabilityReasonCode::UnverifiedGameType]
    );

    let mut remix_stock = make_replayable_remix();
    remix_stock.match_settings.as_mut().unwrap().game_type = 2;
    assert_eq!(
        codes(&assess_emulator_replayability(&remix_stock)),
        vec![ReplayabilityReasonCode::UnverifiedGameType]
    );

    let mut dmg200 = make_replayable_vanilla();
    dmg200.match_settings.as_mut().unwrap().damage_ratio = 200;
    assert_eq!(
        codes(&assess_emulator_replayability(&dmg200)),
        vec![ReplayabilityReasonCode::UnverifiedDamageRatio]
    );

    // Client and RSP edge cases (including rmgr-resim and U+FEFF BOM)
    for client_name in [
        "RMG-K",
        "RMG-K rmgr-resim",
        "RMG-K test-fixture",
        "RMG-K vtest",
        "RMG-K-fork v1",
        "PJ64KVE converter 2",
    ] {
        let mut r = make_replayable_vanilla();
        r.header.client_name = client_name.into();
        let rep = assess_emulator_replayability(&r);
        assert_eq!(rep.status, ReplayabilityStatus::Unknown, "{client_name}");
        assert_eq!(
            codes(&rep),
            vec![ReplayabilityReasonCode::UnverifiedEmulatorClient],
            "{client_name}"
        );
    }

    for rsp in ["RSP", "mupen64plus-rsp-", "\u{FEFF}mupen64plus-rsp-hle"] {
        let mut r = make_replayable_vanilla();
        r.session_settings.as_mut().unwrap().rsp_plugin = Some(rsp.into());
        let rep = assess_emulator_replayability(&r);
        assert_eq!(rep.status, ReplayabilityStatus::Unknown, "{rsp:?}");
        assert_eq!(
            codes(&rep),
            vec![ReplayabilityReasonCode::NonMupenRspPlugin],
            "{rsp:?}"
        );
    }

    // Future unrecognized ROM -> Unknown (not Unsupported)
    let mut future_rom = make_replayable_vanilla();
    future_rom.header.good_name = "SmashRemix2.1.0".into();
    let rep = assess_emulator_replayability(&future_rom);
    assert_eq!(rep.status, ReplayabilityStatus::Unknown);
    assert_eq!(codes(&rep), vec![ReplayabilityReasonCode::UnrecognizedRom]);

    let mut newer = make_replayable_vanilla();
    newer.header.version = FORMAT_VERSION + 1;
    assert!(codes(&assess_emulator_replayability(&newer))
        .contains(&ReplayabilityReasonCode::NewerFormatVersion));

    let mut te = make_replayable_vanilla();
    te.header.good_name = GoodName::TE_19XX_1_6.into();
    assert!(codes(&assess_emulator_replayability(&te))
        .contains(&ReplayabilityReasonCode::UnverifiedRomBuild));

    // Empty frame-0 SRAM marker and legacy save_loading_disabled -> ExternalSaveDependency
    let mut empty_marker = make_replayable_vanilla();
    empty_marker.session_settings.as_mut().unwrap().save_source = Some(SaveSource::OWN);
    empty_marker.save_data = vec![SaveDataGroup {
        frame: 0,
        kind: SaveDataKind::SRAM,
        data: Vec::new(),
    }];
    assert!(codes(&assess_emulator_replayability(&empty_marker))
        .contains(&ReplayabilityReasonCode::ExternalSaveDependency));

    let mut legacy_save = make_replayable_vanilla();
    let ss = legacy_save.session_settings.as_mut().unwrap();
    ss.save_source = None;
    ss.legacy_save_loading_disabled = Some(true);
    assert!(codes(&assess_emulator_replayability(&legacy_save))
        .contains(&ReplayabilityReasonCode::ExternalSaveDependency));

    let mut unknown_cheats = make_replayable_vanilla();
    unknown_cheats.has_cheat_code_data = false;
    assert!(codes(&assess_emulator_replayability(&unknown_cheats))
        .contains(&ReplayabilityReasonCode::UnknownCheatState));

    let mut caveats = make_replayable_vanilla();
    caveats.cheat_codes = vec![CheatCode {
        frame: -10,
        cheat_index: 0,
        address: 0x800a_28f7,
        value: 0x00ff,
    }];
    caveats.save_data = vec![SaveDataGroup {
        frame: 60,
        kind: SaveDataKind::SRAM,
        data: vec![1, 2, 3, 4],
    }];
    caveats.match_start.slot_type = [
        SlotType::Human,
        SlotType::Human,
        SlotType::Cpu,
        SlotType::Empty,
    ];
    let ms = caveats.match_settings.as_mut().unwrap();
    ms.stage_id = StageId::BATTLEFIELD;
    ms.game_type = 5; // Stamina
    ms.item_frequency = 3;
    ms.item_toggles = Some(0xffff_ffff);
    ms.teams_enabled = true;
    ms.team_attack = Some(true);
    ms.handicap_mode = HandicapMode::On;
    ms.port_cpu_level = [0, 0, 9, 0];
    ms.scene_seed_prev = Some(ms.scene_seed.unwrap() + 1);
    ms.backup_error_flags = Some(BACKUP_ERROR_HALF_STICK_RANGE);
    let report = assess_emulator_replayability(&caveats);
    assert_eq!(report.status, ReplayabilityStatus::Unknown);
    let c = codes(&report);
    assert!(c.contains(&ReplayabilityReasonCode::MidMatchCheatChange));
    assert!(c.contains(&ReplayabilityReasonCode::MidMatchSaveData));
    assert!(c.contains(&ReplayabilityReasonCode::UncertainSceneSeed));
    assert!(c.contains(&ReplayabilityReasonCode::NonZeroBackupErrorFlags));
    assert!(c.contains(&ReplayabilityReasonCode::UnverifiedStage));
    assert!(c.contains(&ReplayabilityReasonCode::UnverifiedGameType));
    assert!(c.contains(&ReplayabilityReasonCode::UnverifiedItemsEnabled));
    assert!(c.contains(&ReplayabilityReasonCode::UnverifiedTeamsEnabled));
    assert!(c.contains(&ReplayabilityReasonCode::UnverifiedCpuPort));
    assert!(c.contains(&ReplayabilityReasonCode::UnverifiedPlayerCount));
    assert!(c.contains(&ReplayabilityReasonCode::UnverifiedHandicapMode));

    let mut remix_unknown = make_replayable_remix();
    remix_unknown.match_settings.as_mut().unwrap().character_id[0] = CharacterId::SONIC;
    let rs = remix_unknown.remix_settings.as_mut().unwrap();
    rs.mode_globals.as_mut().unwrap()[RemixModeGlobalIndex::VS_MODE_FLAG] = 4; // Smashketball
    rs.css_debug_menu.as_mut().unwrap()[9 * 4] = 2; // P1 InputDelay
    rs.toggles.as_mut().unwrap()[REMIX_2_0_1_TOGGLE_INDEX.single_button_mode] = 1;
    let report = assess_emulator_replayability(&remix_unknown);
    assert_eq!(report.status, ReplayabilityStatus::Unknown);
    let c = codes(&report);
    assert!(c.contains(&ReplayabilityReasonCode::UnverifiedRemixMode));
    assert!(c.contains(&ReplayabilityReasonCode::UnverifiedRemixCssOverride));
    assert!(c.contains(&ReplayabilityReasonCode::UnverifiedRemixInputRewrite));
    assert!(c.contains(&ReplayabilityReasonCode::UnverifiedRemixCharacterVariant));
}

#[test]
fn unsupported_reasons_are_ordered_before_unknown_reasons() {
    let mut r = make_replayable_vanilla();
    r.header.client_name = "PJ64KVE converter 1".into();
    r.match_settings.as_mut().unwrap().scene_seed_valid = Some(false);
    let report = assess_emulator_replayability(&r);
    assert_eq!(report.status, ReplayabilityStatus::Unsupported);
    assert_eq!(
        report.reasons.first().unwrap().tier,
        ReplayabilityReasonTier::Unsupported
    );
    assert_eq!(
        report.reasons.last().unwrap().tier,
        ReplayabilityReasonTier::Unknown
    );
}

#[test]
fn shared_recorder_fixtures_match_rmgr_ts() {
    let cases: &[(&str, &[u8], ReplayabilityStatus, &[ReplayabilityReasonCode])] = &[
        (
            "writer-v5-vanilla.rmgr",
            include_bytes!("fixtures/writer-v5-vanilla.rmgr"),
            ReplayabilityStatus::Unknown,
            &[
                ReplayabilityReasonCode::UnverifiedEmulatorClient,
                ReplayabilityReasonCode::NonRawInputs,
            ],
        ),
        (
            "writer-v5-remix.rmgr",
            include_bytes!("fixtures/writer-v5-remix.rmgr"),
            ReplayabilityStatus::Unsupported,
            &[
                ReplayabilityReasonCode::UnsupportedRemixMode,
                ReplayabilityReasonCode::UnverifiedEmulatorClient,
                ReplayabilityReasonCode::NonRawInputs,
                ReplayabilityReasonCode::UnverifiedGameType,
                ReplayabilityReasonCode::UnverifiedRemixCssOverride,
            ],
        ),
        (
            "writer-v7-cpp.rmgr",
            include_bytes!("fixtures/writer-v7-cpp.rmgr"),
            ReplayabilityStatus::Unsupported,
            &[
                ReplayabilityReasonCode::InvalidSceneSeed,
                ReplayabilityReasonCode::MissingRemixSettings,
                ReplayabilityReasonCode::UnverifiedEmulatorClient,
                ReplayabilityReasonCode::NonMupenRspPlugin,
                ReplayabilityReasonCode::UnverifiedGameType,
                ReplayabilityReasonCode::MissingCountdownFrames,
            ],
        ),
        (
            "real-v4-trimmed.rmgr",
            include_bytes!("fixtures/real-v4-trimmed.rmgr"),
            ReplayabilityStatus::Unsupported,
            &[
                ReplayabilityReasonCode::MissingFrameData,
                ReplayabilityReasonCode::NonRawInputs,
                ReplayabilityReasonCode::ExternalSaveDependency,
            ],
        ),
        (
            "synthetic-v7-replayable.rmgr",
            include_bytes!("fixtures/synthetic-v7-replayable.rmgr"),
            ReplayabilityStatus::Replayable,
            &[],
        ),
    ];

    for &(name, bytes, expected_status, expected_codes) in cases {
        let parsed = parse_replay(bytes).expect(name);
        let report = assess_emulator_replayability(&parsed);
        assert_eq!(report.status, expected_status, "{name}");
        assert!(report.complete, "{name}");
        assert_eq!(codes(&report), expected_codes, "{name}");
    }
}

#[test]
fn leading_bom_in_rsp_plugin_survives_parse_and_returns_unknown() {
    let parsed = parse_replay(include_bytes!("fixtures/synthetic-v7-replayable.rmgr")).unwrap();
    let mut editable = parsed.to_serializable();
    editable.session_settings.as_mut().unwrap().rsp_plugin =
        Some("\u{FEFF}mupen64plus-rsp-hle".into());
    let bom_bytes = serialize_replay(&editable).unwrap();
    let reparsed = parse_replay(&bom_bytes).unwrap();
    assert_eq!(
        reparsed
            .session_settings
            .as_ref()
            .and_then(|s| s.rsp_plugin.as_deref()),
        Some("\u{FEFF}mupen64plus-rsp-hle")
    );
    let report = assess_emulator_replayability(&reparsed);
    assert_eq!(report.status, ReplayabilityStatus::Unknown);
    assert_eq!(
        codes(&report),
        vec![ReplayabilityReasonCode::NonMupenRspPlugin]
    );
}

fn make_fix(fix_number: u8, hash: u64) -> RomPatch {
    RomPatch {
        kind: RomPatchKind::GAME_FIX,
        fix_number,
        hash,
        id: String::new(),
        param: String::new(),
    }
}

#[test]
fn rom_patch_replayability_rules() {
    // 1. Pre-0x10 (has_rom_patch_data == false) and declared-empty (has_rom_patch_data == true)
    //    both stay Replayable with empty required_rom_patches.
    let mut unpatched = make_replayable_remix();
    unpatched.has_rom_patch_data = true;
    let report = assess_emulator_replayability(&unpatched);
    assert_eq!(report.status, ReplayabilityStatus::Replayable);
    assert!(report.required_rom_patches.is_empty());

    // 2. Valid fix 0 alone -> Replayable, still listed in required_rom_patches.
    let fix0_jp = make_fix(
        GameFixNumber::CSS_CONTROLLER_SEARCH,
        GAME_FIX_0_HASH_VANILLA_JP,
    );
    let mut jp = make_replayable_vanilla();
    jp.has_rom_patch_data = true;
    jp.rom_patches = vec![fix0_jp.clone()];
    let report = assess_emulator_replayability(&jp);
    assert_eq!(report.status, ReplayabilityStatus::Replayable);
    assert!(report.reasons.is_empty());
    assert_eq!(report.required_rom_patches, vec![fix0_jp.clone()]);
    let meta_report = assess_metadata_replayability(&to_metadata(&jp));
    assert_eq!(meta_report.status, ReplayabilityStatus::Replayable);
    assert_eq!(meta_report.required_rom_patches, vec![fix0_jp]);

    let fix0_default = make_fix(
        GameFixNumber::CSS_CONTROLLER_SEARCH,
        GAME_FIX_0_HASH_DEFAULT,
    );
    let mut remix_fix0 = make_replayable_remix();
    remix_fix0.has_rom_patch_data = true;
    remix_fix0.rom_patches = vec![fix0_default.clone()];
    let report = assess_emulator_replayability(&remix_fix0);
    assert_eq!(report.status, ReplayabilityStatus::Replayable);
    assert_eq!(report.required_rom_patches, vec![fix0_default.clone()]);

    // 3. Valid fix 0 + valid fix 1 (and fix 2) on SmashRemix2.0.1 -> Unknown (RequiresRomPatches)
    //    with all patches in stream order in required_rom_patches.
    let fix1 = make_fix(
        GameFixNumber::REMIX_CARGO_PICKUP_DAMAGE,
        GAME_FIX_1_HASH_REMIX_2_0_1,
    );
    let fix2 = make_fix(
        GameFixNumber::REMIX_JAPANESE_PARITY,
        GAME_FIX_2_HASH_REMIX_2_0_1,
    );
    let mut remix_fixes = make_replayable_remix();
    remix_fixes.has_rom_patch_data = true;
    remix_fixes.rom_patches = vec![fix0_default.clone(), fix1.clone(), fix2.clone()];
    let report = assess_emulator_replayability(&remix_fixes);
    assert_eq!(report.status, ReplayabilityStatus::Unknown);
    assert_eq!(
        codes(&report),
        vec![ReplayabilityReasonCode::RequiresRomPatches]
    );
    assert_eq!(
        report.required_rom_patches,
        vec![fix0_default.clone(), fix1.clone(), fix2]
    );
    assert_eq!(
        assess_metadata_replayability(&to_metadata(&remix_fixes)).required_rom_patches,
        report.required_rom_patches
    );

    // 4. Contradicting hash on fix 0, fix 1, or fix 2 -> Unsupported (InvalidRomPatch).
    let mut bad_jp_fix0 = make_replayable_vanilla();
    bad_jp_fix0.has_rom_patch_data = true;
    bad_jp_fix0.rom_patches = vec![fix0_default.clone()]; // wrong hash for vanilla JP!
    let report = assess_emulator_replayability(&bad_jp_fix0);
    assert_eq!(report.status, ReplayabilityStatus::Unsupported);
    assert_eq!(
        codes(&report),
        vec![ReplayabilityReasonCode::InvalidRomPatch]
    );
    assert_eq!(report.required_rom_patches, vec![fix0_default.clone()]);

    let bad_fix1 = make_fix(GameFixNumber::REMIX_CARGO_PICKUP_DAMAGE, 0xdead_beef);
    let mut remix_bad_fix1 = make_replayable_remix();
    remix_bad_fix1.has_rom_patch_data = true;
    remix_bad_fix1.rom_patches = vec![bad_fix1.clone(), fix1.clone()];
    let report = assess_emulator_replayability(&remix_bad_fix1);
    assert_eq!(report.status, ReplayabilityStatus::Unsupported);
    assert_eq!(
        codes(&report),
        vec![
            ReplayabilityReasonCode::InvalidRomPatch,
            ReplayabilityReasonCode::RequiresRomPatches,
        ]
    );
    assert_eq!(report.required_rom_patches, vec![bad_fix1, fix1.clone()]);

    let bad_fix2 = make_fix(GameFixNumber::REMIX_JAPANESE_PARITY, 0x1234);
    let mut remix_bad_fix2 = make_replayable_remix();
    remix_bad_fix2.has_rom_patch_data = true;
    remix_bad_fix2.rom_patches = vec![bad_fix2];
    let report = assess_emulator_replayability(&remix_bad_fix2);
    assert_eq!(report.status, ReplayabilityStatus::Unsupported);
    assert_eq!(
        codes(&report),
        vec![ReplayabilityReasonCode::InvalidRomPatch]
    );

    // 5. Unknown fix number (>= 3), fix 1 on another ROM, GameOption (kind 2), and reserved kind
    //    all yield Unknown (RequiresRomPatches), never Unsupported.
    let future_fix = make_fix(3, 0x1111_2222_3333_4444);
    let mut remix_future = make_replayable_remix();
    remix_future.has_rom_patch_data = true;
    remix_future.rom_patches = vec![future_fix.clone()];
    let report = assess_emulator_replayability(&remix_future);
    assert_eq!(report.status, ReplayabilityStatus::Unknown);
    assert_eq!(
        codes(&report),
        vec![ReplayabilityReasonCode::RequiresRomPatches]
    );
    assert_eq!(report.required_rom_patches, vec![future_fix]);

    let mut vanilla_with_fix1 = make_replayable_vanilla();
    vanilla_with_fix1.has_rom_patch_data = true;
    vanilla_with_fix1.rom_patches = vec![fix1.clone()];
    let report = assess_emulator_replayability(&vanilla_with_fix1);
    assert_eq!(report.status, ReplayabilityStatus::Unknown);
    assert_eq!(
        codes(&report),
        vec![ReplayabilityReasonCode::RequiresRomPatches]
    );

    let option = RomPatch {
        kind: RomPatchKind::GAME_OPTION,
        fix_number: 0,
        hash: 0xabcd_ef01_2345_6789,
        id: "j-gameplay".into(),
        param: "custom".into(),
    };
    let mut remix_option = make_replayable_remix();
    remix_option.has_rom_patch_data = true;
    remix_option.rom_patches = vec![option.clone()];
    let report = assess_emulator_replayability(&remix_option);
    assert_eq!(report.status, ReplayabilityStatus::Unknown);
    assert_eq!(
        codes(&report),
        vec![ReplayabilityReasonCode::RequiresRomPatches]
    );
    assert_eq!(report.required_rom_patches, vec![option]);

    let reserved = RomPatch {
        kind: 99,
        fix_number: 0,
        hash: 0x5555,
        id: String::new(),
        param: String::new(),
    };
    let mut remix_reserved = make_replayable_remix();
    remix_reserved.has_rom_patch_data = true;
    remix_reserved.rom_patches = vec![reserved.clone()];
    let report = assess_emulator_replayability(&remix_reserved);
    assert_eq!(report.status, ReplayabilityStatus::Unknown);
    assert_eq!(
        codes(&report),
        vec![ReplayabilityReasonCode::RequiresRomPatches]
    );
    assert_eq!(report.required_rom_patches, vec![reserved]);

    // 6. Fix 0 on unrecognized build -> Unknown (UnrecognizedRom + RequiresRomPatches), not InvalidRomPatch.
    let mut unknown_rom = make_replayable_vanilla();
    unknown_rom.header.good_name = "CustomHack1.0".into();
    unknown_rom.has_rom_patch_data = true;
    unknown_rom.rom_patches = vec![fix0_default];
    let report = assess_emulator_replayability(&unknown_rom);
    assert_eq!(report.status, ReplayabilityStatus::Unknown);
    let c = codes(&report);
    assert!(c.contains(&ReplayabilityReasonCode::UnrecognizedRom));
    assert!(c.contains(&ReplayabilityReasonCode::RequiresRomPatches));
    assert!(!c.contains(&ReplayabilityReasonCode::InvalidRomPatch));
}

#[test]
fn smash_remix_2_0_0_and_1_5_2_replayability() {
    // Valid SmashRemix2.0.0 -> Unknown (UnverifiedRomBuild only)
    let mut r200 = make_replayable_remix();
    r200.header.good_name = GoodName::SMASH_REMIX_2_0_0.into();
    let rs200 = r200.remix_settings.as_mut().unwrap();
    rs200.toggles = Some(vec![0u32; REMIX_2_0_0_TOGGLE_COUNT]);
    rs200.mode_globals.as_mut().unwrap()[RemixModeGlobalIndex::SRAM_REVISION] =
        REMIX_2_0_0_SRAM_REVISION;
    let report = assess_emulator_replayability(&r200);
    assert_eq!(report.status, ReplayabilityStatus::Unknown);
    assert_eq!(
        codes(&report),
        vec![ReplayabilityReasonCode::UnverifiedRomBuild]
    );

    // Valid SmashRemix1.5.2 -> Unknown (UnverifiedRomBuild only)
    let mut r152 = make_replayable_remix();
    r152.header.good_name = GoodName::SMASH_REMIX_1_5_2.into();
    let rs152 = r152.remix_settings.as_mut().unwrap();
    rs152.toggles = Some(vec![0u32; REMIX_1_5_2_TOGGLE_COUNT]);
    rs152.mode_globals.as_mut().unwrap()[RemixModeGlobalIndex::SRAM_REVISION] =
        REMIX_1_5_2_SRAM_REVISION;
    let report = assess_emulator_replayability(&r152);
    assert_eq!(report.status, ReplayabilityStatus::Unknown);
    assert_eq!(
        codes(&report),
        vec![ReplayabilityReasonCode::UnverifiedRomBuild]
    );

    // Wrong SRAM revision or toggle count on 2.0.0 -> Unsupported (MalformedRemixSettings)
    let mut bad_r200 = make_replayable_remix();
    bad_r200.header.good_name = GoodName::SMASH_REMIX_2_0_0.into();
    // Still has 2.0.1's 531 toggles and 0x00F7 revision
    let report = assess_emulator_replayability(&bad_r200);
    assert_eq!(report.status, ReplayabilityStatus::Unsupported);
    assert!(codes(&report).contains(&ReplayabilityReasonCode::MalformedRemixSettings));

    // SmashRemix2.0.0 Single Button Mode toggle lives at index 57 (not 59)
    let mut r200_sbm = r200.clone();
    r200_sbm
        .remix_settings
        .as_mut()
        .unwrap()
        .toggles
        .as_mut()
        .unwrap()[57] = 1;
    let report = assess_emulator_replayability(&r200_sbm);
    assert_eq!(report.status, ReplayabilityStatus::Unknown);
    assert!(codes(&report).contains(&ReplayabilityReasonCode::UnverifiedRemixInputRewrite));

    // Index 59 on 2.0.0 is Move Staling, NOT Single Button Mode
    let mut r200_idx59 = r200.clone();
    r200_idx59
        .remix_settings
        .as_mut()
        .unwrap()
        .toggles
        .as_mut()
        .unwrap()[59] = 1;
    let report = assess_emulator_replayability(&r200_idx59);
    assert!(!codes(&report).contains(&ReplayabilityReasonCode::UnverifiedRemixInputRewrite));

    // Non-3 game_type on 2.0.0 / 1.5.2 flags UnverifiedGameType without claiming the build is verified
    let mut r152_gt2 = r152.clone();
    r152_gt2.match_settings.as_mut().unwrap().game_type = 2;
    let report = assess_emulator_replayability(&r152_gt2);
    assert_eq!(report.status, ReplayabilityStatus::Unknown);
    let gt_reason = report
        .reasons
        .iter()
        .find(|r| r.code == ReplayabilityReasonCode::UnverifiedGameType)
        .expect("expected UnverifiedGameType");
    assert!(!gt_reason.message.contains("is verified"));
}
