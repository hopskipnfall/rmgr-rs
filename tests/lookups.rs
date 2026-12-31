use rmgr::lookups::{
    get_action_state_name, get_character_action_state_names, get_character_family,
    get_character_group, get_character_name, get_character_name_for_rom, get_game_definitions,
    get_item_kind_name, get_recognized_rom_by_good_name, get_recognized_rom_by_md5,
    get_remix_setting_value_name, get_remix_setting_value_name_for_rom, get_stage_name,
    is_attack_state, is_captain_falcon_character, is_capture_state, is_crouch_state,
    is_damage_state, is_dead_or_respawning_state, is_dead_state, is_donkey_kong_character,
    is_down_bound_state, is_down_state, is_electric_hit_state, is_fox_character,
    is_get_up_attack_state, is_grab_state, is_heavy_landing_state, is_jigglypuff_character,
    is_jp_original_12, is_jump_squat_state, is_jump_state, is_kirby_character, is_landing_state,
    is_ledge_grab_state, is_ledge_state, is_link_character, is_luigi_character, is_mario_character,
    is_na_original_12, is_ness_character, is_pikachu_character, is_prone_state, is_respawn_state,
    is_roll_forward_state, is_roll_state, is_samus_character, is_shield_break_state,
    is_shield_state, is_shield_stun_state, is_tech_roll_state, is_tech_state, is_tumble_state,
    is_yoshi_character, team_color_for_team, ActionStateId, CharacterFamily, CharacterGroup,
    CharacterId, GoodName, ITKind, ItemLinkId, Language, StageId, WPKind, ACTION_STATE_NAMES,
    ACTION_STATE_NAMES_JA, CHARACTER_NAMES, CHARACTER_NAMES_JA, IT_KIND_NAMES, JP_ORIGINAL_12_IDS,
    NA_ORIGINAL_12_IDS, RECOGNIZED_ROMS, STAGE_NAMES, STAGE_NAMES_JA, TEAM_COLOR_NAMES, TEAM_NAMES,
    WP_KIND_NAMES,
};

fn assert_strictly_sorted<K: Ord + std::fmt::Debug>(pairs: &[(K, &str)], name: &str) {
    for win in pairs.windows(2) {
        assert!(
            win[0].0 < win[1].0,
            "{name} is not strictly sorted: {:?} >= {:?}",
            win[0].0,
            win[1].0
        );
    }
}

#[test]
fn all_binary_searched_lookup_tables_are_strictly_sorted() {
    assert_strictly_sorted(CHARACTER_NAMES, "CHARACTER_NAMES");
    assert_strictly_sorted(CHARACTER_NAMES_JA, "CHARACTER_NAMES_JA");
    assert_strictly_sorted(STAGE_NAMES, "STAGE_NAMES");
    assert_strictly_sorted(STAGE_NAMES_JA, "STAGE_NAMES_JA");
    assert_strictly_sorted(ACTION_STATE_NAMES, "ACTION_STATE_NAMES");
    assert_strictly_sorted(ACTION_STATE_NAMES_JA, "ACTION_STATE_NAMES_JA");
    assert_strictly_sorted(WP_KIND_NAMES, "WP_KIND_NAMES");
    assert_strictly_sorted(IT_KIND_NAMES, "IT_KIND_NAMES");

    for &cid in &NA_ORIGINAL_12_IDS {
        let table = get_character_action_state_names(cid).unwrap();
        assert_strictly_sorted(table, &format!("character_action_states({cid:#x})"));
    }
}

#[test]
fn character_lookups_and_predicates() {
    assert_eq!(
        get_character_name(CharacterId::MARIO, Language::En),
        "Mario"
    );
    assert_eq!(
        get_character_name(CharacterId::MARIO, Language::Ja),
        "マリオ"
    );
    assert_eq!(
        get_character_name(CharacterId::JIGGLYPUFF, Language::En),
        "Jigglypuff"
    );
    assert_eq!(
        get_character_name(CharacterId::JIGGLYPUFF, Language::Ja),
        "プリン"
    );
    assert_eq!(
        get_character_name(CharacterId::FALCO, Language::En),
        "Falco"
    );
    assert_eq!(
        get_character_name(CharacterId::FALCO, Language::Ja),
        "ファルコ"
    );
    assert_eq!(get_character_name(0x99, Language::En), "Character 0x99");
    assert_eq!(get_character_name(0x99, Language::Ja), "キャラクター 0x99");

    assert!(is_mario_character(CharacterId::MARIO));
    assert!(is_mario_character(CharacterId::POLYGON_MARIO));
    assert!(is_mario_character(CharacterId::MARIO_JP));
    assert!(!is_mario_character(CharacterId::LUIGI));

    assert!(is_luigi_character(CharacterId::LUIGI_JP));
    assert!(is_fox_character(CharacterId::POLYGON_FOX));
    assert!(is_donkey_kong_character(CharacterId::DK_JP));
    assert!(is_samus_character(CharacterId::SAMUS_EU));
    assert!(is_link_character(CharacterId::LINK_EU));
    assert!(is_yoshi_character(CharacterId::YOSHI_JP));
    assert!(is_captain_falcon_character(CharacterId::FALCON_JP));
    assert!(is_kirby_character(CharacterId::POLYGON_KIRBY));
    assert!(is_pikachu_character(CharacterId::PIKACHU_EU));
    assert!(is_jigglypuff_character(CharacterId::JIGGLYPUFF_EU));
    assert!(is_ness_character(CharacterId::NESS_JP));

    for &id in &NA_ORIGINAL_12_IDS {
        assert!(is_na_original_12(id));
        assert!(!is_jp_original_12(id));
        assert_eq!(get_character_group(id), CharacterGroup::Na);
    }
    for &id in &JP_ORIGINAL_12_IDS {
        assert!(!is_na_original_12(id));
        assert!(is_jp_original_12(id));
        assert_eq!(get_character_group(id), CharacterGroup::Jp);
    }
    assert_eq!(
        get_character_group(CharacterId::FALCO),
        CharacterGroup::Remix
    );
    assert_eq!(
        get_character_group(CharacterId::GIANT_DK),
        CharacterGroup::Remix
    );
}

#[test]
fn stage_and_recognized_rom_lookups() {
    assert_eq!(
        get_stage_name(StageId::DREAM_LAND, Language::En, None),
        "Dream Land"
    );
    assert_eq!(
        get_stage_name(StageId::DREAM_LAND, Language::Ja, None),
        "プププランド"
    );
    assert_eq!(get_stage_name(0xfe, Language::En, None), "Stage 0xfe");
    assert_eq!(get_stage_name(0xfe, Language::Ja, None), "ステージ 0xfe");

    // 19XXTE stage 0x0E override
    assert_eq!(
        get_stage_name(0x0e, Language::En, Some(GoodName::TE_19XX_1_6)),
        "Battlefield"
    );
    assert_eq!(
        get_stage_name(0x0e, Language::Ja, Some(GoodName::TE_19XXJ_1_1)),
        "戦場"
    );
    assert_eq!(
        get_stage_name(0x0e, Language::En, Some(GoodName::SUPER_SMASH_BROS_U)),
        "Duel Zone"
    );

    let defs = get_game_definitions(Some(GoodName::TE_19XX_1_6));
    assert!(defs.uses_19xxte_stage_names());
    assert_eq!(defs.get_stage_name(0x0e, Language::En), "Battlefield");
    assert_eq!(defs.get_stage_name(0x0e, Language::Ja), "戦場");

    // Smash Remix 2.0.1 / 2.0.0 / 1.5.2 stage tables (verified against src/Stages.asm)
    assert_eq!(STAGE_NAMES.len(), 0xd8);
    let defs_201 = get_game_definitions(Some(GoodName::SMASH_REMIX_2_0_1));
    let defs_200 = get_game_definitions(Some(GoodName::SMASH_REMIX_2_0_0));
    let defs_152 = get_game_definitions(Some(GoodName::SMASH_REMIX_1_5_2));

    let common_remix_stages: &[(u8, &str)] = &[
        (0x11, "Break the Targets"),
        (0x1d, "Board the Platforms"),
        (0x29, "Deku Tree"),
        (0x2a, "First Destination"),
        (0x2d, "Pokemon Stadium"),
        (0x31, "Battlefield"),
        (0x33, "Dr. Mario"),
        (0x37, "Fray's Stage"),
        (0x39, "Fountain of Dreams"),
        (0x3d, "Spiral Mountain"),
        (0x42, "Mushroom Kingdom Ω"),
        (0x4c, "Smashville"),
        (0x50, "Battlefield DL"),
        (0x5a, "Smashketball"),
        (0x60, "Yoshi's Story"),
        (0x63, "Gerudo Valley"),
        (0x68, "Hyrule Castle Ω"),
        (0x69, "Congo Jungle DL"),
        (0x6a, "Congo Jungle Ω"),
        (0x6b, "Peach's Castle DL"),
        (0x6c, "Peach's Castle Ω"),
        (0x6f, "Goomba Road"),
        (0x72, "Saffron City DL"),
        (0x75, "Sector Z Ω"),
        (0x76, "Saffron City Ω"),
        (0x77, "Yoshi's Island Ω"),
        (0x78, "Dream Land Ω"),
        (0x92, "Duel Zone DL"),
        (0xa4, "Pokemon Stadium 2"),
        (0xa9, "Winter Dream Land"),
        (0xb1, "Reverse Castle"),
        (0xb5, "Deku Tree DL"),
        (0xb6, "Crateria DL"),
        (0xc7, "Big Snowman"),
    ];
    for &(id, expected) in common_remix_stages {
        assert_eq!(get_stage_name(id, Language::En, None), expected);
        assert_eq!(defs_201.get_stage_name(id, Language::En), expected);
        assert_eq!(defs_200.get_stage_name(id, Language::En), expected);
        assert_eq!(defs_152.get_stage_name(id, Language::En), expected);
    }

    // 1.5.2 -> 2.0.x renamed stages
    let renamed_stages: &[(u8, &str, &str)] = &[
        (0x5d, "Corneria City", "Raid Blue"),
        (0x5f, "Osohe Castle", "Pigmask Fortress"),
        (0x74, "Zebes DL", "Planet Zebes DL"),
        (0x79, "Zebes Ω", "Planet Zebes Ω"),
    ];
    for &(id, name_152, name_20x) in renamed_stages {
        assert_eq!(defs_152.get_stage_name(id, Language::En), name_152);
        assert_eq!(defs_152.get_stage_name(id, Language::Ja), name_152);
        assert_eq!(defs_200.get_stage_name(id, Language::En), name_20x);
        assert_eq!(defs_201.get_stage_name(id, Language::En), name_20x);
        assert_eq!(defs_201.get_stage_name(id, Language::Ja), name_20x);
    }

    // Stages added in 2.0.0 (0xC8..=0xD6): named in 2.0.0/2.0.1, unknown in 1.5.2
    let stages_200_plus: &[(u8, &str)] = &[
        (0xc8, "Dream Land Beta DL"),
        (0xc9, "LMAO Castle"),
        (0xca, "Discovery Falls"),
        (0xd1, "Soccer"),
        (0xd2, "Time Twister"),
        (0xd4, "N. Sanity Beach"),
        (0xd5, "Snow Go"),
        (0xd6, "Future Frenzy"),
    ];
    for &(id, expected) in stages_200_plus {
        assert_eq!(defs_201.get_stage_name(id, Language::En), expected);
        assert_eq!(defs_200.get_stage_name(id, Language::En), expected);
        assert_eq!(
            defs_152.get_stage_name(id, Language::En),
            format!("Stage 0x{id:x}")
        );
        assert_eq!(
            defs_152.get_stage_name(id, Language::Ja),
            format!("ステージ 0x{id:x}")
        );
    }
    for id in 0xc8..=0xd7u8 {
        assert_eq!(
            defs_152.get_stage_name(id, Language::En),
            format!("Stage 0x{id:x}")
        );
    }

    // Stage added in 2.0.1 (0xD7): named in 2.0.1, unknown in 2.0.0 and 1.5.2
    assert_eq!(
        defs_201.get_stage_name(0xd7, Language::En),
        "Autumn How to Play"
    );
    assert_eq!(
        defs_201.get_stage_name(0xd7, Language::Ja),
        "Autumn How to Play"
    );
    assert_eq!(defs_200.get_stage_name(0xd7, Language::En), "Stage 0xd7");
    assert_eq!(defs_200.get_stage_name(0xd7, Language::Ja), "ステージ 0xd7");
    assert_eq!(defs_152.get_stage_name(0xd7, Language::En), "Stage 0xd7");
    assert_eq!(defs_152.get_stage_name(0xd7, Language::Ja), "ステージ 0xd7");

    // Unknown IDs above 0xD7 (including Random sentinel 0xDE)
    assert_eq!(defs_201.get_stage_name(0xd8, Language::En), "Stage 0xd8");
    assert_eq!(defs_201.get_stage_name(0xde, Language::En), "Stage 0xde");
    assert_eq!(defs_201.get_stage_name(0xde, Language::Ja), "ステージ 0xde");

    // Language::Ja keeps Japanese translations and falls back to English for Remix-only stages
    assert_eq!(defs_201.get_stage_name(0x31, Language::Ja), "戦場");
    assert_eq!(defs_201.get_stage_name(0x39, Language::Ja), "夢の泉");
    assert_eq!(
        defs_201.get_stage_name(0xa9, Language::Ja),
        "Winter Dream Land"
    );
    assert_eq!(defs_201.get_stage_name(0x78, Language::Ja), "Dream Land Ω");

    assert_eq!(RECOGNIZED_ROMS.len(), 6);
    assert_eq!(
        get_recognized_rom_by_md5(" F7C52568A31AADF26E14DC2B6416B2ED ")
            .unwrap()
            .good_name,
        GoodName::SUPER_SMASH_BROS_U
    );
    assert_eq!(
        get_recognized_rom_by_md5("2b2d6b295106c54216b7fc7a2f14346e")
            .unwrap()
            .good_name,
        GoodName::SMASH_REMIX_2_0_1
    );
    assert_eq!(
        get_recognized_rom_by_md5("43571020FA5DDB138BBD7F64A8C9C0D4")
            .unwrap()
            .good_name,
        GoodName::SMASH_REMIX_2_0_0
    );
    assert_eq!(
        get_recognized_rom_by_md5("18ec45dd6c723aab1f2d6577c68164f2")
            .unwrap()
            .good_name,
        GoodName::SMASH_REMIX_1_5_2
    );
    assert_eq!(
        get_recognized_rom_by_good_name(GoodName::SMASH_REMIX_2_0_0)
            .unwrap()
            .description,
        "Smash Remix 2.0.0"
    );
    assert_eq!(
        get_recognized_rom_by_good_name(GoodName::SMASH_REMIX_1_5_2)
            .unwrap()
            .description,
        "Smash Remix 1.5.2"
    );
    assert!(get_recognized_rom_by_md5("00000000000000000000000000000000").is_none());
    assert_eq!(
        get_recognized_rom_by_good_name(GoodName::TE_19XX_1_6)
            .unwrap()
            .description,
        "19XXTE 1.6 (NA)"
    );
    assert!(get_recognized_rom_by_good_name(GoodName::TE_19XXJ_1_1).is_none());
}

#[test]
fn smash_remix_1_5_2_character_numbering() {
    let defs_152 = get_game_definitions(Some(GoodName::SMASH_REMIX_1_5_2));
    let defs_200 = get_game_definitions(Some(GoodName::SMASH_REMIX_2_0_0));
    let defs_201 = get_game_definitions(Some(GoodName::SMASH_REMIX_2_0_1));

    // Up to 0x47 (Dragon King), all Remix versions match.
    assert_eq!(
        defs_152.get_character_name(0x47, Language::En),
        "Dragon King"
    );
    assert_eq!(defs_152.get_character_name(0x47, Language::Ja), "竜王");
    assert_eq!(
        get_character_name_for_rom(0x47, Language::En, Some(GoodName::SMASH_REMIX_1_5_2)),
        "Dragon King"
    );

    // 0x48..=0x59 on 1.5.2 map to 0x4D..=0x5E on 2.0.x (shifted 5 earlier).
    let expected_152: &[(u8, &str, &str)] = &[
        (0x48, "Polygon Wario", "ポリゴンワリオ"),
        (0x49, "Polygon Lucas", "ポリゴンリュカ"),
        (0x4a, "Polygon Bowser", "ポリゴンクッパ"),
        (0x4b, "Polygon Wolf", "ポリゴンウルフ"),
        (0x4c, "Polygon Dr. Mario", "ポリゴンドクターマリオ"),
        (0x4d, "Polygon Sonic", "ポリゴンソニック"),
        (0x4e, "Polygon Sheik", "ポリゴンシーク"),
        (0x4f, "Polygon Marina", "ポリゴンマリナ"),
        (0x50, "Polygon Falco", "ポリゴンファルコ"),
        (0x51, "Polygon Ganondorf", "ポリゴンガノンドロフ"),
        (0x52, "Polygon Dark Samus", "ポリゴンダークサムス"),
        (0x53, "Polygon Marth", "ポリゴンマルス"),
        (0x54, "Polygon Mewtwo", "ポリゴンミュウツー"),
        (0x55, "Polygon Dedede", "ポリゴンデデデ"),
        (0x56, "Polygon Young Link", "ポリゴンこどもリンク"),
        (0x57, "Polygon Goemon", "ポリゴンゴエモン"),
        (0x58, "Polygon Conker", "ポリゴンコンカー"),
        (0x59, "Polygon Banjo", "ポリゴンバンジョー"),
    ];
    for &(id, en, ja) in expected_152 {
        assert_eq!(defs_152.get_character_name(id, Language::En), en);
        assert_eq!(defs_152.get_character_name(id, Language::Ja), ja);
        assert_eq!(
            get_character_name_for_rom(id, Language::En, Some(GoodName::SMASH_REMIX_1_5_2)),
            en
        );
        assert_eq!(
            get_character_name_for_rom(id, Language::Ja, Some(GoodName::SMASH_REMIX_1_5_2)),
            ja
        );
    }

    // 0x5A..=0x60 do not exist on 1.5.2.
    for id in 0x5a..=0x60u8 {
        assert_eq!(
            defs_152.get_character_name(id, Language::En),
            format!("Character 0x{id:x}")
        );
        assert_eq!(
            defs_152.get_character_name(id, Language::Ja),
            format!("キャラクター 0x{id:x}")
        );
    }

    // 2.0.0 and 2.0.1 share the 2.0.x numbering (0x48 Crash .. 0x60 Polygon Crash).
    assert_eq!(defs_200.get_character_name(0x48, Language::En), "Crash");
    assert_eq!(defs_201.get_character_name(0x48, Language::En), "Crash");
    assert_eq!(
        defs_200.get_character_name(0x4d, Language::En),
        "Polygon Wario"
    );
    assert_eq!(
        defs_200.get_character_name(0x60, Language::En),
        "Polygon Crash"
    );
}

#[test]
fn action_state_lookups_and_character_specific_states() {
    assert_eq!(
        get_action_state_name(ActionStateId::IDLE, Language::En, None),
        "Idle"
    );
    assert_eq!(
        get_action_state_name(ActionStateId::IDLE, Language::Ja, None),
        "待機"
    );
    assert_eq!(
        get_action_state_name(ActionStateId::DOWN_WAIT_D, Language::En, None),
        "DownWaitD (Missed Tech)"
    );
    assert_eq!(
        get_action_state_name(ActionStateId::CAPTURE_EGG, Language::Ja, None),
        "タマゴ"
    );
    for id in ActionStateId::FTILT_1..=ActionStateId::FTILT_5 {
        assert_eq!(get_action_state_name(id, Language::En, None), "FTilt");
        assert_eq!(get_action_state_name(id, Language::Ja, None), "横強");
    }
    for id in ActionStateId::FSMASH_1..=ActionStateId::FSMASH_5 {
        assert_eq!(get_action_state_name(id, Language::En, None), "FSmash");
        assert_eq!(get_action_state_name(id, Language::Ja, None), "横スマ");
    }

    // Character-specific >= 0x0DC
    assert_eq!(
        get_action_state_name(0x0dc, Language::En, Some(CharacterId::MARIO)),
        "Attack13"
    );
    assert_eq!(
        get_action_state_name(0x0e1, Language::En, Some(CharacterId::LUIGI)),
        "SpecialHi"
    );
    assert_eq!(
        get_action_state_name(0x0df, Language::En, Some(CharacterId::MARIO_JP)),
        "SpecialN"
    );
    assert_eq!(
        get_action_state_name(0x0f5, Language::En, Some(CharacterId::FOX)),
        "SpecialAirLwTurn"
    );
    assert_eq!(
        get_action_state_name(0x0f9, Language::En, Some(CharacterId::DONKEY_KONG)),
        "HeavyThrowB4"
    );
    assert_eq!(
        get_action_state_name(0x0e3, Language::En, Some(CharacterId::SAMUS_EU)),
        "SpecialHi"
    );
    assert_eq!(
        get_action_state_name(0x0e5, Language::En, Some(CharacterId::LINK)),
        "SpecialN"
    );
    assert_eq!(
        get_action_state_name(0x0de, Language::En, Some(CharacterId::YOSHI)),
        "SpecialHi"
    );
    assert_eq!(
        get_action_state_name(0x0ee, Language::En, Some(CharacterId::CAPTAIN_FALCON)),
        "SpecialAirHi"
    );
    assert_eq!(
        get_action_state_name(0x0e9, Language::En, Some(CharacterId::PIKACHU)),
        "SpecialHi"
    );
    assert_eq!(
        get_action_state_name(0x0eb, Language::En, Some(CharacterId::JIGGLYPUFF)),
        "SpecialAirLw"
    );
    assert_eq!(
        get_action_state_name(0x0f4, Language::En, Some(CharacterId::NESS)),
        "SpecialAirLwEnd"
    );
    assert_eq!(
        get_action_state_name(0x12e, Language::En, Some(CharacterId::KIRBY)),
        "CopyYoshiSpecialAirNRelease"
    );
    assert_eq!(
        get_action_state_name(0x0dc, Language::En, Some(CharacterId::BOWSER)),
        "Special 0xdc"
    );
    assert_eq!(
        get_action_state_name(0x0dc, Language::Ja, None),
        "必殺技 0xdc"
    );

    assert_eq!(
        get_character_family(CharacterId::POLYGON_MARIO),
        Some(CharacterFamily::Mario)
    );
    assert_eq!(get_character_family(CharacterId::DR_MARIO), None);
    assert_eq!(get_character_family(CharacterId::GIANT_DK), None);
}

#[test]
fn action_state_predicates_match_spec() {
    for id in 0x000..=0x004 {
        assert!(is_dead_state(id));
        assert!(!is_respawn_state(id));
        assert!(is_dead_or_respawning_state(id));
    }
    for id in [0x005, 0x007, 0x008, 0x009] {
        assert!(is_respawn_state(id));
        assert!(is_dead_or_respawning_state(id));
    }
    assert!(!is_dead_or_respawning_state(0x006));

    assert!(is_crouch_state(ActionStateId::CROUCH_IDLE));
    assert!(is_jump_squat_state(ActionStateId::JUMP_SQUAT));
    assert!(is_jump_squat_state(ActionStateId::SHIELD_JUMP_SQUAT));

    for id in 0x0df..=0x0e3 {
        assert!(!is_jump_state(id, None));
        assert!(is_jump_state(id, Some(CharacterId::KIRBY)));
        assert!(is_jump_state(id, Some(CharacterId::JIGGLYPUFF_EU)));
        assert!(!is_jump_state(id, Some(CharacterId::MARIO)));

        assert!(!is_attack_state(id, Some(CharacterId::KIRBY)));
        assert!(!is_attack_state(id, Some(CharacterId::JIGGLYPUFF)));
    }
    assert!(!is_attack_state(0x0dd, Some(CharacterId::MARIO))); // AppearR
    assert!(is_attack_state(0x0df, Some(CharacterId::MARIO))); // SpecialN
    assert!(is_attack_state(ActionStateId::GRAB, None));
    assert!(!is_attack_state(ActionStateId::THROW_F, None));
    assert!(!is_attack_state(ActionStateId::LANDING_AIR_N, None));

    assert!(is_landing_state(ActionStateId::LANDING_LIGHT));
    assert!(!is_heavy_landing_state(ActionStateId::LANDING_LIGHT));
    assert!(is_heavy_landing_state(ActionStateId::LANDING_AIR_X));
    assert!(is_damage_state(ActionStateId::DAMAGE_ELEC_1));
    assert!(is_electric_hit_state(ActionStateId::DAMAGE_ELEC_2));
    assert!(is_tumble_state(ActionStateId::TUMBLE));
    assert!(is_down_bound_state(ActionStateId::WALL_BOUNCE));
    assert!(is_prone_state(ActionStateId::DOWN_WAIT_U));
    assert!(is_down_state(ActionStateId::DOWN_STAND_D));
    assert!(!is_down_state(ActionStateId::TECH));
    assert!(is_tech_roll_state(ActionStateId::TECH_F));
    assert!(is_tech_state(ActionStateId::TECH));
    assert!(is_get_up_attack_state(ActionStateId::DOWN_ATTACK_D));
    assert!(is_roll_state(ActionStateId::CLIFF_ESCAPE_QUICK));
    assert!(is_roll_forward_state(ActionStateId::DOWN_FORWARD_U));
    assert!(!is_roll_forward_state(ActionStateId::ROLL_B));
    assert!(is_ledge_grab_state(ActionStateId::CLIFF_CATCH));
    assert!(is_capture_state(ActionStateId::CAPTURE_EGG));
    assert!(is_shield_state(ActionStateId::SHIELD));
    assert!(is_shield_stun_state(ActionStateId::SHIELD_STUN));
    assert!(is_shield_break_state(ActionStateId::FURA_FURA));
    assert!(is_grab_state(ActionStateId::GRAB_WAIT));
    assert!(is_ledge_state(ActionStateId::CLIFF_CLIMB_SLOW_3));
}

#[test]
fn item_team_and_remix_setting_lookups() {
    assert_eq!(get_item_kind_name(ItemLinkId::ITEM, ITKind::BOMB), "Bomb");
    assert_eq!(
        get_item_kind_name(ItemLinkId::ITEM, ITKind::BOWSER_BOMB),
        "BowserBomb"
    );
    assert_eq!(
        get_item_kind_name(ItemLinkId::WEAPON, WPKind::BOOMERANG),
        "Boomerang"
    );
    assert_eq!(get_item_kind_name(ItemLinkId::WEAPON, 0x99), "Weapon 0x99");
    assert_eq!(get_item_kind_name(ItemLinkId::ITEM, 0x99), "Item 0x99");
    assert_eq!(get_item_kind_name(9, 1), "Unknown (linkId 0x9, kind 0x1)");

    assert_eq!(team_color_for_team(0), Some(0));
    assert_eq!(team_color_for_team(1), Some(1));
    assert_eq!(team_color_for_team(2), Some(3));
    assert_eq!(team_color_for_team(3), Some(2));
    assert_eq!(team_color_for_team(4), None);
    for (team, &team_name) in TEAM_NAMES.iter().enumerate() {
        let color = team_color_for_team(team as u8).unwrap();
        assert_eq!(TEAM_COLOR_NAMES[usize::from(color)], team_name);
    }

    assert_eq!(get_remix_setting_value_name("hitlag", 2), "Melee");
    assert_eq!(get_remix_setting_value_name("z_cancel", 3), "Auto");
    assert_eq!(get_remix_setting_value_name("zCancel", 3), "Auto");
    assert_eq!(get_remix_setting_value_name("game_speed", 6), "3.0x");
    assert_eq!(
        get_remix_setting_value_name("hazard_mode", 1),
        "Hazards Off"
    );
    assert_eq!(get_remix_setting_value_name("hitstun", 9), "hitstun 9");
    assert_eq!(
        get_remix_setting_value_name("unknown_field", 0),
        "unknown_field 0"
    );

    // Build-aware Remix setting value names (spec §5.1.1)
    assert_eq!(
        get_remix_setting_value_name_for_rom(
            "punishFailedZCancel",
            9,
            Some(GoodName::SMASH_REMIX_2_0_1)
        ),
        "Sleep"
    );
    assert_eq!(
        get_remix_setting_value_name_for_rom(
            "punishFailedZCancel",
            9,
            Some(GoodName::SMASH_REMIX_2_0_0)
        ),
        "Random"
    );
    assert_eq!(
        get_remix_setting_value_name_for_rom(
            "punish_failed_z_cancel",
            10,
            Some(GoodName::SMASH_REMIX_2_0_0)
        ),
        "punish_failed_z_cancel 10"
    );
    assert_eq!(
        get_remix_setting_value_name_for_rom(
            "punish_failed_z_cancel",
            9,
            Some(GoodName::SMASH_REMIX_1_5_2)
        ),
        "Random"
    );
    assert_eq!(
        get_remix_setting_value_name_for_rom("hitlag", 3, Some(GoodName::SMASH_REMIX_2_0_1)),
        "Ultimate"
    );
    assert_eq!(
        get_remix_setting_value_name_for_rom("hitlag", 3, Some(GoodName::SMASH_REMIX_1_5_2)),
        "None"
    );
    assert_eq!(
        get_remix_setting_value_name_for_rom("hitlag", 4, Some(GoodName::SMASH_REMIX_1_5_2)),
        "hitlag 4"
    );
    assert_eq!(
        get_remix_setting_value_name_for_rom("di", 2, Some(GoodName::SMASH_REMIX_1_5_2)),
        "di 2"
    );
    assert_eq!(
        get_remix_setting_value_name_for_rom("shieldStun", 2, Some(GoodName::SMASH_REMIX_1_5_2)),
        "shieldStun 2"
    );
    assert_eq!(
        get_remix_setting_value_name_for_rom("chargeSmashes", 2, Some(GoodName::SMASH_REMIX_1_5_2)),
        "chargeSmashes 2"
    );
    // Settings absent on older builds keep 0 readable and fall back on non-zero
    assert_eq!(
        get_remix_setting_value_name_for_rom("rage", 0, Some(GoodName::SMASH_REMIX_1_5_2)),
        "Off"
    );
    assert_eq!(
        get_remix_setting_value_name_for_rom("rage", 1, Some(GoodName::SMASH_REMIX_1_5_2)),
        "rage 1"
    );
    assert_eq!(
        get_remix_setting_value_name_for_rom(
            "japaneseStunSleep",
            1,
            Some(GoodName::SMASH_REMIX_2_0_0)
        ),
        "japaneseStunSleep 1"
    );
}
