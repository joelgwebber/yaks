//! The person's own settings: `$XDG_CONFIG_HOME/yaks/config.yaml` (default `~/.config/yaks/config.yaml`),
//! never the farm's. It already holds the TUI's `keys:` (read by toque's keymap); this module reads
//! the rest, so the part of yaks that is *theirs* has one file and one place in the code.
//!
//! Today that is `open:`, where `yaks open` puts a yak or a view (yaks-60d4):
//!
//! ```yaml
//! open:
//!   in: [split, full]     # the places to try, in order (a single word is a list of one)
//!   split:
//!     direction: auto     # auto | right | left | below | above
//!     size: 40            # percent of the space it splits
//!     reuse: true         # one yaks pane per window, replaced on the next open
//!     focus: true         # the new split takes the keyboard
//!     command: ""         # your own multiplexer's split, `{cmd}` where the command goes
//! ```
//!
//! Leniently read: a missing file or key is the default, and what cannot be used (an unknown
//! place, a size out of range) is left out and said once, in a line, by the caller.

use crate::fields::{Fields, Value};
use std::path::PathBuf;

/// Where `yaks open` can put what it opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// A split of the multiplexer this runs in (tmux, Rex, or the person's own command).
    Split,
    /// This terminal: the TUI takes it.
    Full,
}

impl Place {
    pub fn parse(s: &str) -> Option<Place> {
        match s.trim().to_ascii_lowercase().as_str() {
            "split" | "pane" => Some(Place::Split),
            "full" | "fullscreen" => Some(Place::Full),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Place::Split => "split",
            Place::Full => "full",
        }
    }
}

/// Which way a split goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    /// Yaks chooses, from the shape of the terminal it runs in.
    Auto,
    Right,
    Left,
    Below,
    Above,
}

impl Direction {
    pub fn parse(s: &str) -> Option<Direction> {
        match s.trim().to_ascii_lowercase().as_str() {
            "auto" => Some(Direction::Auto),
            "right" => Some(Direction::Right),
            "left" => Some(Direction::Left),
            "below" | "down" | "bottom" => Some(Direction::Below),
            "above" | "up" | "top" => Some(Direction::Above),
            _ => None,
        }
    }
}

/// The `open:` section.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenConfig {
    pub order: Vec<Place>,
    pub direction: Direction,
    pub size: u8,
    pub reuse: bool,
    pub focus: bool,
    pub command: Option<String>,
}

impl Default for OpenConfig {
    fn default() -> Self {
        OpenConfig {
            order: vec![Place::Split, Place::Full],
            direction: Direction::Auto,
            size: 40,
            reuse: true,
            focus: true,
            command: None,
        }
    }
}

/// The path of the person's config file.
pub fn path() -> PathBuf {
    crate::views::config_home().join("yaks").join("config.yaml")
}

/// The `open:` section of the person's config, and what in it could not be used.
pub fn open() -> (OpenConfig, Vec<String>) {
    match std::fs::read_to_string(path()) {
        Ok(text) => parse_open(&text),
        Err(_) => (OpenConfig::default(), Vec::new()),
    }
}

fn truthy(v: &Value) -> Option<bool> {
    match v.as_str()?.trim().to_ascii_lowercase().as_str() {
        "true" | "yes" | "on" => Some(true),
        "false" | "no" | "off" => Some(false),
        _ => None,
    }
}

/// [`open`] over the text of the file.
pub fn parse_open(text: &str) -> (OpenConfig, Vec<String>) {
    let mut c = OpenConfig::default();
    let mut bad: Vec<String> = Vec::new();
    let fields = Fields::parse(text);
    let Some(open) = fields.get("open") else {
        return (c, bad);
    };
    if !matches!(open, Value::Map(_)) {
        if !matches!(open, Value::Null) {
            bad.push("open: is not a map".into());
        }
        return (c, bad);
    }
    if let Some(v) = open.get("in") {
        let mut order = Vec::new();
        for item in v
            .as_list()
            .iter()
            .map(|x| x.as_str())
            .chain(v.as_str().map(Some))
        {
            let Some(word) = item else { continue };
            match Place::parse(word) {
                Some(p) if !order.contains(&p) => order.push(p),
                Some(_) => {}
                None => bad.push(format!("open.in: `{}` is not split or full", word.trim())),
            }
        }
        if !order.is_empty() {
            c.order = order;
        }
    }
    if let Some(split) = open.get("split") {
        if let Some(d) = split.get("direction").and_then(Value::as_str) {
            match Direction::parse(d) {
                Some(d) => c.direction = d,
                None => bad.push(format!(
                    "open.split.direction: `{}` is not auto, right, left, below or above",
                    d.trim()
                )),
            }
        }
        if let Some(s) = split.get("size").and_then(Value::as_str) {
            match s.trim().trim_end_matches('%').parse::<u8>() {
                Ok(n) if (10..=90).contains(&n) => c.size = n,
                _ => bad.push(format!(
                    "open.split.size: `{}` is not a percent from 10 to 90",
                    s.trim()
                )),
            }
        }
        for (key, slot) in [("reuse", &mut c.reuse), ("focus", &mut c.focus)] {
            if let Some(v) = split.get(key) {
                match truthy(v) {
                    Some(b) => *slot = b,
                    None => bad.push(format!("open.split.{key}: not true or false")),
                }
            }
        }
        if let Some(cmd) = split.get("command").and_then(Value::as_str) {
            let cmd = cmd.trim();
            if !cmd.is_empty() {
                c.command = Some(cmd.to_string());
            }
        }
    }
    (c, bad)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_is_the_defaults() {
        assert_eq!(parse_open(""), (OpenConfig::default(), vec![]));
        assert_eq!(
            parse_open("keys: standard\n"),
            (OpenConfig::default(), vec![])
        );
        let d = OpenConfig::default();
        assert_eq!(
            (d.order, d.direction, d.size),
            (vec![Place::Split, Place::Full], Direction::Auto, 40)
        );
        assert!(d.reuse && d.focus && d.command.is_none());
    }

    #[test]
    fn it_reads_every_key() {
        let text = "keys: standard\nopen:\n  in: [full, split]\n  split:\n    direction: below\n    size: 30%\n    reuse: false\n    focus: no\n    command: \"zellij run -- {cmd}\"\n";
        let (c, bad) = parse_open(text);
        assert_eq!(bad, Vec::<String>::new());
        assert_eq!(c.order, vec![Place::Full, Place::Split]);
        assert_eq!(
            (c.direction, c.size, c.reuse, c.focus),
            (Direction::Below, 30, false, false)
        );
        assert_eq!(c.command.as_deref(), Some("zellij run -- {cmd}"));
    }

    #[test]
    fn a_single_word_is_a_list_of_one_and_old_names_are_accepted() {
        assert_eq!(parse_open("open:\n  in: full\n").0.order, vec![Place::Full]);
        assert_eq!(
            parse_open("open:\n  in: [pane, fullscreen, full]\n")
                .0
                .order,
            vec![Place::Split, Place::Full]
        );
        assert_eq!(
            parse_open("open:\n  split:\n    direction: down\n")
                .0
                .direction,
            Direction::Below
        );
    }

    #[test]
    fn what_cannot_be_used_is_left_out_and_said() {
        let (c, bad) = parse_open(
            "open:\n  in: [overlay, split]\n  split:\n    direction: sideways\n    size: 400\n    reuse: maybe\n",
        );
        assert_eq!(c.order, vec![Place::Split], "the usable word stays");
        assert_eq!(
            (c.direction, c.size, c.reuse),
            (Direction::Auto, 40, true),
            "the rest is the default"
        );
        assert_eq!(bad.len(), 4, "{bad:?}");
        assert!(
            bad.iter()
                .any(|b| b.contains("`overlay` is not split or full"))
        );
        assert!(parse_open("open: yes\n").1[0].contains("not a map"));
    }
}
