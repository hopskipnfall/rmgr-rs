use std::env;
use std::fs;
use std::process;

use rmgr::{
    get_character_name, get_item_kind_name, get_port_timeline, get_seated_ports, get_stage_name,
    is_item_held, parse_replay, Language, MatchStart, PortIndex, Replay, SlotType,
};

fn player_label(match_start: &MatchStart, port: PortIndex) -> String {
    let name = &match_start.player_names[usize::from(port)];
    if name.is_empty() {
        format!("Port {}", port + 1)
    } else {
        name.clone()
    }
}

fn game_type_name(game_type: u8) -> String {
    match game_type {
        1 => "Time".to_string(),
        2 => "Stock".to_string(),
        3 => "Time + Stock".to_string(),
        other => format!("unknown ({other})"),
    }
}

fn human_stocks(placement: i8, was_seated: bool) -> String {
    if placement >= 0 {
        let stocks = i16::from(placement) + 1;
        let suffix = if stocks == 1 { "" } else { "s" };
        format!("{stocks} stock{suffix} remaining")
    } else if was_seated {
        "eliminated".to_string()
    } else {
        "n/a (didn't play)".to_string()
    }
}

fn determine_winner(replay: &Replay) -> String {
    let seated = get_seated_ports(replay);
    if seated.len() < 2 {
        return "n/a (fewer than 2 ports recorded)".to_string();
    }
    let Some(result) = &replay.match_result else {
        return "n/a (core-only file - no smash64 result data)".to_string();
    };
    let best = seated
        .iter()
        .copied()
        .map(|port| (port, result.placements[usize::from(port)]))
        .max_by_key(|&(_, placement)| placement);

    match best {
        Some((port, placement)) => format!(
            "{} ({})",
            player_label(&replay.match_start, port),
            human_stocks(placement, true)
        ),
        None => "unknown".to_string(),
    }
}

fn inspect_file(path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let bytes = fs::read(path)?;
    let replay = parse_replay(&bytes)?;
    let duration_seconds = replay.frames.len() as f64 / 60.0;

    let family_info = if replay.header.game_family.is_empty() {
        "(unrecognized)".to_string()
    } else if replay.header.version >= 6 {
        format!(
            "{} v{}",
            replay.header.game_family, replay.header.family_version
        )
    } else {
        format!(
            "{} (v5 schema {})",
            replay.header.game_family,
            replay.header.recorder_schema_version.unwrap_or(0)
        )
    };

    println!("\n=== {path} ===");
    print!(
        "Format version: {} | Game family: {family_info}",
        replay.header.version
    );
    if !replay.header.client_name.is_empty() {
        print!(" | Client: {}", replay.header.client_name);
    }
    if let Some(file_id) = replay.header.file_id {
        print!(" | file_id: {file_id}");
    }
    println!();
    println!(
        "Frames recorded: {} (~{duration_seconds:.1}s @ 60fps), countdown: {}",
        replay.frames.len(),
        replay.countdown_frames.len()
    );
    println!(
        "Compressed: {} bytes ({} uncompressed)",
        replay.header.compressed_length, replay.header.uncompressed_length
    );

    if let Some(ms) = &replay.match_settings {
        let stage = get_stage_name(ms.stage_id, Language::En, Some(&replay.header.good_name));
        let mode = game_type_name(ms.game_type);
        let time_limit = if ms.time_limit_minutes == 100 {
            "infinite".to_string()
        } else {
            format!("{} min", ms.time_limit_minutes)
        };
        println!("Stage: {stage} | Mode: {mode}");
        println!(
            "Stocks: {} | Time limit: {time_limit} | Damage ratio: {}%",
            u16::from(ms.stock_count_setting) + 1,
            ms.damage_ratio
        );
    }

    println!("Players:");
    for port in get_seated_ports(&replay) {
        let idx = usize::from(port);
        let final_stocks = replay
            .match_result
            .as_ref()
            .map(|r| human_stocks(r.placements[idx], true))
            .unwrap_or_else(|| "unknown".to_string());
        let char_label = replay
            .match_settings
            .as_ref()
            .map(|ms| {
                format!(
                    " — {}",
                    get_character_name(ms.character_id[idx], Language::En)
                )
            })
            .unwrap_or_default();
        let slot_str = match replay.match_start.slot_type[idx] {
            SlotType::Human => "human",
            SlotType::Cpu => "cpu",
            SlotType::Empty => "empty",
        };
        let timeline_len = get_port_timeline(&replay, port).len();
        println!(
            "  Port {}: {}{} ({slot_str}, {timeline_len} ongoing frames), final: {final_stocks}",
            port + 1,
            player_label(&replay.match_start, port),
            char_label
        );
    }

    let held_items: usize = replay
        .frames
        .iter()
        .flat_map(|f| f.items.iter())
        .filter(|i| is_item_held(i))
        .count();
    if held_items > 0 {
        println!("Held item observations: {held_items}");
        if let Some(first_held) = replay
            .frames
            .iter()
            .flat_map(|f| f.items.iter())
            .find(|i| is_item_held(i))
        {
            println!(
                "  First held item: {} (frame {}, holder port {:?})",
                get_item_kind_name(first_held.link_id, first_held.kind),
                first_held.frame,
                first_held.holder_port
            );
        }
    }

    println!("Result: {:?}", replay.match_end.end_reason);
    println!("Winner: {}", determine_winner(&replay));
    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("Usage: cargo run --example inspect_replay -- <file.rmgr> [more files...]");
        process::exit(1);
    }
    for path in args {
        if let Err(err) = inspect_file(&path) {
            eprintln!("Error inspecting {path}: {err}");
            process::exit(1);
        }
    }
}
