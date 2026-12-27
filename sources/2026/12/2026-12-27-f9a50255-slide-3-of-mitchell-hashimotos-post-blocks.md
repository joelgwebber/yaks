---
type: source
title: 'Slide 3 of Mitchell Hashimoto''s post: Blocks Advertise Custom APIs (methods, discoverable by humans and machines)'
description: Snapshot of mitch-3.jpg
file: mitch-3.jpg
media_type: image/jpeg
size: 328337
sha256: f9a502559b7eb165d0c888b902bd96669df00ece08b81b929c1bf0c9445aca10
part_of: /sources/2026/12/2026-12-27-7a22ab0d-mitchell-hashimoto-custom-blocks-in-pure-lua-and.md
sources:
  - id: file
    resource: mitch-3.jpg
    last_modified: 2026-12-27T18:12:48Z
    retrieved: 2026-12-27T18:13:02Z
generated: {by: pi-yaks, at: 2026-12-27T18:13:02Z}
---

Slide 3 of 3 in the post: "Blocks Advertise Custom APIs" (Discoverable and callable by humans and machines). 3200x1800 JPEG.

**This text is an OCR transcription by tesseract (`--psm 6`), not a reading by a person or a model, and it is noisy:** the slide puts code, a UI mockup and prose side by side, so lines from different columns interleave and some characters are wrong. The image is authoritative.

```text
Blocks Advertise Custom APIs G2 Rex Lua ap
Discoverable and callable by humans and machines.
notes/initlua Declare a method From anywhere
local Notes = rex.block_type{ Discover it: Rex lists every method a block has
name = "“demo.notes. list", title = "Notes" } rex block inspect notes
function Notes:create() # METHOD DESCRIPTION
self.state.notes = self.state.notes or {} # add Add a note.
end # wa.
function Notes:draw(frame)
. . Call it from a shell, or from a coding agent
frame: list{ items = self.state.notes } ;
end rex block call —b notes add '{"text":"ship 1.1"}'
Notes.methods.add = { ee Gaur el
description = "Add a note.", Call it from another block, or from init.lua
args = { text = "string" }, rex.block("notes"):add{ text = "record the demo" }
run = function(self, args)
table. insert(self.state.notes, args.text)
return { count = #self.state.notes } Rex checks the arguments before your code runs. Add a title toa
end, method that needs no arguments and it also shows up in the command
} palette, ready for a key binding.
```
