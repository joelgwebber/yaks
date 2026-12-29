// The yaks TUI painted by Pi: `yaks tui --embed` runs as a child, its styled frames are drawn in an
// overlay, and Pi's keys go back to it as actions. Nothing here imports Pi: what it needs of Pi's
// TUI library comes in as `Host`, so node can load and test this file on its own.
//
// The stream is toque's embed stream (`toque.embed.v1`, one JSON object per line; see yaks's
// docs/tui.md, "Embedding the TUI"): a `hello`, a `frame` with styled rows after each action,
// `event`s (`open`, `exit`) and `error`s. Only erasable TypeScript syntax, as status.ts.
import { spawn, type ChildProcess } from "node:child_process";

/** What this file takes from Pi's TUI library (`@earendil-works/pi-tui`). */
export interface Host {
  parseKey(data: string): string | undefined;
  decodeKittyPrintable(data: string): string | undefined;
  isKeyRelease(data: string): boolean;
  truncateToWidth(text: string, width: number, ellipsis?: string, pad?: boolean): string;
}

/** What the stream says. */
export type Msg =
  | { type: "hello"; protocol: string; width: number; height: number; formats: string[] }
  | { type: "frame"; seq: number; width: number; height: number; state: string; lines: string[] }
  | { type: "event"; name: string; detail: string }
  | { type: "error"; message: string };

export const PROTOCOL_PREFIX = "toque.embed.v";

/** One line of the stream, or `undefined` for anything that is not a message (a stray log line). */
export function parseStreamLine(line: string): Msg | undefined {
  try {
    const v = JSON.parse(line);
    return v && typeof v.type === "string" ? (v as Msg) : undefined;
  } catch {
    return undefined;
  }
}

const NAMED: Record<string, string> = {
  enter: "Enter",
  escape: "Esc",
  tab: "Tab",
  "shift+tab": "BackTab",
  backspace: "Backspace",
  delete: "Delete",
  up: "Up",
  down: "Down",
  left: "Left",
  right: "Right",
  home: "Home",
  end: "End",
  pageUp: "PageUp",
  pageDown: "PageDown",
  space: "Space",
};

/**
 * What Pi's raw key data means as a toque action (`key j`, `key C-x`, `type ...`), or `undefined`
 * for a key the app has no use for (alt combinations, key releases, unknown sequences).
 */
export function keyToAction(data: string, host: Host): string | undefined {
  if (host.isKeyRelease(data)) return undefined;
  const key = host.parseKey(data);
  if (key) {
    if (NAMED[key]) return `key ${NAMED[key]}`;
    const ctrl = /^ctrl\+([a-z])$/.exec(key);
    if (ctrl) return `key C-${ctrl[1]}`;
    if ([...key].length === 1) return `key ${key}`; // j, J, #, /
    const shifted = /^shift\+(.)$/.exec(key);
    if (shifted) {
      // The kitty protocol reports shift+j with the base key: j, shifted.
      const p = host.decodeKittyPrintable(data) ?? shifted[1];
      return `key ${[...p].length === 1 ? p.toUpperCase() : shifted[1].toUpperCase()}`;
    }
    return undefined;
  }
  // Not a key Pi names: pasted text, or a glyph (an emoji). Printable only; a toque `type` line has no newline.
  if (data.length > 0 && !/[\x00-\x1f\x7f]/.test(data)) return `type ${data}`;
  return undefined;
}

export interface EmbedOpts {
  /** How to start the child: `yaks` and its arguments, minus `--size`. */
  command: string;
  args: string[];
  cwd: string;
  /** Pi's TUI object: `requestRender()` and the terminal's size. */
  tui: { requestRender(force?: boolean): void; terminal: { columns: number; rows: number } };
  theme: { fg(colour: string, text: string): string };
  host: Host;
  /** Called once, when the view is over, with why (`exit`, `closed`, or an error message). */
  onDone(reason: string): void;
  /** The child asks the host to open a link or file. */
  onOpen?(target: string): void;
  /** `side`: a panel on the right; `center` (the default): most of the screen. */
  layout?: "center" | "side";
  /** The key that closes the overlay without the app's say (a Pi key id), default `ctrl+]`. */
  closeKey?: string;
  spawnFn?: typeof spawn;
}

/**
 * The terminal size to give the child for a given Pi terminal: most of the screen (`center`), or the
 * panel on the right (`side`, 42% of the width and the full height, matching the overlay's options).
 */
export function sizeFor(terminalColumns: number, terminalRows: number, layout: "center" | "side" = "center"): { cols: number; rows: number } {
  if (layout === "side") {
    return {
      cols: Math.max(20, Math.floor(terminalColumns * 0.42)),
      // less the title line and the footer line this view adds
      rows: Math.max(6, terminalRows - 2),
    };
  }
  return {
    cols: Math.max(20, Math.floor(terminalColumns * 0.94)),
    // less the title line and the footer line this view adds
    rows: Math.max(6, Math.floor(terminalRows * 0.88) - 2),
  };
}

/** A Pi component (render, handleInput) over a `yaks tui --embed` child. */
export class EmbedView {
  private child: ChildProcess;
  private lines: string[] = [];
  private state = "";
  private note = "starting yaks…";
  private buffer = "";
  private stderr = "";
  private cols: number;
  private rows: number;
  private helloSeen = false;
  private over = false;
  private opts: EmbedOpts;

  constructor(opts: EmbedOpts) {
    this.opts = opts;
    const size = sizeFor(opts.tui.terminal.columns, opts.tui.terminal.rows, opts.layout);
    this.cols = size.cols;
    this.rows = size.rows;
    const run = opts.spawnFn ?? spawn;
    this.child = run(opts.command, [...opts.args, "--size", `${this.cols}x${this.rows}`], {
      cwd: opts.cwd,
      env: process.env,
      stdio: ["pipe", "pipe", "pipe"],
    });
    this.child.stdout?.setEncoding("utf8");
    this.child.stdout?.on("data", (d: string) => this.onData(d));
    this.child.stderr?.setEncoding("utf8");
    this.child.stderr?.on("data", (d: string) => {
      this.stderr = (this.stderr + d).slice(-2000);
    });
    this.child.stdin?.on("error", () => {}); // the child went away between our write and its read
    this.child.on("error", (e) => this.finish(`could not run ${opts.command}: ${e.message}`));
    this.child.on("close", (code) => {
      if (this.over) return;
      if (!this.helloSeen) {
        const why = this.stderr.trim().split("\n").pop() || `exited with status ${code}`;
        this.finish(`${opts.command} ${opts.args.join(" ")}: ${why}`);
      } else {
        this.finish("exit");
      }
    });
  }

  private send(action: string) {
    if (!this.over) this.child.stdin?.write(action + "\n");
  }

  private onData(chunk: string) {
    this.buffer += chunk;
    for (;;) {
      const nl = this.buffer.indexOf("\n");
      if (nl < 0) break;
      const line = this.buffer.slice(0, nl);
      this.buffer = this.buffer.slice(nl + 1);
      const m = parseStreamLine(line);
      if (m) this.onMessage(m);
    }
  }

  private onMessage(m: Msg) {
    switch (m.type) {
      case "hello":
        if (!m.protocol.startsWith(PROTOCOL_PREFIX) || !m.formats.includes("ansi-lines")) {
          this.finish(`this yaks speaks ${m.protocol} (${m.formats.join(", ")}), not ${PROTOCOL_PREFIX}1 with ansi-lines`);
          return;
        }
        this.helloSeen = true;
        return;
      case "frame":
        this.lines = m.lines;
        this.state = m.state;
        this.note = "";
        this.opts.tui.requestRender();
        return;
      case "event":
        if (m.name === "open" && m.detail) this.opts.onOpen?.(m.detail);
        else if (m.name === "exit") this.finish("exit");
        return;
      case "error":
        this.note = m.message;
        this.opts.tui.requestRender();
        return;
    }
  }

  private finish(reason: string) {
    if (this.over) return;
    this.over = true;
    this.dispose();
    this.opts.onDone(reason);
  }

  /** Stop the child. Safe to call twice. */
  dispose() {
    try {
      this.child.stdin?.end();
    } catch {
      // already closed
    }
    if (this.child.exitCode === null && !this.child.killed) {
      const t = setTimeout(() => this.child.kill("SIGKILL"), 1000);
      t.unref?.();
      this.child.once("close", () => clearTimeout(t));
      this.child.kill("SIGTERM");
    }
  }

  handleInput(data: string): void {
    if (this.over) return;
    if (this.opts.host.parseKey(data) === (this.opts.closeKey ?? "ctrl+]")) {
      this.finish("closed");
      return;
    }
    const a = keyToAction(data, this.opts.host);
    if (a) this.send(a);
  }

  invalidate(): void {}

  render(width: number): string[] {
    const { theme, host } = this.opts;
    // The overlay's width is Pi's to say: follow it, so the app lays out for what is drawn.
    const rows = sizeFor(this.opts.tui.terminal.columns, this.opts.tui.terminal.rows, this.opts.layout).rows;
    if ((width !== this.cols || rows !== this.rows) && width >= 20) {
      this.cols = width;
      this.rows = rows;
      this.send(`resize ${width} ${rows}`);
    }
    const fit = (s: string) => host.truncateToWidth(s, width, "", true);
    const title = theme.fg("accent", " yaks ") + theme.fg("dim", `${this.note || this.state}`);
    const body: string[] = [];
    for (let i = 0; i < this.rows; i++) body.push(fit(this.lines[i] ?? ""));
    const foot = theme.fg("dim", " q quits yaks · ctrl+] closes this view ");
    return [fit(title), ...body, fit(foot)];
  }
}
