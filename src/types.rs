//! Data types mirroring the `.rmgr` binary format specification.

use crate::constants::SMASH_64_FAMILY;
use crate::error::ReplayError;
use crate::file_id::FileId;
use crate::input::InputKind;

/// N64 controller port, 0-indexed (`0..=3`).
pub type PortIndex = u8;

/// Number of controller ports on an N64 console.
pub const PORT_COUNT: usize = 4;

/// Per-port `[P1, P2, P3, P4]` array used by `RemixCssDebugMenu` and `RemixModeGlobals`.
pub type PortValues = [u32; PORT_COUNT];

/// Slot type for a controller port in `MatchStart`.
///
/// Wire values: `0` human, `1` CPU, `2` empty.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
#[repr(u8)]
pub enum SlotType {
    /// Human player.
    Human = 0,
    /// CPU-controlled player.
    Cpu = 1,
    /// Unseated/empty port.
    #[default]
    Empty = 2,
}

impl SlotType {
    /// Decodes a wire byte into a [`SlotType`].
    pub fn from_wire(wire: u8) -> Result<Self, ReplayError> {
        match wire {
            0 => Ok(Self::Human),
            1 => Ok(Self::Cpu),
            2 => Ok(Self::Empty),
            _ => Err(ReplayError::MalformedStream(format!(
                "unknown slot_type wire value: {wire}"
            ))),
        }
    }

    /// Encodes this [`SlotType`] to its wire byte.
    #[must_use]
    pub const fn to_wire(self) -> u8 {
        self as u8
    }
}

/// Match end reason in `MatchEnd`.
///
/// Wire values: `0` aborted, `1` normal end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
#[repr(u8)]
pub enum GameEndReason {
    /// Match reset, exited early, or emulator stopped before a normal end.
    #[default]
    Aborted = 0,
    /// Normal match end.
    Normal = 1,
}

impl GameEndReason {
    /// Decodes a wire byte into a [`GameEndReason`].
    #[must_use]
    pub const fn from_wire(wire: u8) -> Self {
        if wire == 1 {
            Self::Normal
        } else {
            Self::Aborted
        }
    }

    /// Encodes this [`GameEndReason`] to its wire byte.
    #[must_use]
    pub const fn to_wire(self) -> u8 {
        self as u8
    }
}

/// Handicap mode in `MatchSettings`.
///
/// Wire values: `0` off, `1` on, `2` auto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
#[repr(u8)]
pub enum HandicapMode {
    /// Handicap disabled.
    #[default]
    Off = 0,
    /// Manual per-port handicap values enabled.
    On = 1,
    /// Auto-handicap enabled.
    Auto = 2,
}

impl HandicapMode {
    /// Decodes a wire byte into a [`HandicapMode`].
    #[must_use]
    pub const fn from_wire(wire: u8) -> Self {
        match wire {
            1 => Self::On,
            2 => Self::Auto,
            _ => Self::Off,
        }
    }

    /// Encodes this [`HandicapMode`] to its wire byte.
    #[must_use]
    pub const fn to_wire(self) -> u8 {
        self as u8
    }
}

/// Core event (`0x02`), always present regardless of `ReplayHeader.game_family`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MatchStart {
    /// Player display names per port (`0..4`) from netplay room metadata; empty strings for offline/unnamed ports.
    pub player_names: [String; PORT_COUNT],
    /// Slot type per port (`0..4`).
    pub slot_type: [SlotType; PORT_COUNT],
}

/// Core event (`0x0A`). Emulator session settings resolved by the core.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SessionSettings {
    /// Effective CP0 `Count` cycles per emulated instruction (`CountPerOp`).
    pub count_per_op: u32,
    /// Effective `CountPerOpDenomPot` overclock exponent (`0..=31`).
    pub count_per_op_denom_pot: u32,
    /// Effective SI DMA duration.
    pub si_dma_duration: i32,
    /// `true` if the 4MB Expansion Pak (8MB RDRAM) was installed.
    pub expansion_pak: bool,
    /// ROM save type as numbered by mupen64plus-core (`0` EEPROM 4K, `1` EEPROM 16K, `2` SRAM, `3` FlashRAM, `4` Controller Pak, `5` none).
    pub save_type: u8,
    /// `true` if random `0..=63` cycle PI/SI interrupt jitter was enabled.
    pub randomize_interrupt: bool,
    /// Provenance of cartridge save memory when `SaveData` (`0x0E`) is declared in `EventPayloads`.
    pub save_source: Option<u8>,
    /// Legacy byte `0x0F` meaning (`saveLoadingDisabled`) when `0x0A` was declared without `0x0E`.
    pub legacy_save_loading_disabled: Option<bool>,
    /// Graphics plugin file name (without directory or platform extension), present in 81-byte events.
    pub gfx_plugin: Option<String>,
    /// RSP plugin file name (without directory or platform extension), present in 81-byte events.
    pub rsp_plugin: Option<String>,
    /// Graphics plugin frame buffer emulation flag (`0` off, `1` on, `0xFF` unknown/N/A), present in 81-byte events.
    pub frame_buffer_emulation: Option<u8>,
}

/// Core event (`0x0B`). One GameShark cheat code in effect from `frame` onward.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CheatCode {
    /// First frame this code applies from; `0` at match start.
    pub frame: i32,
    /// Groups codes belonging to one cheat; `0xFFFF` (`CHEAT_INDEX_NONE`) marks no cheats.
    pub cheat_index: u16,
    /// Code address word as handed to the core.
    pub address: u32,
    /// Code value word as handed to the core.
    pub value: u32,
}

/// Reassembled `SaveData` (`0x0E`) group for a single `(frame, kind)` pair.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SaveDataGroup {
    /// First frame these save contents apply from; `0` at match start.
    pub frame: i32,
    /// Save memory kind (`0..=6`, see `SaveDataKind`).
    pub kind: u8,
    /// Reassembled save bytes in cartridge byte order (empty if `total_size == 0`).
    pub data: Vec<u8>,
}

/// Core event (`0x10`). One ROM patch applied in memory before boot (`docs/RMGR_SPEC.md` §4.7).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct RomPatch {
    /// `1` (`RomPatchKind::GAME_FIX`) or `2` (`RomPatchKind::GAME_OPTION`); other values are reserved.
    pub kind: u8,
    /// Fix number for `kind == 1`; `0` for `kind == 2`.
    pub fix_number: u8,
    /// 64-bit FNV-1a hash of the applied patches.
    pub hash: u64,
    /// Option id for `kind == 2` (up to 32 UTF-8 bytes), empty for `kind == 1`.
    pub id: String,
    /// Option choice for `kind == 2` (up to 256 UTF-8 bytes), empty if none or for `kind == 1`.
    pub param: String,
}

/// The 31 Gameplay Settings from Smash Remix's `Toggles.asm` (`MatchSettings` offsets `0x24..=0x42`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct RemixGameplaySettings {
    pub hitstun: u8,
    pub hitlag: u8,
    pub di: u8,
    pub japanese_sounds: u8,
    pub japanese_stun_sleep: u8,
    pub momentum_slide: u8,
    pub shield_stun: u8,
    pub z_cancel: u8,
    pub punish_failed_z_cancel: u8,
    pub improved_ai: u8,
    pub tripping: u8,
    pub rage: u8,
    pub footstool_jumping: u8,
    pub air_dodging: u8,
    pub jab_locking: u8,
    pub edge_c_jumping: u8,
    pub perfect_shielding: u8,
    pub parrying: u8,
    pub spot_dodging: u8,
    pub fast_fall_aerials: u8,
    pub ledge_trumping: u8,
    pub wall_teching: u8,
    pub charge_smashes: u8,
    pub item_containers: u8,
    pub game_speed: u8,
    pub special_zoom: u8,
    pub blastzone_warp: u8,
    pub single_button_mode: u8,
    pub all_items_r_drop_aerial: u8,
    pub move_staling: u8,
    pub stopwatch_item: u8,
}

/// The 8 core Stage Settings from Smash Remix's `Toggles.asm` (`MatchSettings` offsets `0x43..=0x4A`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct RemixStageSettings {
    pub stage_select_layout: u8,
    pub hazard_mode: u8,
    pub whispy_mode: u8,
    pub saffron_pokemon_rate: u8,
    pub pokemon_announcer: u8,
    pub dragon_king_hud: u8,
    pub camera_mode: u8,
    pub yoshi_island_cloud_anims: u8,
}

/// `smash64` extension event (`0x08`). Static match settings.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MatchSettings {
    pub stage_id: u8,
    /// `1` time, `2` stock, `3` both.
    pub game_type: u8,
    /// 0-based stock count (`2` means 3 stocks).
    pub stock_count_setting: u8,
    /// Time limit in minutes (`100` = infinite).
    pub time_limit_minutes: u8,
    /// Damage ratio percentage (`100` = 100%).
    pub damage_ratio: u8,
    /// Item frequency (`0` none .. `5` very high).
    pub item_frequency: u8,
    pub teams_enabled: bool,
    pub handicap_mode: HandicapMode,
    pub character_id: [u8; PORT_COUNT],
    pub costume_id: [u8; PORT_COUNT],
    /// Display color per port (`0` red, `1` blue, `2` yellow, `3` green, `4` grey CPU).
    pub team_color: [u8; PORT_COUNT],
    /// Team ID when `teams_enabled` is true, else port index.
    pub port_team: [u8; PORT_COUNT],
    pub port_handicap: [u8; PORT_COUNT],
    pub port_cpu_level: [u8; PORT_COUNT],
    /// `sSYUtilsRandomSeed` at file open (absent in legacy schema 1/2 files).
    pub rng_seed: Option<i32>,
    /// Smash Remix gameplay settings (absent in legacy schema 1/2 files).
    pub gameplay_settings: Option<RemixGameplaySettings>,
    /// Smash Remix stage settings (absent in legacy schema 1/2 files).
    pub stage_settings: Option<RemixStageSettings>,
    /// Team attack enabled (present from `smash64` family v2).
    pub team_attack: Option<bool>,
    /// `sSYUtilsRandomSeed` captured at switch to VS battle screen `0x16` (family v3+).
    pub scene_seed: Option<i32>,
    /// `true` if `scene_seed` was verified reachable to `rng_seed` (family v3+).
    pub scene_seed_valid: Option<bool>,
    /// Exact LCG draw count from `scene_seed` to `rng_seed` (family v3+).
    pub scene_seed_draws: Option<u16>,
    /// Seed on the frame callback immediately preceding the `0x16` screen switch (family v3+).
    pub scene_seed_prev: Option<i32>,
    /// Smash Remix `Global.frame_counter` captured at the `0x16` switch (family v5+).
    pub scene_frame_counter: Option<u32>,
    /// Per-item enabled bitmask: low 32 bits vanilla, high 32 bits Smash Remix extended (family v5+).
    pub item_toggles: Option<u64>,
    /// Raw `gSCManagerBackupData.error_flags` byte (family v6+).
    pub backup_error_flags: Option<u8>,
}

/// Core event (`0x03`). Controller input for one port on one frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct InputFrame {
    pub frame: i32,
    pub port: PortIndex,
    pub buttons: u16,
    pub stick_x: i8,
    pub stick_y: i8,
}

/// `smash64` extension event (`0x04`). Post-physics fighter state for one port on one frame.
#[derive(Debug, Clone, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct StateFrame {
    pub frame: i32,
    pub port: PortIndex,
    pub character_id: u8,
    pub action_state_id: u16,
    pub position_x: f32,
    pub position_y: f32,
    /// `1` = facing right, `-1` = facing left.
    pub facing_direction: i32,
    pub velocity_x: f32,
    pub velocity_y: f32,
    pub damage_percent: u32,
    /// 0-based; negative once eliminated.
    pub stocks_remaining: i8,
    pub jumps_remaining: u8,
    pub grounded: bool,
    pub hurtbox_state: u8,
    pub hitstun_counter: u16,
    pub action_frame_counter: u32,
    pub combo_hit_count: u32,
    pub combo_damage: u32,
    pub scale_x: Option<f32>,
    pub scale_y: Option<f32>,
    pub character_specific: Option<i32>,
    pub shield_health: Option<i32>,
    pub special_hit_status: Option<u8>,
    pub knockback_resist: Option<f32>,
}

/// One seated port's frame data for a single frame.
#[derive(Debug, Clone, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct FramePortData {
    pub input: InputFrame,
    pub state: Option<StateFrame>,
}

/// `smash64` extension event (`0x06`). One live Item or Weapon object on a frame.
#[derive(Debug, Clone, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ItemUpdate {
    pub frame: i32,
    pub object_address: u32,
    /// `4` = Item, `5` = Weapon.
    pub link_id: u8,
    /// `ITKind` (`link_id == 4`) or `WPKind` (`link_id == 5`).
    pub kind: i32,
    pub position_x: f32,
    pub position_y: f32,
    pub position_z: f32,
    pub scale_x: Option<f32>,
    pub scale_y: Option<f32>,
    /// Holder port `0..=3` if carried by a fighter, `0xFF` (`ITEM_NOT_HELD`) if not held, or `None` for pre-fv7 files.
    pub holder_port: Option<u8>,
}

/// One recorded frame (ongoing `frame >= 0` or pre-match countdown `frame < 0`).
#[derive(Debug, Clone, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Frame {
    pub frame: i32,
    pub ports: [Option<FramePortData>; PORT_COUNT],
    pub items: Vec<ItemUpdate>,
    pub hazard_flags: u8,
    pub rng_seed: Option<i32>,
}

impl Frame {
    /// Returns the frame data for `port` (`0..=3`), or `None` if not seated or out of range.
    #[must_use]
    pub fn port(&self, port: PortIndex) -> Option<&FramePortData> {
        self.ports.get(usize::from(port)).and_then(|p| p.as_ref())
    }
}

/// `smash64` extension event (`0x0D`). Raw controller input for one port during a paused frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PauseFrame {
    /// Last ongoing `frame >= 0` before the pause began.
    pub frame: i32,
    /// 0-based frame counter within this pause span.
    pub pause_index: u32,
    /// Controller port (`0..=3`).
    pub port: PortIndex,
    pub buttons: u16,
    pub stick_x: i8,
    pub stick_y: i8,
    /// Port (`0..=3`) that initiated and controls this pause.
    pub pausing_port: PortIndex,
}

/// One paused emulated frame grouping all recorded ports' `PauseFrame` events.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PausedFrame {
    pub frame: i32,
    pub pause_index: u32,
    pub pausing_port: PortIndex,
    pub ports: [Option<PauseFrame>; PORT_COUNT],
}

/// One contiguous pause span immediately following ongoing frame `after_frame`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct PauseSpan {
    pub after_frame: i32,
    pub pausing_port: PortIndex,
    pub frames: Vec<PausedFrame>,
}

/// Reassembled `RemixSettings` (`0x0F`, `smash64` family v5+).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct RemixSettingsData {
    /// Five saved `Toggles.asm` lists (`kind 0`, 531 elements on `SmashRemix2.0.1`), or `None` when missing/malformed/`totalCount == 0`.
    pub toggles: Option<Vec<u32>>,
    pub toggles_capture_source: Option<u8>,
    /// VS CSS debug menu per-port overrides (`kind 1`, 76 elements in `item * 4 + port` order).
    pub css_debug_menu: Option<Vec<u32>>,
    pub css_debug_menu_capture_source: Option<u8>,
    /// Scalar Remix mode and match globals (`kind 2`, 22 elements; index `0` is `sram_revision`).
    pub mode_globals: Option<Vec<u32>>,
    pub mode_globals_capture_source: Option<u8>,
    /// Known kinds (`0`, `1`, `2`) whose chunk groups failed validation, sorted ascending.
    pub malformed_kinds: Vec<u8>,
}

/// Typed view over `RemixSettings` `kind 1` (19 VS CSS debug menu per-port override arrays).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct RemixCssDebugMenu {
    pub shield: PortValues,
    pub player_tag: PortValues,
    pub visibility: PortValues,
    pub skeleton: PortValues,
    pub model_display: PortValues,
    pub input_display: PortValues,
    pub size: PortValues,
    pub stock_mode: PortValues,
    pub knockback: PortValues,
    pub input_delay: PortValues,
    pub handicap: PortValues,
    pub start_with: PortValues,
    pub taunt_item: PortValues,
    pub taunt_button: PortValues,
    pub kirby_hat: PortValues,
    pub dpad_functions: PortValues,
    pub dpad_control: PortValues,
    pub damage: PortValues,
    pub poison_dmg: PortValues,
}

/// Typed view over `RemixSettings` `kind 2` (22 scalar Remix mode and match globals).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct RemixModeGlobals {
    pub sram_revision: u32,
    pub vs_mode_flag: u32,
    pub twelve_cb_flag: u32,
    pub koth_time: u32,
    pub koth_teams: u32,
    /// Raw `Stamina.TOTAL_HP` (`HP - 1`, 0-based).
    pub stamina_total_hp: u32,
    /// Human-readable Stamina HP (`stamina_total_hp + 1`).
    pub stamina_hp: u32,
    pub stock_mode_stock_count: PortValues,
    pub stock_mode_previous_stock_count: PortValues,
    pub tag_team_stocks: u32,
    pub smashketball_type: u32,
    pub smashketball_spawn_golden: u32,
    pub smashketball_winning_score: u32,
    pub tug_of_war_stocks: u32,
    pub tug_of_war_teams: u32,
    pub tug_of_war_is_1v1: u32,
    pub is_salty_runback: u32,
}

/// Core event (`0x05`), written once at the end of the match.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MatchEnd {
    pub final_frame: i32,
    pub end_reason: GameEndReason,
}

/// `smash64` extension event (`0x09`), written immediately after `MatchEnd`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MatchResult {
    /// Final stocks remaining per port (`0..4`); `-1` for eliminated or unseated ports.
    pub placements: [i8; PORT_COUNT],
}

/// Parsed `.rmgr` file header (108 bytes in v5, 136 in v6, 152 in v7).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ReplayHeader {
    pub version: u8,
    pub file_id: Option<FileId>,
    pub family_version: u16,
    pub game_family: String,
    pub good_name: String,
    pub client_name: String,
    pub recorder_schema_version: Option<u32>,
    pub recorded_at_epoch_millis: u64,
    pub uncompressed_length: u32,
    pub compressed_length: u32,
}

/// Header and match preamble parsed before the first frame event.
///
/// Returned by [`crate::parse::parse_match_metadata`] and
/// [`crate::parse::parse_match_metadata_from_reader`], which stop decompressing as
/// soon as frame events begin so large replay directories can be indexed quickly.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MatchMetadata {
    pub header: ReplayHeader,
    pub match_start: MatchStart,
    pub session_settings: Option<SessionSettings>,
    pub cheat_codes: Vec<CheatCode>,
    pub has_cheat_code_data: bool,
    pub save_data: Vec<SaveDataGroup>,
    pub has_save_data: bool,
    pub malformed_save_data_kinds: Vec<u8>,
    #[cfg_attr(feature = "serde", serde(default))]
    pub rom_patches: Vec<RomPatch>,
    #[cfg_attr(feature = "serde", serde(default))]
    pub has_rom_patch_data: bool,
    pub match_settings: Option<MatchSettings>,
    pub remix_settings: Option<RemixSettingsData>,
    pub has_remix_settings: bool,
    pub has_pause_data: bool,
    pub has_item_holder_data: bool,
}

/// A fully parsed `.rmgr` replay file.
#[derive(Debug, Clone, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Replay {
    pub header: ReplayHeader,
    pub match_start: MatchStart,
    pub session_settings: Option<SessionSettings>,
    pub cheat_codes: Vec<CheatCode>,
    pub has_cheat_code_data: bool,
    pub save_data: Vec<SaveDataGroup>,
    pub has_save_data: bool,
    pub malformed_save_data_kinds: Vec<u8>,
    #[cfg_attr(feature = "serde", serde(default))]
    pub rom_patches: Vec<RomPatch>,
    #[cfg_attr(feature = "serde", serde(default))]
    pub has_rom_patch_data: bool,
    pub match_settings: Option<MatchSettings>,
    pub remix_settings: Option<RemixSettingsData>,
    pub has_remix_settings: bool,
    pub frames: Vec<Frame>,
    pub countdown_frames: Vec<Frame>,
    pub pauses: Vec<PauseSpan>,
    pub has_pause_data: bool,
    pub has_item_holder_data: bool,
    pub match_end: MatchEnd,
    pub match_result: Option<MatchResult>,
}

impl Replay {
    /// Converts this parsed [`Replay`] into a [`SerializableReplay`] for editing and re-saving,
    /// preserving `file_id`, `input_kind` (when `family_version >= 6`), and capability flags.
    #[must_use]
    pub fn to_serializable(&self) -> SerializableReplay {
        self.clone().into_serializable()
    }

    /// Consumes this parsed [`Replay`] and converts it into a [`SerializableReplay`].
    #[must_use]
    pub fn into_serializable(self) -> SerializableReplay {
        let input_kind =
            if self.header.game_family == SMASH_64_FAMILY && self.header.family_version >= 6 {
                Some(InputKind::Raw)
            } else {
                None
            };
        SerializableReplay {
            game_family: self.header.game_family,
            good_name: self.header.good_name,
            client_name: self.header.client_name,
            recorded_at_epoch_millis: self.header.recorded_at_epoch_millis,
            file_id: self.header.file_id,
            match_start: self.match_start,
            session_settings: self.session_settings,
            cheat_codes: self.cheat_codes,
            has_cheat_code_data: Some(self.has_cheat_code_data),
            save_data: self.save_data,
            has_save_data: Some(self.has_save_data),
            rom_patches: self.rom_patches,
            has_rom_patch_data: Some(self.has_rom_patch_data),
            match_settings: self.match_settings,
            input_kind,
            remix_settings: self.remix_settings,
            has_remix_settings: Some(self.has_remix_settings),
            frames: self.frames,
            countdown_frames: self.countdown_frames,
            pauses: self.pauses,
            has_pause_data: Some(self.has_pause_data),
            has_item_holder_data: Some(self.has_item_holder_data),
            match_end: self.match_end,
            match_result: self.match_result,
        }
    }
}

/// Replay representation accepted by [`crate::serialize::serialize_replay`].
///
/// Header fields such as container `version`, `family_version`, `uncompressed_length`,
/// and `compressed_length` are computed automatically during serialization.
#[derive(Debug, Clone, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SerializableReplay {
    /// `""` for a core-only file, or `"smash64"` ([`SMASH_64_FAMILY`]).
    pub game_family: String,
    pub good_name: String,
    pub client_name: String,
    pub recorded_at_epoch_millis: u64,
    /// `Some(id)` writes container v7; `None` writes container v6.
    pub file_id: Option<FileId>,
    pub match_start: MatchStart,
    pub session_settings: Option<SessionSettings>,
    pub cheat_codes: Vec<CheatCode>,
    pub has_cheat_code_data: Option<bool>,
    pub save_data: Vec<SaveDataGroup>,
    pub has_save_data: Option<bool>,
    #[cfg_attr(feature = "serde", serde(default))]
    pub rom_patches: Vec<RomPatch>,
    #[cfg_attr(feature = "serde", serde(default))]
    pub has_rom_patch_data: Option<bool>,
    pub match_settings: Option<MatchSettings>,
    pub input_kind: Option<InputKind>,
    pub remix_settings: Option<RemixSettingsData>,
    pub has_remix_settings: Option<bool>,
    pub frames: Vec<Frame>,
    pub countdown_frames: Vec<Frame>,
    pub pauses: Vec<PauseSpan>,
    pub has_pause_data: Option<bool>,
    pub has_item_holder_data: Option<bool>,
    pub match_end: MatchEnd,
    pub match_result: Option<MatchResult>,
}
