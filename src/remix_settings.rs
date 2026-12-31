//! Typed accessors for `smash64` `family_version >= 5` `RemixSettings` (`0x0F`).

use crate::constants::{RemixCssDebugMenuItem, RemixModeGlobalIndex};
use crate::lookups::GoodName;
use crate::types::{
    PortIndex, PortValues, RemixCssDebugMenu, RemixModeGlobals, RemixSettingsData, Replay,
    PORT_COUNT,
};

/// `SRAM.REVISION` (`kind 2` index `0`) for `SmashRemix2.0.1` (`docs/RMGR_SPEC.md` §5.8/§8.8).
pub const REMIX_2_0_1_SRAM_REVISION: u32 = 0x00f7;

/// Expected `kind 0` element count on `SmashRemix2.0.1` (`docs/RMGR_SPEC.md` §5.8/§8.8).
pub const REMIX_2_0_1_TOGGLE_COUNT: usize = 531;

/// `SRAM.REVISION` (`kind 2` index `0`) for `SmashRemix2.0.0` (`docs/RMGR_SPEC.md` §5.8/§8.8).
pub const REMIX_2_0_0_SRAM_REVISION: u32 = 0x00f5;

/// Expected `kind 0` element count on `SmashRemix2.0.0` (`docs/RMGR_SPEC.md` §5.8/§8.8).
pub const REMIX_2_0_0_TOGGLE_COUNT: usize = 525;

/// `SRAM.REVISION` (`kind 2` index `0`) for `SmashRemix1.5.2` (`docs/RMGR_SPEC.md` §5.8/§8.8).
pub const REMIX_1_5_2_SRAM_REVISION: u32 = 0x00c2;

/// Expected `kind 0` element count on `SmashRemix1.5.2` (`docs/RMGR_SPEC.md` §5.8/§8.8).
pub const REMIX_1_5_2_TOGGLE_COUNT: usize = 464;

const CSS_DEBUG_MENU_ITEM_COUNT: usize = 19;
const CSS_DEBUG_MENU_MIN_ELEMENTS: usize = CSS_DEBUG_MENU_ITEM_COUNT * PORT_COUNT;
const MODE_GLOBALS_MIN_ELEMENTS: usize = 22;

/// Named 0-based `RemixSettings` `kind 0` toggle indices for `SmashRemix2.0.1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Remix201ToggleIndex {
    // Remix Settings (0..=31)
    pub skip_results_screen: usize,
    pub hold_to_pause: usize,
    pub css_panel_menu: usize,
    pub color_overlays: usize,
    pub cinematic_entry: usize,
    pub flash_on_z_cancel: usize,
    pub fps_display: usize,
    pub model_display: usize,
    pub special_model_display: usize,
    pub advanced_hurtbox_display: usize,
    pub hold_to_exit_training: usize,
    pub improved_combo_meter: usize,
    pub tech_chase_combo_meter: usize,
    pub combo_meter: usize,
    pub one_vs_one_combo_meter_swap: usize,
    pub neutral_spawns: usize,
    pub salty_runback: usize,
    pub widescreen: usize,
    pub stereo_fix_for_hit_sfx: usize,
    pub random_select: usize,
    pub disable_hud: usize,
    pub disable_anti_aliasing: usize,
    pub always_show_full_results: usize,
    pub skip_start_cheer: usize,
    pub default_cpu_level_vs: usize,
    pub jigglypuff_sing_gfx_anims: usize,
    pub l_selects_random_character: usize,
    pub dpad_css_cursor_control: usize,
    pub pk_thunder_reflect_crash_fix: usize,
    pub flash_guard: usize,
    pub screenshake: usize,
    pub blast_zone_gfx: usize,

    // Gameplay Settings (32..=62) — same order as MatchSettings 0x24..=0x42
    pub hitstun: usize,
    pub hitlag: usize,
    pub di: usize,
    pub japanese_sounds: usize,
    pub japanese_stun_sleep: usize,
    pub momentum_slide: usize,
    pub shield_stun: usize,
    pub z_cancel: usize,
    pub punish_failed_z_cancel: usize,
    pub improved_ai: usize,
    pub tripping: usize,
    pub rage: usize,
    pub footstool_jumping: usize,
    pub air_dodging: usize,
    pub jab_locking: usize,
    pub edge_c_jumping: usize,
    pub perfect_shielding: usize,
    pub parrying: usize,
    pub spot_dodging: usize,
    pub fast_fall_aerials: usize,
    pub ledge_trumping: usize,
    pub wall_teching: usize,
    pub charge_smashes: usize,
    pub item_containers: usize,
    pub game_speed: usize,
    pub special_zoom: usize,
    pub blastzone_warp: usize,
    pub single_button_mode: usize,
    pub all_items_r_drop_aerial: usize,
    pub move_staling: usize,
    pub stopwatch_item: usize,

    // Music Settings header (63..=70)
    pub play_music: usize,
    pub random_music: usize,
    pub salty_runback_preserves_song: usize,
    pub menu_music: usize,
    pub music_title_at_match_start: usize,
    pub bgm_volume: usize,
    pub sfx_volume: usize,
    pub load_music_profile: usize,

    // Stage Settings header (364..=372) — 364..=371 match MatchSettings 0x43..=0x4A
    pub stage_select_layout: usize,
    pub hazard_mode: usize,
    pub whispy_mode: usize,
    pub saffron_pokemon_rate: usize,
    pub pokemon_announcer: usize,
    pub dragon_king_hud: usize,
    pub camera_mode: usize,
    pub yoshi_island_cloud_anims: usize,
    pub load_stage_profile: usize,

    // Pokémon Settings (517..=530)
    pub pokemon_sfx: usize,
    pub onix: usize,
    pub snorlax: usize,
    pub goldeen: usize,
    pub meowth: usize,
    pub charizard: usize,
    pub beedrill: usize,
    pub blastoise: usize,
    pub chansey: usize,
    pub starmie: usize,
    pub hitmonlee: usize,
    pub koffing: usize,
    pub clefairy: usize,
    pub mew: usize,
}

/// Named 0-based `RemixSettings` `kind 0` toggle indices for `SmashRemix2.0.1` (`docs/RMGR_SPEC.md` §8.8).
pub const REMIX_2_0_1_TOGGLE_INDEX: Remix201ToggleIndex = Remix201ToggleIndex {
    skip_results_screen: 0,
    hold_to_pause: 1,
    css_panel_menu: 2,
    color_overlays: 3,
    cinematic_entry: 4,
    flash_on_z_cancel: 5,
    fps_display: 6,
    model_display: 7,
    special_model_display: 8,
    advanced_hurtbox_display: 9,
    hold_to_exit_training: 10,
    improved_combo_meter: 11,
    tech_chase_combo_meter: 12,
    combo_meter: 13,
    one_vs_one_combo_meter_swap: 14,
    neutral_spawns: 15,
    salty_runback: 16,
    widescreen: 17,
    stereo_fix_for_hit_sfx: 18,
    random_select: 19,
    disable_hud: 20,
    disable_anti_aliasing: 21,
    always_show_full_results: 22,
    skip_start_cheer: 23,
    default_cpu_level_vs: 24,
    jigglypuff_sing_gfx_anims: 25,
    l_selects_random_character: 26,
    dpad_css_cursor_control: 27,
    pk_thunder_reflect_crash_fix: 28,
    flash_guard: 29,
    screenshake: 30,
    blast_zone_gfx: 31,

    hitstun: 32,
    hitlag: 33,
    di: 34,
    japanese_sounds: 35,
    japanese_stun_sleep: 36,
    momentum_slide: 37,
    shield_stun: 38,
    z_cancel: 39,
    punish_failed_z_cancel: 40,
    improved_ai: 41,
    tripping: 42,
    rage: 43,
    footstool_jumping: 44,
    air_dodging: 45,
    jab_locking: 46,
    edge_c_jumping: 47,
    perfect_shielding: 48,
    parrying: 49,
    spot_dodging: 50,
    fast_fall_aerials: 51,
    ledge_trumping: 52,
    wall_teching: 53,
    charge_smashes: 54,
    item_containers: 55,
    game_speed: 56,
    special_zoom: 57,
    blastzone_warp: 58,
    single_button_mode: 59,
    all_items_r_drop_aerial: 60,
    move_staling: 61,
    stopwatch_item: 62,

    play_music: 63,
    random_music: 64,
    salty_runback_preserves_song: 65,
    menu_music: 66,
    music_title_at_match_start: 67,
    bgm_volume: 68,
    sfx_volume: 69,
    load_music_profile: 70,

    stage_select_layout: 364,
    hazard_mode: 365,
    whispy_mode: 366,
    saffron_pokemon_rate: 367,
    pokemon_announcer: 368,
    dragon_king_hud: 369,
    camera_mode: 370,
    yoshi_island_cloud_anims: 371,
    load_stage_profile: 372,

    pokemon_sfx: 517,
    onix: 518,
    snorlax: 519,
    goldeen: 520,
    meowth: 521,
    charizard: 522,
    beedrill: 523,
    blastoise: 524,
    chansey: 525,
    starmie: 526,
    hitmonlee: 527,
    koffing: 528,
    clefairy: 529,
    mew: 530,
};

/// Named `SmashRemix2.0.1` `kind 0` toggle keys accepted by [`get_remix_201_toggle`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[repr(usize)]
pub enum Remix201ToggleKey {
    SkipResultsScreen = 0,
    HoldToPause = 1,
    CssPanelMenu = 2,
    ColorOverlays = 3,
    CinematicEntry = 4,
    FlashOnZCancel = 5,
    FpsDisplay = 6,
    ModelDisplay = 7,
    SpecialModelDisplay = 8,
    AdvancedHurtboxDisplay = 9,
    HoldToExitTraining = 10,
    ImprovedComboMeter = 11,
    TechChaseComboMeter = 12,
    ComboMeter = 13,
    OneVsOneComboMeterSwap = 14,
    NeutralSpawns = 15,
    SaltyRunback = 16,
    Widescreen = 17,
    StereoFixForHitSfx = 18,
    RandomSelect = 19,
    DisableHud = 20,
    DisableAntiAliasing = 21,
    AlwaysShowFullResults = 22,
    SkipStartCheer = 23,
    DefaultCpuLevelVs = 24,
    JigglypuffSingGfxAnims = 25,
    LSelectsRandomCharacter = 26,
    DpadCssCursorControl = 27,
    PkThunderReflectCrashFix = 28,
    FlashGuard = 29,
    Screenshake = 30,
    BlastZoneGfx = 31,

    Hitstun = 32,
    Hitlag = 33,
    Di = 34,
    JapaneseSounds = 35,
    JapaneseStunSleep = 36,
    MomentumSlide = 37,
    ShieldStun = 38,
    ZCancel = 39,
    PunishFailedZCancel = 40,
    ImprovedAi = 41,
    Tripping = 42,
    Rage = 43,
    FootstoolJumping = 44,
    AirDodging = 45,
    JabLocking = 46,
    EdgeCJumping = 47,
    PerfectShielding = 48,
    Parrying = 49,
    SpotDodging = 50,
    FastFallAerials = 51,
    LedgeTrumping = 52,
    WallTeching = 53,
    ChargeSmashes = 54,
    ItemContainers = 55,
    GameSpeed = 56,
    SpecialZoom = 57,
    BlastzoneWarp = 58,
    SingleButtonMode = 59,
    AllItemsRDropAerial = 60,
    MoveStaling = 61,
    StopwatchItem = 62,

    PlayMusic = 63,
    RandomMusic = 64,
    SaltyRunbackPreservesSong = 65,
    MenuMusic = 66,
    MusicTitleAtMatchStart = 67,
    BgmVolume = 68,
    SfxVolume = 69,
    LoadMusicProfile = 70,

    StageSelectLayout = 364,
    HazardMode = 365,
    WhispyMode = 366,
    SaffronPokemonRate = 367,
    PokemonAnnouncer = 368,
    DragonKingHud = 369,
    CameraMode = 370,
    YoshiIslandCloudAnims = 371,
    LoadStageProfile = 372,

    PokemonSfx = 517,
    Onix = 518,
    Snorlax = 519,
    Goldeen = 520,
    Meowth = 521,
    Charizard = 522,
    Beedrill = 523,
    Blastoise = 524,
    Chansey = 525,
    Starmie = 526,
    Hitmonlee = 527,
    Koffing = 528,
    Clefairy = 529,
    Mew = 530,
}

impl Remix201ToggleKey {
    /// Returns the 0-based `kind 0` element index for this toggle.
    #[must_use]
    pub const fn index(self) -> usize {
        self as usize
    }
}

/// Source accepted by [`get_remix_201_toggle`] (`&Replay` or `&RemixSettingsData`).
#[derive(Debug, Clone, Copy)]
pub enum RemixToggleSource<'a> {
    Replay(&'a Replay),
    Settings(&'a RemixSettingsData),
}

impl<'a> From<&'a Replay> for RemixToggleSource<'a> {
    fn from(replay: &'a Replay) -> Self {
        Self::Replay(replay)
    }
}

impl<'a> From<&'a RemixSettingsData> for RemixToggleSource<'a> {
    fn from(settings: &'a RemixSettingsData) -> Self {
        Self::Settings(settings)
    }
}

/// Looks up a single per-port value from `RemixSettings` `kind 1` (item-major `item * 4 + port`).
///
/// Returns `None` if `css_debug_menu` is absent, `port >= 4`, or the computed index is out of range.
#[must_use]
pub fn get_remix_css_debug_menu_value(
    remix_settings: &RemixSettingsData,
    item: usize,
    port: PortIndex,
) -> Option<u32> {
    let arr = remix_settings.css_debug_menu.as_deref()?;
    let port_idx = usize::from(port);
    if port_idx >= PORT_COUNT {
        return None;
    }
    let idx = item.checked_mul(PORT_COUNT)?.checked_add(port_idx)?;
    arr.get(idx).copied()
}

fn read_port_values(arr: &[u32], item: usize) -> PortValues {
    let base = item * PORT_COUNT;
    [arr[base], arr[base + 1], arr[base + 2], arr[base + 3]]
}

/// Returns `RemixSettings` `kind 1` as a typed [`RemixCssDebugMenu`] struct with all 19
/// `[P1, P2, P3, P4]` override arrays, or `None` if `css_debug_menu` is absent or shorter than 76 elements.
#[must_use]
pub fn get_remix_css_debug_menu(remix_settings: &RemixSettingsData) -> Option<RemixCssDebugMenu> {
    let arr = remix_settings.css_debug_menu.as_deref()?;
    if arr.len() < CSS_DEBUG_MENU_MIN_ELEMENTS {
        return None;
    }
    Some(RemixCssDebugMenu {
        shield: read_port_values(arr, RemixCssDebugMenuItem::SHIELD),
        player_tag: read_port_values(arr, RemixCssDebugMenuItem::PLAYER_TAG),
        visibility: read_port_values(arr, RemixCssDebugMenuItem::VISIBILITY),
        skeleton: read_port_values(arr, RemixCssDebugMenuItem::SKELETON),
        model_display: read_port_values(arr, RemixCssDebugMenuItem::MODEL_DISPLAY),
        input_display: read_port_values(arr, RemixCssDebugMenuItem::INPUT_DISPLAY),
        size: read_port_values(arr, RemixCssDebugMenuItem::SIZE),
        stock_mode: read_port_values(arr, RemixCssDebugMenuItem::STOCK_MODE),
        knockback: read_port_values(arr, RemixCssDebugMenuItem::KNOCKBACK),
        input_delay: read_port_values(arr, RemixCssDebugMenuItem::INPUT_DELAY),
        handicap: read_port_values(arr, RemixCssDebugMenuItem::HANDICAP),
        start_with: read_port_values(arr, RemixCssDebugMenuItem::START_WITH),
        taunt_item: read_port_values(arr, RemixCssDebugMenuItem::TAUNT_ITEM),
        taunt_button: read_port_values(arr, RemixCssDebugMenuItem::TAUNT_BUTTON),
        kirby_hat: read_port_values(arr, RemixCssDebugMenuItem::KIRBY_HAT),
        dpad_functions: read_port_values(arr, RemixCssDebugMenuItem::DPAD_FUNCTIONS),
        dpad_control: read_port_values(arr, RemixCssDebugMenuItem::DPAD_CONTROL),
        damage: read_port_values(arr, RemixCssDebugMenuItem::DAMAGE),
        poison_dmg: read_port_values(arr, RemixCssDebugMenuItem::POISON_DMG),
    })
}

/// Returns `RemixSettings` `kind 2` as a typed [`RemixModeGlobals`] struct, or `None`
/// if `mode_globals` is absent or shorter than 22 elements.
#[must_use]
pub fn get_remix_mode_globals(remix_settings: &RemixSettingsData) -> Option<RemixModeGlobals> {
    let g = remix_settings.mode_globals.as_deref()?;
    if g.len() < MODE_GLOBALS_MIN_ELEMENTS {
        return None;
    }
    let stamina_total_hp = g[RemixModeGlobalIndex::STAMINA_TOTAL_HP];
    Some(RemixModeGlobals {
        sram_revision: g[RemixModeGlobalIndex::SRAM_REVISION],
        vs_mode_flag: g[RemixModeGlobalIndex::VS_MODE_FLAG],
        twelve_cb_flag: g[RemixModeGlobalIndex::TWELVE_CB_FLAG],
        koth_time: g[RemixModeGlobalIndex::KOTH_TIME],
        koth_teams: g[RemixModeGlobalIndex::KOTH_TEAMS],
        stamina_total_hp,
        stamina_hp: stamina_total_hp.saturating_add(1),
        stock_mode_stock_count: [
            g[RemixModeGlobalIndex::STOCK_MODE_STOCK_COUNT_P1],
            g[RemixModeGlobalIndex::STOCK_MODE_STOCK_COUNT_P2],
            g[RemixModeGlobalIndex::STOCK_MODE_STOCK_COUNT_P3],
            g[RemixModeGlobalIndex::STOCK_MODE_STOCK_COUNT_P4],
        ],
        stock_mode_previous_stock_count: [
            g[RemixModeGlobalIndex::STOCK_MODE_PREVIOUS_STOCK_COUNT_P1],
            g[RemixModeGlobalIndex::STOCK_MODE_PREVIOUS_STOCK_COUNT_P2],
            g[RemixModeGlobalIndex::STOCK_MODE_PREVIOUS_STOCK_COUNT_P3],
            g[RemixModeGlobalIndex::STOCK_MODE_PREVIOUS_STOCK_COUNT_P4],
        ],
        tag_team_stocks: g[RemixModeGlobalIndex::TAG_TEAM_STOCKS],
        smashketball_type: g[RemixModeGlobalIndex::SMASHKETBALL_TYPE],
        smashketball_spawn_golden: g[RemixModeGlobalIndex::SMASHKETBALL_SPAWN_GOLDEN],
        smashketball_winning_score: g[RemixModeGlobalIndex::SMASHKETBALL_WINNING_SCORE],
        tug_of_war_stocks: g[RemixModeGlobalIndex::TUG_OF_WAR_STOCKS],
        tug_of_war_teams: g[RemixModeGlobalIndex::TUG_OF_WAR_TEAMS],
        tug_of_war_is_1v1: g[RemixModeGlobalIndex::TUG_OF_WAR_IS_1V1],
        is_salty_runback: g[RemixModeGlobalIndex::IS_SALTY_RUNBACK],
    })
}

/// Looks up a named `SmashRemix2.0.1` `kind 0` toggle value by key.
///
/// Accepts either `&Replay` (additionally verifying `header.good_name == "SmashRemix2.0.1"`)
/// or `&RemixSettingsData`. Strictly requires `toggles` to have length
/// [`REMIX_2_0_1_TOGGLE_COUNT`] (`531`) and `mode_globals[0] == REMIX_2_0_1_SRAM_REVISION`
/// (`0x00F7`); otherwise returns `None`.
#[must_use]
pub fn get_remix_201_toggle<'a>(
    source: impl Into<RemixToggleSource<'a>>,
    key: Remix201ToggleKey,
) -> Option<u32> {
    let rs = match source.into() {
        RemixToggleSource::Replay(replay) => {
            if replay.header.good_name != GoodName::SMASH_REMIX_2_0_1 {
                return None;
            }
            replay.remix_settings.as_ref()?
        }
        RemixToggleSource::Settings(settings) => settings,
    };

    let toggles = rs.toggles.as_deref()?;
    if toggles.len() != REMIX_2_0_1_TOGGLE_COUNT {
        return None;
    }

    let mode_globals = rs.mode_globals.as_deref()?;
    if mode_globals
        .get(RemixModeGlobalIndex::SRAM_REVISION)
        .copied()
        != Some(REMIX_2_0_1_SRAM_REVISION)
    {
        return None;
    }

    toggles.get(key.index()).copied()
}
