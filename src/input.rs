//! Controller input representation and raw-to-processed derivation.

use crate::constants::{BACKUP_ERROR_HALF_STICK_RANGE, ButtonBit, SMASH_64_FAMILY};
use crate::types::{InputFrame, Replay};

/// Which representation an `InputFrame` holds (`docs/RMGR_SPEC.md` §4.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum InputKind {
    /// Raw controller device state (`gSYControllerDevices`).
    Raw,
    /// Processed fighter input (`FTStruct->input.pl`): `R` expands to `A|Z`, stick axes
    /// are clamped to `[-80, 80]` (and halved under the half-stick flag), and CPU ports
    /// carry AI output.
    Processed,
}

/// Controller button bitmask and stick axes as recorded in `InputFrame` or returned
/// by [`derive_processed_input`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ControllerInput {
    pub buttons: u16,
    pub stick_x: i8,
    pub stick_y: i8,
}

impl From<&InputFrame> for ControllerInput {
    fn from(input: &InputFrame) -> Self {
        Self {
            buttons: input.buttons,
            stick_x: input.stick_x,
            stick_y: input.stick_y,
        }
    }
}

impl From<InputFrame> for ControllerInput {
    fn from(input: InputFrame) -> Self {
        Self::from(&input)
    }
}

/// Returns which input representation the `InputFrame`s at `frame` hold in `replay`.
///
/// `frame` uses the `InputFrame.frame` numbering (negative = pre-match countdown).
/// - Non-`smash64` files: [`InputKind::Raw`].
/// - `smash64` `family_version >= 6`: [`InputKind::Raw`] on every frame.
/// - `smash64` `family_version` `4..=5`: [`InputKind::Raw`] for `frame <= 0`,
///   [`InputKind::Processed`] for `frame >= 1`.
/// - `smash64` `family_version <= 3` (including legacy container v5 files):
///   [`InputKind::Processed`] on every frame.
#[must_use]
pub fn input_kind(replay: &Replay, frame: i32) -> InputKind {
    if replay.header.game_family != SMASH_64_FAMILY {
        return InputKind::Raw;
    }
    let fv = replay.header.family_version;
    if fv >= 6 {
        InputKind::Raw
    } else if fv >= 4 {
        if frame <= 0 {
            InputKind::Raw
        } else {
            InputKind::Processed
        }
    } else {
        InputKind::Processed
    }
}

const fn clamp_stick(value: i8) -> i8 {
    if value < -80 {
        -80
    } else if value > 80 {
        80
    } else {
        value
    }
}

/// Derives the game's processed input for a human fighter from a raw `InputFrame`
/// value, matching `ftMainProcUpdateInterrupt` (`docs/RMGR_SPEC.md` §4.2):
/// 1. If `R` (`0x0010`) is held, `A | Z` (`0x8000 | 0x2000`) are also set.
/// 2. Each stick axis is clamped to `[-80, 80]`.
/// 3. If `backup_error_flags & BACKUP_ERROR_HALF_STICK_RANGE` (`0x02`) is set,
///    each clamped axis is halved with truncation toward zero.
///
/// Valid only when the port's Smash Remix `DpadControl` and `DpadFunctions` settings
/// are both `0`. Does not model control-locked frames or hitlag tap/release accumulation.
#[must_use]
pub const fn derive_processed_input(
    raw: ControllerInput,
    backup_error_flags: u8,
) -> ControllerInput {
    let mut buttons = raw.buttons;
    if (buttons & ButtonBit::R) != 0 {
        buttons |= ButtonBit::A | ButtonBit::Z;
    }
    let mut stick_x = clamp_stick(raw.stick_x);
    let mut stick_y = clamp_stick(raw.stick_y);
    if (backup_error_flags & BACKUP_ERROR_HALF_STICK_RANGE) != 0 {
        stick_x /= 2;
        stick_y /= 2;
    }
    ControllerInput {
        buttons,
        stick_x,
        stick_y,
    }
}
