mod common;

use rmgr::constants::{ButtonBit, BACKUP_ERROR_HALF_STICK_RANGE};
use rmgr::input::{derive_processed_input, input_kind, ControllerInput, InputKind};
use rmgr::{parse_replay, serialize_replay};

use common::{make_core_only_replay, make_replay};

fn replay_with_fv(family_version: u16) -> rmgr::Replay {
    let mut replay = parse_replay(&serialize_replay(&make_replay()).unwrap()).unwrap();
    replay.header.family_version = family_version;
    replay
}

#[test]
fn input_kind_follows_spec_across_family_versions() {
    for fv in [6u16, 7, 8] {
        let replay = replay_with_fv(fv);
        for frame in [-300, -1, 0, 1, 5000] {
            assert_eq!(input_kind(&replay, frame), InputKind::Raw);
        }
    }

    for fv in [4u16, 5] {
        let replay = replay_with_fv(fv);
        assert_eq!(input_kind(&replay, -10), InputKind::Raw);
        assert_eq!(input_kind(&replay, -1), InputKind::Raw);
        assert_eq!(input_kind(&replay, 0), InputKind::Raw);
        assert_eq!(input_kind(&replay, 1), InputKind::Processed);
        assert_eq!(input_kind(&replay, 999), InputKind::Processed);
    }

    for fv in [0u16, 1, 2, 3] {
        let replay = replay_with_fv(fv);
        assert_eq!(input_kind(&replay, 0), InputKind::Processed);
        assert_eq!(input_kind(&replay, 1), InputKind::Processed);
    }

    let core = parse_replay(&serialize_replay(&make_core_only_replay()).unwrap()).unwrap();
    assert_eq!(input_kind(&core, 0), InputKind::Raw);
    assert_eq!(input_kind(&core, 1), InputKind::Raw);
}

#[test]
fn derive_processed_input_expands_r_clamps_and_halves_correctly() {
    let raw = |buttons, stick_x, stick_y| ControllerInput {
        buttons,
        stick_x,
        stick_y,
    };

    assert_eq!(
        derive_processed_input(raw(ButtonBit::R, 0, 0), 0).buttons,
        ButtonBit::R | ButtonBit::A | ButtonBit::Z
    );
    assert_eq!(
        derive_processed_input(raw(ButtonBit::R | ButtonBit::B, 0, 0), 0).buttons,
        ButtonBit::R | ButtonBit::B | ButtonBit::A | ButtonBit::Z
    );
    let plain_buttons = ButtonBit::A | ButtonBit::L | ButtonBit::START;
    assert_eq!(
        derive_processed_input(raw(plain_buttons, 0, 0), 0).buttons,
        plain_buttons
    );

    let clamp_cases = [
        (80i8, 80i8),
        (81, 80),
        (127, 80),
        (-80, -80),
        (-81, -80),
        (-128, -80),
        (0, 0),
        (79, 79),
        (-79, -79),
    ];
    for (input, expected) in clamp_cases {
        let out = derive_processed_input(raw(0, input, input), 0);
        assert_eq!(out.stick_x, expected);
        assert_eq!(out.stick_y, expected);
    }

    // Half-stick flag (0x02): halves toward zero after clamping
    let half_cases = [
        ((80i8, -80i8), (40i8, -40i8)),
        ((127, -128), (40, -40)),
        ((7, -7), (3, -3)),
        ((1, -1), (0, 0)),
        ((-15, 15), (-7, 7)),
    ];
    for ((sx, sy), (ex, ey)) in half_cases {
        let out = derive_processed_input(raw(0, sx, sy), BACKUP_ERROR_HALF_STICK_RANGE);
        assert_eq!((out.stick_x, out.stick_y), (ex, ey));
    }

    // Other backup_error_flags bits do not halve sticks
    for flags in [0u8, 0x01, 0x04, 0x08, 0x0d] {
        let out = derive_processed_input(raw(0, 79, -79), flags);
        assert_eq!((out.stick_x, out.stick_y), (79, -79));
    }
    let out = derive_processed_input(raw(0, 79, -79), 0x0f);
    assert_eq!((out.stick_x, out.stick_y), (39, -39));
}
