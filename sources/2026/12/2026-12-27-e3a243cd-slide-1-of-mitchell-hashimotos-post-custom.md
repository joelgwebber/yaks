---
type: source
title: 'Slide 1 of Mitchell Hashimoto''s post: Custom Blocks in Lua (a live board of coding agents)'
description: Snapshot of mitch-1.jpg
file: mitch-1.jpg
media_type: image/jpeg
size: 310350
sha256: e3a243cd550d286a48799419149b7f7517641489e89190988e4672e1b5887ecf
part_of: /sources/2026/12/2026-12-27-7a22ab0d-mitchell-hashimoto-custom-blocks-in-pure-lua-and.md
sources:
  - id: file
    resource: mitch-1.jpg
    last_modified: 2026-12-27T18:12:48Z
    retrieved: 2026-12-27T18:13:01Z
generated: {by: pi-yaks, at: 2026-12-27T18:13:01Z}
---

Slide 1 of 3 in the post: "Custom Blocks in Lua" (A live board of your coding agents in under 20 lines of code). 3200x1800 JPEG.

**This text is an OCR transcription by tesseract (`--psm 6`), not a reading by a person or a model, and it is noisy:** the slide puts code, a UI mockup and prose side by side, so lines from different columns interleave and some characters are wrong. The image is authoritative.

```text
Custom Blocks in Lua Gi Rex Lua API
Example: a live board of your coding agents in under 20 lines of code.
board/initlua The whole plugin What Rex draws
local bold = rex.tui.style{ bold = true } One line in init.lua
local Board = rex.block_typet rex.plugin { name = "board", module = "board" }
name = "demo.mini.board", title = "Agents" }
Open it
rex block new demo.mini. board
Board.on["terminal.program_status_changed"] =
function(self, ev) It redraws when a program reports a new status
self.statelev.record.app!] = ev.record . a
| api blocked May I push to origin?
web done Finished: yes, but to a branch
function Board:draw( frame) dees; (woticitg Runming! the: ests
local y = 1
for app, now in pairs(self.state) do
frame:print(1, y, bold(app), " ", now.state,
" "  now.msg)
y=yHtil
end self.state is saved with the block, so it is still there after a server
end restart. Edit the file, run rex config reload, and open blocks pick up the
new code.
```
