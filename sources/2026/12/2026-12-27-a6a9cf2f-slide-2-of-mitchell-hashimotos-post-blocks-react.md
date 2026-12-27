---
type: source
title: 'Slide 2 of Mitchell Hashimoto''s post: Blocks React to Input (reply to agents from Lua)'
description: Snapshot of mitch-2.jpg
file: mitch-2.jpg
media_type: image/jpeg
size: 271136
sha256: a6a9cf2f503be31606d4c37bc3f8afa9428cf2e3686c0dfd890a65e3faac4acd
part_of: /sources/2026/12/2026-12-27-7a22ab0d-mitchell-hashimoto-custom-blocks-in-pure-lua-and.md
sources:
  - id: file
    resource: mitch-2.jpg
    last_modified: 2026-12-27T18:12:48Z
    retrieved: 2026-12-27T18:13:01Z
generated: {by: pi-yaks, at: 2026-12-27T18:13:01Z}
---

Slide 2 of 3 in the post: "Blocks React to Input" (Reply to agents in other blocks from Lua). 3200x1800 JPEG.

**This text is an OCR transcription by tesseract (`--psm 6`), not a reading by a person or a model, and it is noisy:** the slide puts code, a UI mockup and prose side by side, so lines from different columns interleave and some characters are wrong. The image is authoritative.

```text
Blocks React to Input 6) Rex Lua ari
Example: reply to agents in other blocks from Lua.
Code One key of a114-line plugin While you type a reply
function Board.keys:r() Pera F wateina fer
local it = self.items[self.state. row] es a a.
LT t it th ue
ce es * on FoRnra. Ge A api blocked May I push to origin?
; ; web May I push to origin?
—-— Only this block waits for the answer. : ae i
: @e docs working Writing a fix
local text = self:inputt{ . ;

; ; e@ deploy working Reading the code

title = "Reply to " .. it.status.app }

if text then

rex.block(it.id):input{ parts = {
{ paste = text J, Rea yes, but to a branch
{ key = "enter" },

} }

end
end
The reply is pasted and submitted in one write. Any program that reports
its state with the Program Status Protocol shows up here.
```
