//! Read-only query helpers over parsed [`Replay`] structures.

use crate::lookups::team_color_for_team;
use crate::types::{
    Frame, InputFrame, ItemUpdate, PauseFrame, PauseSpan, PortIndex, Replay, SlotType, StateFrame,
    PORT_COUNT,
};

/// One port's frame data together with the frame number it belongs to.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct PortFrame<'a> {
    pub frame: i32,
    pub input: &'a InputFrame,
    pub state: Option<&'a StateFrame>,
}

/// Returns `true` when `item` is carried by a fighter (`holder_port` is `Some(0..=3)`).
///
/// Returns `false` for `Some(ITEM_NOT_HELD)` (`0xFF`), any other out-of-range byte,
/// or `None` (files before `smash64` `family_version` 7). While `true`, `item.position_*`
/// are hand-local coordinates rather than world coordinates.
#[must_use]
pub const fn is_item_held(item: &ItemUpdate) -> bool {
    matches!(item.holder_port, Some(0..=3))
}

/// Looks up a single frame by number.
///
/// Searches `replay.countdown_frames` when `frame_number < 0` and `replay.frames`
/// when `frame_number >= 0`.
#[must_use]
pub fn get_frame(replay: &Replay, frame_number: i32) -> Option<&Frame> {
    if frame_number < 0 {
        replay
            .countdown_frames
            .iter()
            .find(|f| f.frame == frame_number)
    } else {
        replay.frames.iter().find(|f| f.frame == frame_number)
    }
}

/// Returns all recorded frames in chronological order: pre-match countdown frames
/// (`-N..=-1`, if any) followed by ongoing frames (`0..=F`).
#[must_use]
pub fn get_all_frames(replay: &Replay) -> Vec<&Frame> {
    let mut all = Vec::with_capacity(replay.countdown_frames.len() + replay.frames.len());
    all.extend(replay.countdown_frames.iter());
    all.extend(replay.frames.iter());
    all
}

/// Looks up the pause span occurring immediately after ongoing frame `frame_number`, if any.
#[must_use]
pub fn get_pause_after_frame(replay: &Replay, frame_number: i32) -> Option<&PauseSpan> {
    replay
        .pauses
        .iter()
        .find(|span| span.after_frame == frame_number)
}

/// Flattens all `PauseFrame` events across `replay.pauses` in canonical wire order
/// (`after_frame` ascending, `pause_index` ascending, `port` `0..=3`).
#[must_use]
pub fn get_pause_frames(replay: &Replay) -> Vec<&PauseFrame> {
    let mut out = Vec::new();
    for span in &replay.pauses {
        for pf in &span.frames {
            for event in pf.ports.iter().flatten() {
                out.push(event);
            }
        }
    }
    out
}

/// Returns the chronological sequence of ongoing frames (`frame >= 0`) in which
/// `port` was seated and live, excluding pre-match countdown frames.
#[must_use]
pub fn get_port_timeline(replay: &Replay, port: PortIndex) -> Vec<PortFrame<'_>> {
    let port_idx = usize::from(port);
    if port_idx >= PORT_COUNT {
        return Vec::new();
    }
    let mut timeline = Vec::new();
    for frame in &replay.frames {
        if let Some(data) = &frame.ports[port_idx] {
            timeline.push(PortFrame {
                frame: frame.frame,
                input: &data.input,
                state: data.state.as_ref(),
            });
        }
    }
    timeline
}

/// Returns the sorted list of ports (`0..=3`) that have at least one recorded
/// frame in `countdown_frames` or `frames`.
#[must_use]
pub fn get_seated_ports(replay: &Replay) -> Vec<PortIndex> {
    let mut seen = [false; PORT_COUNT];
    for frame in replay.countdown_frames.iter().chain(replay.frames.iter()) {
        for (idx, slot) in frame.ports.iter().enumerate() {
            if slot.is_some() {
                seen[idx] = true;
            }
        }
    }
    seen.into_iter()
        .enumerate()
        .filter_map(|(idx, present)| present.then_some(idx as PortIndex))
        .collect()
}

/// Returns the display color for `port` (`0` red, `1` blue, `2` yellow, `3` green,
/// `4` grey CPU), or `None` for an out-of-range/empty port or a file with no `match_settings`.
///
/// Uses the recorded `team_color` for `smash64` family v2+, and derives the color
/// from `port_team` / `slot_type` for earlier files whose `team_color` byte was wrong.
#[must_use]
pub fn get_port_color(replay: &Replay, port: PortIndex) -> Option<u8> {
    let idx = usize::from(port);
    if idx >= PORT_COUNT {
        return None;
    }
    let settings = replay.match_settings.as_ref()?;
    let slot = replay.match_start.slot_type[idx];
    if slot == SlotType::Empty {
        return None;
    }
    if replay.header.family_version >= 2 {
        return Some(settings.team_color[idx]);
    }
    if settings.teams_enabled {
        return team_color_for_team(settings.port_team[idx]);
    }
    Some(if slot == SlotType::Cpu { 4 } else { port })
}

/// Returns the reassembled `SaveData` (`0x0E`) bytes in effect at `frame`
/// (typically `0` for match start) for `kind`, or `None` if no valid group exists.
///
/// Selects the group with the greatest `group.frame <= frame` (choosing the later
/// occurrence on ties), or the earliest group overall if `frame` precedes all groups.
#[must_use]
pub fn get_save_data(replay: &Replay, kind: u8, frame: i32) -> Option<&[u8]> {
    let mut best_le: Option<&crate::types::SaveDataGroup> = None;
    let mut earliest: Option<&crate::types::SaveDataGroup> = None;

    for group in &replay.save_data {
        if group.kind != kind {
            continue;
        }
        if group.frame <= frame && best_le.is_none_or(|b| group.frame >= b.frame) {
            best_le = Some(group);
        }
        if earliest.is_none_or(|e| group.frame < e.frame) {
            earliest = Some(group);
        }
    }

    best_le.or(earliest).map(|g| g.data.as_slice())
}
