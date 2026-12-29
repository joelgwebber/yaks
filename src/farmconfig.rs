//! The farm's `config.yaml` (the global -> herd cascade) and `yaks init`.
//! Split out of `store` (yaks-f734).

use crate::farmschema::SCHEMA;
use crate::layout::all_ids;
use crate::layout::ensure_lock_ignored;
use anyhow::{Context, Result};
use std::fs;
use std::path::Path;

/// Per-herd config overrides within a farm. A field left `None`/empty inherits
/// the farm-global value (a single-level global -> herd cascade).
#[derive(Clone, Default)]
pub struct HerdConfig {
    pub default_type: Option<String>,
    pub default_priority: Option<u8>,
    /// Verify commands for this herd, keyed by label (plus `default`); cascades
    /// over the global `verify` map per lookup key.
    pub verify: std::collections::HashMap<String, String>,
}

/// Config read from `.yaks/config.yaml` (only the keys we use).
#[derive(Clone)]
pub struct Config {
    pub prefix: String,
    /// True only when `config.yaml` actually names a default herd (`herd:` or
    /// the legacy `prefix:`). `prefix` alone can't say: it holds the built-in
    /// "yak" when config is silent, which is indistinguishable from an explicit
    /// `herd: yak`. `create` needs the difference (yaks-b47b).
    pub prefix_declared: bool,
    pub default_type: String,
    pub default_priority: u8,
    /// When true (the default), the TUI draws the images of a top-level
    /// body paragraph in place under it (yaks-0bf0, yaks-0370); false keeps it a `🖼 alt` link row.
    /// For a terminal whose image protocol misbehaves.
    pub inline_images: bool,
    /// Optional default verification commands, keyed by label (plus a `default`
    /// key). A yak with no explicit `verify:` field resolves its command here by
    /// label. The project's levers, named once (see `resolve_verify`).
    pub verify: std::collections::HashMap<String, String>,
    /// Declared herds (id prefixes) within this farm and their overrides. Keys
    /// are the *known-herd set* used by the UI pickers; each value overrides the
    /// farm globals for yaks in that herd. Empty means a single implicit herd
    /// equal to `prefix` (back-compat).
    pub herds: std::collections::HashMap<String, HerdConfig>,
    /// How often the TUI syncs the farm in the background (`sync_interval:`);
    /// `None` when switched off (`0` / `off`). Farm-wide: not per herd.
    pub sync_interval: Option<std::time::Duration>,
    /// The oldest yaks this farm asks for (`min_version:`, e.g. `0.0.31`); an
    /// older binary warns on every command and in the TUI, but still runs
    /// ([`min_version_notice`]). Set before a schema bump, so every machine
    /// upgrades before `yaks migrate` makes old binaries refuse the farm.
    pub min_version: Option<String>,
    /// The farm's time zone as `timezone:` names it (an IANA name, yaks-ac6a).
    /// Farm-wide: not per herd. Read it through [`Config::zone`].
    pub timezone: Option<String>,
    /// Other farms this one links into (`neighbors:`, yaks-1588), in file
    /// order. Farm-wide: not per herd. Read them through
    /// [`crate::neighbors::Neighbors`]; a malformed entry is in
    /// [`Config::neighbor_problems`], not here.
    pub neighbors: Vec<NeighborConfig>,
    /// One line per `neighbors:` entry that could not be read (what `doctor`
    /// reports).
    pub neighbor_problems: Vec<String>,
}

/// One `neighbors:` entry of `config.yaml`, as written:
///
/// ```yaml
/// neighbors:
///   potemkin:
///     url: https://github.com/fullstorydev/potemkin
///     herds: [potemkin]   # optional: the herds it holds, default the name
///     branch: yaks        # optional: its farm branch, default `yaks`
///     host: github        # optional: the forge of a custom domain
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NeighborConfig {
    pub name: String,
    pub url: String,
    pub herds: Vec<String>,
    pub branch: String,
    pub host: Option<String>,
}

/// The farm branch of a neighbour that does not say.
pub const DEFAULT_NEIGHBOR_BRANCH: &str = "yaks";

/// The `neighbors:` map of a parsed `config.yaml`: the entries it could read,
/// and a line for each it could not.
fn read_neighbors(v: &crate::fields::Value) -> (Vec<NeighborConfig>, Vec<String>) {
    use crate::fields::Value;
    let (mut out, mut bad) = (Vec::new(), Vec::new());
    let Value::Map(entries) = v else {
        if !matches!(v, Value::Null) {
            bad.push("neighbors: is not a map of name -> {url: ...}".to_string());
        }
        return (out, bad);
    };
    for (name, e) in entries {
        let text = |k: &str| {
            e.get(k)
                .and_then(Value::as_str)
                .map(|s| s.trim().to_string())
        };
        let Some(url) = text("url").filter(|u| !u.is_empty()) else {
            bad.push(format!(
                "neighbors: {name}: no `url:` (the neighbour's repository)"
            ));
            continue;
        };
        let herds: Vec<String> = match e.get("herds") {
            None | Some(Value::Null) => vec![name.clone()],
            Some(h) => h
                .as_list()
                .iter()
                .filter_map(|x| x.as_str().map(|s| s.trim().to_string()))
                .filter(|s| !s.is_empty())
                .collect(),
        };
        if herds.is_empty() {
            bad.push(format!("neighbors: {name}: `herds:` names no herd"));
            continue;
        }
        out.push(NeighborConfig {
            name: name.clone(),
            url,
            herds,
            branch: text("branch")
                .filter(|b| !b.is_empty())
                .unwrap_or_else(|| DEFAULT_NEIGHBOR_BRANCH.to_string()),
            host: text("host").filter(|h| !h.is_empty()),
        });
    }
    (out, bad)
}

/// The TUI's background sync interval when `config.yaml` is silent.
pub const DEFAULT_SYNC_INTERVAL: std::time::Duration = std::time::Duration::from_secs(300);

/// Parse a `sync_interval:` value: seconds (`90`) or a number with a unit
/// (`30s`, `5m`, `2h`). `0` and `off` (or `false`, which is what YAML makes of
/// an unquoted `off`) switch it off: `Some(None)`. `None` for anything else, so
/// a typo keeps the default rather than silently turning syncing off.
pub fn parse_sync_interval(s: &str) -> Option<Option<std::time::Duration>> {
    let s = s.trim().to_ascii_lowercase();
    if matches!(s.as_str(), "off" | "false") {
        return Some(None);
    }
    let (digits, unit) = match s.char_indices().find(|(_, c)| !c.is_ascii_digit()) {
        Some((i, _)) => s.split_at(i),
        None => (s.as_str(), "s"),
    };
    let n: u64 = digits.parse().ok()?;
    let secs = n.checked_mul(match unit {
        "s" => 1,
        "m" => 60,
        "h" => 3600,
        _ => return None,
    })?;
    Some((secs > 0).then(|| std::time::Duration::from_secs(secs)))
}

impl Config {
    /// The known-herd set: the declared `herds` keys (sorted), or just `prefix`
    /// when none are declared. Powers the create/TUI herd picker (consumed by
    /// yaks-3290).
    #[allow(dead_code)]
    pub fn known_herds(&self) -> Vec<String> {
        if self.herds.is_empty() {
            return vec![self.prefix.clone()];
        }
        let mut v: Vec<String> = self.herds.keys().cloned().collect();
        v.sort();
        v
    }

    /// The farm's clock for calendar dates: `timezone:`, else the machine's
    /// zone. A name the tz database does not know also falls back to the
    /// machine's zone; [`Config::timezone_problem`] says so.
    pub fn zone(&self) -> crate::zone::Zone {
        self.timezone
            .as_deref()
            .and_then(crate::zone::Zone::parse)
            .unwrap_or_default()
    }

    /// Why `timezone:` is not in force, when it names a zone the tz database
    /// does not know (the farm then keeps the machine's zone).
    pub fn timezone_problem(&self) -> Option<String> {
        let name = self.timezone.as_deref()?;
        crate::zone::Zone::parse(name).is_none().then(|| {
            format!(
                "timezone: {name:?} in config.yaml is not an IANA zone name (like America/New_York); using this machine's zone"
            )
        })
    }

    /// Default type for a new yak in `herd`: the herd override, else the global.
    pub fn default_type_for(&self, herd: &str) -> String {
        self.herds
            .get(herd)
            .and_then(|h| h.default_type.clone())
            .unwrap_or_else(|| self.default_type.clone())
    }

    /// Default priority for a new yak in `herd`: the herd override, else global.
    pub fn default_priority_for(&self, herd: &str) -> u8 {
        self.herds
            .get(herd)
            .and_then(|h| h.default_priority)
            .unwrap_or(self.default_priority)
    }

    /// Resolve a default verify command for a yak's labels, cascading each
    /// lookup key herd -> global: the first of `labels` with an entry (label
    /// order), else the `default` entry, else none. `herd` is the yak's herd
    /// (its id prefix); pass `None` to consult only the globals. The yak's own
    /// explicit `verify:` field always wins over this.
    pub fn resolve_verify(&self, tags: &[String], herd: Option<&str>) -> Option<String> {
        let hc = herd.and_then(|h| self.herds.get(h));
        let get = |k: &str| {
            hc.and_then(|h| h.verify.get(k))
                .or_else(|| self.verify.get(k))
                .cloned()
        };
        tags.iter().find_map(|l| get(l)).or_else(|| get("default"))
    }
}

/// Read `.yaks/config.yaml`; missing file/keys fall back to the built-in
/// defaults (prefix "yak", type "task", priority 3).
pub fn read_config(root: &Path) -> Config {
    let mut c = Config {
        prefix: "yak".to_string(),
        prefix_declared: false,
        default_type: "task".to_string(),
        default_priority: 3,
        inline_images: true,
        verify: std::collections::HashMap::new(),
        herds: std::collections::HashMap::new(),
        sync_interval: Some(DEFAULT_SYNC_INTERVAL),
        min_version: None,
        timezone: None,
        neighbors: Vec::new(),
        neighbor_problems: Vec::new(),
    };
    if let Ok(text) = fs::read_to_string(root.join("config.yaml")) {
        // `neighbors:` nests deeper than the line pass below reads: the
        // frontmatter parser (block and flow maps) reads that one entry.
        let fields = crate::fields::Fields::parse(&text);
        if fields.contains("neighbors") {
            match fields.get("neighbors") {
                Some(v) => (c.neighbors, c.neighbor_problems) = read_neighbors(&v),
                None => c
                    .neighbor_problems
                    .push("neighbors: could not be read as YAML".to_string()),
            }
        }
        // A tiny indent-aware pass over the small YAML subset we emit: top-level
        // scalars, a nested `verify:` map, and a `herds:` map of per-herd blocks
        // (each with its own scalars + `verify:`). Canonical nesting is 2 spaces
        // per level: herd name at 2, herd fields at 4, herd verify labels at 6.
        #[derive(PartialEq)]
        enum Sec {
            Top,
            GlobalVerify,
            Herds,
            /// `neighbors:`, read above by the frontmatter parser: skipped here.
            Neighbors,
        }
        let mut sec = Sec::Top;
        let mut cur_herd: Option<String> = None;
        let mut herd_verify = false;
        for line in text.lines() {
            let bare = line.trim();
            // Skip blanks and comments anywhere. Comments have no `:` (or a
            // stray one inside prose), so without this they'd fall through to
            // the no-colon `else` below and reset an open block — silently
            // dropping every `verify:`/`herds:` entry after an inline comment
            // (yaks-451d).
            if bare.is_empty() || bare.starts_with('#') {
                continue;
            }
            let indent = line.chars().take_while(|c| *c == ' ' || *c == '\t').count();
            let Some((k, v)) = line.split_once(':') else {
                if sec == Sec::Neighbors && indent > 0 {
                    continue;
                }
                sec = Sec::Top;
                herd_verify = false;
                cur_herd = None;
                continue;
            };
            let key = k.trim().to_string();
            let val = crate::fields::scalar_text(v);

            if sec == Sec::GlobalVerify && indent > 0 {
                if !val.is_empty() {
                    c.verify.insert(key, val);
                }
                continue;
            }
            if sec == Sec::Neighbors && indent > 0 {
                continue;
            }
            if sec == Sec::Herds && indent > 0 {
                if indent <= 2 {
                    // A new herd entry; its scalars/verify follow, indented more.
                    herd_verify = false;
                    cur_herd = Some(key.clone());
                    c.herds.entry(key).or_default();
                } else if let Some(h) = cur_herd.clone() {
                    let hc = c.herds.entry(h).or_default();
                    if herd_verify && indent >= 6 {
                        if !val.is_empty() {
                            hc.verify.insert(key, val);
                        }
                    } else {
                        match key.as_str() {
                            "default_type" if !val.is_empty() => {
                                hc.default_type = Some(val);
                                herd_verify = false;
                            }
                            "default_priority" => {
                                if let Ok(n) = val.parse() {
                                    hc.default_priority = Some(n);
                                }
                                herd_verify = false;
                            }
                            "verify" if val.is_empty() => herd_verify = true,
                            _ => herd_verify = false,
                        }
                    }
                }
                continue;
            }

            // A top-level key ends any open block.
            sec = Sec::Top;
            herd_verify = false;
            cur_herd = None;
            match key.as_str() {
                // `herd:` is the current name for the default id prefix;
                // `prefix:` is the legacy alias kept for on-disk farms.
                "herd" | "prefix" if !val.is_empty() => {
                    c.prefix = val;
                    c.prefix_declared = true;
                }
                "default_type" if !val.is_empty() => c.default_type = val,
                "default_priority" => {
                    if let Ok(n) = val.parse() {
                        c.default_priority = n;
                    }
                }
                "inline_images" => {
                    c.inline_images = matches!(val.as_str(), "true" | "True" | "yes" | "1")
                }
                "sync_interval" => {
                    if let Some(i) = parse_sync_interval(&val) {
                        c.sync_interval = i;
                    }
                }
                "timezone" if !val.is_empty() => c.timezone = Some(val),
                "min_version" if !val.is_empty() => {
                    c.min_version = Some(val.trim_start_matches('v').to_string())
                }
                "verify" if val.is_empty() => sec = Sec::GlobalVerify,
                "herds" if val.is_empty() => sec = Sec::Herds,
                "neighbors" => sec = Sec::Neighbors,
                _ => {}
            }
        }
    }
    c
}

/// Rewrite the farm's default-herd line of `config.yaml` to `new`, leaving
/// every other line untouched (appending a `herd:` line if none exists, and
/// creating the file if missing). Used by the herd-rename migration so the
/// config and the on-disk ids agree afterwards. Matches both the current
/// `herd:` key and the legacy `prefix:` alias, and always writes `herd:` — so
/// a migration also upgrades a legacy `prefix:` line in place.
pub fn set_config_prefix(root: &Path, new: &str) -> Result<()> {
    let path = root.join("config.yaml");
    let existing = fs::read_to_string(&path).unwrap_or_default();
    let mut lines: Vec<String> = Vec::new();
    let mut replaced = false;
    for line in existing.lines() {
        let is_herd = line
            .split_once(':')
            .map(|(k, _)| matches!(k.trim(), "herd" | "prefix"))
            .unwrap_or(false);
        if is_herd {
            lines.push(format!("herd: {new}"));
            replaced = true;
        } else {
            lines.push(line.to_string());
        }
    }
    if !replaced {
        lines.push(format!("herd: {new}"));
    }
    let mut out = lines.join("\n");
    out.push('\n');
    fs::write(&path, out).with_context(|| format!("writing {}", path.display()))?;
    Ok(())
}

/// Declare `new_herds` in `config.yaml`'s `herds:` map, so merged-in herds join
/// the *known-herd set* the UI pickers offer (yaks-095a). Returns the herds
/// actually added (sorted); already-declared ones are skipped, so this is
/// idempotent.
///
/// Only ever **adds** bare `  <herd>:` entries — existing entries, their
/// per-herd overrides, comments, and key order are left byte-for-byte alone. If
/// the farm has no `herds:` block yet it is appended, seeded with the farm's
/// *current* known herds as well: materializing the block makes it
/// authoritative, so omitting them would drop the destination's own herds from
/// the picker.
pub fn declare_herds(root: &Path, new_herds: &[String]) -> Result<Vec<String>> {
    let cfg = read_config(root);
    // Skip herds already declared, and de-duplicate the request.
    let mut adding: Vec<String> = Vec::new();
    for h in new_herds {
        if !cfg.herds.contains_key(h) && !adding.contains(h) {
            adding.push(h.clone());
        }
    }
    if adding.is_empty() {
        return Ok(Vec::new());
    }
    adding.sort();

    let path = root.join("config.yaml");
    let existing = fs::read_to_string(&path).unwrap_or_default();
    let had_block = !cfg.herds.is_empty();
    let mut out: Vec<String> = Vec::new();

    if had_block {
        // Insert after the last line of the existing `herds:` block, so the new
        // entries land inside it rather than after an unrelated trailing key.
        let lines: Vec<&str> = existing.lines().collect();
        let start = lines.iter().position(|l| {
            l.split_once(':')
                .is_some_and(|(k, v)| k.trim() == "herds" && v.trim().is_empty())
        });
        // The block ends at the first later non-blank, non-comment line that
        // isn't indented (a new top-level key).
        let end = start.map(|s| {
            lines
                .iter()
                .enumerate()
                .skip(s + 1)
                .find(|(_, l)| {
                    let t = l.trim();
                    !t.is_empty()
                        && !t.starts_with('#')
                        && !l.starts_with(' ')
                        && !l.starts_with('\t')
                })
                .map(|(i, _)| i)
                .unwrap_or(lines.len())
        });
        match end {
            Some(e) => {
                out.extend(lines[..e].iter().map(|s| s.to_string()));
                out.extend(adding.iter().map(|h| format!("  {h}:")));
                out.extend(lines[e..].iter().map(|s| s.to_string()));
            }
            // `herds` parsed non-empty but no block line found (shouldn't
            // happen); fall back to appending a fresh block.
            None => {
                out.extend(lines.iter().map(|s| s.to_string()));
                out.push("herds:".to_string());
                out.extend(adding.iter().map(|h| format!("  {h}:")));
            }
        }
    } else {
        out.extend(existing.lines().map(|s| s.to_string()));
        if out.last().is_some_and(|l| !l.trim().is_empty()) {
            out.push(String::new());
        }
        out.push("herds:".to_string());
        // Seed with the farm's current known herds (its configured default
        // herd + any prefix already present on disk) so materializing the block
        // doesn't shrink the known-herd set.
        let mut all: Vec<String> = adding.clone();
        for h in cfg.known_herds() {
            if !all.contains(&h) {
                all.push(h);
            }
        }
        for id in all_ids(root) {
            if let Some((p, _)) = id.split_once('-') {
                if !all.iter().any(|h| h == p) {
                    all.push(p.to_string());
                }
            }
        }
        all.sort();
        out.extend(all.iter().map(|h| format!("  {h}:")));
    }

    let mut text = out.join("\n");
    text.push('\n');
    fs::write(&path, text).with_context(|| format!("writing {}", path.display()))?;
    Ok(adding)
}

/// The values [`init`] seeds a new farm's `config.yaml` with. The `Default`
/// impl mirrors the built-in fallbacks in [`read_config`] (prefix "yak",
/// type "task", priority 3).
pub struct InitConfig {
    pub prefix: String,
    pub default_type: String,
    pub default_priority: u8,
}

impl Default for InitConfig {
    fn default() -> Self {
        InitConfig {
            prefix: "yak".to_string(),
            default_type: "task".to_string(),
            default_priority: 3,
        }
    }
}

/// Result of [`init`].
pub enum InitOutcome {
    /// A fresh farm was written at the root.
    Created,
    /// A farm already existed at the root; nothing was written.
    AlreadyExists,
}

/// Create a fresh farm at `root` (a `.yaks/` directory, or a branch root):
/// a `config.yaml` seeded from `cfg` and the `schema` marker for this build.
/// Yak files go directly in `root` as they are created. Refuses to touch an
/// existing farm: the caller gets [`InitOutcome::AlreadyExists`] and nothing
/// is written. A farm exists when `config.yaml` or `schema` does, or when
/// `root` is a `.yaks/` directory that already exists (whatever it holds). A
/// branch root always exists, so the markers are what count there.
pub fn init(root: &Path, cfg: &InitConfig) -> Result<InitOutcome> {
    let legacy_dir = root.file_name().is_some_and(|n| n == ".yaks") && root.exists();
    if legacy_dir || root.join("config.yaml").exists() || root.join("schema").exists() {
        return Ok(InitOutcome::AlreadyExists);
    }
    fs::create_dir_all(root).with_context(|| format!("creating {}", root.display()))?;
    let config = format!(
        "herd: {}\ndefault_type: {}\ndefault_priority: {}\n",
        cfg.prefix, cfg.default_type, cfg.default_priority,
    );
    let config_path = root.join("config.yaml");
    fs::write(&config_path, config)
        .with_context(|| format!("writing {}", config_path.display()))?;
    let schema_path = root.join("schema");
    fs::write(&schema_path, format!("{SCHEMA}\n"))
        .with_context(|| format!("writing {}", schema_path.display()))?;
    ensure_lock_ignored(root)?;
    Ok(InitOutcome::Created)
}

#[cfg(test)]
mod init_tests {
    use super::*;
    use crate::model::Status;
    use crate::store::*;
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    static SEQ: AtomicU64 = AtomicU64::new(0);

    fn temp_dir() -> PathBuf {
        let mut p = std::env::temp_dir();
        p.push(format!(
            "yaksrs-init-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        p
    }

    #[test]
    fn init_creates_dirs_config_and_schema() {
        let base = temp_dir();
        let root = base.join(".yaks");
        let cfg = InitConfig {
            prefix: "acme".into(),
            default_type: "chore".into(),
            default_priority: 1,
        };
        assert!(matches!(init(&root, &cfg).unwrap(), InitOutcome::Created));

        // Flat layout: no status directories; yak files go in the root.
        for sub in ["hairy", "shaving", "shorn", "dead"] {
            assert!(!root.join(sub).exists(), "unexpected {sub}/");
        }
        assert_eq!(
            fs::read_to_string(root.join("schema")).unwrap(),
            format!("{SCHEMA}\n")
        );

        // The seeded config round-trips through the reader.
        let read = read_config(&root);
        assert_eq!(read.prefix, "acme");
        assert_eq!(read.default_type, "chore");
        assert_eq!(read.default_priority, 1);

        // The key family is the person's, not the farm's (yaks-1b7b): a new
        // farm's config does not carry one, and an old farm's `vim_mode:` line
        // reads as nothing at all.
        let text = fs::read_to_string(root.join("config.yaml")).unwrap();
        assert!(!text.contains("vim_mode"), "{text}");
        fs::write(root.join("config.yaml"), format!("{text}vim_mode: false\n")).unwrap();
        let old = read_config(&root);
        assert_eq!((old.prefix.as_str(), old.default_priority), ("acme", 1));

        // A fresh farm opens through YAKS_DIR and is empty.
        assert_eq!(
            discover_with(&base, Some(&root.display().to_string()))
                .unwrap()
                .root,
            root
        );
        assert!(load(&root, &[Status::Hairy]).unwrap().is_empty());

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn init_refuses_to_clobber_existing_farm() {
        let base = temp_dir();
        let root = base.join(".yaks");
        assert!(matches!(
            init(&root, &InitConfig::default()).unwrap(),
            InitOutcome::Created
        ));
        // Drop a marker file, then re-init: it must be left untouched.
        fs::write(root.join("keep.md"), "x").unwrap();
        assert!(matches!(
            init(&root, &InitConfig::default()).unwrap(),
            InitOutcome::AlreadyExists
        ));
        assert_eq!(fs::read_to_string(root.join("keep.md")).unwrap(), "x");

        let _ = fs::remove_dir_all(&base);
    }
}
