//! `yaks --help` grouped by function (yaks-671c). clap lists subcommands in
//! one flat block, so the root help is a template written here from
//! [`GROUPS`] and each command's own one-line `about`: a command's line
//! lives on the command, its place lives in this table.
//! `every_visible_command_is_in_exactly_one_group` makes a new command pick a
//! group (or `#[command(hide = true)]`).
//!
//! Flag sections are clap's `help_heading`s, declared once on the shared
//! flag sets in `main.rs` (`FILTER`, `WRITE`, `OUTPUT`, `GLOBAL`): a
//! command's `--help` lists its own flags under `Options`, then the shared
//! sections, then the global flags, every flag with its one-line help.

use clap::Command;

/// The root help's groups, in order, and the commands each one lists.
pub const GROUPS: &[(&str, &[&str])] = &[
    (
        "Yaks",
        &[
            "create",
            "update",
            "shave",
            "shorn",
            "regrow",
            "slaughter",
            "revive",
            "reparent",
            "dep",
            "snooze",
            "verify",
            "bulk",
        ],
    ),
    (
        "Find",
        &[
            "list", "next", "tangled", "search", "find", "show", "refs", "log", "inbox", "tags",
            "view", "open", "goto",
        ],
    ),
    (
        "Documents and links",
        &[
            "dok",
            "source",
            "session",
            "attach",
            "attachment",
            "mv",
            "archive",
            "unarchive",
            "peek",
            "url",
            "path",
        ],
    ),
    (
        "Coordinate",
        &[
            "ask", "answer", "request", "pickup", "wait", "sheds", "brief", "land", "whoami",
            "context", "tick",
        ],
    ),
    (
        "Farm",
        &[
            "init",
            "farms",
            "sync",
            "commit",
            "status",
            "undo",
            "conflicts",
            "doctor",
            "check",
            "preflight",
            "weight",
            "lfs",
            "private",
            "api",
            "rename-herd",
            "migrate",
            "merge",
            "skills",
            "index",
            "release",
            "stats",
            "rollup",
            "commits",
            "tui",
        ],
    ),
];

/// `cmd` (the root) with its help grouped by [`GROUPS`]. Subcommands keep
/// clap's own help; only the root's command list is replaced.
pub fn grouped(cmd: Command) -> Command {
    let template = root_template(&cmd);
    cmd.help_template(template)
}

/// The root help: about, usage, one section per group (`name  about`, with
/// visible aliases as clap writes them), then the root's options.
fn root_template(cmd: &Command) -> String {
    let line = |name: &str| -> Option<(String, String)> {
        let sub = cmd.find_subcommand(name)?;
        let about = sub.get_about().map(|a| a.to_string()).unwrap_or_default();
        let aliases: Vec<&str> = sub.get_visible_aliases().collect();
        let about = if aliases.is_empty() {
            about
        } else {
            let noun = if aliases.len() == 1 {
                "alias"
            } else {
                "aliases"
            };
            format!("{about} [{noun}: {}]", aliases.join(", "))
        };
        Some((name.to_string(), about))
    };
    let width = GROUPS
        .iter()
        .flat_map(|(_, names)| names.iter())
        .map(|n| n.len())
        .max()
        .unwrap_or(0);
    let mut out = String::from("{about-with-newline}\n{usage-heading} {usage}\n");
    for (heading, names) in GROUPS {
        out.push_str(&format!("\n{heading}:\n"));
        for (name, about) in names.iter().filter_map(|n| line(n)) {
            out.push_str(&format!("  {name:width$}  {about}\n"));
        }
    }
    out.push_str(
        "\n`yaks help <command>` or `yaks <command> --help` for a command's flags.\n\n\
         Options:\n{options}",
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    /// Run `f` on a thread with room for clap to build the whole command:
    /// an unoptimized build of this large a tree overflows a test thread's
    /// default 2 MiB stack (the binary's main thread has 8 MiB).
    fn big_stack(f: impl FnOnce() + Send + 'static) {
        std::thread::Builder::new()
            .stack_size(16 << 20)
            .spawn(f)
            .unwrap()
            .join()
            .unwrap_or_else(|e| std::panic::resume_unwind(e));
    }

    fn visible() -> Vec<String> {
        crate::Cli::command()
            .get_subcommands()
            .filter(|c| !c.is_hide_set())
            .map(|c| c.get_name().to_string())
            .collect()
    }

    #[test]
    fn every_visible_command_is_in_exactly_one_group() {
        big_stack(|| {
            let listed: Vec<&str> = GROUPS.iter().flat_map(|(_, n)| n.iter().copied()).collect();
            for name in visible() {
                let n = listed.iter().filter(|l| **l == name).count();
                assert_eq!(
                    n, 1,
                    "`{name}` is in {n} groups of `help::GROUPS`: put a new command in exactly one (or hide it)"
                );
            }
            let cmd = crate::Cli::command();
            for name in &listed {
                let sub = cmd.find_subcommand(name);
                assert!(
                    sub.is_some_and(|s| !s.is_hide_set()),
                    "`help::GROUPS` lists `{name}`, which is not a visible command"
                );
            }
        });
    }

    /// Joel's condition on yaks-da00: a command's own `--help` lists every
    /// flag it takes, globals included, each with a line saying what it does.
    #[test]
    fn every_flag_of_every_command_has_a_help_line() {
        big_stack(|| {
            fn walk(cmd: &Command, path: &str, missing: &mut Vec<String>) {
                for a in cmd.get_arguments() {
                    if a.is_positional() || a.is_hide_set() {
                        continue;
                    }
                    if a.get_help().is_none() && a.get_long_help().is_none() {
                        missing.push(format!("{path} --{}", a.get_id()));
                    }
                }
                for sub in cmd.get_subcommands().filter(|s| !s.is_hide_set()) {
                    walk(sub, &format!("{path} {}", sub.get_name()), missing);
                }
            }
            let mut cmd = crate::Cli::command();
            cmd.build();
            let mut missing = Vec::new();
            walk(&cmd, "yaks", &mut missing);
            assert!(missing.is_empty(), "flags with no help line: {missing:#?}");
        });
    }

    #[test]
    fn a_commands_help_shows_its_sections_and_the_globals() {
        big_stack(|| {
            let mut cmd = crate::Cli::command();
            cmd.build();
            let help = cmd
                .find_subcommand_mut("update")
                .unwrap()
                .render_help()
                .to_string();
            let at = |s: &str| help.find(s).unwrap_or_else(|| panic!("no {s:?}:\n{help}"));
            assert!(at("Options:") < at("Write:"), "{help}");
            assert!(at("Write:") < at("Global options:"), "{help}");
            for flag in [
                "--title",
                "--description",
                "--note",
                "--as <ACTOR>",
                "--json",
                "-C <PATH>",
            ] {
                at(flag);
            }
        });
    }

    #[test]
    fn root_help_prints_the_groups_and_hides_the_internal_commands() {
        big_stack(|| {
            let help = grouped(crate::Cli::command()).render_help().to_string();
            let mut at = 0;
            for (heading, _) in GROUPS {
                let h = format!("\n{heading}:\n");
                let i = help[at..].find(&h).map(|i| i + at);
                assert!(i.is_some(), "no `{heading}:` section in order:\n{help}");
                at = i.unwrap();
            }
            assert!(
                help.contains("  next ") && help.contains("[alias: ready]"),
                "{help}"
            );
            for hidden in ["merge-driver", "render", "scan-ids", "regrow-due"] {
                assert!(
                    !help.contains(&format!("\n  {hidden} ")),
                    "{hidden} is listed:\n{help}"
                );
            }
            assert!(
                help.contains("--as <ACTOR>") && help.contains("--json"),
                "{help}"
            );
        });
    }
}
