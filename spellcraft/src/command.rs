//! Server commands, run from in-game chat and from the console.
//!
//! Each command needs an operator level (0 to 4). The console is always level 4.
//! Levels are kept by player name on the roster; see `Roster::level`.

use crate::blocks;
use crate::roster::{GiveAmount, GivePace, Roster};
use std::time::Duration;
use sanctum::BlockPos;
use incantation::Writer;

/// Node flags in the command tree (declare_commands).
const NODE_ROOT: u8 = 0;
const NODE_LITERAL: u8 = 1;
const NODE_ARGUMENT: u8 = 2;
const NODE_EXECUTABLE: u8 = 0x04;
const NODE_SUGGESTIONS: u8 = 0x10;

/// Brigadier parser IDs used here.
const PARSER_FLOAT: i32 = 1;
const PARSER_INTEGER: i32 = 3;
const PARSER_STRING: i32 = 5;
const PARSER_BLOCK_STATE: i32 = 12;
const PARSER_BLOCK_POS: i32 = 8;
const PARSER_GAMEMODE: i32 = 41;
/// String modes: one word, and the rest of the line.
const STRING_SINGLE_WORD: i32 = 0;
const STRING_GREEDY: i32 = 2;

/// Suggestion source that asks the server for completions.
const SUGGEST_ASK_SERVER: &str = "minecraft:ask_server";

/// Name the console uses in messages, and its operator level.
pub const CONSOLE: &str = "Console";
pub const CONSOLE_LEVEL: u8 = 4;

/// Game mode names, by number.
const MODE_NAMES: [&str; 4] = ["survival", "creative", "adventure", "spectator"];

/// Parses a game mode by name or number.
pub fn parse_mode(text: &str) -> Option<u8> {
    let text = text.to_lowercase();
    MODE_NAMES
        .iter()
        .position(|n| *n == text)
        .or_else(|| text.parse::<usize>().ok().filter(|&n| n < MODE_NAMES.len()))
        .map(|n| n as u8)
}

/// Range for `/debug tps goal`, in ticks per second.
const MIN_TICK_GOAL: f64 = 0.0;

/// Largest side of `/debug block area`.
const MAX_AREA: i32 = 32;

/// Blocks that open a window when used, for `/debug block uilist`.
const UI_BLOCKS: &[&str] = &[
    "chest", "trapped_chest", "ender_chest", "barrel", "shulker_box", "dispenser", "dropper", "hopper",
    "furnace", "blast_furnace", "smoker", "crafting_table", "anvil", "enchanting_table", "brewing_stand",
    "grindstone", "smithing_table", "stonecutter", "loom", "cartography_table", "lectern", "beacon",
];

/// Largest count `/debug item giveall` gives of one item, and the count "overstack" means.
const MAX_GIVE: i32 = 6400;
const OVERSTACK: i32 = 65;

/// Parses the pace of `/debug item giveall`: `wait` for once per tick, or steps per second.
fn parse_pace(text: &str) -> Option<GivePace> {
    if text == "wait" {
        return Some(GivePace::Tick);
    }
    let rate = text.parse::<f64>().ok()?;
    (rate.is_finite() && rate > 0.0)
        .then(|| GivePace::Every(Duration::from_secs_f64(1.0 / rate)))
}

/// Parses the amount of `/debug item giveall`: a number, `stack`, or `overstack`.
fn parse_give_amount(text: &str) -> Option<GiveAmount> {
    match text {
        "stack" => Some(GiveAmount::Stack),
        "overstack" => Some(GiveAmount::Count(OVERSTACK)),
        _ => text.parse::<i32>().ok().filter(|n| (1..=MAX_GIVE).contains(n)).map(GiveAmount::Count),
    }
}

/// The declare_commands payload

/// Highest operator level.
pub const MAX_LEVEL: u8 = 4;

struct Command {
    name: &'static str,
    level: u8,
    usage: &'static str,
    summary: &'static str,
}

const COMMANDS: &[Command] = &[
    Command { name: "help", level: 0, usage: "/help", summary: "List the commands you can use" },
    Command { name: "list", level: 0, usage: "/list", summary: "List online players" },
    Command { name: "say", level: 1, usage: "/say <message>", summary: "Send a message to everyone" },
    Command { name: "op", level: 4, usage: "/op <player> [0-4]", summary: "Set a player's operator level (default 4)" },
    Command { name: "deop", level: 4, usage: "/deop <player>", summary: "Remove a player's operator level" },
    Command { name: "debug", level: 4, usage: "/debug tick [display | goal <x|0|20|unlimited> | fixed] | /debug item giveall <wait|rate> <number|stack|overstack> | /debug block placeonentity | /debug block area <size> <block> | /debug block uilist | /debug stat <bandwidth|packets|cpu|memory> | /debug gui <uicode>", summary: "Debug utilities (server started with --debugutils)" },
    Command { name: "gamemode", level: 2, usage: "/gamemode <survival|creative|adventure|spectator> [player]", summary: "Change a game mode" },
    Command { name: "setblock", level: 2, usage: "/setblock <x> <y> <z> <block>", summary: "Place a block; ~ counts from you" },
];

/// A node of the command tree before it is written out.
struct Node {
    flags: u8,
    children: Vec<usize>,
    kind: Kind,
}

enum Kind {
    Root,
    Literal(&'static str),
    Argument { name: &'static str, parser: Parser, suggest: bool },
}

enum Parser {
    Integer { min: i32, max: i32 },
    Word,
    Greedy,
    /// A block name, completed by the client from its own block list.
    BlockState,
    /// A decimal number with bounds.
    Float { min: f32, max: f32 },
    /// Three coordinates, with ~ offsets and completion by the client.
    BlockPos,
    /// A game mode name, completed by the client.
    GameMode,
}

fn add(nodes: &mut Vec<Node>, flags: u8, children: Vec<usize>, kind: Kind) -> usize {
    nodes.push(Node { flags, children, kind });
    nodes.len() - 1
}

/// The command tree for a sender at `level`. Commands above that level are left out,
/// so the client only suggests what the sender can run. Returns the nodes and the root index.
fn tree(level: u8, debug: bool) -> (Vec<Node>, usize) {
    let mut nodes = Vec::new();
    let mut root_children = Vec::new();
    let allowed = |name: &str| {
        COMMANDS.iter().any(|c| c.name == name && level >= c.level)
            && (name != "debug" || debug)
    };
    if allowed("debug") {
        let display = add(&mut nodes, NODE_LITERAL | NODE_EXECUTABLE, vec![], Kind::Literal("display"));
        let goal_x = add(
            &mut nodes,
            NODE_ARGUMENT | NODE_EXECUTABLE,
            vec![],
            Kind::Argument { name: "ticks", parser: Parser::Float { min: MIN_TICK_GOAL as f32, max: f32::MAX }, suggest: false },
        );
        let unlimited = add(&mut nodes, NODE_LITERAL | NODE_EXECUTABLE, vec![], Kind::Literal("unlimited"));
        let zero = add(&mut nodes, NODE_LITERAL | NODE_EXECUTABLE, vec![], Kind::Literal("0"));
        let twenty = add(&mut nodes, NODE_LITERAL | NODE_EXECUTABLE, vec![], Kind::Literal("20"));
        let goal = add(&mut nodes, NODE_LITERAL, vec![goal_x, unlimited, zero, twenty], Kind::Literal("goal"));
        let fixed = add(&mut nodes, NODE_LITERAL | NODE_EXECUTABLE, vec![], Kind::Literal("fixed"));
        let tick = add(&mut nodes, NODE_LITERAL, vec![display, goal, fixed], Kind::Literal("tick"));
        let wait_amounts = give_amount_nodes(&mut nodes);
        let pace_wait = add(&mut nodes, NODE_LITERAL, wait_amounts, Kind::Literal("wait"));
        let rate_amounts = give_amount_nodes(&mut nodes);
        let pace_rate = add(
            &mut nodes,
            NODE_ARGUMENT,
            rate_amounts,
            Kind::Argument { name: "per_second", parser: Parser::Float { min: 1.0, max: f32::MAX }, suggest: false },
        );
        let giveall = add(&mut nodes, NODE_LITERAL, vec![pace_wait, pace_rate], Kind::Literal("giveall"));
        let item = add(&mut nodes, NODE_LITERAL, vec![giveall], Kind::Literal("item"));
        let placeonentity = add(&mut nodes, NODE_LITERAL | NODE_EXECUTABLE, vec![], Kind::Literal("placeonentity"));
        let power = add(
            &mut nodes,
            NODE_ARGUMENT | NODE_EXECUTABLE,
            vec![],
            Kind::Argument { name: "power", parser: Parser::Float { min: 0.1, max: 32.0 }, suggest: false },
        );
        let explode_pos = add(
            &mut nodes,
            NODE_ARGUMENT | NODE_SUGGESTIONS,
            vec![power],
            Kind::Argument { name: "pos", parser: Parser::BlockPos, suggest: true },
        );
        let explode = add(&mut nodes, NODE_LITERAL, vec![explode_pos], Kind::Literal("explode"));
        let area_block = add(
            &mut nodes,
            NODE_ARGUMENT | NODE_EXECUTABLE,
            vec![],
            Kind::Argument { name: "block", parser: Parser::BlockState, suggest: false },
        );
        let area_size = add(
            &mut nodes,
            NODE_ARGUMENT,
            vec![area_block],
            Kind::Argument { name: "size", parser: Parser::Integer { min: 1, max: MAX_AREA }, suggest: false },
        );
        let area = add(&mut nodes, NODE_LITERAL, vec![area_size], Kind::Literal("area"));
        let uilist = add(&mut nodes, NODE_LITERAL | NODE_EXECUTABLE, vec![], Kind::Literal("uilist"));
        let block = add(&mut nodes, NODE_LITERAL, vec![placeonentity, area, uilist], Kind::Literal("block"));
        let uicode = add(
            &mut nodes,
            NODE_ARGUMENT | NODE_EXECUTABLE,
            vec![],
            Kind::Argument { name: "uicode", parser: Parser::Integer { min: 0, max: 255 }, suggest: false },
        );
        let gui = add(&mut nodes, NODE_LITERAL, vec![uicode], Kind::Literal("gui"));
        let stat_names: Vec<usize> = crate::stats::NAMES
            .iter()
            .map(|name| add(&mut nodes, NODE_LITERAL | NODE_EXECUTABLE, vec![], Kind::Literal(name)))
            .collect();
        let stat = add(&mut nodes, NODE_LITERAL, stat_names, Kind::Literal("stat"));
        root_children.push(add(&mut nodes, NODE_LITERAL, vec![tick, item, block, explode, gui, stat], Kind::Literal("debug")));
    }

    if allowed("help") {
        root_children.push(add(&mut nodes, NODE_LITERAL | NODE_EXECUTABLE, vec![], Kind::Literal("help")));
    }
    if allowed("list") {
        root_children.push(add(&mut nodes, NODE_LITERAL | NODE_EXECUTABLE, vec![], Kind::Literal("list")));
    }
    if allowed("say") {
        let message = add(
            &mut nodes,
            NODE_ARGUMENT | NODE_EXECUTABLE,
            vec![],
            Kind::Argument { name: "message", parser: Parser::Greedy, suggest: false },
        );
        root_children.push(add(&mut nodes, NODE_LITERAL, vec![message], Kind::Literal("say")));
    }
    if allowed("op") {
        let lvl = add(
            &mut nodes,
            NODE_ARGUMENT | NODE_EXECUTABLE,
            vec![],
            Kind::Argument { name: "level", parser: Parser::Integer { min: 0, max: MAX_LEVEL as i32 }, suggest: false },
        );
        let player = add(
            &mut nodes,
            NODE_ARGUMENT | NODE_SUGGESTIONS | NODE_EXECUTABLE,
            vec![lvl],
            Kind::Argument { name: "player", parser: Parser::Word, suggest: true },
        );
        root_children.push(add(&mut nodes, NODE_LITERAL, vec![player], Kind::Literal("op")));
    }
    if allowed("setblock") {
        let block = add(
            &mut nodes,
            NODE_ARGUMENT | NODE_EXECUTABLE,
            vec![],
            Kind::Argument { name: "block", parser: Parser::BlockState, suggest: false },
        );
        let pos = add(
            &mut nodes,
            NODE_ARGUMENT | NODE_SUGGESTIONS,
            vec![block],
            Kind::Argument { name: "pos", parser: Parser::BlockPos, suggest: true },
        );
        root_children.push(add(&mut nodes, NODE_LITERAL, vec![pos], Kind::Literal("setblock")));
    }
    if allowed("gamemode") {
        let player = add(
            &mut nodes,
            NODE_ARGUMENT | NODE_SUGGESTIONS | NODE_EXECUTABLE,
            vec![],
            Kind::Argument { name: "player", parser: Parser::Word, suggest: true },
        );
        let mode = add(
            &mut nodes,
            NODE_ARGUMENT | NODE_EXECUTABLE,
            vec![player],
            Kind::Argument { name: "mode", parser: Parser::GameMode, suggest: false },
        );
        root_children.push(add(&mut nodes, NODE_LITERAL, vec![mode], Kind::Literal("gamemode")));
    }
    if allowed("deop") {
        let player = add(
            &mut nodes,
            NODE_ARGUMENT | NODE_SUGGESTIONS | NODE_EXECUTABLE,
            vec![],
            Kind::Argument { name: "player", parser: Parser::Word, suggest: true },
        );
        root_children.push(add(&mut nodes, NODE_LITERAL, vec![player], Kind::Literal("deop")));
    }

    let root = add(&mut nodes, NODE_ROOT, root_children, Kind::Root);
    (nodes, root)
}

/// The amount argument of `/debug item giveall`: a number, `stack`, or `overstack`.
/// Each call makes new nodes, since a node has one parent.
fn give_amount_nodes(nodes: &mut Vec<Node>) -> Vec<usize> {
    let number = add(
        nodes,
        NODE_ARGUMENT | NODE_EXECUTABLE,
        vec![],
        Kind::Argument { name: "amount", parser: Parser::Integer { min: 1, max: MAX_GIVE }, suggest: false },
    );
    let stack = add(nodes, NODE_LITERAL | NODE_EXECUTABLE, vec![], Kind::Literal("stack"));
    let overstack = add(nodes, NODE_LITERAL | NODE_EXECUTABLE, vec![], Kind::Literal("overstack"));
    vec![number, stack, overstack]
}

/// The declare_commands payload: the command tree for a sender at `level`.
pub fn declare(level: u8, debug: bool) -> Vec<u8> {
    let (nodes, root) = tree(level, debug);
    let mut w = Writer::new();
    w.varint(nodes.len() as i32);
    for node in &nodes {
        w.u8(node.flags);
        w.varint(node.children.len() as i32);
        for &child in &node.children {
            w.varint(child as i32);
        }
        match &node.kind {
            Kind::Root => {}
            Kind::Literal(name) => w.string(name),
            Kind::Argument { name, parser, suggest } => {
                w.string(name);
                match parser {
                    Parser::Float { min, max } => {
                        w.varint(PARSER_FLOAT);
                        w.u8(0x03); // both bounds present
                        w.f32(*min);
                        w.f32(*max);
                    }
                    Parser::Integer { min, max } => {
                        w.varint(PARSER_INTEGER);
                        w.u8(0x03); // both bounds present
                        w.i32(*min);
                        w.i32(*max);
                    }
                    Parser::Word => {
                        w.varint(PARSER_STRING);
                        w.varint(STRING_SINGLE_WORD);
                    }
                    Parser::Greedy => {
                        w.varint(PARSER_STRING);
                        w.varint(STRING_GREEDY);
                    }
                    Parser::BlockState => w.varint(PARSER_BLOCK_STATE),
                    Parser::BlockPos => w.varint(PARSER_BLOCK_POS),
                    Parser::GameMode => w.varint(PARSER_GAMEMODE),
                }
                if *suggest {
                    w.string(SUGGEST_ASK_SERVER);
                }
            }
        }
    }
    w.varint(root as i32);
    w.into_bytes()
}

/// Completions for the text typed after the slash. `start` and `length` are
/// the part of the text being replaced, and `matches` are the replacements.
#[derive(Debug, PartialEq, Eq)]
pub struct Completions {
    pub start: usize,
    pub length: usize,
    pub matches: Vec<String>,
}

/// Completions for the text typed after the slash, for a sender at `level`.
/// Player names complete for `op`, `deop`, and `gamemode <mode>`. Coordinates
/// complete for `setblock`: `~` and the sender's own block coordinate.
pub fn completions_for(roster: &Roster, sender: &str, level: u8, text: &str) -> Completions {
    let text = text.strip_prefix('/').unwrap_or(text);
    let none = Completions { start: text.len(), length: 0, matches: Vec::new() };
    let parts: Vec<&str> = text.split(' ').collect();
    let token = parts.last().copied().unwrap_or("");
    let finish = |options: Vec<String>| {
        let prefix = token.to_lowercase();
        let matches = options.into_iter().filter(|o| o.to_lowercase().starts_with(&prefix)).collect();
        Completions { start: text.len() - token.len(), length: token.len(), matches }
    };
    let needed = |name: &str| COMMANDS.iter().find(|c| c.name == name).map_or(u8::MAX, |c| c.level);

    match parts[0] {
        "op" | "deop" if parts.len() == 2 => {
            if level < needed(parts[0]) {
                return none;
            }
            finish(roster.player_names())
        }
        "gamemode" if parts.len() == 3 => {
            if level < needed("gamemode") {
                return none;
            }
            finish(roster.player_names())
        }
        "setblock" if (2..=4).contains(&parts.len()) => {
            if level < needed("setblock") {
                return none;
            }
            let axis = parts.len() - 2;
            let mut options = vec!["~".to_string()];
            if let Some(pos) = roster.player_block_pos(sender) {
                let value = [pos.x, pos.y, pos.z][axis];
                options.push(value.to_string());
            }
            finish(options)
        }
        _ => none,
    }
}

/// One coordinate of `/setblock`: absolute, or `~` with an optional offset from `base`.
fn coordinate(token: &str, base: i32) -> Option<i32> {
    match token.strip_prefix('~') {
        Some("") => Some(base),
        Some(offset) => offset.parse::<i32>().ok().map(|o| base + o),
        None => token.parse::<i32>().ok(),
    }
}

/// Parses `/setblock` arguments into a position and a block state. Coordinates
/// with `~` count from `origin`, the sender's block (or the spawn, for the console).
fn parse_setblock(args: &str, origin: BlockPos) -> Result<(BlockPos, u16), String> {
    let parts: Vec<&str> = args.split_whitespace().collect();
    if parts.len() != 4 {
        return Err(String::new());
    }
    let x = coordinate(parts[0], origin.x);
    let y = coordinate(parts[1], origin.y);
    let z = coordinate(parts[2], origin.z);
    let (Some(x), Some(y), Some(z)) = (x, y, z) else {
        return Err(String::new());
    };
    // Block states such as "stone[...]" are not parsed; the default state is used.
    let name = parts[3].split('[').next().unwrap_or("");
    let state = blocks::default_state(name).ok_or_else(|| format!("Unknown block: {}", parts[3]))?;
    Ok((BlockPos::new(x, y, z), state))
}

/// Runs one command line (without the leading slash) for a sender at `level`.
/// Returns the lines to show the sender. Side effects, such as broadcasts and
/// level changes, happen on the roster.
pub fn run(roster: &Roster, sender: &str, level: u8, line: &str) -> Vec<String> {
    let line = line.trim();
    let (name, args) = match line.split_once(char::is_whitespace) {
        Some((name, args)) => (name, args.trim()),
        None => (line, ""),
    };
    if name.is_empty() {
        return vec!["Type /help for a list of commands.".to_string()];
    }
    let Some(cmd) = COMMANDS.iter().find(|c| c.name == name) else {
        return vec![format!("Unknown command: {name}. Type /help for a list.")];
    };
    if level < cmd.level {
        return vec!["You don't have permission to use that command.".to_string()];
    }

    match cmd.name {
        "help" => COMMANDS
            .iter()
            .filter(|c| level >= c.level && (c.name != "debug" || roster.debug_utils()))
            .map(|c| format!("{} - {}", c.usage, c.summary))
            .collect(),
        "list" => {
            let names = roster.player_names();
            vec![format!("{} online: {}", names.len(), names.join(", "))]
        }
        "say" => {
            if args.is_empty() {
                return vec![cmd.usage.to_string()];
            }
            roster.broadcast(format!("[{sender}] {args}"));
            Vec::new()
        }
        "op" => {
            let mut parts = args.split_whitespace();
            let target = parts.next();
            // Without a level, operators are made level 4.
            let new_level = match parts.next() {
                None => Some(MAX_LEVEL),
                Some(l) => l.parse::<u8>().ok(),
            };
            match (target, new_level) {
                (Some(who), Some(l)) if l <= MAX_LEVEL => match roster.online_name(who) {
                    Some(name) => {
                        roster.set_level(&name, l);
                        vec![format!("Set {name} to level {l}")]
                    }
                    None => vec![format!("No online player named {who}.")],
                },
                _ => vec![cmd.usage.to_string()],
            }
        }
        "debug" => {
            if !roster.debug_utils() {
                return vec![format!("Unknown command: {name}. Type /help for a list.")];
            }
            let words: Vec<&str> = args.split_whitespace().collect();
            match words.as_slice() {
                ["tick", "display"] => match sender {
                    CONSOLE => vec!["Only players can see the tick display.".to_string()],
                    _ => match roster.entity_id_of(sender) {
                        Some(id) => {
                            let on = roster.toggle_tps(id);
                            vec![format!("Tick display {}.", if on { "on" } else { "off" })]
                        }
                        None => vec![cmd.usage.to_string()],
                    },
                },
                ["explode", x, y, z, power] => {
                    let origin = if sender == CONSOLE {
                        roster.spawn()
                    } else {
                        roster.player_block_pos(sender).unwrap_or_else(|| roster.spawn())
                    };
                    let coords = (coordinate(x, origin.x), coordinate(y, origin.y), coordinate(z, origin.z));
                    match (coords, power.parse::<f64>()) {
                        ((Some(x), Some(y), Some(z)), Ok(power)) if (0.1..=32.0).contains(&power) => {
                            let (broken, cracked) = roster.explode(BlockPos::new(x, y, z), power);
                            vec![format!("Explosion at {x} {y} {z}: {broken} blocks broke, {cracked} cracked.")]
                        }
                        _ => vec!["Usage: /debug explode <x> <y> <z> <power 0.1 to 32>".to_string()],
                    }
                }
                ["stat", name] if crate::stats::NAMES.contains(name) => match (sender, roster.entity_id_of(sender)) {
                    (CONSOLE, _) => vec!["Only players can show usage stats.".to_string()],
                    (_, Some(id)) => {
                        let on = roster.toggle_stat(id, name);
                        vec![format!("{name} {}.", if on { "on" } else { "off" })]
                    }
                    (_, None) => vec![cmd.usage.to_string()],
                },
                ["gui", code] => match (sender, code.parse::<i32>()) {
                    (CONSOLE, _) => vec!["Only players can open a debug UI.".to_string()],
                    (_, Ok(code)) if (0..=255).contains(&code) => match roster.entity_id_of(sender) {
                        Some(id) => {
                            roster.open_debug_window(id, code);
                            vec![format!("Opening UI code {code}.")]
                        }
                        None => vec![cmd.usage.to_string()],
                    },
                    _ => vec!["Usage: /debug gui <uicode 0 to 255>".to_string()],
                },
                ["block", "area", size, name] => match (sender, size.parse::<i32>(), name.split('[').next().and_then(crate::blocks::default_state)) {
                    (CONSOLE, _, _) => vec!["Only players can place an area.".to_string()],
                    (_, Ok(size), Some(state)) if (1..=MAX_AREA).contains(&size) => match roster.player_block_pos(sender) {
                        Some(feet) => {
                            // A cube of blocks directly under the player's feet, centred on them.
                            let x0 = feet.x - size / 2;
                            let z0 = feet.z - size / 2;
                            let mut changes = Vec::with_capacity((size * size * size) as usize);
                            for y in (feet.y - size)..feet.y {
                                for x in x0..x0 + size {
                                    for z in z0..z0 + size {
                                        changes.push((BlockPos::new(x, y, z), state));
                                    }
                                }
                            }
                            let placed = roster.set_blocks(changes);
                            vec![format!("Placed {placed} blocks in a {size} x {size} x {size} cube under you.")]
                        }
                        None => vec![cmd.usage.to_string()],
                    },
                    _ => vec![format!("Usage: /debug block area <size 1 to {MAX_AREA}> <block>")],
                },
                ["block", "uilist"] => match sender {
                    CONSOLE => vec!["Only players can place the UI list.".to_string()],
                    _ => match roster.player_block_pos(sender) {
                        Some(feet) => {
                            // One of each block with a UI, in a row two blocks apart, on the floor in front of the player.
                            let mut placed = Vec::new();
                            for (i, name) in UI_BLOCKS.iter().enumerate() {
                                let Some(state) = crate::blocks::default_state(name) else { continue };
                                let pos = BlockPos::new(feet.x + 2 + 2 * i as i32, feet.y - 1, feet.z);
                                if roster.set_block(pos, state) {
                                    placed.push(*name);
                                }
                            }
                            vec![format!("Placed {} UI blocks in a row: {}", placed.len(), placed.join(", "))]
                        }
                        None => vec![cmd.usage.to_string()],
                    },
                },
                ["block", "placeonentity"] => {
                    let allowed = roster.toggle_placing_on_players();
                    vec![if allowed {
                        "Blocks can now be placed where players stand.".to_string()
                    } else {
                        "Blocks can't be placed where players stand.".to_string()
                    }]
                }
                ["tick", "goal", "0"] => {
                    roster.set_tick_goal(0.0);
                    vec!["Ticks paused.".to_string()]
                }
                ["tick", "goal", "20"] => {
                    roster.set_tick_goal(20.0);
                    vec!["Tick goal set to 20 per second.".to_string()]
                }
                ["item", "giveall", pace, amount] => match (sender, parse_pace(pace), parse_give_amount(amount)) {
                    (CONSOLE, _, _) => vec!["Only players can run giveall.".to_string()],
                    (_, Some(pace), Some(amount)) => match roster.entity_id_of(sender) {
                        Some(id) => match roster.start_give_all(id, pace, amount) {
                            Ok(()) => Vec::new(),
                            Err(msg) => vec![msg],
                        },
                        None => vec![cmd.usage.to_string()],
                    },
                    _ => vec![cmd.usage.to_string()],
                },
                ["tick", "goal", "unlimited"] => {
                    roster.set_tick_goal(f64::INFINITY);
                    vec!["Tick goal unlimited.".to_string()]
                }
                ["tick", "goal", x] => match x.parse::<f64>() {
                    Ok(goal) if goal.is_finite() && goal >= MIN_TICK_GOAL => {
                        roster.set_tick_goal(goal);
                        vec![format!("Tick goal set to {goal} per second.")]
                    }
                    _ => vec![format!("Tick goal must be a number of {MIN_TICK_GOAL} or more, or unlimited.")],
                },
                ["tick", "fixed"] => {
                    let on = roster.toggle_fixed_ticks();
                    let (goal, _) = roster.tick_settings();
                    let goal = if goal.is_infinite() { "unlimited".to_string() } else { format!("{goal} per second") };
                    vec![format!("Fixed ticks {} at {goal}.", if on { "on" } else { "off" })]
                }
                _ => vec![cmd.usage.to_string()],
            }
        }
        "gamemode" => {
            let parts: Vec<&str> = args.split_whitespace().collect();
            let mode = parts.first().and_then(|m| parse_mode(m));
            // Without a player, the sender changes their own mode; the console must name one.
            let target = parts.get(1).copied().or((sender != CONSOLE).then_some(sender));
            match (mode, target) {
                (Some(mode), Some(who)) => match roster.online_name(who) {
                    Some(name) => {
                        roster.set_gamemode(&name, mode);
                        vec![format!("Set {name} to {}", MODE_NAMES[mode as usize])]
                    }
                    None => vec![format!("No online player named {who}.")],
                },
                _ => vec![cmd.usage.to_string()],
            }
        }
        "setblock" => {
            // Relative coordinates count from the sender's block; the console uses the spawn.
            let origin = if sender == CONSOLE {
                roster.spawn()
            } else {
                roster.player_block_pos(sender).unwrap_or_else(|| roster.spawn())
            };
            match parse_setblock(args, origin) {
                Err(msg) if msg.is_empty() => vec![cmd.usage.to_string()],
                Err(msg) => vec![msg],
                Ok((pos, state)) => {
                    if roster.set_block(pos, state) {
                        vec![format!("Set block at {} {} {}", pos.x, pos.y, pos.z)]
                    } else {
                        vec!["That position is outside the world.".to_string()]
                    }
                }
            }
        }
        "deop" => {
            let who = args.split_whitespace().next();
            match who {
                Some(who) => match roster.online_name(who) {
                    Some(name) => {
                        roster.set_level(&name, 0);
                        vec![format!("Removed operator level from {name}")]
                    }
                    None => vec![format!("No online player named {who}.")],
                },
                None => vec![cmd.usage.to_string()],
            }
        }
        _ => vec![format!("Unknown command: {name}.")],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn roster() -> Roster {
        Roster::new(&[("Admin".to_string(), 4)])
    }

    #[test]
    fn unknown_commands_say_so() {
        let out = run(&roster(), "Steve", 0, "fly");
        assert!(out[0].starts_with("Unknown command: fly"));
    }

    #[test]
    fn commands_need_their_level() {
        let out = run(&roster(), "Steve", 0, "say hi");
        assert_eq!(out, vec!["You don't have permission to use that command.".to_string()]);
        let out = run(&roster(), "Steve", 0, "op Steve 4");
        assert!(out[0].starts_with("You don't"));
    }

    #[test]
    fn help_lists_only_usable_commands() {
        let low = run(&roster(), "Steve", 0, "help");
        assert!(low.iter().all(|l| !l.starts_with("/op")));
        let high = run(&roster(), "Admin", 4, "help");
        assert!(high.iter().any(|l| l.starts_with("/op")));
    }

    #[test]
    fn op_sets_and_removes_levels() {
        let r = roster();
        r.join("Steve", [2; 16], crate::roster::Pose { x: 0.0, y: 64.0, z: 0.0, yaw: 0.0, pitch: 0.0, on_ground: true });
        assert_eq!(run(&r, "Console", CONSOLE_LEVEL, "op Steve 2"), vec!["Set Steve to level 2".to_string()]);
        assert_eq!(r.level("Steve"), 2);
        run(&r, "Console", CONSOLE_LEVEL, "deop Steve");
        assert_eq!(r.level("Steve"), 0);
    }

    #[test]
    fn op_needs_an_online_player_and_uses_their_real_name() {
        let r = roster();
        assert_eq!(run(&r, "Console", CONSOLE_LEVEL, "op Nobody 2"), vec!["No online player named Nobody.".to_string()]);
        assert_eq!(r.level("Nobody"), 0);
        r.join("AnoPhox", [1; 16], crate::roster::Pose { x: 0.0, y: 64.0, z: 0.0, yaw: 0.0, pitch: 0.0, on_ground: true });
        assert_eq!(run(&r, "Console", CONSOLE_LEVEL, "op anophox 4"), vec!["Set AnoPhox to level 4".to_string()]);
        assert_eq!(r.level("AnoPhox"), 4);
        assert_eq!(r.level("anophox"), 0);
        assert_eq!(run(&r, "Console", CONSOLE_LEVEL, "deop ANOPHOX"), vec!["Removed operator level from AnoPhox".to_string()]);
        assert_eq!(r.level("AnoPhox"), 0);
    }

    #[test]
    fn op_rejects_bad_levels() {
        let r = roster();
        let out = run(&r, "Console", CONSOLE_LEVEL, "op Steve 9");
        assert!(out[0].starts_with("/op"));
        assert_eq!(r.level("Steve"), 0);
    }

    #[test]
    fn tree_hides_commands_above_the_level() {
        let (low, _) = tree(0, false);
        let (high, _) = tree(4, false);
        assert!(high.len() > low.len());
        // Root lists help and list only at level 0.
        let root_low = &low[low.len() - 1];
        assert_eq!(root_low.children.len(), 2);
    }

    #[test]
    fn gamemode_completes_player_names_after_the_mode() {
        let r = roster();
        r.join("Steve", [2; 16], crate::roster::Pose { x: 0.0, y: 64.0, z: 0.0, yaw: 0.0, pitch: 0.0, on_ground: true });
        let c = completions_for(&r, "", 2, "gamemode creative St");
        assert_eq!(c.matches, vec!["Steve".to_string()]);
        assert_eq!(c.length, 2);
        assert!(completions_for(&r, "", 2, "gamemode creative").matches.is_empty());
    }

    #[test]
    fn setblock_suggests_tilde_for_each_coordinate() {
        let r = roster();
        assert!(completions_for(&r, "", 2, "setblock ").matches.contains(&"~".to_string()));
        assert!(completions_for(&r, "", 2, "setblock 1 ~").matches.contains(&"~".to_string()));
        assert!(completions_for(&r, "", 0, "setblock ").matches.is_empty());
    }

    #[test]
    fn completion_needs_op_level_and_a_player_prefix() {
        let r = roster();
        assert_eq!(completions_for(&r, "", 0, "op St").matches.len(), 0);
        let c = completions_for(&r, "", 4, "op ");
        assert_eq!((c.start, c.length), (3, 0));
        let c = completions_for(&r, "", 4, "op St");
        assert_eq!((c.start, c.length), (3, 2));
        assert!(completions_for(&r, "", 4, "op St 2").matches.is_empty());
    }

    #[test]
    fn every_suggesting_argument_sets_the_suggestions_flag() {
        // The client reads a suggestion string only when the flag is set, so a
        // mismatch makes the whole tree undecodable.
        for debug in [false, true] {
            for level in 0..=4 {
                let (nodes, _) = tree(level, debug);
                for node in &nodes {
                    if let Kind::Argument { name, suggest: true, .. } = node.kind {
                        assert!(node.flags & NODE_SUGGESTIONS != 0, "argument {name} at level {level}");
                    }
                }
            }
        }
    }

    #[test]
    fn declare_encodes_a_root_index() {
        let bytes = declare(4, false);
        assert!(!bytes.is_empty());
    }

    #[test]
    fn setblock_places_a_block_and_checks_arguments() {
        let r = roster();
        let out = run(&r, "Console", CONSOLE_LEVEL, "setblock 1 64 2 stone");
        assert_eq!(out, vec!["Set block at 1 64 2".to_string()]);
        assert_eq!(r.block(BlockPos::new(1, 64, 2)), 1);
        assert_eq!(run(&r, "Console", CONSOLE_LEVEL, "setblock 1 64 2 nope"), vec!["Unknown block: nope".to_string()]);
        // The console counts ~ from the spawn, which is (0, 64, 0) here.
        assert_eq!(run(&r, "Console", CONSOLE_LEVEL, "setblock ~-1 ~0 2 stone"), vec!["Set block at -1 64 2".to_string()]);
        assert_eq!(run(&r, "Console", CONSOLE_LEVEL, "setblock ~ ~1 ~ stone"), vec!["Set block at 0 65 0".to_string()]);
        assert!(run(&r, "Console", CONSOLE_LEVEL, "setblock ^1 64 2 stone")[0].starts_with("/setblock"));
        assert!(run(&r, "Console", CONSOLE_LEVEL, "setblock 1 64 2")[0].starts_with("/setblock"));
        assert!(run(&r, "Console", CONSOLE_LEVEL, "setblock 1 999 2 stone")[0].contains("outside"));
        assert!(run(&r, "Steve", 1, "setblock 1 64 2 stone")[0].starts_with("You don't"));
    }

    #[test]
    fn gamemode_takes_names_and_numbers() {
        assert_eq!(parse_mode("Creative"), Some(1));
        assert_eq!(parse_mode("3"), Some(3));
        assert_eq!(parse_mode("4"), None);
        assert_eq!(parse_mode("hard"), None);
    }

    #[test]
    fn gamemode_needs_a_mode_and_a_player_from_the_console() {
        let r = roster();
        assert!(run(&r, "Console", CONSOLE_LEVEL, "gamemode creative")[0].starts_with("/gamemode"));
        assert_eq!(run(&r, "Console", CONSOLE_LEVEL, "gamemode creative Nobody"), vec!["No online player named Nobody.".to_string()]);
        r.join("Steve", [3; 16], crate::roster::Pose { x: 0.0, y: 64.0, z: 0.0, yaw: 0.0, pitch: 0.0, on_ground: true });
        assert_eq!(run(&r, "Console", CONSOLE_LEVEL, "gamemode survival steve"), vec!["Set Steve to survival".to_string()]);
        assert_eq!(run(&r, "Steve", 2, "gamemode creative"), vec!["Set Steve to creative".to_string()]);
    }

    #[test]
    fn op_defaults_to_level_four() {
        let r = roster();
        r.join("Steve", [4; 16], crate::roster::Pose { x: 0.0, y: 64.0, z: 0.0, yaw: 0.0, pitch: 0.0, on_ground: true });
        assert_eq!(run(&r, "Console", CONSOLE_LEVEL, "op Steve"), vec!["Set Steve to level 4".to_string()]);
        assert_eq!(r.level("Steve"), 4);
    }

    #[test]
    fn debug_stat_toggles_per_player() {
        let mut r = roster();
        r.set_debug_utils(true);
        assert!(run(&r, "Console", CONSOLE_LEVEL, "debug stat cpu")[0].starts_with("Only players"));
        let pose = crate::roster::Pose { x: 0.5, y: 64.0, z: 0.5, yaw: 0.0, pitch: 0.0, on_ground: true };
        let _session = r.join("Steve", [2; 16], pose);
        assert_eq!(run(&r, "Steve", 4, "debug stat cpu"), vec!["cpu on.".to_string()]);
        assert_eq!(run(&r, "Steve", 4, "debug stat cpu"), vec!["cpu off.".to_string()]);
    }

    #[test]
    fn debug_block_area_and_uilist_need_a_player() {
        let mut r = roster();
        r.set_debug_utils(true);
        assert!(run(&r, "Console", CONSOLE_LEVEL, "debug block area 3 stone")[0].starts_with("Only players"));
        assert!(run(&r, "Console", CONSOLE_LEVEL, "debug block uilist")[0].starts_with("Only players"));
        assert!(run(&r, "Steve", 4, "debug block area 99 stone")[0].starts_with("Usage"));
        assert!(run(&r, "Steve", 4, "debug block area 2 nope")[0].starts_with("Usage"));
    }

    #[test]
    fn debug_block_area_fills_a_cube_under_the_player() {
        let mut r = roster();
        r.set_debug_utils(true);
        let pose = crate::roster::Pose { x: 0.5, y: 64.0, z: 0.5, yaw: 0.0, pitch: 0.0, on_ground: true };
        let _session = r.join("Steve", [2; 16], pose);
        assert_eq!(run(&r, "Steve", 4, "debug block area 3 stone"), vec!["Placed 27 blocks in a 3 x 3 x 3 cube under you.".to_string()]);
        let stone = crate::blocks::default_state("stone").unwrap();
        for y in 61..=63 {
            assert_eq!(r.block(BlockPos::new(0, y, 0)), stone, "layer {y} should be stone");
        }
        assert_ne!(r.block(BlockPos::new(0, 64, 0)), stone, "nothing placed at the player's feet");
    }

    #[test]
    fn debug_gui_opens_a_code_for_players_only() {
        let mut r = roster();
        r.set_debug_utils(true);
        assert!(run(&r, "Console", CONSOLE_LEVEL, "debug gui 12")[0].starts_with("Only players"));
        assert!(run(&r, "Steve", 4, "debug gui nope")[0].starts_with("Usage"));
        assert!(run(&r, "Steve", 4, "debug gui 300")[0].starts_with("Usage"));
    }

    #[test]
    fn debug_tps_toggles_only_with_debug_utils() {
        let mut r = roster();
        assert!(run(&r, "Console", CONSOLE_LEVEL, "debug tick display")[0].starts_with("Unknown command: debug"));
        r.set_debug_utils(true);
        r.join("Steve", [5; 16], crate::roster::Pose { x: 0.0, y: 64.0, z: 0.0, yaw: 0.0, pitch: 0.0, on_ground: true });
        assert_eq!(run(&r, "Steve", 4, "debug tick display"), vec!["Tick display on.".to_string()]);
        assert_eq!(run(&r, "Steve", 4, "debug tick display"), vec!["Tick display off.".to_string()]);
        assert!(run(&r, "Console", CONSOLE_LEVEL, "debug tick display")[0].starts_with("Only players"));
    }

    #[test]
    fn tick_goal_and_fixed_mode() {
        let mut r = roster();
        r.set_debug_utils(true);
        assert_eq!(run(&r, "Console", CONSOLE_LEVEL, "debug tick goal 40"), vec!["Tick goal set to 40 per second.".to_string()]);
        assert_eq!(r.tick_settings().0, 40.0);
        assert!(run(&r, "Console", CONSOLE_LEVEL, "debug tick goal -1")[0].starts_with("Tick goal must"));
        assert_eq!(run(&r, "Console", CONSOLE_LEVEL, "debug tick goal 5000"), vec!["Tick goal set to 5000 per second.".to_string()]);
        assert!(run(&r, "Console", CONSOLE_LEVEL, "debug tick goal nope")[0].starts_with("Tick goal must"));
        assert!(run(&r, "Console", CONSOLE_LEVEL, "debug tick fixed")[0].starts_with("Fixed ticks on at 5000"));
        assert!(r.tick_settings().1);
        assert!(run(&r, "Console", CONSOLE_LEVEL, "debug tick fixed")[0].starts_with("Fixed ticks off"));
        assert!(!r.tick_settings().1);
    }

    #[test]
    fn tick_goal_accepts_unlimited() {
        let mut r = roster();
        r.set_debug_utils(true);
        assert_eq!(run(&r, "Console", CONSOLE_LEVEL, "debug tick goal unlimited"), vec!["Tick goal unlimited.".to_string()]);
        assert!(r.tick_settings().0.is_infinite());
    }

    #[test]
    fn tick_goal_presets_and_pause() {
        let mut r = roster();
        r.set_debug_utils(true);
        assert_eq!(run(&r, "Console", CONSOLE_LEVEL, "debug tick goal 0"), vec!["Ticks paused.".to_string()]);
        assert_eq!(r.tick_settings().0, 0.0);
        assert_eq!(run(&r, "Console", CONSOLE_LEVEL, "debug tick goal 20"), vec!["Tick goal set to 20 per second.".to_string()]);
        assert_eq!(r.tick_settings().0, 20.0);
    }

    #[test]
    fn giveall_parses_pace_and_amount() {
        assert!(matches!(parse_pace("wait"), Some(GivePace::Tick)));
        assert!(matches!(parse_pace("20"), Some(GivePace::Every(_))));
        assert!(parse_pace("0").is_none());
        assert_eq!(parse_give_amount("1"), Some(GiveAmount::Count(1)));
        assert_eq!(parse_give_amount("stack"), Some(GiveAmount::Stack));
        assert_eq!(parse_give_amount("overstack"), Some(GiveAmount::Count(65)));
        assert!(parse_give_amount("0").is_none());
    }

    #[test]
    fn giveall_gives_then_removes_each_item() {
        let mut r = roster();
        r.set_debug_utils(true);
        r.join("Steve", [8; 16], crate::roster::Pose { x: 0.0, y: 64.0, z: 0.0, yaw: 0.0, pitch: 0.0, on_ground: true });
        assert!(run(&r, "Steve", 4, "debug item giveall wait 1").is_empty());
        assert!(run(&r, "Steve", 4, "debug item giveall wait 1")[0].contains("already"));
        let now = std::time::Instant::now();
        r.give_step(now); // gives item 0
        r.give_step(now); // removes it
        r.give_step(now); // gives item 1
        assert!(r.give_job_running());
    }

    #[test]
    fn list_names_online_players() {
        assert_eq!(run(&roster(), "Steve", 0, "list"), vec!["0 online: ".to_string()]);
    }
}
