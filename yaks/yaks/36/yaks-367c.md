---
id: yaks-367c
title: 'Pi extension: hand the terminal over asynchronously, so an agent run is not frozen (`/yaks-tui`, the link picker)'
status: shorn
type: task
priority: 2
created: '2026-12-27T18:15:23Z'
parent: yaks-f43a
tags:
- agent
---

`/yaks-tui` (and the link picker's `t`) hand the terminal over with `spawnSync`, which freezes Pi's whole process for as long as the child runs: timers, the model stream's reads, tool output. Measured in a real Pi against a streaming mock model ([Embedding TUIs across processes](/doks/research/embedding-tuis-across-processes.md#does-a-run-continue-while-a-child-tui-has-the-terminal-measured-yes-if-the-handoff-is-async)): a 6 s `spawnSync` handoff had 0 heartbeats and a 6.1 s gap; the same with async `spawn` had 59 and a 102 ms gap, and a 12 s handoff to the real `yaks tui` kept the agent run streaming underneath.

Pi's own `ctrl+g` editor handoff is async and says "Do not use spawnSync here". Match it:

- `await` a `spawn(..., { stdio: "inherit" })` between `tui.stop()` and `tui.start()`, as `dist/modes/interactive/external-editor.js` does, in [npm/yaks/extensions/yaks.ts](code:npm/yaks/extensions/yaks.ts#L226-L231) and wherever the picker hands off.
- In fullscreen mode Pi's editor handoff calls `tui.stop({ preserveScreen: true })` and dumps the transcript to the main screen first: check whether we need it (our handoff has looked clean without it).
- Decide what the person sees about the run while the child has the terminal (the footer is not drawn either): nothing, or a line on return saying what finished.

Evidence: re-run the probe's hotkey and heartbeat check against the changed code, and `npm/yaks/test-extension.mjs` still green. Family: [yaks-f43a](/yaks/yaks/f4/yaks-f43a.md).

#### 2026-12-28T01:54:52Z

*pi-yaks · kind: move · from: hairy · to: shaving*

moved: hairy -> shaving

#### 2026-12-28T01:57:47Z

*pi-yaks*

Done. `runTui` in [npm/yaks/extensions/yaks.ts](code:npm/yaks/extensions/yaks.ts) now awaits an async `spawn` between `tui.stop()` and `tui.start()`, as Pi's own `ctrl+g` handoff does. It serves both `/yaks-tui` and the link picker's `t`: there was one handoff site.

- **Event loop:** in a real Pi against a mock model, an agent run streamed to completion underneath the open `yaks tui`: 385 heartbeats in 38.8 s, longest gap 113 ms, with a handoff of about 20 s inside it. Before: 0 heartbeats and a 6.1 s gap in a 6 s handoff.
- **On return,** Pi says "The agent finished a run while the yaks TUI was open" when one settled meanwhile (Pi draws nothing while stopped), and the footer is re-read. A non-zero exit or a signal is reported; a missing binary is an error, and Pi still restarts.
- **`preserveScreen`:** Pi's editor handoff calls `tui.stop({ preserveScreen: true })` and dumps the transcript first, for a child that writes to the main screen. `yaks tui` uses the alternate screen and Pi redrew cleanly on return in every run, so it is not needed here; it would be for a child that prints.
- **Test:** `npm/yaks/test-extension.mjs` runs a fake `yaks` that holds the "terminal" for 0.4 s and counts event-loop ticks; swapping `spawnSync` back in fails it with 0 ticks. `docs/pi.md` says Pi keeps running while it is away.
- The first `q` to `yaks tui` was dropped again here: [yaks-4f0b](/yaks/yaks/4f/yaks-4f0b.md).

Uncommitted in the code checkout, like the rest of the extension. Transcript attached.

#### 2026-12-28T01:57:48Z

*pi-yaks · kind: move · from: shaving · to: shorn*

moved: shaving -> shorn

#### 2026-12-28T01:57:48Z

*pi-yaks · kind: change · section: none*

No user-facing change.

#### 2026-12-28T16:42:40Z

*pi-yaks · commit: c1f7e33b33261d90b7813372df56e1a861aba712*

Landed on main in [c1f7e33b](commit:c1f7e33b) with the rest of the Pi extension.
