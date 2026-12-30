# @j15r/yaks

**yaks** is a task tracker made of markdown files. Each task (a *yak*) is one file with YAML
frontmatter, kept on its own git branch, so every checkout of your repository shares one live task
list. There is no database, daemon or server. It is built for people and coding agents working in
the same repository: a command-line tool, a terminal UI, and skills that teach an agent the
workflow (claim a task before coding, keep notes, finish with evidence, ask a human when it should).

This package holds two things:

- the **`yaks` command**: a launcher that runs the prebuilt binary for macOS, Linux or Windows;
- an **extension for the [Pi coding agent](https://pi.dev)** that puts your tasks on Pi's screen.

## The command

```sh
npm i -g @j15r/yaks      # then: yaks --help
npx @j15r/yaks list      # or without installing
```

Start in a git repository with `yaks init`, then `yaks create "Wire up the login form"`,
`yaks next`, `yaks shave <id>`, `yaks shorn <id>`. `yaks tui` is the interactive view.

## In Pi

```sh
pi install npm:@j15r/yaks
```

- the farm's counts (shaving, awaiting you, waiting for an agent, overdue) in Pi's footer;
- `yaks context`, a digest of the farm (who the agent is, what it holds, what waits, what is ready),
  with the first prompt of each session, folded to one line in the transcript;
- `/yaks [yak | dok | view]` opens the yaks TUI on what you name, where your `open:` config in
  `~/.config/yaks/config.yaml` says: a split of your tmux or Rex beside Pi (the next open replaces it),
  or the whole terminal; and `/yaks ` completes from the yaks and documents the conversation mentions;
- yak links in the transcript become clickable.

The extension runs the `yaks` on your `PATH`, so install the command as well, and keep it current: the
extension needs the matching yaks (it says once that it is too old, and stays off). It says nothing in a project without a farm. Details: [yaks in
Pi](https://github.com/joelgwebber/yaks/blob/main/docs/pi.md).

## More

- Documentation: <https://github.com/joelgwebber/yaks/tree/main/docs> (the command line, the TUI,
  the agent skills, Pi)
- Changelog: <https://github.com/joelgwebber/yaks/blob/main/CHANGELOG.md>
- Source and issues: <https://github.com/joelgwebber/yaks>

## Contact

Joel Webber, <jgw@pobox.com>. Bugs and ideas are welcome as [GitHub
issues](https://github.com/joelgwebber/yaks/issues) or by email. Apache-2.0.
