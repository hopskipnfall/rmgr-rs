//! Three-tier in-emulator replayability heuristic for `.rmgr` replays.
//!
//! Classifies a parsed [`Replay`] (or [`MatchMetadata`]) as:
//! - [`ReplayabilityStatus::Replayable`]: matches an exact configuration
//!   empirically verified end-to-end in RMG-K.
//! - [`ReplayabilityStatus::Unsupported`]: known not to replay accurately
//!   (missing required data, non-deterministic settings, or known unreplayable
//!   mode/configuration).
//! - [`ReplayabilityStatus::Unknown`]: not proven broken, but outside the
//!   empirically verified envelope or carrying uncertain provenance (for
//!   example another emulator, unverified modes/stages, or an external save
//!   dependency).

use std::collections::HashSet;

use crate::constants::{
    RemixSettingsCaptureSource, RemixSettingsKind, SaveDataKind, SaveSource, FORMAT_VERSION,
    SMASH_64_FAMILY, SMASH_64_FAMILY_VERSION,
};
use crate::lookups::{get_recognized_rom_by_good_name, CharacterId, GoodName, StageId};
use crate::remix_settings::{
    get_remix_css_debug_menu, get_remix_mode_globals, REMIX_2_0_1_SRAM_REVISION,
    REMIX_2_0_1_TOGGLE_COUNT, REMIX_2_0_1_TOGGLE_INDEX,
};
use crate::types::{
    CheatCode, HandicapMode, MatchMetadata, MatchSettings, MatchStart, RemixSettingsData, Replay,
    ReplayHeader, SaveDataGroup, SessionSettings, SlotType,
};

/// Three-tier classification of whether an `.rmgr` replay can be loaded back
/// into RMG-K for exact in-emulator replay.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum ReplayabilityStatus {
    /// Matches a configuration empirically verified end-to-end.
    Replayable,
    /// Known not to replay accurately.
    Unsupported,
    /// Not proven broken, but not verified end-to-end or uncertain provenance.
    Unknown,
}

/// Whether an individual finding blocks replay or leaves it unverified.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum ReplayabilityReasonTier {
    Unsupported,
    Unknown,
}

/// Machine-readable reason codes emitted by [`assess_emulator_replayability`]
/// and [`assess_metadata_replayability`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum ReplayabilityReasonCode {
    // Unsupported (known not to replay accurately)
    NotSmash64Family,
    UnrecognizedRom,
    MissingMatchSettings,
    NoSeatedPorts,
    NoFrames,
    MissingSceneSeed,
    InvalidSceneSeed,
    SceneSeedLcgMismatch,
    NonRawInputs,
    MissingPauseData,
    MissingSessionSettings,
    RandomizedInterrupts,
    MalformedSaveData,
    MissingItemToggles,
    MissingTeamAttack,
    MissingCpuLevel,
    MissingRemixSettings,
    MalformedRemixSettings,
    RemixSettingsFallbackCapture,
    MissingSceneFrameCounter,
    UnsupportedRemixMode,
    MissingFrameData,

    // Unknown (not proven broken, but not verified end-to-end)
    NewerFormatVersion,
    UnverifiedEmulatorClient,
    NonMupenRspPlugin,
    UnverifiedRomBuild,
    UncertainSceneSeed,
    UnknownCheatState,
    MidMatchCheatChange,
    ExternalSaveDependency,
    MidMatchSaveData,
    NonZeroBackupErrorFlags,
    UnverifiedGameType,
    UnverifiedRemixMode,
    UnverifiedItemsEnabled,
    UnverifiedTeamsEnabled,
    UnverifiedCpuPort,
    UnverifiedPlayerCount,
    UnverifiedHandicapMode,
    UnverifiedStage,
    UnverifiedRemixCssOverride,
    UnverifiedRemixInputRewrite,
    UnverifiedRemixCharacterVariant,
}

/// One structured finding contributing to a [`ReplayabilityReport`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ReplayabilityReason {
    pub code: ReplayabilityReasonCode,
    pub tier: ReplayabilityReasonTier,
    pub message: String,
}

/// Result of [`assess_emulator_replayability`] or [`assess_metadata_replayability`].
///
/// `reasons` is empty when `status == ReplayabilityStatus::Replayable`.
/// Otherwise it lists every triggered finding, ordered with
/// [`ReplayabilityReasonTier::Unsupported`] reasons before
/// [`ReplayabilityReasonTier::Unknown`] reasons.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ReplayabilityReport {
    pub status: ReplayabilityStatus,
    pub reasons: Vec<ReplayabilityReason>,
}

const GAME_TYPE_STOCK: u8 = 2;
const GAME_TYPE_TIMED_STOCK: u8 = 3;
const CSS_DEBUG_MENU_MIN_ELEMENTS: usize = 76;
const MODE_GLOBALS_MIN_ELEMENTS: usize = 22;

const RMGK_CLIENT_EXACT: &str = "RMG-K";
const RMGK_CLIENT_PREFIX: &str = "RMG-K ";
const MUPEN_RSP_PREFIX: &str = "mupen64plus-rsp-";

const fn is_verified_standard_stage(stage_id: u8) -> bool {
    matches!(
        stage_id,
        StageId::PEACHS_CASTLE
            | StageId::SECTOR_Z
            | StageId::CONGO_JUNGLE
            | StageId::PLANET_ZEBES
            | StageId::HYRULE_CASTLE
            | StageId::YOSHIS_ISLAND
            | StageId::DREAM_LAND
            | StageId::SAFFRON_CITY
            | StageId::MUSHROOM_KINGDOM
    )
}

fn is_rmgk_client(client_name: &str) -> bool {
    client_name == RMGK_CLIENT_EXACT || client_name.starts_with(RMGK_CLIENT_PREFIX)
}

fn has_embedded_frame0_save_for_type(save_data: &[SaveDataGroup], save_type: u8) -> bool {
    match save_type {
        0 | 1 => save_data
            .iter()
            .any(|g| g.frame == 0 && g.kind == SaveDataKind::EEPROM && !g.data.is_empty()),
        2 => save_data
            .iter()
            .any(|g| g.frame == 0 && g.kind == SaveDataKind::SRAM && !g.data.is_empty()),
        3 => save_data
            .iter()
            .any(|g| g.frame == 0 && g.kind == SaveDataKind::FLASH_RAM && !g.data.is_empty()),
        4 => save_data.iter().any(|g| {
            g.frame == 0
                && (SaveDataKind::CONTROLLER_PAK_1..=SaveDataKind::CONTROLLER_PAK_4)
                    .contains(&g.kind)
                && !g.data.is_empty()
        }),
        5 => true,
        _ => false,
    }
}

/// Steps Smash 64's 32-bit LCG (`s' = s * 214013 + 2531011 mod 2^32`) `draws` times.
fn step_lcg(seed: i32, draws: u16) -> u32 {
    let mut s = seed as u32;
    for _ in 0..draws {
        s = s.wrapping_mul(214_013).wrapping_add(2_531_011);
    }
    s
}

struct ReasonCollector {
    unsupported: Vec<ReplayabilityReason>,
    unknown: Vec<ReplayabilityReason>,
    seen: HashSet<ReplayabilityReasonCode>,
}

impl ReasonCollector {
    fn new() -> Self {
        Self {
            unsupported: Vec::new(),
            unknown: Vec::new(),
            seen: HashSet::new(),
        }
    }

    fn add(
        &mut self,
        tier: ReplayabilityReasonTier,
        code: ReplayabilityReasonCode,
        message: impl Into<String>,
    ) {
        if !self.seen.insert(code) {
            return;
        }
        let reason = ReplayabilityReason {
            code,
            tier,
            message: message.into(),
        };
        match tier {
            ReplayabilityReasonTier::Unsupported => self.unsupported.push(reason),
            ReplayabilityReasonTier::Unknown => self.unknown.push(reason),
        }
    }

    fn finish(mut self) -> ReplayabilityReport {
        if !self.unsupported.is_empty() {
            self.unsupported.extend(self.unknown);
            ReplayabilityReport {
                status: ReplayabilityStatus::Unsupported,
                reasons: self.unsupported,
            }
        } else if !self.unknown.is_empty() {
            ReplayabilityReport {
                status: ReplayabilityStatus::Unknown,
                reasons: self.unknown,
            }
        } else {
            ReplayabilityReport {
                status: ReplayabilityStatus::Replayable,
                reasons: Vec::new(),
            }
        }
    }
}

struct MetadataView<'a> {
    header: &'a ReplayHeader,
    match_start: &'a MatchStart,
    session_settings: Option<&'a SessionSettings>,
    cheat_codes: &'a [CheatCode],
    has_cheat_code_data: bool,
    save_data: &'a [SaveDataGroup],
    malformed_save_data_kinds: &'a [u8],
    match_settings: Option<&'a MatchSettings>,
    remix_settings: Option<&'a RemixSettingsData>,
    has_remix_settings: bool,
    has_pause_data: bool,
}

fn check_metadata(view: &MetadataView<'_>, out: &mut ReasonCollector) -> (Vec<usize>, Vec<usize>) {
    let header = view.header;
    let match_start = view.match_start;
    let session_settings = view.session_settings;
    let match_settings = view.match_settings;

    // --- Forward-compat version check ---
    if header.version > FORMAT_VERSION || header.family_version > SMASH_64_FAMILY_VERSION {
        out.add(
            ReplayabilityReasonTier::Unknown,
            ReplayabilityReasonCode::NewerFormatVersion,
            format!(
                "Format v{} / familyVersion {} is newer than this library's verified support (v{} / fv{}).",
                header.version, header.family_version, FORMAT_VERSION, SMASH_64_FAMILY_VERSION
            ),
        );
    }

    // --- Container & ROM identity ---
    if header.game_family != SMASH_64_FAMILY {
        out.add(
            ReplayabilityReasonTier::Unsupported,
            ReplayabilityReasonCode::NotSmash64Family,
            format!(
                "Game family \"{}\" is not \"{}\".",
                header.game_family, SMASH_64_FAMILY
            ),
        );
    }

    if get_recognized_rom_by_good_name(&header.good_name).is_none() {
        out.add(
            ReplayabilityReasonTier::Unsupported,
            ReplayabilityReasonCode::UnrecognizedRom,
            format!(
                "ROM \"{}\" is not a recognized Smash 64 build.",
                header.good_name
            ),
        );
    } else if header.good_name == GoodName::TE_19XX_1_6 {
        out.add(
            ReplayabilityReasonTier::Unknown,
            ReplayabilityReasonCode::UnverifiedRomBuild,
            "19XXTE 1.6 replayability is unverified (and Stages.frozen_mode is not recorded in .rmgr).",
        );
    }

    // --- Emulator & plugin provenance ---
    if !is_rmgk_client(&header.client_name) {
        out.add(
            ReplayabilityReasonTier::Unknown,
            ReplayabilityReasonCode::UnverifiedEmulatorClient,
            format!(
                "Client \"{}\" is not RMG-K; recordings from other emulators may desync.",
                header.client_name
            ),
        );
    }

    if let Some(rsp) = session_settings
        .and_then(|ss| ss.rsp_plugin.as_deref())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let lower = rsp.to_ascii_lowercase();
        if !lower.starts_with(MUPEN_RSP_PREFIX) || lower.len() == MUPEN_RSP_PREFIX.len() {
            out.add(
                ReplayabilityReasonTier::Unknown,
                ReplayabilityReasonCode::NonMupenRspPlugin,
                format!("RSP plugin \"{rsp}\" is not a verified mupen64plus RSP plugin."),
            );
        }
    }

    // --- Seated ports ---
    let mut seated_ports = Vec::with_capacity(4);
    let mut seated_human_ports = Vec::with_capacity(4);
    let mut seated_cpu_ports = Vec::with_capacity(4);
    for (p, &slot) in match_start.slot_type.iter().enumerate() {
        if slot != SlotType::Empty {
            seated_ports.push(p);
            if slot == SlotType::Human {
                seated_human_ports.push(p);
            } else if slot == SlotType::Cpu {
                seated_cpu_ports.push(p);
            }
        }
    }

    if seated_ports.is_empty() {
        out.add(
            ReplayabilityReasonTier::Unsupported,
            ReplayabilityReasonCode::NoSeatedPorts,
            "MatchStart declares zero seated ports.",
        );
    } else {
        if !seated_cpu_ports.is_empty() {
            out.add(
                ReplayabilityReasonTier::Unknown,
                ReplayabilityReasonCode::UnverifiedCpuPort,
                "Matches with CPU ports have not been verified end-to-end.",
            );
        }
        if seated_ports.len() != 2 {
            out.add(
                ReplayabilityReasonTier::Unknown,
                ReplayabilityReasonCode::UnverifiedPlayerCount,
                format!(
                    "Only 2-player matches are verified (found {} seated ports).",
                    seated_ports.len()
                ),
            );
        }
    }

    // --- Input representation & pause/countdown coverage ---
    if header.family_version < 6 {
        out.add(
            ReplayabilityReasonTier::Unsupported,
            ReplayabilityReasonCode::NonRawInputs,
            format!(
                "smash64 familyVersion {} records processed fighter input instead of raw controller input.",
                header.family_version
            ),
        );
    }

    if !view.has_pause_data {
        out.add(
            ReplayabilityReasonTier::Unsupported,
            ReplayabilityReasonCode::MissingPauseData,
            "Replay does not declare PauseFrame (0x0D) / countdown input coverage.",
        );
    }

    // --- SessionSettings & SaveData ---
    match session_settings {
        None => {
            out.add(
                ReplayabilityReasonTier::Unsupported,
                ReplayabilityReasonCode::MissingSessionSettings,
                "SessionSettings (0x0A) event is absent.",
            );
        }
        Some(ss) => {
            if ss.randomize_interrupt {
                out.add(
                    ReplayabilityReasonTier::Unsupported,
                    ReplayabilityReasonCode::RandomizedInterrupts,
                    "SessionSettings.randomize_interrupt is enabled; interrupt jitter breaks deterministic replay.",
                );
            }
        }
    }

    if !view.malformed_save_data_kinds.is_empty() {
        out.add(
            ReplayabilityReasonTier::Unsupported,
            ReplayabilityReasonCode::MalformedSaveData,
            format!(
                "SaveData contains malformed save kinds: {:?}.",
                view.malformed_save_data_kinds
            ),
        );
    }

    if view.save_data.iter().any(|g| g.frame != 0) {
        out.add(
            ReplayabilityReasonTier::Unknown,
            ReplayabilityReasonCode::MidMatchSaveData,
            "Non-frame-0 SaveData changes have not been verified end-to-end.",
        );
    }

    if let Some(ss) = session_settings {
        // Only SaveSource::BLANK (or save_type == 5, no save) is guaranteed blank.
        // Legacy save_loading_disabled == Some(true) means "blank or session-supplied"
        // without embedded SaveData, so it cannot be treated as guaranteed blank.
        let is_self_contained_save = ss.save_source == Some(SaveSource::BLANK)
            || ss.save_type == 5
            || has_embedded_frame0_save_for_type(view.save_data, ss.save_type);
        if !is_self_contained_save {
            out.add(
                ReplayabilityReasonTier::Unknown,
                ReplayabilityReasonCode::ExternalSaveDependency,
                "Match ran with non-blank or uncertain save memory and embeds no matching non-empty frame-0 SaveData.",
            );
        }
    }

    // --- Cheats ---
    if !view.has_cheat_code_data {
        out.add(
            ReplayabilityReasonTier::Unknown,
            ReplayabilityReasonCode::UnknownCheatState,
            "CheatCode (0x0B) was not declared, so active cheats are unknown.",
        );
    } else if view.cheat_codes.iter().any(|c| c.frame != 0) {
        out.add(
            ReplayabilityReasonTier::Unknown,
            ReplayabilityReasonCode::MidMatchCheatChange,
            "Non-frame-0 cheat changes have not been verified end-to-end.",
        );
    }

    // --- MatchSettings, sceneSeed, stage, rules ---
    let Some(ms) = match_settings else {
        out.add(
            ReplayabilityReasonTier::Unsupported,
            ReplayabilityReasonCode::MissingMatchSettings,
            "MatchSettings (0x08) event is absent.",
        );
        return (seated_ports, seated_human_ports);
    };

    // Scene-entry RNG seed checks
    if header.family_version < 3 || ms.scene_seed.is_none() {
        out.add(
            ReplayabilityReasonTier::Unsupported,
            ReplayabilityReasonCode::MissingSceneSeed,
            "Pre-init scene_seed is absent (requires smash64 familyVersion >= 3).",
        );
    } else if ms.scene_seed_valid != Some(true)
        || ms.rng_seed.is_none()
        || ms.scene_seed_draws.is_none()
    {
        out.add(
            ReplayabilityReasonTier::Unsupported,
            ReplayabilityReasonCode::InvalidSceneSeed,
            "MatchSettings.scene_seed_valid is false or seed verification fields are incomplete.",
        );
    } else if let (Some(scene_seed), Some(rng_seed), Some(draws)) =
        (ms.scene_seed, ms.rng_seed, ms.scene_seed_draws)
    {
        let expected_rng = step_lcg(scene_seed, draws);
        if expected_rng != rng_seed as u32 {
            out.add(
                ReplayabilityReasonTier::Unsupported,
                ReplayabilityReasonCode::SceneSeedLcgMismatch,
                format!("Stepping scene_seed by {draws} LCG draws does not match rng_seed."),
            );
        }

        if let Some(prev) = ms.scene_seed_prev {
            if prev != scene_seed {
                out.add(
                    ReplayabilityReasonTier::Unknown,
                    ReplayabilityReasonCode::UncertainSceneSeed,
                    "scene_seed differs from scene_seed_prev; an RNG draw occurred during the screen transition.",
                );
            }
        }
    }

    // Conditional MatchSettings completeness & rules envelope
    if ms.item_frequency > 0 {
        if ms.item_toggles.is_none() {
            out.add(
                ReplayabilityReasonTier::Unsupported,
                ReplayabilityReasonCode::MissingItemToggles,
                "Items are enabled but item_toggles bitmask is absent.",
            );
        }
        out.add(
            ReplayabilityReasonTier::Unknown,
            ReplayabilityReasonCode::UnverifiedItemsEnabled,
            "Matches with items enabled have not been broadly verified end-to-end.",
        );
    }

    if ms.teams_enabled {
        if ms.team_attack.is_none() {
            out.add(
                ReplayabilityReasonTier::Unsupported,
                ReplayabilityReasonCode::MissingTeamAttack,
                "Teams are enabled but team_attack setting is absent.",
            );
        }
        out.add(
            ReplayabilityReasonTier::Unknown,
            ReplayabilityReasonCode::UnverifiedTeamsEnabled,
            "Team battles have not been verified end-to-end.",
        );
    }

    for &p in &seated_cpu_ports {
        if ms.port_cpu_level[p] == 0 {
            out.add(
                ReplayabilityReasonTier::Unsupported,
                ReplayabilityReasonCode::MissingCpuLevel,
                format!("CPU port {p} has port_cpu_level == 0 (unrecorded CPU difficulty)."),
            );
            break;
        }
    }

    if ms.handicap_mode != HandicapMode::Off {
        out.add(
            ReplayabilityReasonTier::Unknown,
            ReplayabilityReasonCode::UnverifiedHandicapMode,
            format!(
                "Handicap mode {:?} has not been verified end-to-end.",
                ms.handicap_mode
            ),
        );
    }

    if ms.game_type != GAME_TYPE_STOCK && ms.game_type != GAME_TYPE_TIMED_STOCK {
        out.add(
            ReplayabilityReasonTier::Unknown,
            ReplayabilityReasonCode::UnverifiedGameType,
            format!(
                "Only Stock (2) and Timed Stock (3) matches are verified (found game_type {}).",
                ms.game_type
            ),
        );
    }

    if !is_verified_standard_stage(ms.stage_id) {
        out.add(
            ReplayabilityReasonTier::Unknown,
            ReplayabilityReasonCode::UnverifiedStage,
            format!(
                "Stage 0x{:02x} is outside the verified standard VS stage set.",
                ms.stage_id
            ),
        );
    }

    if let Some(flags) = ms.backup_error_flags {
        if flags != 0 {
            out.add(
                ReplayabilityReasonTier::Unknown,
                ReplayabilityReasonCode::NonZeroBackupErrorFlags,
                format!(
                    "Non-zero backup_error_flags (0x{flags:02x}) has not been verified end-to-end."
                ),
            );
        }
    }

    // Smash Remix 2.0.1 specific checks
    if header.good_name == GoodName::SMASH_REMIX_2_0_1 {
        if ms.scene_frame_counter.is_none() {
            out.add(
                ReplayabilityReasonTier::Unsupported,
                ReplayabilityReasonCode::MissingSceneFrameCounter,
                "Smash Remix requires scene_frame_counter (Global.frame_counter at 0x16 switch).",
            );
        }

        match (view.has_remix_settings, view.remix_settings) {
            (false, _) | (_, None) => {
                out.add(
                    ReplayabilityReasonTier::Unsupported,
                    ReplayabilityReasonCode::MissingRemixSettings,
                    "Smash Remix replay is missing RemixSettings (0x0F).",
                );
            }
            (true, Some(rs)) => {
                if !rs.malformed_kinds.is_empty() {
                    out.add(
                        ReplayabilityReasonTier::Unsupported,
                        ReplayabilityReasonCode::MalformedRemixSettings,
                        format!(
                            "RemixSettings has malformed kinds: {:?}.",
                            rs.malformed_kinds
                        ),
                    );
                }

                // Validate each kind independently so one bad table does not mask
                // findings on the other tables.
                match rs.toggles.as_deref() {
                    None => {
                        if !rs.malformed_kinds.contains(&RemixSettingsKind::TOGGLES) {
                            out.add(
                                ReplayabilityReasonTier::Unsupported,
                                ReplayabilityReasonCode::MissingRemixSettings,
                                "RemixSettings is missing the toggles table (kind 0).",
                            );
                        }
                    }
                    Some(toggles) if toggles.len() != REMIX_2_0_1_TOGGLE_COUNT => {
                        out.add(
                            ReplayabilityReasonTier::Unsupported,
                            ReplayabilityReasonCode::MalformedRemixSettings,
                            format!(
                                "RemixSettings toggles table has {} elements (expected {}).",
                                toggles.len(),
                                REMIX_2_0_1_TOGGLE_COUNT
                            ),
                        );
                    }
                    Some(_) => {}
                }

                match rs.css_debug_menu.as_deref() {
                    None => {
                        if !rs
                            .malformed_kinds
                            .contains(&RemixSettingsKind::CSS_DEBUG_MENU)
                        {
                            out.add(
                                ReplayabilityReasonTier::Unsupported,
                                ReplayabilityReasonCode::MissingRemixSettings,
                                "RemixSettings is missing the CSS debug menu table (kind 1).",
                            );
                        }
                    }
                    Some(css) if css.len() < CSS_DEBUG_MENU_MIN_ELEMENTS => {
                        out.add(
                            ReplayabilityReasonTier::Unsupported,
                            ReplayabilityReasonCode::MalformedRemixSettings,
                            format!(
                                "RemixSettings css_debug_menu has {} elements (expected at least {}).",
                                css.len(),
                                CSS_DEBUG_MENU_MIN_ELEMENTS
                            ),
                        );
                    }
                    Some(_) => {}
                }

                match rs.mode_globals.as_deref() {
                    None => {
                        if !rs
                            .malformed_kinds
                            .contains(&RemixSettingsKind::MODE_GLOBALS)
                        {
                            out.add(
                                ReplayabilityReasonTier::Unsupported,
                                ReplayabilityReasonCode::MissingRemixSettings,
                                "RemixSettings is missing the mode globals table (kind 2).",
                            );
                        }
                    }
                    Some(mode_globals)
                        if mode_globals.len() < MODE_GLOBALS_MIN_ELEMENTS
                            || mode_globals[0] != REMIX_2_0_1_SRAM_REVISION =>
                    {
                        out.add(
                            ReplayabilityReasonTier::Unsupported,
                            ReplayabilityReasonCode::MalformedRemixSettings,
                            "RemixSettings mode_globals size or SRAM revision does not match Smash Remix 2.0.1.",
                        );
                    }
                    Some(_) => {}
                }

                let capture_sources = [
                    rs.toggles_capture_source,
                    rs.css_debug_menu_capture_source,
                    rs.mode_globals_capture_source,
                ];
                if capture_sources
                    .into_iter()
                    .flatten()
                    .any(|src| src != RemixSettingsCaptureSource::SCENE_SWITCH)
                {
                    out.add(
                        ReplayabilityReasonTier::Unsupported,
                        ReplayabilityReasonCode::RemixSettingsFallbackCapture,
                        "RemixSettings was captured via file-open fallback rather than at the 0x16 screen switch.",
                    );
                }

                if let Some(globals) = get_remix_mode_globals(rs) {
                    if globals.vs_mode_flag == 1
                        || globals.twelve_cb_flag != 0
                        || globals.vs_mode_flag == 2
                        || globals.vs_mode_flag == 3
                        || globals.is_salty_runback != 0
                    {
                        out.add(
                            ReplayabilityReasonTier::Unsupported,
                            ReplayabilityReasonCode::UnsupportedRemixMode,
                            format!(
                                "Smash Remix mode (vs_mode_flag={}, twelve_cb_flag={}, is_salty_runback={}) is known not to replay accurately.",
                                globals.vs_mode_flag,
                                globals.twelve_cb_flag,
                                globals.is_salty_runback
                            ),
                        );
                    } else if globals.vs_mode_flag != 0 {
                        out.add(
                            ReplayabilityReasonTier::Unknown,
                            ReplayabilityReasonCode::UnverifiedRemixMode,
                            format!(
                                "Smash Remix mode vs_mode_flag={} has not been verified end-to-end.",
                                globals.vs_mode_flag
                            ),
                        );
                    }
                }

                if let Some(css_debug) = get_remix_css_debug_menu(rs) {
                    let gameplay_override_fields = [
                        css_debug.shield,
                        css_debug.size,
                        css_debug.stock_mode,
                        css_debug.knockback,
                        css_debug.input_delay,
                        css_debug.handicap,
                        css_debug.start_with,
                        css_debug.taunt_item,
                        css_debug.taunt_button,
                        css_debug.kirby_hat,
                        css_debug.dpad_functions,
                        css_debug.dpad_control,
                        css_debug.damage,
                        css_debug.poison_dmg,
                    ];
                    let has_override = seated_ports
                        .iter()
                        .any(|&p| gameplay_override_fields.iter().any(|vals| vals[p] != 0));
                    if has_override {
                        out.add(
                            ReplayabilityReasonTier::Unknown,
                            ReplayabilityReasonCode::UnverifiedRemixCssOverride,
                            "Non-default Remix CSS debug menu overrides have not been verified end-to-end.",
                        );
                    }
                }
            }
        }

        let single_button_mode = ms
            .gameplay_settings
            .is_some_and(|g| g.single_button_mode != 0)
            || view
                .remix_settings
                .and_then(|rs| rs.toggles.as_deref())
                .and_then(|toggles| toggles.get(REMIX_2_0_1_TOGGLE_INDEX.single_button_mode))
                .copied()
                .unwrap_or(0)
                != 0;
        if single_button_mode {
            out.add(
                ReplayabilityReasonTier::Unknown,
                ReplayabilityReasonCode::UnverifiedRemixInputRewrite,
                "Smash Remix Single Button Mode rewrites raw inputs and has not been verified end-to-end.",
            );
        }

        if seated_ports
            .iter()
            .any(|&p| ms.character_id[p] == CharacterId::SONIC)
        {
            out.add(
                ReplayabilityReasonTier::Unknown,
                ReplayabilityReasonCode::UnverifiedRemixCharacterVariant,
                "Classic vs Modern Sonic is not distinguished in .rmgr.",
            );
        }
    }

    (seated_ports, seated_human_ports)
}

/// Assesses whether a parsed [`MatchMetadata`] can be loaded back into RMG-K
/// for exact in-emulator replay without decompressing the full frame stream.
///
/// Runs every header, session, seed, settings, cheat, save, and Remix check
/// available before frame `0`. It cannot verify frame/countdown/pause stream
/// contiguity ([`ReplayabilityReasonCode::NoFrames`] /
/// [`ReplayabilityReasonCode::MissingFrameData`]) or detect mid-match
/// `CheatCode`/`SaveData` events occurring at `frame != 0`; call
/// [`assess_emulator_replayability`] on a full [`Replay`] for the complete
/// check.
#[must_use]
pub fn assess_metadata_replayability(metadata: &MatchMetadata) -> ReplayabilityReport {
    let mut out = ReasonCollector::new();
    let view = MetadataView {
        header: &metadata.header,
        match_start: &metadata.match_start,
        session_settings: metadata.session_settings.as_ref(),
        cheat_codes: &metadata.cheat_codes,
        has_cheat_code_data: metadata.has_cheat_code_data,
        save_data: &metadata.save_data,
        malformed_save_data_kinds: &metadata.malformed_save_data_kinds,
        match_settings: metadata.match_settings.as_ref(),
        remix_settings: metadata.remix_settings.as_ref(),
        has_remix_settings: metadata.has_remix_settings,
        has_pause_data: metadata.has_pause_data,
    };
    check_metadata(&view, &mut out);
    out.finish()
}

/// Assesses whether a fully parsed [`Replay`] can be loaded back into RMG-K
/// for exact in-emulator replay, returning a three-tier verdict
/// ([`ReplayabilityStatus::Replayable`], [`ReplayabilityStatus::Unsupported`],
/// or [`ReplayabilityStatus::Unknown`]) and every reason that contributed to it.
#[must_use]
pub fn assess_emulator_replayability(replay: &Replay) -> ReplayabilityReport {
    let mut out = ReasonCollector::new();
    let view = MetadataView {
        header: &replay.header,
        match_start: &replay.match_start,
        session_settings: replay.session_settings.as_ref(),
        cheat_codes: &replay.cheat_codes,
        has_cheat_code_data: replay.has_cheat_code_data,
        save_data: &replay.save_data,
        malformed_save_data_kinds: &replay.malformed_save_data_kinds,
        match_settings: replay.match_settings.as_ref(),
        remix_settings: replay.remix_settings.as_ref(),
        has_remix_settings: replay.has_remix_settings,
        has_pause_data: replay.has_pause_data,
    };
    let (_seated_ports, seated_human_ports) = check_metadata(&view, &mut out);

    // --- Full-stream frame, countdown, and pause completeness ---
    let frames = &replay.frames;
    let countdown_frames = &replay.countdown_frames;
    let pauses = &replay.pauses;
    let final_frame = replay.match_end.final_frame;

    let validate_countdown = || -> bool {
        if countdown_frames.is_empty() {
            return true;
        }
        if countdown_frames.last().map(|f| f.frame) != Some(-1) {
            return false;
        }
        for (i, frame) in countdown_frames.iter().enumerate() {
            if frame.frame >= 0 {
                return false;
            }
            if i > 0 && countdown_frames[i - 1].frame.checked_add(1) != Some(frame.frame) {
                return false;
            }
            for &p in &seated_human_ports {
                if frame.ports[p].is_none() {
                    return false;
                }
            }
        }
        true
    };

    let validate_pauses = || -> bool {
        if pauses.is_empty() {
            return true;
        }
        if final_frame < 0 {
            return false;
        }
        let mut prev_after: Option<i32> = None;
        for span in pauses {
            if span.after_frame < 0 || span.after_frame > final_frame {
                return false;
            }
            if let Some(prev) = prev_after {
                if span.after_frame <= prev {
                    return false;
                }
            }
            prev_after = Some(span.after_frame);
            if span.frames.is_empty() {
                return false;
            }
            for (i, pf) in span.frames.iter().enumerate() {
                if pf.frame != span.after_frame || usize::try_from(pf.pause_index).ok() != Some(i) {
                    return false;
                }
                if pf.ports.iter().any(Option::is_none) {
                    return false;
                }
            }
        }
        true
    };

    if frames.is_empty() && countdown_frames.is_empty() {
        out.add(
            ReplayabilityReasonTier::Unsupported,
            ReplayabilityReasonCode::NoFrames,
            "Replay contains no recorded frames.",
        );
    } else if final_frame >= 0 {
        let expected_len = usize::try_from(final_frame)
            .ok()
            .and_then(|n| n.checked_add(1));
        let mut valid_stream =
            expected_len == Some(frames.len()) && validate_countdown() && validate_pauses();
        if valid_stream {
            for (i, frame) in frames.iter().enumerate() {
                if usize::try_from(frame.frame).ok() != Some(i) {
                    valid_stream = false;
                    break;
                }
                for &p in &seated_human_ports {
                    if frame.ports[p].is_none() {
                        valid_stream = false;
                        break;
                    }
                }
                if !valid_stream {
                    break;
                }
            }
        }
        if !valid_stream {
            out.add(
                ReplayabilityReasonTier::Unsupported,
                ReplayabilityReasonCode::MissingFrameData,
                "Recorded ongoing, countdown, or pause frames are non-contiguous or missing required inputs.",
            );
        }
    } else {
        // Match ended before GO (during countdown): spec §4.2/§4.3 requires final_frame == -1
        let valid_countdown_abort = final_frame == -1
            && frames.is_empty()
            && !countdown_frames.is_empty()
            && pauses.is_empty()
            && validate_countdown();
        if !valid_countdown_abort {
            out.add(
                ReplayabilityReasonTier::Unsupported,
                ReplayabilityReasonCode::MissingFrameData,
                "Countdown-aborted replay has non-contiguous frames, invalid final_frame, unexpected pauses, or missing inputs.",
            );
        }
    }

    out.finish()
}
