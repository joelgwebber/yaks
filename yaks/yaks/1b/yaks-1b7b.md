---
id: yaks-1b7b
title: Many common keys (eg, j/k) not working over ssh
status: shaving
type: bug
priority: 2
created: '2026-12-29T18:50:43Z'
tags:
- tui
needs: human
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
