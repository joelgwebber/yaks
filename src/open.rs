//! `yaks open` (yaks-60d4): put a yak, note, dok, commit, code range or view where the person's
//! setup says: a split beside them in the multiplexer they already use, or this terminal.
//!
//! The same command for Pi, a shell and, later, a Rex block, because the settings are the person's
//! (`open:` in `~/.config/yaks/config.yaml`, [`crate::userconfig`]) and the logic is here, not in
//! each host. What it does:
//!
//! - **What**: a target is a view when `views::find` knows the word (`inbox`, `overdue`), else a
//!   link `yaks peek` reads. It is checked first (an unknown yak is an error on stderr, before
//!   anything opens: a split that opens and vanishes in a second says nothing).
//! - **Where**: the first of `--in` or the configured order that applies. `split` applies when
//!   there is a multiplexer: the person's own command, else tmux, else Rex. `full` always does.
//! - **How**: the split runs *this* binary (`current_exe`, not whatever `yaks` is first on the
//!   multiplexer's PATH, and not the npm launcher's `node` hop), in the same directory and with
//!   the same `YAKS_DIR`. One yaks pane per window: the next open replaces it (tmux marks the pane
//!   with the option `@yaks_open` and respawns it in place; Rex labels the block, splits the old one
//!   and closes it afterwards, so the new block takes the old one's slot). A replaced pane keeps
//!   its side and its share: `--dir` and `--size` only apply to the first open (and `direction`
//!   is null). The new split takes focus unless the config says not. `auto` picks the direction from the shape of
//!   the terminal it runs in.
//!
//! With `--json` it never takes the terminal: `full` is reported (`opened: false`, `argv`) for the
//! caller to run, as Pi does with its own terminal handoff. The multiplexer is told what to do
//! through its own command line, never by sending keys.

use crate::farm::Farm;
use crate::userconfig::{Direction, OpenConfig, Place};
use crate::{links, locate, neighbors, store, views};
use serde_json::{Value as Json, json};
use std::path::{Path, PathBuf};

/// The label Rex gives the block, and the value of the tmux pane option, that mark a yaks pane.
pub const MARK: &str = "yaks-open";
const TMUX_OPTION: &str = "@yaks_open";

// ---- the target -------------------------------------------------------------------------------

/// What a link written on the command line names (`peek`, `tui --open`, `open`): a link of this
/// farm, of a neighbour's, or the code repository's own host URL, which reads as the commit or
/// file it names.
pub fn cli_link(farm: &Farm, text: &str) -> links::Link {
    let cwd = std::env::current_dir().ok();
    let code = links::code_base(farm.root(), cwd.as_deref());
    let ids = store::all_ids(farm.root());
    let parsed = match neighbors::Neighbors::at(farm.root()).written(text, |s| ids.contains(s)) {
        Some(f) => links::Link::Foreign(f),
        None => links::parse(text, links::From::Cli, |s| ids.contains(s)),
    };
    locate::Space::new(farm.root(), code).read_url(parsed)
}

/// The link `yaks tui --open <arg>` opens on, or what is wrong with it. Anything the TUI's pane
/// cannot show (a URL, a place in another repository) and anything that is not there is refused
/// here, in words, before the terminal is taken.
pub fn tui_target(farm: &Farm, arg: &str) -> Result<links::Link, String> {
    let parsed = cli_link(farm, arg);
    let cwd = std::env::current_dir().ok();
    let code = links::code_base(farm.root(), cwd.as_deref());
    let bases = links::Bases {
        farm: farm.root(),
        code: code.as_deref(),
    };
    // `peek` is the check: it reads what the link names, with the reasons it gives.
    match links::peek(&parsed, &bases, 0) {
        Ok(_) => Ok(parsed),
        // An id-shaped word that is no yak is most likely a mistyped id; a farm path starts with `/`.
        Err(_)
            if !arg.contains(['/', '.', '#', ':'])
                && arg.contains('-')
                && matches!(&parsed, links::Link::Farm { .. }) =>
        {
            Err(format!(
                "{arg}: no such yak (a farm path starts with `/`, as `/doks/x.md`)"
            ))
        }
        Err(e) => Err(e.to_string()),
    }
}

/// What a request names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    /// The whole TUI.
    Tui,
    /// A view, by its key.
    View(String),
    /// A link `yaks tui --open` takes.
    Link(String),
}

impl Target {
    /// The arguments of `yaks` that open it.
    pub fn argv(&self) -> Vec<String> {
        match self {
            Target::Tui => vec!["tui".into()],
            Target::View(k) => vec!["tui".into(), "--view".into(), k.clone()],
            Target::Link(l) => vec!["tui".into(), "--open".into(), l.clone()],
        }
    }

    fn json(&self) -> Json {
        match self {
            Target::Tui => json!({"kind": "tui"}),
            Target::View(k) => json!({"kind": "view", "name": k}),
            Target::Link(l) => json!({"kind": "link", "link": l}),
        }
    }
}

/// Words that name a view though no view is called that.
fn view_alias(word: &str) -> &str {
    match word {
        "overdue" => "due",
        w => w,
    }
}

/// The target a word names, checked: a view if one answers to it, else a link that is there.
pub fn target(farm: &Farm, word: Option<&str>) -> Result<Target, String> {
    let Some(word) = word.map(str::trim).filter(|w| !w.is_empty()) else {
        return Ok(Target::Tui);
    };
    let all = views::load_views(farm.root());
    if let Some(i) = views::find(&all, view_alias(&word.to_lowercase())) {
        return Ok(Target::View(all[i].key.clone()));
    }
    tui_target(farm, word).map(|_| Target::Link(word.to_string()))
}

// ---- where ------------------------------------------------------------------------------------

/// What the process runs in, read once (and replaced whole by a test).
#[derive(Clone, Debug, Default)]
pub struct Env {
    pub tmux: Option<String>,
    pub tmux_pane: Option<String>,
    pub rex_block: Option<String>,
    pub yaks_dir: Option<String>,
    pub cwd: PathBuf,
    pub exe: PathBuf,
    /// The columns and rows of the terminal this runs in (the anchor pane's own size).
    pub term: Option<(u16, u16)>,
}

impl Env {
    pub fn current() -> Env {
        let var = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
        Env {
            tmux: var("TMUX"),
            tmux_pane: var("TMUX_PANE"),
            rex_block: var("REX_BLOCK"),
            yaks_dir: var("YAKS_DIR"),
            cwd: std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
            exe: std::env::current_exe().unwrap_or_else(|_| PathBuf::from("yaks")),
            term: terminal_size(),
        }
    }
}

/// The size of the controlling terminal, in columns and rows.
fn terminal_size() -> Option<(u16, u16)> {
    #[cfg(unix)]
    {
        use std::os::fd::AsRawFd;
        let tty = std::fs::File::open("/dev/tty").ok()?;
        let mut ws: libc::winsize = unsafe { std::mem::zeroed() };
        // SAFETY: a plain ioctl on an fd we hold, into a struct of the size it expects.
        let ok = unsafe { libc::ioctl(tty.as_raw_fd(), libc::TIOCGWINSZ, &mut ws) } == 0;
        (ok && ws.ws_col > 0 && ws.ws_row > 0).then_some((ws.ws_col, ws.ws_row))
    }
    #[cfg(not(unix))]
    {
        None
    }
}

/// A split's four directions: `auto` resolved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Right,
    Left,
    Below,
    Above,
}

impl Side {
    fn name(self) -> &'static str {
        match self {
            Side::Right => "right",
            Side::Left => "left",
            Side::Below => "below",
            Side::Above => "above",
        }
    }
}

/// `auto` is the shape of the terminal: a landscape one (columns at least twice the rows, cells
/// being about twice as tall as wide) with room for the new pane (at least 48 columns of it) goes
/// right, anything else below. Not known: right.
pub fn resolve_direction(d: Direction, term: Option<(u16, u16)>, size: u8) -> Side {
    match d {
        Direction::Right => Side::Right,
        Direction::Left => Side::Left,
        Direction::Below => Side::Below,
        Direction::Above => Side::Above,
        Direction::Auto => match term {
            Some((cols, rows))
                if cols >= rows.saturating_mul(2)
                    && u32::from(cols) * u32::from(size) / 100 >= 48 =>
            {
                Side::Right
            }
            Some(_) => Side::Below,
            None => Side::Right,
        },
    }
}

/// Which multiplexer would take a split.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mux {
    Command,
    Tmux,
    Rex,
}

impl Mux {
    fn name(self) -> &'static str {
        match self {
            Mux::Command => "command",
            Mux::Tmux => "tmux",
            Mux::Rex => "rex",
        }
    }
}

/// The person's own command wins; then tmux (innermost, even inside Rex); then Rex.
pub fn multiplexer(cfg: &OpenConfig, env: &Env) -> Option<Mux> {
    if cfg.command.is_some() {
        Some(Mux::Command)
    } else if env.tmux.is_some() {
        Some(Mux::Tmux)
    } else if env.rex_block.is_some() {
        Some(Mux::Rex)
    } else {
        None
    }
}

/// The first place of `order` that applies, or the one asked for.
pub fn choose(
    order: &[Place],
    asked: Option<Place>,
    cfg: &OpenConfig,
    env: &Env,
) -> Result<(Place, Option<Mux>), String> {
    let mux = multiplexer(cfg, env);
    let applies = |p: Place| p == Place::Full || mux.is_some();
    let place = match asked {
        Some(p) if applies(p) => p,
        Some(_) => return Err(no_multiplexer()),
        None => order
            .iter()
            .copied()
            .find(|p| applies(*p))
            .ok_or_else(no_multiplexer)?,
    };
    Ok((place, (place == Place::Split).then_some(mux).flatten()))
}

fn no_multiplexer() -> String {
    "no multiplexer to split: not in tmux or Rex, and no `open.split.command` in ~/.config/yaks/config.yaml".into()
}

// ---- the command lines ------------------------------------------------------------------------

/// A word quoted for `sh`.
pub fn shell_quote(word: &str) -> String {
    let plain = !word.is_empty()
        && word
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_@%+=:,./-".contains(&b));
    if plain {
        word.to_string()
    } else {
        format!("'{}'", word.replace('\'', "'\\''"))
    }
}

/// `exe tui ...` as one line for a shell.
pub fn command_line(exe: &Path, argv: &[String]) -> String {
    std::iter::once(exe.to_string_lossy().into_owned())
        .chain(argv.iter().cloned())
        .map(|w| shell_quote(&w))
        .collect::<Vec<_>>()
        .join(" ")
}

/// tmux's arguments to split beside `env.tmux_pane`.
pub fn tmux_split(cfg: &OpenConfig, env: &Env, side: Side, size: u8, line: &str) -> Vec<String> {
    let mut a: Vec<String> = vec!["split-window".into()];
    if !cfg.focus {
        a.push("-d".into());
    }
    a.push(
        if matches!(side, Side::Right | Side::Left) {
            "-h"
        } else {
            "-v"
        }
        .into(),
    );
    if matches!(side, Side::Left | Side::Above) {
        a.push("-b".into());
    }
    a.extend([
        "-l".into(),
        format!("{size}%"),
        "-c".into(),
        env.cwd.to_string_lossy().into_owned(),
    ]);
    if let Some(d) = &env.yaks_dir {
        a.extend(["-e".into(), format!("YAKS_DIR={d}")]);
    }
    a.extend(["-P".into(), "-F".into(), "#{pane_id}".into()]);
    if let Some(p) = &env.tmux_pane {
        a.extend(["-t".into(), p.clone()]);
    }
    a.push(line.to_string());
    a
}

/// Rex's arguments to split `anchor`: Pi's block, or the earlier yaks pane to replace.
pub fn rex_split(
    cfg: &OpenConfig,
    env: &Env,
    anchor: Option<&str>,
    side: Side,
    size: u8,
    exe: &Path,
    argv: &[String],
) -> Vec<String> {
    let mut a: Vec<String> = vec![
        "split".into(),
        format!("--split={}", side.name()),
        "--ratio".into(),
        size.to_string(),
    ];
    a.extend([
        "--label".into(),
        MARK.into(),
        "--cwd".into(),
        env.cwd.to_string_lossy().into_owned(),
        "--json".into(),
    ]);
    if !cfg.focus {
        a.push("--focus=false".into());
    }
    if env.yaks_dir.is_some() {
        a.extend(["--env".into(), "YAKS_DIR".into()]);
    }
    if let Some(b) = anchor {
        a.extend(["-b".into(), b.to_string()]);
    }
    a.push("--".into());
    a.push(exe.to_string_lossy().into_owned());
    a.extend(argv.iter().cloned());
    a
}

/// The person's own command, with `{cmd}` (or the end) the line.
pub fn custom_command(template: &str, line: &str) -> String {
    if template.contains("{cmd}") {
        template.replacen("{cmd}", line, 1)
    } else {
        format!("{template} {line}")
    }
}

/// The ids of the Rex blocks that are ours (labelled) in the window of `anchor`, from
/// `rex block ls --json`.
pub fn rex_ours(ls: &Json, anchor: &str) -> Vec<String> {
    let blocks = ls
        .get("blocks")
        .and_then(Json::as_array)
        .or_else(|| ls.as_array())
        .cloned()
        .unwrap_or_default();
    let field = |b: &Json, k: &str| b.get(k).and_then(Json::as_str).map(str::to_string);
    let window = blocks
        .iter()
        .find(|b| field(b, "block_id").as_deref() == Some(anchor))
        .and_then(|b| field(b, "window_id"));
    blocks
        .iter()
        .filter(|b| field(b, "label").as_deref() == Some(MARK))
        .filter(|b| window.is_none() || field(b, "window_id") == window)
        .filter_map(|b| field(b, "block_id"))
        .filter(|id| id != anchor)
        .collect()
}

/// The ids of the tmux panes marked ours, from `list-panes -F '#{pane_id} #{@yaks_open}'`.
pub fn tmux_ours(listing: &str) -> Vec<String> {
    listing
        .lines()
        .filter_map(|l| {
            let mut w = l.split_whitespace();
            let (id, flag) = (w.next()?, w.next()?);
            (flag == "1").then(|| id.to_string())
        })
        .collect()
}

// ---- doing it ---------------------------------------------------------------------------------

/// What was asked, after the flags and the config met.
#[derive(Clone, Debug)]
pub struct Request {
    pub place: Option<Place>,
    pub direction: Option<Direction>,
    pub size: Option<u8>,
    pub dry_run: bool,
}

/// What happened (or, with `dry_run`, would).
#[derive(Debug)]
pub struct Outcome {
    pub placement: Place,
    pub via: Option<Mux>,
    pub opened: bool,
    pub reused: bool,
    pub pane: Option<String>,
    pub side: Option<Side>,
    pub argv: Vec<String>,
    pub target: Target,
}

impl Outcome {
    pub fn json(&self, exe: &Path) -> Json {
        json!({
            "target": self.target.json(),
            "placement": self.placement.as_str(),
            "via": self.via.map(Mux::name),
            "opened": self.opened,
            "reused": self.reused,
            "pane": self.pane,
            "direction": self.side.map(Side::name),
            "argv": self.argv,
            "exe": exe.to_string_lossy(),
        })
    }

    pub fn say(&self) -> String {
        match (self.opened, self.via) {
            (true, Some(m)) => format!(
                "opened in a {} split{}",
                m.name(),
                if self.reused {
                    " (the yaks pane, replaced)"
                } else {
                    ""
                }
            ),
            (false, Some(m)) => format!("would open in a {} split", m.name()),
            _ => "would open in this terminal".to_string(),
        }
    }
}

/// Run `program args`, returning (success, stdout, stderr).
fn exec(program: &str, args: &[String]) -> Result<(bool, String, String), String> {
    #[allow(clippy::disallowed_methods)]
    // the person's multiplexer: tmux or rex (or their own command)
    let out = std::process::Command::new(program)
        .args(args)
        .stdin(std::process::Stdio::null())
        .output()
        .map_err(|e| format!("could not run {program}: {e}"))?;
    Ok((
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    ))
}

fn must(program: &str, args: &[String]) -> Result<String, String> {
    let (ok, out, err) = exec(program, args)?;
    if ok {
        Ok(out)
    } else {
        let first = err.lines().next().unwrap_or("").trim();
        Err(format!(
            "{program} {}: {}",
            args.first().map(String::as_str).unwrap_or(""),
            if first.is_empty() { "failed" } else { first }
        ))
    }
}

/// Open `target` as `req` and the config say, in `env`.
pub fn open(target: Target, cfg: &OpenConfig, req: &Request, env: &Env) -> Result<Outcome, String> {
    let argv = target.argv();
    let (placement, mux) = choose(&cfg.order, req.place, cfg, env)?;
    let mut out = Outcome {
        placement,
        via: mux,
        opened: false,
        reused: false,
        pane: None,
        side: None,
        argv: argv.clone(),
        target,
    };
    let Some(mux) = mux else {
        return Ok(out); // full: the caller runs it
    };
    let size = req.size.unwrap_or(cfg.size);
    let side = resolve_direction(req.direction.unwrap_or(cfg.direction), env.term, size);
    out.side = Some(side);
    if req.dry_run {
        return Ok(out);
    }
    let line = command_line(&env.exe, &argv);
    match mux {
        Mux::Command => {
            let template = cfg.command.as_deref().unwrap_or_default();
            must("sh", &["-c".to_string(), custom_command(template, &line)])?;
        }
        Mux::Tmux => {
            let target_pane = env.tmux_pane.clone();
            let mut reused = None;
            if cfg.reuse {
                let mut ls: Vec<String> = vec!["list-panes".into()];
                if let Some(p) = &target_pane {
                    ls.extend(["-t".into(), p.clone()]);
                }
                ls.extend(["-F".into(), format!("#{{pane_id}} #{{{TMUX_OPTION}}}")]);
                if let Ok((true, listing, _)) = exec("tmux", &ls) {
                    reused = tmux_ours(&listing).into_iter().next();
                }
            }
            if let Some(id) = reused {
                let mut re: Vec<String> =
                    vec!["respawn-pane".into(), "-k".into(), "-t".into(), id.clone()];
                re.extend([
                    "-c".into(),
                    env.cwd.to_string_lossy().into_owned(),
                    line.clone(),
                ]);
                must("tmux", &re)?;
                if cfg.focus {
                    must("tmux", &["select-pane".into(), "-t".into(), id.clone()])?;
                }
                out.reused = true;
                out.pane = Some(id);
            } else {
                let printed = must("tmux", &tmux_split(cfg, env, side, size, &line))?;
                let id = printed.lines().next().unwrap_or("").trim().to_string();
                if !id.is_empty() {
                    let _ = exec(
                        "tmux",
                        &[
                            "set-option".into(),
                            "-p".into(),
                            "-t".into(),
                            id.clone(),
                            TMUX_OPTION.into(),
                            "1".into(),
                        ],
                    );
                    out.pane = Some(id);
                }
            }
        }
        Mux::Rex => {
            let mut old: Vec<String> = Vec::new();
            if cfg.reuse {
                if let (Some(anchor), Ok((true, ls, _))) = (
                    &env.rex_block,
                    exec("rex", &["block".into(), "ls".into(), "--json".into()]),
                ) {
                    if let Ok(v) = serde_json::from_str::<Json>(&ls) {
                        old = rex_ours(&v, anchor);
                    }
                }
            }
            // Replacing: split the old pane and close it afterwards, so the new one takes its
            // slot, with its side and its share, whichever side the temporary split is on. (Closing
            // first and splitting Pi again resolves `auto` from Pi's pane, which the first split
            // made narrower: the second open went below.) If the split fails the old pane stays.
            let from = old.first().cloned().or_else(|| env.rex_block.clone());
            let ratio = if old.is_empty() { size } else { 50 };
            let printed = must(
                "rex",
                &rex_split(cfg, env, from.as_deref(), side, ratio, &env.exe, &argv),
            )?;
            for id in &old {
                if exec("rex", &["block".into(), "close".into(), id.clone()]).is_ok_and(|r| r.0) {
                    out.reused = true;
                }
            }
            out.pane = serde_json::from_str::<Json>(&printed).ok().and_then(|v| {
                v.get("block_id")
                    .or_else(|| v.get("block").and_then(|b| b.get("block_id")))
                    .and_then(Json::as_str)
                    .map(str::to_string)
            });
        }
    }
    if out.reused {
        // A replaced pane keeps the side it had: none was chosen this time.
        out.side = None;
    }
    out.opened = true;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env() -> Env {
        Env {
            tmux: Some("/tmp/tmux-1/default,1,0".into()),
            tmux_pane: Some("%3".into()),
            rex_block: Some("block:anchor".into()),
            yaks_dir: Some("/farm".into()),
            cwd: PathBuf::from("/work"),
            exe: PathBuf::from("/opt/yaks"),
            term: Some((200, 46)),
        }
    }

    #[test]
    fn the_target_becomes_the_tuis_arguments() {
        assert_eq!(Target::Tui.argv(), ["tui"]);
        assert_eq!(
            Target::View("inbox".into()).argv(),
            ["tui", "--view", "inbox"]
        );
        assert_eq!(
            Target::Link("yaks-1#a b".into()).argv(),
            ["tui", "--open", "yaks-1#a b"]
        );
    }

    #[test]
    fn auto_reads_the_shape_of_the_terminal() {
        let auto = |c, r| resolve_direction(Direction::Auto, Some((c, r)), 40);
        assert_eq!(
            auto(200, 46),
            Side::Right,
            "a landscape terminal: side by side"
        );
        assert_eq!(
            auto(120, 50),
            Side::Right,
            "2.4:1 and 48 columns for the pane"
        );
        assert_eq!(
            auto(100, 50),
            Side::Below,
            "2:1 but a 40-column pane is too narrow"
        );
        assert_eq!(auto(80, 50), Side::Below, "tall: stack");
        assert_eq!(
            resolve_direction(Direction::Auto, None, 40),
            Side::Right,
            "unknown: right"
        );
        assert_eq!(
            resolve_direction(Direction::Left, Some((80, 50)), 40),
            Side::Left,
            "named wins"
        );
    }

    #[test]
    fn the_multiplexer_is_the_persons_command_then_tmux_then_rex() {
        let mut cfg = OpenConfig::default();
        assert_eq!(
            multiplexer(&cfg, &env()),
            Some(Mux::Tmux),
            "tmux is innermost even inside Rex"
        );
        let rex_only = Env {
            tmux: None,
            ..env()
        };
        assert_eq!(multiplexer(&cfg, &rex_only), Some(Mux::Rex));
        assert_eq!(multiplexer(&cfg, &Env::default()), None);
        cfg.command = Some("zellij run -- {cmd}".into());
        assert_eq!(
            multiplexer(&cfg, &env()),
            Some(Mux::Command),
            "theirs first"
        );
    }

    #[test]
    fn where_is_the_first_place_that_applies_or_the_one_asked_for() {
        let cfg = OpenConfig::default();
        assert_eq!(
            choose(&cfg.order, None, &cfg, &env()).unwrap().0,
            Place::Split
        );
        let bare = Env::default();
        assert_eq!(
            choose(&cfg.order, None, &cfg, &bare).unwrap(),
            (Place::Full, None),
            "no multiplexer: this terminal"
        );
        assert!(
            choose(&cfg.order, Some(Place::Split), &cfg, &bare)
                .unwrap_err()
                .contains("no multiplexer")
        );
        assert_eq!(
            choose(&cfg.order, Some(Place::Full), &cfg, &env())
                .unwrap()
                .0,
            Place::Full
        );
        assert!(
            choose(&[Place::Split], None, &cfg, &bare).is_err(),
            "split only, and nowhere to split"
        );
    }

    #[test]
    fn tmux_splits_beside_pi_with_the_options_as_asked() {
        let cfg = OpenConfig::default();
        let a = tmux_split(&cfg, &env(), Side::Right, 40, "/opt/yaks tui --open yaks-1");
        assert_eq!(
            a.join(" "),
            "split-window -h -l 40% -c /work -e YAKS_DIR=/farm -P -F #{pane_id} -t %3 /opt/yaks tui --open yaks-1"
        );
        let b = tmux_split(
            &OpenConfig {
                focus: false,
                ..cfg.clone()
            },
            &Env {
                yaks_dir: None,
                tmux_pane: None,
                ..env()
            },
            Side::Above,
            30,
            "x",
        );
        assert_eq!(
            b.join(" "),
            "split-window -d -v -b -l 30% -c /work -P -F #{pane_id} x"
        );
        assert!(tmux_split(&cfg, &env(), Side::Left, 40, "x").contains(&"-b".to_string()));
    }

    #[test]
    fn rex_splits_the_anchor_with_a_label_and_the_options_as_asked() {
        let a = rex_split(
            &OpenConfig::default(),
            &env(),
            Some("block:anchor"),
            Side::Below,
            35,
            Path::new("/opt/yaks"),
            &["tui".into(), "--view".into(), "inbox".into()],
        );
        assert_eq!(
            a.join(" "),
            "split --split=below --ratio 35 --label yaks-open --cwd /work --json --env YAKS_DIR -b block:anchor -- /opt/yaks tui --view inbox"
        );
        let b = rex_split(
            &OpenConfig {
                focus: false,
                ..OpenConfig::default()
            },
            &Env {
                yaks_dir: None,
                ..env()
            },
            None,
            Side::Right,
            40,
            Path::new("y"),
            &[],
        );
        assert!(b.contains(&"--focus=false".to_string()) && !b.contains(&"--env".to_string()));
        assert!(
            !b.contains(&"-b".to_string()),
            "no anchor: Rex's focused block"
        );
        // the earlier pane as the anchor, for a replace
        let c = rex_split(
            &OpenConfig::default(),
            &env(),
            Some("block:old"),
            Side::Right,
            50,
            Path::new("y"),
            &[],
        );
        assert_eq!(
            c.windows(2).find(|w| w[0] == "-b").map(|w| &w[1]),
            Some(&"block:old".to_string())
        );
    }

    #[test]
    fn our_panes_are_found_by_what_the_multiplexer_says() {
        assert_eq!(tmux_ours("%1 \n%2 1\n%3 0\n%4 1\n"), ["%2", "%4"]);
        let ls = json!({"blocks": [
            {"block_id": "b1", "label": "shell", "window_id": "w1"},
            {"block_id": "b2", "label": "yaks-open", "window_id": "w1"},
            {"block_id": "b3", "label": "yaks-open", "window_id": "w2"},
            {"block_id": "b4", "label": "shell", "window_id": "w2"}]});
        assert_eq!(
            rex_ours(&ls, "b1"),
            ["b2"],
            "only ours, only in the anchor's window"
        );
        assert_eq!(rex_ours(&ls, "b4"), ["b3"]);
        assert_eq!(rex_ours(&json!([]), "b1"), Vec::<String>::new());
    }

    #[test]
    fn a_line_for_a_shell_is_quoted_and_a_template_takes_it() {
        assert_eq!(
            command_line(
                Path::new("/opt/y aks"),
                &["tui".into(), "--open".into(), "it's".into()]
            ),
            "'/opt/y aks' tui --open 'it'\\''s'"
        );
        assert_eq!(
            custom_command("zellij run -- {cmd}", "yaks tui"),
            "zellij run -- yaks tui"
        );
        assert_eq!(
            custom_command("wezterm cli split-pane --", "yaks tui"),
            "wezterm cli split-pane -- yaks tui"
        );
    }

    #[test]
    fn full_is_reported_not_run_and_a_dry_run_changes_nothing() {
        let cfg = OpenConfig::default();
        let req = Request {
            place: Some(Place::Full),
            direction: None,
            size: None,
            dry_run: false,
        };
        let o = open(Target::Link("yaks-1".into()), &cfg, &req, &env()).unwrap();
        assert_eq!((o.placement, o.opened, o.via), (Place::Full, false, None));
        assert_eq!(o.argv, ["tui", "--open", "yaks-1"]);
        let dry = Request {
            place: None,
            direction: None,
            size: None,
            dry_run: true,
        };
        let o = open(Target::Tui, &cfg, &dry, &env()).unwrap();
        assert_eq!(
            (o.placement, o.opened, o.via, o.side),
            (Place::Split, false, Some(Mux::Tmux), Some(Side::Right))
        );
        assert!(o.say().starts_with("would open in a tmux split"));
    }
}
