//! Server commands, run from in-game chat and from the console.
//!
//! Each command needs an operator level (0 to 4). The console is always level 4.
//! Levels are kept by player name on the roster; see `Roster::level`.

use crate::blocks;
use crate::roster::Roster;
use sanctum::BlockPos;
use incantation::Writer;

/// Node flags in the command tree (declare_commands).
const NODE_ROOT: u8 = 0;
const NODE_LITERAL: u8 = 1;
const NODE_ARGUMENT: u8 = 2;
const NODE_EXECUTABLE: u8 = 0x04;
const NODE_SUGGESTIONS: u8 = 0x10;

/// Brigadier parser IDs used here.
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
    Command { name: "op", level: 4, usage: "/op <player> <0-4>", summary: "Set a player's operator level" },
    Command { name: "deop", level: 4, usage: "/deop <player>", summary: "Remove a player's operator level" },
    Command { name: "debug", level: 4, usage: "/debug", summary: "Debug utilities (server started with --debugutils)" },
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
        root_children.push(add(&mut nodes, NODE_LITERAL | NODE_EXECUTABLE, vec![], Kind::Literal("debug")));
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
            NODE_ARGUMENT | NODE_SUGGESTIONS,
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
            NODE_ARGUMENT,
            vec![block],
            Kind::Argument { name: "pos", parser: Parser::BlockPos, suggest: false },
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

/// Completes player names for `op` and `deop`, for a sender at `level`.
/// Other text gets no completions, since command names are in the tree.
pub fn completions(roster: &Roster, level: u8, text: &str) -> Completions {
    let text = text.strip_prefix('/').unwrap_or(text);
    let none = Completions { start: text.len(), length: 0, matches: Vec::new() };
    let parts: Vec<&str> = text.split(' ').collect();
    if parts.len() != 2 || !matches!(parts[0], "op" | "deop") {
        return none;
    }
    let needed = COMMANDS.iter().find(|c| c.name == parts[0]).map_or(u8::MAX, |c| c.level);
    if level < needed {
        return none;
    }
    let prefix = parts[1].to_lowercase();
    let matches = roster
        .player_names()
        .into_iter()
        .filter(|n| n.to_lowercase().starts_with(&prefix))
        .collect();
    Completions { start: text.len() - parts[1].len(), length: parts[1].len(), matches }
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
            let new_level = parts.next().and_then(|l| l.parse::<u8>().ok());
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
            if roster.debug_utils() {
                vec!["No debug utilities are installed yet.".to_string()]
            } else {
                vec![format!("Unknown command: {name}. Type /help for a list.")]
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
    fn completion_needs_op_level_and_a_player_prefix() {
        let r = roster();
        assert_eq!(completions(&r, 0, "op St").matches.len(), 0);
        let c = completions(&r, 4, "op ");
        assert_eq!((c.start, c.length), (3, 0));
        let c = completions(&r, 4, "op St");
        assert_eq!((c.start, c.length), (3, 2));
        assert!(completions(&r, 4, "op St 2").matches.is_empty());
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
    fn list_names_online_players() {
        assert_eq!(run(&roster(), "Steve", 0, "list"), vec!["0 online: ".to_string()]);
    }
}
