#![forbid(unsafe_code)]
//! Reader, editor, query utilities, and writer for RMG-K `.rmgr` replay files.
//!
//! Supports reading container format versions 5, 6, and 7 (`file_id`), and reading/writing
//! `smash64` extension events through `family_version` 7 (including raw inputs, held items
//! with `holder_port`, 81-byte `SessionSettings`, 100-byte `MatchSettings`, `SaveData`,
//! `CheatCode`, `RomPatch`, `PauseFrame`, and `RemixSettings`).
//!
//! # Example
//!
//! ```
//! use rmgr::{
//!     ButtonBit, ControllerInput, MatchStart, SlotType, derive_processed_input, generate_file_id,
//!     parse_replay, serialize_replay, SerializableReplay, MatchEnd, GameEndReason,
//! };
//!
//! let mut replay = SerializableReplay::default();
//! replay.good_name = "SomeCoreGame".to_string();
//! replay.client_name = "RMG-K v0.9.16".to_string();
//! replay.file_id = Some(generate_file_id()?);
//! replay.match_start = MatchStart {
//!     player_names: ["Alice".into(), "".into(), "".into(), "".into()],
//!     slot_type: [SlotType::Human, SlotType::Empty, SlotType::Empty, SlotType::Empty],
//! };
//! replay.match_end = MatchEnd {
//!     final_frame: 0,
//!     end_reason: GameEndReason::Normal,
//! };
//!
//! let bytes = serialize_replay(&replay)?;
//! let parsed = parse_replay(&bytes)?;
//! assert_eq!(parsed.header.version, 7);
//! assert_eq!(parsed.match_start.player_names[0], "Alice");
//!
//! let processed = derive_processed_input(
//!     ControllerInput { buttons: ButtonBit::R, stick_x: 100, stick_y: -100 },
//!     0,
//! );
//! assert_eq!(processed.buttons, ButtonBit::R | ButtonBit::A | ButtonBit::Z);
//! assert_eq!((processed.stick_x, processed.stick_y), (80, -80));
//! # Ok::<(), rmgr::ReplayError>(())
//! ```

mod binary;
pub mod compression;
pub mod constants;
pub mod error;
pub mod file_id;
pub mod input;
pub mod lookups;
pub mod parse;
pub mod query;
pub mod remix_settings;
pub mod replayability;
pub mod serialize;
pub mod types;

pub use crate::compression::{deflate, inflate};
pub use crate::constants::*;
pub use crate::error::ReplayError;
pub use crate::file_id::{format_file_id, generate_file_id, parse_file_id, FileId, FILE_ID_WIDTH};
pub use crate::input::{derive_processed_input, input_kind, ControllerInput, InputKind};
pub use crate::lookups::*;
pub use crate::parse::{
    parse_header, parse_header_from_reader, parse_match_metadata, parse_match_metadata_from_reader,
    parse_replay, parse_replay_from_reader,
};
pub use crate::query::{
    get_all_frames, get_frame, get_pause_after_frame, get_pause_frames, get_port_color,
    get_port_timeline, get_save_data, get_seated_ports, is_item_held, PortFrame,
};
pub use crate::remix_settings::{
    get_remix_201_toggle, get_remix_css_debug_menu, get_remix_css_debug_menu_value,
    get_remix_mode_globals, Remix201ToggleIndex, Remix201ToggleKey, RemixToggleSource,
    REMIX_1_5_2_SRAM_REVISION, REMIX_1_5_2_TOGGLE_COUNT, REMIX_2_0_0_SRAM_REVISION,
    REMIX_2_0_0_TOGGLE_COUNT, REMIX_2_0_1_SRAM_REVISION, REMIX_2_0_1_TOGGLE_COUNT,
    REMIX_2_0_1_TOGGLE_INDEX,
};
pub use crate::replayability::{
    assess_emulator_replayability, assess_metadata_replayability, ReplayabilityReason,
    ReplayabilityReasonCode, ReplayabilityReasonTier, ReplayabilityReport, ReplayabilityStatus,
};
pub use crate::serialize::serialize_replay;
pub use crate::types::*;
