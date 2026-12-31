# `rmgr`

Idiomatic Rust reader, editor, query utilities, and writer for RMG-K's `.rmgr`
replay file format — per-match recordings of N64 controller inputs and, for the
`smash64` game family, per-frame game state for _Super Smash Bros. (N64)_
(Smash Remix 2.0.1 / 2.0.0 / 1.5.2, vanilla NA and JP, and 19XXTE 1.6 NA).

> This is an unofficial, fan-made project and is not affiliated with, endorsed
> by, or sponsored by Nintendo. "Super Smash Bros." and other referenced
> trademarks are the property of their respective owners.

## Features

- `#![forbid(unsafe_code)]` with minimal dependencies (`flate2`, `thiserror`,
  `getrandom`, and optional `serde` via `features = ["serde"]`).
- **Format versions 5, 6, and 7 (read) / 6 and 7 (write)**:
  - `parse_header` / `parse_header_from_reader` read only the 108/136/152-byte
    header without decompressing the event stream.
  - `parse_match_metadata` / `parse_match_metadata_from_reader` stream-inflate
    only the match preamble (`MatchStart`, `SessionSettings`, `MatchSettings`,
    `SaveData`, `RomPatch`, `RemixSettings`, initial `CheatCode`s) and stop
    before the first frame event for fast directory indexing.
  - `parse_replay` / `parse_replay_from_reader` validate bounds safely, inflate
    the zlib event stream with exact length verification, skip unknown events
    and future trailing fields via `EventPayloads`, reassemble `SaveData` and
    `RemixSettings` chunk runs, and separate negative countdown frames and
    pause spans from ongoing frames (`frame >= 0`).
  - `serialize_replay` writes container v7 (152-byte header with `file_id`) or
    v6 (136-byte header when `file_id` is `None`), infers/validates `smash64`
    `family_version` (`3..=7`), truncates fixed-width UTF-8 strings on character
    boundaries, and chunks `SaveData` and `RemixSettings`.
- **File ID (`file_id`)**: `FileId`, `format_file_id`, `parse_file_id`, and
  `generate_file_id` (RFC 4122 v4 UUIDs).
- **Input processing (`input`)**: `input_kind` and `derive_processed_input`
  matching RMG-K / game `ftMainProcUpdateInterrupt` (`R` → `A|Z`, `[-80, 80]`
  stick clamping, and `BACKUP_ERROR_HALF_STICK_RANGE` halving).
- **Queries (`query`)**: `get_frame`, `get_all_frames`, `get_pause_after_frame`,
  `get_pause_frames`, `get_port_timeline`, `get_seated_ports`,
  `get_port_color`, `get_save_data`, and `is_item_held`.
- **Remix Settings (`remix_settings`)**: typed accessors for Smash Remix
  `Toggles.asm` (`get_remix_201_toggle`), VS CSS debug menu overrides
  (`get_remix_css_debug_menu`, `get_remix_css_debug_menu_value`), and scalar
  mode globals (`get_remix_mode_globals`).
- **Constants & Lookups (`constants`, `lookups`)**: EN/JA names for characters
  (including `SmashRemix1.5.2`'s shifted polygon IDs via
  `get_character_name_for_rom` / `GameDefinitions`), stages (including 19XXTE
  `0x0E` Battlefield override), shared and character-specific (`>= 0x0DC`)
  action states, item/weapon kinds, team names/colors, recognized ROMs
  (`get_recognized_rom_by_md5`, `get_recognized_rom_by_good_name`), Remix
  setting value names, and character / action-state predicates.

## Quick start

```rust,no_run
use std::fs;
use rmgr::{
    Language, get_character_name, get_port_timeline, get_stage_name, parse_replay,
    serialize_replay,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let bytes = fs::read("match.rmgr")?;
    let replay = parse_replay(&bytes)?;

    println!(
        "Players: {:?} | Ongoing frames: {}",
        replay.match_start.player_names,
        replay.frames.len()
    );

    if let Some(ms) = &replay.match_settings {
        println!(
            "Stage: {}",
            get_stage_name(ms.stage_id, Language::En, Some(&replay.header.good_name))
        );
        println!(
            "Port 1 character: {}",
            get_character_name(ms.character_id[0], Language::En)
        );
    }

    for pf in get_port_timeline(&replay, 0) {
        if let Some(state) = pf.state {
            if pf.frame == 0 {
                println!("Frame 0 damage: {}%", state.damage_percent);
            }
        }
    }

    // Edit metadata while preserving file_id and raw input semantics:
    let mut editable = replay.to_serializable();
    editable.match_start.player_names[0] = "Player 1".to_string();
    let updated_bytes = serialize_replay(&editable)?;
    fs::write("match-edited.rmgr", updated_bytes)?;

    Ok(())
}
```

Inspect a replay from the command line with the included example:

```bash
cargo run --example inspect_replay -- path/to/match.rmgr
```

## In-emulator replayability heuristic

`assess_emulator_replayability(&replay)` (and `assess_metadata_replayability(&meta)`
for fast corpus scanning with `parse_match_metadata`) classifies whether a
replay can be loaded back into an emulator for exact playback:

- `ReplayabilityStatus::Replayable` — matches a configuration tested end-to-end
  on `family_version` 7 files written by RMG-K's recorder on vanilla J, vanilla
  NA, and Smash Remix 2.0.1 in the headless `rmgr-resim` (`libmupen64plus`)
  harness: a real RMG-K recorder version string on vanilla J/NA (2P Stock) or
  Smash Remix 2.0.1 (2P Timed Stock), `family_version` 6–7 raw inputs with
  pause/countdown support and non-empty countdown frames, verified pre-init
  `scene_seed`, deterministic `SessionSettings` (`randomize_interrupt == false`),
  self-contained save memory (not `SaveSource::EMULATOR_STATE`), default 100%
  `damage_ratio`, standard VS stage, complete scene-switch `RemixSettings` on
  Remix, and — when `report.complete` is `true` — contiguous
  frame/countdown/pause inputs (with pauses initiated only by seated human
  ports). Still extrapolated or untested: `family_version` 6, frame-0 cheats
  (the current RMG-K recorder only logs match-start `frame == 0` cheats),
  standard stages outside the test runs, and vanilla recordings made on another
  platform. RMG-K itself does not yet implement `.rmgr` playback.
- `ReplayabilityStatus::Unsupported` — known not to replay accurately (non-`smash64`
  family, missing `MatchSettings`/`SessionSettings`, missing or invalid
  `scene_seed`, malformed `SaveData`, `RomPatch` entries whose hash contradicts
  spec §4.7, missing/malformed/fallback `RemixSettings`, known unreplayable
  Remix modes such as King of the Hill, 12-Character Battle, Tag Team, and Salty
  Runback, or missing/non-contiguous frame/countdown/pause inputs).
- `ReplayabilityStatus::Unknown` — not proven broken, but outside the verified
  envelope or carrying uncertain provenance (unrecognized ROM builds,
  `SmashRemix2.0.0`, `SmashRemix1.5.2`, `19XX TE 1.6`, gameplay-affecting
  `RomPatch` entries such as fixes 1/2 or game options, non-RMG-K recorder
  clients such as `RMG-K rmgr-resim` or PJ64KVE converters, non-mupen64plus RSP
  plugins, `family_version < 6`, missing `PauseFrame` declaration or missing
  countdown frames, unseated/CPU pause ports, `randomize_interrupt == true`,
  `SaveSource::EMULATOR_STATE` or external save dependencies, non-frame-0
  cheat/save changes, non-100% `damage_ratio`, unverified modes/stages/rules,
  Remix CSS debug overrides, or Sonic).

Every `ReplayabilityReport` also carries `required_rom_patches`, listing all
`RomPatch` (`0x10`) events from the replay in stream order (including valid fix
`0`, which does not itself downgrade `Replayable`).

`assess_metadata_replayability` returns `report.complete == false` because it
stops before frame `0` and cannot verify frame/countdown/pause contiguity,
missing countdown frames, unseated pauses, or non-frame-0 `CheatCode` /
`SaveData` events; call `assess_emulator_replayability` on a full `Replay` for
`complete == true`.

## Optional `serde` feature

Enable `serde` support for all replay types and `FileId`:

```toml
[dependencies]
rmgr = { version = "0.1", features = ["serde"] }
```

## Testing

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo clippy --all-targets --no-default-features -- -D warnings
cargo test --all-features
cargo test --no-default-features
cargo doc --no-deps --all-features
```

## License

Licensed under the Apache License, Version 2.0 ([LICENSE](LICENSE)).
