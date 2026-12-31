//! Wire-format constants, event codes, payload sizes, and bitmasks.

/// ASCII magic bytes at offset `0x00` of every `.rmgr` file.
pub const MAGIC: &[u8; 4] = b"RMGR";

/// Current container format version written by `serialize_replay` by default.
pub const FORMAT_VERSION: u8 = 7;

/// Previous container format version (no `file_id`), written when `file_id` is `None`.
pub const V6_FORMAT_VERSION: u8 = 6;

/// Oldest container format version accepted by `parse_replay` and `parse_header`.
pub const MIN_READABLE_FORMAT_VERSION: u8 = 5;

/// Fixed size of the v6 file header, in bytes.
pub const HEADER_SIZE: usize = 136;

/// Alias for [`HEADER_SIZE`] (v6 header size in bytes).
pub const V6_HEADER_SIZE: usize = 136;

/// Fixed size of the v7 file header (v6 header plus 16-byte `file_id`), in bytes.
pub const V7_HEADER_SIZE: usize = 152;

/// Fixed size of the legacy v5 file header, in bytes.
pub const V5_HEADER_SIZE: usize = 108;

/// Fixed width of the header's `good_name` field, in bytes.
pub const GOOD_NAME_WIDTH: usize = 64;

/// Fixed width of the header's `game_family` field, in bytes.
pub const GAME_FAMILY_WIDTH: usize = 16;

/// Fixed width of the header's `client_name` field, in bytes.
pub const CLIENT_NAME_WIDTH: usize = 32;

/// Fixed width of each `MatchStart.player_names` entry, in bytes.
pub const PLAYER_NAME_WIDTH: usize = 32;

/// Fixed width of `SessionSettings.gfx_plugin` and `rsp_plugin`, in bytes.
pub const PLUGIN_ID_WIDTH: usize = 32;

/// `ReplayHeader.game_family` value for Smash Remix / vanilla SSB64 / 19XXTE recordings.
pub const SMASH_64_FAMILY: &str = "smash64";

/// Highest `ReplayHeader.family_version` this crate reads and writes for [`SMASH_64_FAMILY`].
pub const SMASH_64_FAMILY_VERSION: u16 = 7;

/// Event command codes in the decompressed `.rmgr` event stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[repr(u8)]
pub enum EventCode {
    /// Self-describing table of `(code, payload_size)` pairs; always the first event.
    EventPayloads = 0x01,
    /// Core: player names and port slot types.
    MatchStart = 0x02,
    /// Core: controller inputs for one port on one frame.
    InputFrame = 0x03,
    /// `smash64`: post-physics fighter state for one port on one frame.
    StateFrame = 0x04,
    /// Core: final frame counter and end reason.
    MatchEnd = 0x05,
    /// `smash64`: one live item or weapon object on a frame.
    ItemUpdate = 0x06,
    /// `smash64`: active stage hazard bitmask on a frame.
    StageHazardUpdate = 0x07,
    /// `smash64`: static match and Remix toggle settings.
    MatchSettings = 0x08,
    /// `smash64`: final stock placements per port.
    MatchResult = 0x09,
    /// Core: emulator settings resolved for the session.
    SessionSettings = 0x0a,
    /// Core: active GameShark cheat code entries.
    CheatCode = 0x0b,
    /// `smash64` (fv3+): RNG seed on first frame and on change.
    RngSeed = 0x0c,
    /// `smash64` (fv4+): 4-port raw controller inputs during pause/unpause frames.
    PauseFrame = 0x0d,
    /// Core: chunked cartridge / Controller Pak save data.
    SaveData = 0x0e,
    /// `smash64` (fv5+): chunked Smash Remix toggles, CSS debug overrides, and mode globals.
    RemixSettings = 0x0f,
    /// Core: in-memory ROM patch applied before boot (`docs/RMGR_SPEC.md` §4.7).
    RomPatch = 0x10,
}

impl EventCode {
    /// Converts a raw command code byte to an [`EventCode`], or `None` if unrecognized.
    #[must_use]
    pub const fn from_wire(code: u8) -> Option<Self> {
        match code {
            0x01 => Some(Self::EventPayloads),
            0x02 => Some(Self::MatchStart),
            0x03 => Some(Self::InputFrame),
            0x04 => Some(Self::StateFrame),
            0x05 => Some(Self::MatchEnd),
            0x06 => Some(Self::ItemUpdate),
            0x07 => Some(Self::StageHazardUpdate),
            0x08 => Some(Self::MatchSettings),
            0x09 => Some(Self::MatchResult),
            0x0a => Some(Self::SessionSettings),
            0x0b => Some(Self::CheatCode),
            0x0c => Some(Self::RngSeed),
            0x0d => Some(Self::PauseFrame),
            0x0e => Some(Self::SaveData),
            0x0f => Some(Self::RemixSettings),
            0x10 => Some(Self::RomPatch),
            _ => None,
        }
    }

    /// Returns the wire byte for this event code.
    #[must_use]
    pub const fn as_u8(self) -> u8 {
        self as u8
    }
}

/// Payload size of `MatchStart` (`0x02`), in bytes.
pub const MATCH_START_SIZE: u16 = 132;
/// Payload size of `InputFrame` (`0x03`), in bytes.
pub const INPUT_FRAME_SIZE: u16 = 9;
/// Full payload size of `StateFrame` (`0x04`), in bytes.
pub const STATE_FRAME_SIZE: u16 = 71;
/// Legacy v5 schema-1 payload size of `StateFrame`, ending after `combo_damage`.
pub const STATE_FRAME_SIZE_SCHEMA_1: usize = 50;
/// Payload size of `MatchEnd` (`0x05`), in bytes.
pub const MATCH_END_SIZE: u16 = 5;
/// Pre-fv7 payload size of `ItemUpdate` (`0x06`), in bytes.
pub const ITEM_UPDATE_SIZE: u16 = 33;
/// Legacy v5 schema-1 payload size of `ItemUpdate`, ending after `position_z`.
pub const ITEM_UPDATE_SIZE_WITHOUT_SCALE: usize = 25;
/// `smash64` fv7 payload size of `ItemUpdate`, appending `holder_port`.
pub const ITEM_UPDATE_SIZE_FAMILY_V7: usize = 34;
/// Payload size of `StageHazardUpdate` (`0x07`), in bytes.
pub const STAGE_HAZARD_UPDATE_SIZE: u16 = 5;
/// Legacy v5 schema-1/2 payload size of `MatchSettings`, ending after `port_cpu_level`.
pub const MATCH_SETTINGS_SIZE_WITHOUT_REMIX_SETTINGS: usize = 32;
/// `MatchSettings` payload size in `smash64` family v1.
pub const MATCH_SETTINGS_SIZE_FAMILY_V1: usize = 75;
/// `MatchSettings` payload size in `smash64` family v2 (adds `team_attack`).
pub const MATCH_SETTINGS_SIZE_FAMILY_V2: usize = 76;
/// `MatchSettings` payload size in `smash64` family v3 (adds `scene_seed*`).
pub const MATCH_SETTINGS_SIZE_FAMILY_V3: usize = 87;
/// `MatchSettings` payload size in `smash64` family v4 (identical to v3).
pub const MATCH_SETTINGS_SIZE_FAMILY_V4: usize = 87;
/// `MatchSettings` payload size in `smash64` family v5 (adds `scene_frame_counter` and `item_toggles`).
pub const MATCH_SETTINGS_SIZE_FAMILY_V5: usize = 99;
/// `MatchSettings` payload size in `smash64` family v6+ (adds `backup_error_flags`).
pub const MATCH_SETTINGS_SIZE_FAMILY_V6: usize = 100;
/// Payload size of `MatchResult` (`0x09`), in bytes.
pub const MATCH_RESULT_SIZE: u16 = 4;
/// Base payload size of `SessionSettings` (`0x0A`), in bytes.
pub const SESSION_SETTINGS_SIZE: usize = 16;
/// Extended payload size of `SessionSettings` in `smash64` family v7 (adds plugin diagnostic fields).
pub const SESSION_SETTINGS_SIZE_FAMILY_V7: usize = 81;
/// Payload size of `CheatCode` (`0x0B`), in bytes.
pub const CHEAT_CODE_SIZE: u16 = 14;
/// Payload size of `RngSeed` (`0x0C`), in bytes.
pub const RNG_SEED_SIZE: u16 = 8;
/// Payload size of `PauseFrame` (`0x0D`), in bytes.
pub const PAUSE_FRAME_SIZE: u16 = 14;
/// Payload size of `SaveData` (`0x0E`), in bytes.
pub const SAVE_DATA_SIZE: u16 = 272;
/// Payload size of `RemixSettings` (`0x0F`), in bytes.
pub const REMIX_SETTINGS_SIZE: u16 = 268;
/// Payload size of `RomPatch` (`0x10`), in bytes (`docs/RMGR_SPEC.md` §4.7).
pub const ROM_PATCH_SIZE: u16 = 300;
/// Fixed width of `RomPatch.id`, in bytes.
pub const ROM_PATCH_ID_WIDTH: usize = 32;
/// Fixed width of `RomPatch.param`, in bytes.
pub const ROM_PATCH_PARAM_WIDTH: usize = 256;

/// `SessionSettings.frame_buffer_emulation` value meaning unknown or not applicable.
pub const FRAME_BUFFER_EMULATION_UNKNOWN: u8 = 0xff;

/// `ItemUpdate.holder_port` sentinel meaning not held by a fighter.
pub const ITEM_NOT_HELD: u8 = 0xff;

/// `MatchSettings.backup_error_flags` bit: random knockback.
pub const BACKUP_ERROR_RANDOM_KNOCKBACK: u8 = 0x01;
/// `MatchSettings.backup_error_flags` bit: halved stick range (`LBBACKUP_ERROR_HALFSTICKRANGE`).
pub const BACKUP_ERROR_HALF_STICK_RANGE: u8 = 0x02;
/// `MatchSettings.backup_error_flags` bit: forces Mario in 1P.
pub const BACKUP_ERROR_FORCE_MARIO_1P: u8 = 0x04;
/// `MatchSettings.backup_error_flags` bit: forces Peach's Castle in VS.
pub const BACKUP_ERROR_FORCE_PEACHS_CASTLE: u8 = 0x08;

/// `CheatCode.cheat_index` sentinel meaning "no cheats from this frame on".
pub const CHEAT_INDEX_NONE: u16 = 0xffff;

/// Byte capacity of one `SaveData` chunk's `data` array.
pub const SAVE_DATA_CHUNK_BYTES: usize = 256;

/// Number of `u32` elements in one `RemixSettings` chunk.
pub const REMIX_SETTINGS_CHUNK_ELEMENTS: usize = 64;

/// `SessionSettings.save_source` provenance constants.
#[derive(Debug, Clone, Copy)]
pub struct SaveSource;

impl SaveSource {
    /// This player's own save files.
    pub const OWN: u8 = 0;
    /// A blank save (or a ROM with no save, `save_type == 5`).
    pub const BLANK: u8 = 1;
    /// A save supplied by the session (e.g. rollback host save).
    pub const SESSION_SUPPLIED: u8 = 2;
    /// An emulator state that replaced save memory (late join / savestate).
    pub const EMULATOR_STATE: u8 = 3;
}

/// `SaveData` memory kind identifiers.
#[derive(Debug, Clone, Copy)]
pub struct SaveDataKind;

impl SaveDataKind {
    /// Cartridge EEPROM.
    pub const EEPROM: u8 = 0;
    /// Cartridge SRAM.
    pub const SRAM: u8 = 1;
    /// Cartridge FlashRAM.
    pub const FLASH_RAM: u8 = 2;
    /// Controller Pak in port 1 (0-indexed port 0).
    pub const CONTROLLER_PAK_1: u8 = 3;
    /// Controller Pak in port 2 (0-indexed port 1).
    pub const CONTROLLER_PAK_2: u8 = 4;
    /// Controller Pak in port 3 (0-indexed port 2).
    pub const CONTROLLER_PAK_3: u8 = 5;
    /// Controller Pak in port 4 (0-indexed port 3).
    pub const CONTROLLER_PAK_4: u8 = 6;
}

/// `RomPatch.kind` values (`docs/RMGR_SPEC.md` §4.7).
#[derive(Debug, Clone, Copy)]
pub struct RomPatchKind;

impl RomPatchKind {
    /// Small emulator game fix.
    pub const GAME_FIX: u8 = 1;
    /// Host-selected game option pack.
    pub const GAME_OPTION: u8 = 2;
}

/// Known `RomPatch.fix_number` values for `kind == RomPatchKind::GAME_FIX` (`docs/RMGR_SPEC.md` §4.7).
#[derive(Debug, Clone, Copy)]
pub struct GameFixNumber;

impl GameFixNumber {
    /// Smash 64 VS CSS controller-search bounds fix (no effect during a match).
    pub const CSS_CONTROLLER_SEARCH: u8 = 0;
    /// Smash Remix 2.0.1 DK/Marina cargo pick-up damage stale-value fix.
    pub const REMIX_CARGO_PICKUP_DAMAGE: u8 = 1;
    /// Smash Remix 2.0.1 Japanese character and Shield Stun: Japanese parity fix.
    pub const REMIX_JAPANESE_PARITY: u8 = 2;
}

/// Spec §4.7 64-bit FNV-1a hash of game fix `0` on all recognized builds except vanilla JP.
pub const GAME_FIX_0_HASH_DEFAULT: u64 = 0x9e71_5e6b_e0cb_a88c;
/// Spec §4.7 64-bit FNV-1a hash of game fix `0` on vanilla JP (`Nintendo All-Star! Dairantou Smash Brothers (J) [!]`).
pub const GAME_FIX_0_HASH_VANILLA_JP: u64 = 0xfeac_955e_ed35_27f7;
/// Spec §4.7 64-bit FNV-1a hash of game fix `1` on `SmashRemix2.0.1`.
pub const GAME_FIX_1_HASH_REMIX_2_0_1: u64 = 0xb88d_4079_c743_78cb;
/// Spec §4.7 64-bit FNV-1a hash of game fix `2` on `SmashRemix2.0.1`.
pub const GAME_FIX_2_HASH_REMIX_2_0_1: u64 = 0x5033_ac26_e99b_921c;

/// `RemixSettings` table kind identifiers.
#[derive(Debug, Clone, Copy)]
pub struct RemixSettingsKind;

impl RemixSettingsKind {
    /// Five saved `Toggles.asm` lists (`block_head_table[0..4]`).
    pub const TOGGLES: u8 = 0;
    /// VS character-select debug menu per-port `u32[4]` override arrays.
    pub const CSS_DEBUG_MENU: u8 = 1;
    /// Scalar Remix mode and match globals (index `0` = `sram_revision`).
    pub const MODE_GLOBALS: u8 = 2;
}

/// `RemixSettings` capture source values.
#[derive(Debug, Clone, Copy)]
pub struct RemixSettingsCaptureSource;

impl RemixSettingsCaptureSource {
    /// Captured at the exact `0x16` VS battle screen switch.
    pub const SCENE_SWITCH: u8 = 0;
    /// Fallback read from live memory at file open (no `0x16` switch seen).
    pub const FILE_OPEN_FALLBACK: u8 = 1;
}

/// Fixed append-only item indices for `RemixSettings` `kind 1` (VS CSS debug menu per-port overrides).
#[derive(Debug, Clone, Copy)]
pub struct RemixCssDebugMenuItem;

impl RemixCssDebugMenuItem {
    pub const SHIELD: usize = 0;
    pub const PLAYER_TAG: usize = 1;
    pub const VISIBILITY: usize = 2;
    pub const SKELETON: usize = 3;
    pub const MODEL_DISPLAY: usize = 4;
    pub const INPUT_DISPLAY: usize = 5;
    pub const SIZE: usize = 6;
    pub const STOCK_MODE: usize = 7;
    pub const KNOCKBACK: usize = 8;
    pub const INPUT_DELAY: usize = 9;
    pub const HANDICAP: usize = 10;
    pub const START_WITH: usize = 11;
    pub const TAUNT_ITEM: usize = 12;
    pub const TAUNT_BUTTON: usize = 13;
    pub const KIRBY_HAT: usize = 14;
    pub const DPAD_FUNCTIONS: usize = 15;
    pub const DPAD_CONTROL: usize = 16;
    pub const DAMAGE: usize = 17;
    pub const POISON_DMG: usize = 18;
}

/// Fixed append-only indices for `RemixSettings` `kind 2` (scalar Remix mode and match globals).
#[derive(Debug, Clone, Copy)]
pub struct RemixModeGlobalIndex;

impl RemixModeGlobalIndex {
    pub const SRAM_REVISION: usize = 0;
    pub const VS_MODE_FLAG: usize = 1;
    pub const TWELVE_CB_FLAG: usize = 2;
    pub const KOTH_TIME: usize = 3;
    pub const KOTH_TEAMS: usize = 4;
    pub const STAMINA_TOTAL_HP: usize = 5;
    pub const STOCK_MODE_STOCK_COUNT_P1: usize = 6;
    pub const STOCK_MODE_STOCK_COUNT_P2: usize = 7;
    pub const STOCK_MODE_STOCK_COUNT_P3: usize = 8;
    pub const STOCK_MODE_STOCK_COUNT_P4: usize = 9;
    pub const STOCK_MODE_PREVIOUS_STOCK_COUNT_P1: usize = 10;
    pub const STOCK_MODE_PREVIOUS_STOCK_COUNT_P2: usize = 11;
    pub const STOCK_MODE_PREVIOUS_STOCK_COUNT_P3: usize = 12;
    pub const STOCK_MODE_PREVIOUS_STOCK_COUNT_P4: usize = 13;
    pub const TAG_TEAM_STOCKS: usize = 14;
    pub const SMASHKETBALL_TYPE: usize = 15;
    pub const SMASHKETBALL_SPAWN_GOLDEN: usize = 16;
    pub const SMASHKETBALL_WINNING_SCORE: usize = 17;
    pub const TUG_OF_WAR_STOCKS: usize = 18;
    pub const TUG_OF_WAR_TEAMS: usize = 19;
    pub const TUG_OF_WAR_IS_1V1: usize = 20;
    pub const IS_SALTY_RUNBACK: usize = 21;
}

/// Controller button bit constants for `InputFrame.buttons` and `PauseFrame.buttons`.
#[derive(Debug, Clone, Copy)]
pub struct ButtonBit;

impl ButtonBit {
    pub const A: u16 = 0x8000;
    pub const B: u16 = 0x4000;
    pub const Z: u16 = 0x2000;
    pub const START: u16 = 0x1000;
    pub const D_UP: u16 = 0x0800;
    pub const D_DOWN: u16 = 0x0400;
    pub const D_LEFT: u16 = 0x0200;
    pub const D_RIGHT: u16 = 0x0100;
    pub const L: u16 = 0x0020;
    pub const R: u16 = 0x0010;
    pub const C_UP: u16 = 0x0008;
    pub const C_DOWN: u16 = 0x0004;
    pub const C_LEFT: u16 = 0x0002;
    pub const C_RIGHT: u16 = 0x0001;
}

/// Returns `true` if every bit in `bits` is set in `buttons`.
#[must_use]
pub const fn has_button(buttons: u16, bits: u16) -> bool {
    (buttons & bits) == bits
}

/// `StageHazardUpdate` (`Frame.hazard_flags`) bit constants.
#[derive(Debug, Clone, Copy)]
pub struct HazardFlag;

impl HazardFlag {
    /// Whispy Woods is currently blowing (Dream Land only).
    pub const WHISPY_BLOWING: u8 = 0x01;
    /// Wind direction: unset = blowing left, set = blowing right.
    /// Only meaningful when [`HazardFlag::WHISPY_BLOWING`] is also set.
    pub const WHISPY_BLOWING_RIGHT: u8 = 0x02;
}

/// Returns `true` if every bit in `bits` is set in `hazard_flags`.
#[must_use]
pub const fn has_hazard_flag(hazard_flags: u8, bits: u8) -> bool {
    (hazard_flags & bits) == bits
}
