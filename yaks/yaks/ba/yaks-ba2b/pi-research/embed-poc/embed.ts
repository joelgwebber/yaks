// PoC: embed `yaks tui --headless` (toque's line protocol) in a Pi overlay. Monochrome: toque's text frames carry no colour.
import { spawn } from "node:child_process";
import { appendFileSync, writeFileSync } from "node:fs";
const LOG = "/tmp/probe/embed.log";
const log = (s: string) => appendFileSync(LOG, `${Date.now()} ${s}\n`);

// Pi raw key data -> toque action. Printable text is sent with `type` so spaces and symbols survive.
function toAction(d: string): string | undefined {
  const named: Record<string, string> = { "\r": "Enter", "\x1b": "Esc", "\t": "Tab", "\x1b[Z": "BackTab", "\x7f": "Backspace",
    "\x1b[A": "Up", "\x1b[B": "Down", "\x1b[C": "Right", "\x1b[D": "Left", "\x1b[5~": "PageUp", "\x1b[6~": "PageDown", "\x1b[H": "Home", "\x1b[F": "End", " ": "Space" };
  if (named[d]) return `key ${named[d]}`;
  if (d.length === 1 && d >= "\x01" && d <= "\x1a") return `key C-${String.fromCharCode(d.charCodeAt(0) + 96)}`;
  if (/^[\x20-\x7e]+$/.test(d)) return d.length === 1 ? `key ${d}` : `type ${d}`;
  return undefined;
}

export default function (pi: any) {
  pi.registerCommand("yaks-embed", {
    description: "PoC: yaks TUI embedded in a Pi overlay through toque's headless protocol",
    handler: async (_a: string, ctx: any) => {
      writeFileSync(LOG, "");
      await ctx.ui.custom((tui: any, theme: any, _kb: any, done: any) => {
        let W = Math.floor(tui.terminal.columns * 0.9) - 2, H = Math.floor(tui.terminal.rows * 0.8) - 4;
        const t0 = Date.now();
        const child = spawn("yaks", ["tui", "--headless", "--size", `${W}x${H}`], { cwd: ctx.cwd });
        let acc = "", lines: string[] = ["starting yaks…"], header = "", frames = 0, sentAt = 0;
        child.stdout.setEncoding("utf8");
        child.stdout.on("data", (d: string) => {
          acc += d;
          for (;;) {
            const end = acc.indexOf("=== end ===\n"); if (end < 0) break;
            const frame = acc.slice(0, end); acc = acc.slice(end + "=== end ===\n".length);
            const rows = frame.split("\n"); const hi = rows.findIndex((r) => r.startsWith("=== frame"));
            if (hi < 0) continue;
            header = rows[hi]; lines = rows.slice(hi + 1); frames++;
            log(frames === 1 ? `first-frame +${Date.now() - t0}ms` : sentAt ? `key->frame ${Date.now() - sentAt}ms` : "frame");
            sentAt = 0; tui.requestRender();
          }
        });
        child.on("close", () => { log("child closed"); done(null); });
        const send = (a: string) => { sentAt = Date.now(); child.stdin.write(a + "\n"); };
        return {
          render(width: number) {
            const w = width - 2, h = Math.max(5, H);
            if (w !== W && w > 20) { W = w; send(`resize ${W} ${h}`); }
            const title = theme.fg("accent", " yaks (embedded, headless protocol; ctrl+] closes) ") + theme.fg("dim", header.replace(/^=== /, "").slice(0, Math.max(0, width - 52)));
            const body = lines.slice(0, h).map((l) => " " + l.padEnd(w).slice(0, w) + " ");
            return [title, ...body, theme.fg("dim", "─".repeat(width))];
          },
          handleInput(data: string) {
            if (data === "\x1d") { child.kill(); return; }          // ctrl+]
            const a = toAction(data); if (a) send(a);
          },
          invalidate() {},
        };
      });
      ctx.ui.notify("yaks-embed closed", "info");
    },
  });
}
