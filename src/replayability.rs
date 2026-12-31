//! Three-tier in-emulator replayability heuristic for `.rmgr` replays.
//!
//! Classifies a parsed [`Replay`] (or [`MatchMetadata`]) as:
//! - [`ReplayabilityStatus::Replayable`]: matches a configuration tested
//!   end-to-end on `family_version` 7 files written by RMG-K's recorder on
//!   vanilla J, vanilla NA, and Smash Remix 2.0.1 in the headless `rmgr-resim`
//!   (`libmupen64plus`) harness. Still extrapolated or untested:
//!   `family_version` 6, frame-0 cheats (the current recorder only logs
//!   match-start `frame == 0` cheats), standard stages outside the test runs,
//!   and vanilla recordings made on another platform. RMG-K itself does not
//!   yet implement `.rmgr` playback.
//! - [`ReplayabilityStatus::Unsupported`]: known not to replay accurately
//!   (missing required data or known unreplayable mode/configuration).
//! - [`ReplayabilityStatus::Unknown`]: not proven broken, but outside the
//!   verified envelope or carrying uncertain provenance (for example another
//!   emulator, `rmgr-resim` converter output, pre-raw-input
//!   `family_version`s, offline `randomize_interrupt`, unverified
//!   modes/stages, or an external save dependency).

use std::collections::HashSet;

use crate::constants::{
    GameFixNumber, RemixSettingsCaptureSource, RemixSettingsKind, RomPatchKind, SaveDataKind,
    SaveSource, FORMAT_VERSION, GAME_FIX_0_HASH_DEFAULT, GAME_FIX_0_HASH_VANILLA_JP,
    GAME_FIX_1_HASH_REMIX_2_0_1, GAME_FIX_2_HASH_REMIX_2_0_1, SMASH_64_FAMILY,
    SMASH_64_FAMILY_VERSION,
};
use crate::lookups::{get_recognized_rom_by_good_name, CharacterId, GoodName, StageId};
use crate::remix_settings::{
    get_remix_css_debug_menu, get_remix_mode_globals, REMIX_1_5_2_SRAM_REVISION,
    REMIX_1_5_2_TOGGLE_COUNT, REMIX_2_0_0_SRAM_REVISION, REMIX_2_0_0_TOGGLE_COUNT,
    REMIX_2_0_1_SRAM_REVISION, REMIX_2_0_1_TOGGLE_COUNT, REMIX_2_0_1_TOGGLE_INDEX,
};
use crate::types::{
    CheatCode, HandicapMode, MatchMetadata, MatchSettings, MatchStart, RemixSettingsData, Replay,
    ReplayHeader, RomPatch, SaveDataGroup, SessionSettings, SlotType,
};

/// Three-tier classification of whether an `.rmgr` replay can be loaded back
/// into an emulator for exact playback.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum ReplayabilityStatus {
    /// Matches a configuration tested end-to-end on `fv7` RMG-K recordings in `rmgr-resim`
    /// (`fv6`, frame-0 cheats, untested standard stages, and cross-platform vanilla files remain extrapolated).
    Replayable,
    /// Known not to replay accurately.
    Unsupported,
    /// Not proven broken, but not verified end-to-end or uncertain provenance.
    Unknown,
}

/// Whether an individual finding blocks replay or leaves it unverified.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum ReplayabilityReasonTier {
    Unsupported,
    Unknown,
}

/// Machine-readable reason codes emitted by [`assess_emulator_replayability`]
/// and [`assess_metadata_replayability`].
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum ReplayabilityReasonCode {
    // Unsupported (known not to replay accurately)
    NotSmash64Family,
    MissingMatchSettings,
    NoSeatedPorts,
    NoFrames,
    MissingSceneSeed,
    InvalidSceneSeed,
    SceneSeedLcgMismatch,
    MissingSessionSettings,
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
    InvalidRomPatch,

    // Unknown (not proven broken, but not verified end-to-end)
    NewerFormatVersion,
    UnrecognizedRom,
    UnverifiedRomBuild,
    RequiresRomPatches,
    UnverifiedEmulatorClient,
    NonMupenRspPlugin,
    NonRawInputs,
    MissingPauseData,
    MissingCountdownFrames,
    UnverifiedPausePort,
    RandomizedInterrupts,
    UncertainSceneSeed,
    UnknownCheatState,
    MidMatchCheatChange,
    ExternalSaveDependency,
    EmulatorStateSaveSource,
    MidMatchSaveData,
    NonZeroBackupErrorFlags,
    UnverifiedGameType,
    UnverifiedDamageRatio,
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
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ReplayabilityReason {
    pub code: ReplayabilityReasonCode,
    pub tier: ReplayabilityReasonTier,
    pub message: String,
}

/// Result of [`assess_emulator_replayability`] or [`assess_metadata_replayability`].
///
/// `complete` is `true` for [`assess_emulator_replayability`] (which inspects
/// the full frame, countdown, and pause stream) and `false` for
/// [`assess_metadata_replayability`] (which stops before frame `0` and cannot
/// see stream gaps, missing countdowns, unseated pauses, or non-frame-0
/// `CheatCode`/`SaveData` events).
///
/// `reasons` is empty when `status == ReplayabilityStatus::Replayable`.
/// Otherwise it lists every triggered finding, ordered with
/// [`ReplayabilityReasonTier::Unsupported`] reasons before
/// [`ReplayabilityReasonTier::Unknown`] reasons.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ReplayabilityReport {
    pub status: ReplayabilityStatus,
    pub complete: bool,
    pub reasons: Vec<ReplayabilityReason>,
    /// All `RomPatch` (`0x10`) events recorded in the replay, in stream order (empty if none).
    #[cfg_attr(feature = "serde", serde(default))]
    pub required_rom_patches: Vec<RomPatch>,
}

const GAME_TYPE_STOCK: u8 = 2;
const GAME_TYPE_TIMED_STOCK: u8 = 3;
const DEFAULT_DAMAGE_RATIO: u8 = 100;
const CSS_DEBUG_MENU_MIN_ELEMENTS: usize = 76;
const MODE_GLOBALS_MIN_ELEMENTS: usize = 22;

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

/// Matches real RMG-K C++ recorder `client_name` strings (`"RMG-K " + CoreGetVersion()`),
/// such as `"RMG-K v0.9.16"`, `"RMG-K vdev-2503-661f2eaa"`, or `"RMG-K 0.9.16"`,
/// while rejecting synthetic/converter strings such as `"RMG-K rmgr-resim"`,
/// `"RMG-K test-fixture"`, `"RMG-K vtest"`, or `"PJ64KVE converter 2"`.
fn is_rmgk_recorder_client(client_name: &str) -> bool {
    let Some(rest) = client_name.strip_prefix(RMGK_CLIENT_PREFIX) else {
        return false;
    };
    let bytes = rest.as_bytes();
    if let Some(&first) = bytes.first() {
        if first.is_ascii_digit() {
            return true;
        }
        if first == b'v' {
            if bytes.get(1).is_some_and(u8::is_ascii_digit) {
                return true;
            }
            if let Some(after_vdev) = rest.strip_prefix("vdev") {
                return after_vdev.is_empty() || after_vdev.starts_with('-');
            }
        }
    }
    false
}

/// Trims ASCII whitespace only, matching JS so U+FEFF (BOM) is not stripped.
fn trim_ascii(value: &str) -> &str {
    value.trim_matches(|c: char| matches!(c, ' ' | '\t' | '\r' | '\n'))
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

    fn finish(
        mut self,
        complete: bool,
        required_rom_patches: Vec<RomPatch>,
    ) -> ReplayabilityReport {
        if !self.unsupported.is_empty() {
            self.unsupported.extend(self.unknown);
            ReplayabilityReport {
                status: ReplayabilityStatus::Unsupported,
                complete,
                reasons: self.unsupported,
                required_rom_patches,
            }
        } else if !self.unknown.is_empty() {
            ReplayabilityReport {
                status: ReplayabilityStatus::Unknown,
                complete,
                reasons: self.unknown,
                required_rom_patches,
            }
        } else {
            ReplayabilityReport {
                status: ReplayabilityStatus::Replayable,
                complete,
                reasons: Vec::new(),
                required_rom_patches,
            }
        }
    }
}

fn remix_build_spec(good_name: &str) -> Option<(usize, u32)> {
    match good_name {
        GoodName::SMASH_REMIX_2_0_1 => Some((REMIX_2_0_1_TOGGLE_COUNT, REMIX_2_0_1_SRAM_REVISION)),
        GoodName::SMASH_REMIX_2_0_0 => Some((REMIX_2_0_0_TOGGLE_COUNT, REMIX_2_0_0_SRAM_REVISION)),
        GoodName::SMASH_REMIX_1_5_2 => Some((REMIX_1_5_2_TOGGLE_COUNT, REMIX_1_5_2_SRAM_REVISION)),
        _ => None,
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
    rom_patches: &'a [RomPatch],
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
                "Format v{} / familyVersion {} is outside this library's verified support (v{} / fv{}).",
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

    let recognized_rom = get_recognized_rom_by_good_name(&header.good_name);
    if recognized_rom.is_none() {
        out.add(
            ReplayabilityReasonTier::Unknown,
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
    } else if header.good_name == GoodName::SMASH_REMIX_2_0_0
        || header.good_name == GoodName::SMASH_REMIX_1_5_2
    {
        out.add(
            ReplayabilityReasonTier::Unknown,
            ReplayabilityReasonCode::UnverifiedRomBuild,
            format!(
                "{} replayability has not been verified in the re-simulation harness.",
                header.good_name
            ),
        );
    }

    // --- ROM patches (0x10) ---
    let mut invalid_rom_patch_details: Vec<String> = Vec::new();
    let mut required_patch_details: Vec<String> = Vec::new();
    for patch in view.rom_patches {
        if patch.kind == RomPatchKind::GAME_FIX {
            match patch.fix_number {
                GameFixNumber::CSS_CONTROLLER_SEARCH => {
                    if recognized_rom.is_some() {
                        let expected_hash = if header.good_name == GoodName::SUPER_SMASH_BROS_J {
                            GAME_FIX_0_HASH_VANILLA_JP
                        } else {
                            GAME_FIX_0_HASH_DEFAULT
                        };
                        if patch.hash != expected_hash {
                            invalid_rom_patch_details.push(format!(
                                "fix 0 hash 0x{:016x} != expected 0x{:016x}",
                                patch.hash, expected_hash
                            ));
                        }
                    } else {
                        required_patch_details.push(format!(
                            "fix 0 (hash 0x{:016x}) on unrecognized build",
                            patch.hash
                        ));
                    }
                }
                GameFixNumber::REMIX_CARGO_PICKUP_DAMAGE | GameFixNumber::REMIX_JAPANESE_PARITY
                    if header.good_name == GoodName::SMASH_REMIX_2_0_1 =>
                {
                    let expected_hash =
                        if patch.fix_number == GameFixNumber::REMIX_CARGO_PICKUP_DAMAGE {
                            GAME_FIX_1_HASH_REMIX_2_0_1
                        } else {
                            GAME_FIX_2_HASH_REMIX_2_0_1
                        };
                    if patch.hash == expected_hash {
                        required_patch_details.push(format!(
                            "fix {} (hash 0x{:016x})",
                            patch.fix_number, patch.hash
                        ));
                    } else {
                        invalid_rom_patch_details.push(format!(
                            "fix {} hash 0x{:016x} != expected 0x{:016x}",
                            patch.fix_number, patch.hash, expected_hash
                        ));
                    }
                }
                other_fix => {
                    required_patch_details
                        .push(format!("fix {other_fix} (hash 0x{:016x})", patch.hash));
                }
            }
        } else if patch.kind == RomPatchKind::GAME_OPTION {
            if patch.param.is_empty() {
                required_patch_details.push(format!(
                    "option {:?} (hash 0x{:016x})",
                    patch.id, patch.hash
                ));
            } else {
                required_patch_details.push(format!(
                    "option {:?} param {:?} (hash 0x{:016x})",
                    patch.id, patch.param, patch.hash
                ));
            }
        } else {
            required_patch_details.push(format!(
                "unknown patch kind {} (hash 0x{:016x})",
                patch.kind, patch.hash
            ));
        }
    }
    if !invalid_rom_patch_details.is_empty() {
        out.add(
            ReplayabilityReasonTier::Unsupported,
            ReplayabilityReasonCode::InvalidRomPatch,
            format!(
                "ROM patch hash does not match RMGR spec §4.7: {}.",
                invalid_rom_patch_details.join("; ")
            ),
        );
    }
    if !required_patch_details.is_empty() {
        out.add(
            ReplayabilityReasonTier::Unknown,
            ReplayabilityReasonCode::RequiresRomPatches,
            format!(
                "Replay requires ROM patches that must be applied by the emulator: {}.",
                required_patch_details.join("; ")
            ),
        );
    }

    // --- Emulator & plugin provenance ---
    if !is_rmgk_recorder_client(&header.client_name) {
        out.add(
            ReplayabilityReasonTier::Unknown,
            ReplayabilityReasonCode::UnverifiedEmulatorClient,
            format!(
                "Client \"{}\" is not a verified RMG-K recorder version string.",
                header.client_name
            ),
        );
    }

    if let Some(rsp) = session_settings
        .and_then(|ss| ss.rsp_plugin.as_deref())
        .map(trim_ascii)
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
                "Matches with CPU ports have not been verified in the re-simulation harness.",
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
            ReplayabilityReasonTier::Unknown,
            ReplayabilityReasonCode::NonRawInputs,
            format!(
                "smash64 familyVersion {} records processed fighter input instead of raw controller input.",
                header.family_version
            ),
        );
    }

    if !view.has_pause_data {
        out.add(
            ReplayabilityReasonTier::Unknown,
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
                    ReplayabilityReasonTier::Unknown,
                    ReplayabilityReasonCode::RandomizedInterrupts,
                    "SessionSettings.randomize_interrupt was enabled (RMG-K offline default); matches often reproduce when replayed with 0, but deterministic timing is not guaranteed.",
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
            "Non-frame-0 SaveData changes have not been verified in the re-simulation harness.",
        );
    }

    if let Some(ss) = session_settings {
        if ss.save_source == Some(SaveSource::EMULATOR_STATE) {
            out.add(
                ReplayabilityReasonTier::Unknown,
                ReplayabilityReasonCode::EmulatorStateSaveSource,
                "Save memory came from an emulator state (savestate or late join) and has not been verified.",
            );
        } else {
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
            "Non-frame-0 cheat changes have not been verified in the re-simulation harness.",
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
            "Matches with items enabled have not been broadly verified in the re-simulation harness.",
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
            "Team battles have not been verified in the re-simulation harness.",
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
                "Handicap mode {:?} has not been verified in the re-simulation harness.",
                ms.handicap_mode
            ),
        );
    }

    // Verified game_type is per ROM: Timed Stock (3) on Smash Remix 2.0.1
    // (and expected on 2.0.0 / 1.5.2), Stock (2) on vanilla NTSC-J / NTSC-NA.
    if remix_build_spec(&header.good_name).is_some() {
        if ms.game_type != GAME_TYPE_TIMED_STOCK {
            let msg = if header.good_name == GoodName::SMASH_REMIX_2_0_1 {
                format!(
                    "Only Timed Stock (game_type 3) is verified on Smash Remix 2.0.1 (found game_type {}).",
                    ms.game_type
                )
            } else {
                format!(
                    "{} expects Timed Stock (game_type 3), found game_type {}.",
                    header.good_name, ms.game_type
                )
            };
            out.add(
                ReplayabilityReasonTier::Unknown,
                ReplayabilityReasonCode::UnverifiedGameType,
                msg,
            );
        }
    } else if header.good_name == GoodName::SUPER_SMASH_BROS_J
        || header.good_name == GoodName::SUPER_SMASH_BROS_U
    {
        if ms.game_type != GAME_TYPE_STOCK {
            out.add(
                ReplayabilityReasonTier::Unknown,
                ReplayabilityReasonCode::UnverifiedGameType,
                format!(
                    "Only Stock (game_type 2) is verified on vanilla Smash 64 (found game_type {}).",
                    ms.game_type
                ),
            );
        }
    } else if ms.game_type != GAME_TYPE_STOCK && ms.game_type != GAME_TYPE_TIMED_STOCK {
        out.add(
            ReplayabilityReasonTier::Unknown,
            ReplayabilityReasonCode::UnverifiedGameType,
            format!(
                "Game type {} has not been verified in the re-simulation harness.",
                ms.game_type
            ),
        );
    }

    if ms.damage_ratio != DEFAULT_DAMAGE_RATIO {
        out.add(
            ReplayabilityReasonTier::Unknown,
            ReplayabilityReasonCode::UnverifiedDamageRatio,
            format!(
                "Only default 100% damage_ratio is verified (found {}%).",
                ms.damage_ratio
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
                    "Non-zero backup_error_flags (0x{flags:02x}) has not been verified in the re-simulation harness."
                ),
            );
        }
    }

    // Smash Remix specific checks (2.0.1, 2.0.0, 1.5.2)
    if let Some((expected_toggle_count, expected_sram_revision)) =
        remix_build_spec(&header.good_name)
    {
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
                    Some(toggles) if toggles.len() != expected_toggle_count => {
                        out.add(
                            ReplayabilityReasonTier::Unsupported,
                            ReplayabilityReasonCode::MalformedRemixSettings,
                            format!(
                                "RemixSettings toggles table has {} elements (expected {}).",
                                toggles.len(),
                                expected_toggle_count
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
                            || mode_globals[0] != expected_sram_revision =>
                    {
                        out.add(
                            ReplayabilityReasonTier::Unsupported,
                            ReplayabilityReasonCode::MalformedRemixSettings,
                            format!(
                                "RemixSettings mode_globals size or SRAM revision does not match {}.",
                                header.good_name
                            ),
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
                                "Smash Remix mode vs_mode_flag={} has not been verified in the re-simulation harness.",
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
                            "Non-default Remix CSS debug menu overrides have not been verified in the re-simulation harness.",
                        );
                    }
                }
            }
        }

        let single_button_toggle_idx = match header.good_name.as_str() {
            GoodName::SMASH_REMIX_2_0_1 => Some(REMIX_2_0_1_TOGGLE_INDEX.single_button_mode),
            // SmashRemix2.0.0 omits BlastZone GFX (31) and Japanese Stun/Sleep (36),
            // shifting Single Button Mode from index 59 to 57 (spec §8.8).
            GoodName::SMASH_REMIX_2_0_0 => Some(57),
            _ => None,
        };
        let single_button_mode = ms
            .gameplay_settings
            .is_some_and(|g| g.single_button_mode != 0)
            || single_button_toggle_idx.is_some_and(|idx| {
                view.remix_settings
                    .and_then(|rs| rs.toggles.as_deref())
                    .and_then(|toggles| toggles.get(idx))
                    .copied()
                    .unwrap_or(0)
                    != 0
            });
        if single_button_mode {
            out.add(
                ReplayabilityReasonTier::Unknown,
                ReplayabilityReasonCode::UnverifiedRemixInputRewrite,
                "Smash Remix Single Button Mode rewrites raw inputs and has not been verified in the re-simulation harness.",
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

/// Assesses whether a parsed [`MatchMetadata`] can be loaded back into an
/// emulator for exact playback without decompressing the full frame stream.
///
/// Always returns `complete: false`. Runs every header, session, seed,
/// settings, cheat, save, ROM patch, and Remix check available before frame `0`, but
/// cannot verify frame/countdown/pause contiguity, detect missing countdowns
/// or unseated pauses, or see non-frame-0 `CheatCode`/`SaveData` events. Call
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
        rom_patches: &metadata.rom_patches,
        match_settings: metadata.match_settings.as_ref(),
        remix_settings: metadata.remix_settings.as_ref(),
        has_remix_settings: metadata.has_remix_settings,
        has_pause_data: metadata.has_pause_data,
    };
    check_metadata(&view, &mut out);
    out.finish(false, metadata.rom_patches.clone())
}

/// Assesses whether a fully parsed [`Replay`] can be loaded back into an
/// emulator for exact playback, returning a three-tier verdict
/// ([`ReplayabilityStatus::Replayable`], [`ReplayabilityStatus::Unsupported`],
/// or [`ReplayabilityStatus::Unknown`]) with `complete: true` and every reason
/// that contributed to it.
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
        rom_patches: &replay.rom_patches,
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

    let mut has_unverified_pause_port = false;
    let mut validate_pauses = || -> bool {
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
            if span.pausing_port > 3 {
                return false;
            }
            if replay.match_start.slot_type[usize::from(span.pausing_port)] != SlotType::Human {
                has_unverified_pause_port = true;
            }
            prev_after = Some(span.after_frame);
            if span.frames.is_empty() {
                return false;
            }
            for (i, pf) in span.frames.iter().enumerate() {
                if pf.frame != span.after_frame
                    || usize::try_from(pf.pause_index).ok() != Some(i)
                    || pf.pausing_port != span.pausing_port
                {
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
        if countdown_frames.is_empty() {
            out.add(
                ReplayabilityReasonTier::Unknown,
                ReplayabilityReasonCode::MissingCountdownFrames,
                "Replay has no pre-match countdown frames (may have started mid-match or from a converter that omits countdown).",
            );
        }
        let expected_len = usize::try_from(final_frame)
            .ok()
            .and_then(|n| n.checked_add(1));
        let countdown_valid = validate_countdown();
        let pauses_valid = validate_pauses();
        let mut valid_stream =
            expected_len == Some(frames.len()) && countdown_valid && pauses_valid;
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
        if has_unverified_pause_port {
            out.add(
                ReplayabilityReasonTier::Unknown,
                ReplayabilityReasonCode::UnverifiedPausePort,
                "A pause was initiated by an unseated or CPU port, which can diverge on replay.",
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

    out.finish(true, replay.rom_patches.clone())
}
