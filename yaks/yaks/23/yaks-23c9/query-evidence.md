# yaks-23c9 evidence: one query tree (scratch farm, branch build)

```text
$ yaks find cafe
yak/yaks/yak-016a.md  Menu for the café
yak/yaks/yak-016a.md:3: title: Menu for the café

doks/heat.md  Heat pump
doks/heat.md:13: Café notes.
[exit 0]

$ yaks find "when the new row"
yak/yaks/yak-016a.md  Menu for the café
yak/yaks/yak-016a.md:14: The renderer panics when the
[exit 0]

$ yaks search 123
  [H] yak-016a  p3 task     Menu for the café [TUI]
[exit 0]

$ yaks search source:123
  [H] yak-016a  p3 task     Menu for the café [TUI]
[exit 0]

$ yaks list --tag tui
  [H] yak-016a  p3 task     Menu for the café [TUI]
[exit 0]

$ yaks search tag:ui
No tasks found.
[exit 0]

$ yaks search tag:ui-design
  [H] yak-8535  p3 task     Search ranking [ui-design]
[exit 0]

$ yaks search earch
No tasks found.
[exit 0]

$ yaks list --where tags=~ui
  [H] yak-016a  p3 task     Menu for the café [TUI]
  [H] yak-8535  p3 task     Search ranking [ui-design]
[exit 0]

$ yaks list --kind dok --where renews=<2026-12-01
  doks/heat.md  dok      appliance  Heat pump
[exit 0]

$ yaks dok query --where engagement.coop=>90
Error: --where "engagement.coop=>90": `engagement.coop` is a path into a field; fields are flat, so --where tests only top-level keys
[exit 1]

$ yaks search cafe --kind yak --kind dok
  [H] yak-016a  p3 task     Menu for the café [TUI]
  doks/heat.md  dok      appliance  Heat pump
[exit 0]

$ yaks session list --since 2026-11-25
sessions/2026/11/b-2.md  2026-11-28  b  []  b-2
[exit 0]

$ yaks session list --where actor=a
sessions/2026/11/a-1.md  2026-11-20  a  []  a-1
[exit 0]

$ yaks bulk --kind dok --type appliance --add-tag warranty
would update 1 doks:
  doks/heat.md  Heat pump
mutation: add tags [warranty]
(dry run — pass --commit to apply)
[exit 0]

```

![TUI / with an open phrase across a line break](tui-phrase.png)

![TUI /cafe finds café](tui-search.png)
