---
id: yaks-1b7b
title: Many common keys (eg, j/k) not working over ssh
status: shorn
type: bug
priority: 2
created: '2026-12-29T18:50:43Z'
tags:
- tui
needs: agent
---

Seems to affect any ssh session, whether via Rex or Terminal. Many other keys as well.

#### 2026-12-29T18:53:22Z

*pi-ssh-keys · kind: move · from: hairy · to: shaving*

moved: hairy -> shaving

#### 2026-12-29T18:53:23Z

*pi-ssh-keys*

Picking this up (pi-ssh-keys). No repro yet; starting with what differs on a remote pty (startup terminal queries, latency, env). Asked for: remote host, OS, yaks version there, what j/k do (nothing vs odd chars).

#### 2026-12-29T19:03:30Z

*pi-ssh-keys · kind: ask · needs: human*

asked: needs human

I cannot reproduce "j/k dead over ssh" from this Mac, and need something from the remote side.

**Tried**, all with `j j k j` landing on the right row:

- a real `sshd` on a loopback port (run as my user), with `ssh -tt` inside a fake terminal on a pty that answers the startup queries (keyboard probe, DA1, `OSC 10/11`, cell size, kitty graphics, `CSI 5 n`)
- replies delayed 0.3 to 2.5 s, with 0.1 to 1.2 s between one reply and the next
- no queries answered at all (this is [yaks-4f0b](/yaks/yaks/4f/yaks-4f0b.md): the installed 0.0.51 loses the first key, HEAD does not; both keep every key after it)
- an empty `$HOME` (no `config.yaml`, so the default vim keys)

**Found while looking** (not shown to be this): [yaks-b578](/yaks/yaks/b5/yaks-b578.md). The TUI's background sync (every 5 min, and `U`) can make git or ssh prompt on the TUI's own terminal when the machine has no stored credential, which is the usual state of a fresh ssh target. The prompt is drawn at the bottom, garbles the frame and eats keys. I reproduced it.

**Questions**, any of which would narrow this:

1. A host I can `ssh` to without a prompt (an alias in `~/.ssh/config` is enough) with `yaks` installed: I will drive it through the same fake terminal and look at the frames. This is the most useful.
2. On the remote: `yaks --version`, how it was installed (cargo, npm, a copy), the OS, and `git -C "$(yaks path)" remote -v`.
3. What you see when it is "dead": nothing at all, a prompt at the bottom (`Username for`, `Enter passphrase`, `authenticity of host`), an overlay (a form, a search box), or characters like `]11;rgb:` typed into something? Do arrows, `Tab`, `?` or `q` work? Does it start dead, or after a few minutes?
4. Does `YAKS_NO_AUTOSYNC=1 yaks tui` on the remote behave differently? (If yes, it is [yaks-b578](/yaks/yaks/b5/yaks-b578.md).)

#### 2026-12-29T19:27:31Z

*pi-ssh-keys*

**Cause found, no reply needed to the questions above** (the earlier ones about the host, version and what the dead screen looks like).

Driven through the real Rex app with `rex window new -- ssh -t HOST 'yaks tui'`, `rex send-key` and `rex capture`, on a scratch farm on each host:

| host | yaks | `~/.config/yaks/config.yaml` | `j j k j` | bottom hint |
|---|---|---|---|---|
| hearth (Linux aarch64) | 0.0.51 | `vim_mode: false` | selection stays on row 1 | `↑/↓:move` |
| hearth, `XDG_CONFIG_HOME` at a dir with `vim_mode: true` | 0.0.51 | `vim_mode: true` | lands on row 3, as it should | `j/k:move` |
| j15r (Linux) | 0.0.47 | none | lands on row 3 | `j/k:move` |

So on hearth the TUI runs in the **standard key family**, where `j`/`k`, `h`/`l`, `g`/`G`, `d`/`u` and the other vim keys are not bound (arrows, PgUp/PgDn and Home/End are). `vim_mode: false` is the legacy alias for `keys: standard` (`src/tui/keymap/overrides.rs`), and that file on hearth says `vim_mode: false`. The Mac's says `true`. Nothing to do with ssh, Rex or Terminal: it is a per-machine config file, which is why every ssh session looked broken. The hint bar already says `↑/↓:move` there, but nobody reads it.

What is odd, and the decision for a human: the config file's own comment calls `vim_mode` "Vim-style line editing in all text inputs", and nothing in it says that `false` also turns off `j`/`k` in the list. The text I can see on hearth predates this repo's history (no commit has it), so I do not know what wrote `false` there, a first-run template or a hand edit.

Options:

1. No code: set `vim_mode: true` (or `keys: vim`) on hearth. Fastest; leaves the trap for the next machine.
2. Keep the alias, but say so: a one-time line in the TUI when the family comes from `vim_mode: false` (`keys: standard` already says what it is), and a `?`/docs line saying the key family can be changed.
3. Stop reading `vim_mode` as a key-family alias (only `keys: standard|vim` picks the family; `vim_mode` stays editor-only). Cleanest, but changes the behaviour of anyone whose `vim_mode: false` means "arrows".

My lean is 2, then 3 if it is the only way the trap gets avoided. Not started. [yaks-b578](/yaks/yaks/b5/yaks-b578.md) stays a real, separate bug.

#### 2026-12-29T19:35:36Z

*pi-ssh-keys*

**Precedence, checked (the two `config.yaml` files).**

The code, `docs/tui.md` ("Key families and rules"), `README.md` and the `?` text all say the same, and a run of every combination agrees (the hint bar names the family; `XDG_CONFIG_HOME` pointed at a scratch dir, a scratch farm):

| user `~/.config/yaks/config.yaml` | farm `vim_mode: true` | farm `vim_mode: false` |
|---|---|---|
| no file | vim | standard |
| `vim_mode: true` | vim | vim |
| `vim_mode: false` | standard | standard |
| `keys: vim` | vim | vim |
| `keys: standard` | standard | standard |

So **the user's file wins over the farm's, and its `keys:` family wins over its `vim_mode`**. The intended and the actual behaviour are the same. What is stale is the user file on the two machines:

- Its header says "Per-project .yaks/config.yaml keys override anything set here". That is the opposite of today's rule, and it names `.yaks/`, which farms left in schema 9.
- Both files are older than this repository (mtimes Apr 16 on the Mac, Apr 24 on hearth; first commit Aug 19), so an earlier implementation wrote them, with `vim_mode` described as editor-only line editing.
- Until [yaks-7c6e](/yaks/yaks/7c/yaks-7c6e.md) (v0.0.35, 2026-11-07) the Rust `yaks` read `vim_mode` from the farm's `config.yaml` only (`editor_vim`, editors only) and read only `keys:` from the user file. The user file's `vim_mode: false` was inert. 7c6e made it a key-family alias that beats the farm, so a file nobody had looked at since April started turning off `j`/`k` on the machines that had `false` in it.
- The farm's `vim_mode: true` is just what `yaks init` writes (`farmconfig.rs`), committed and shared by every machine, so it was never a choice. A key family is a per-person setting, which is an argument for it not living in the farm file at all.

This sharpens option 3 above: reading `vim_mode` out of the user file is what turned a dead setting live. Still a decision for a human; nothing changed.

[key-family-matrix](yaks-1b7b/key-family-matrix.txt)

#### 2026-12-29T20:04:59Z

*pi-ssh-keys*

Decision: Joel, in chat, 2026-12-29: take option 3 and simplify. The key family is per-user, never per-farm.

Done, on branches that are not landed (landing is Joel's):

- toque `yaks-1b7b-drop-vim-mode` at `f172e02` (worktree `~/src/toque-1b7b`): `keys:` is the only thing that picks the family; the `vim_mode:` alias and `Family::from_vim_mode` are gone. Only yaks used them (canon does not read a keys config).
- yaks `yaks-1b7b-key-family` at `27c6970c` (worktree `~/src/yaks-1b7b`): the farm's `vim_mode` is gone from `farmconfig` (a leftover line in an old farm's `config.yaml` parses as nothing), `yaks init` no longer writes it, `yaks init --emacs` is removed, `load_user()` takes no default, and `README.md`, `docs/tui.md` and the `?` text say the family is yours alone. Tests moved with it, and the family tests now assert that `vim_mode` is ignored.

Evidence:

- toque `cargo test --all-features` passes. yaks `cargo test` passes (1705 unit tests and every integration test), `cargo fmt --check` is clean and the CI clippy lint is clean, all run against the toque branch through `--config 'patch."https://github.com/joelgwebber/toque".toque.path=...'`, so `Cargo.lock` is untouched.
- The real binary, in a pty, with hearth's actual `~/.config/yaks/config.yaml` (`vim_mode: false`): the hint bar says `j/k:move` and `j j k j` lands on the right row, for a farm with `vim_mode: true`, `false` or nothing. `keys: standard` still gives `↑/↓:move`. The whole matrix is attached (`key-family-matrix.txt`).

To land, in this order:

1. Land toque `f172e02` on main by fast-forward (so the SHA stays).
2. In yaks, `cargo update -p toque`, then merge `yaks-1b7b-key-family`. Until step 2 the branch builds but its family tests fail, because the pinned toque still reads `vim_mode`.
3. `cargo install --path .`, then restart any running `yaks tui`.

Not done, and not mine to do: the user files themselves. `~/.config/yaks/config.yaml` on the Mac and hearth still has the April template, whose header says the opposite of today's rule. With this change its `vim_mode` line is inert, so it can stay or go.

Suggested change line for `yaks shorn`: "The TUI's key family is yours alone: only `keys: vim|standard` in `~/.config/yaks/config.yaml` picks it, and `vim_mode:` (yours, or a farm's) is no longer read, so an old `vim_mode: false` no longer turns `j`/`k` off; `yaks init --emacs` is gone."

[yaks-b578](/yaks/yaks/b5/yaks-b578.md) (the sync prompt that eats keys) is separate and untouched.

#### 2026-12-29T20:44:49Z

*pi-ssh-keys · kind: landed · commit: 36a389d7fffefd35f439dac68d825381aac2033f · source: f0b3e452e072a150ed6a66120bb70b0687278c0e · branch: main*

landed: [36a389d7](https://github.com/joelgwebber/yaks/commit/36a389d7fffefd35f439dac68d825381aac2033f) yaks-1b7b: the key family is the user's alone; vim_mode is read nowhere

#### 2026-12-29T20:45:08Z

*pi-ssh-keys · kind: move · from: shaving · to: shorn*

moved: shaving -> shorn

#### 2026-12-29T20:45:08Z

*pi-ssh-keys · kind: change*

The TUI's key family is yours alone: only `keys: vim|standard` in `~/.config/yaks/config.yaml` picks it, and `vim_mode:` (yours, or a farm's) is no longer read, so an old `vim_mode: false` no longer turns `j`/`k` off; `yaks init --emacs` is gone, and `yaks init` no longer writes `vim_mode:` into a new farm.

#### 2026-12-29T22:16:31Z

*Joel Webber · kind: answer · needs: agent*

All fixed now.
