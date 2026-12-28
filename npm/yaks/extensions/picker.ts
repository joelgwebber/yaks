// The link picker overlay: the yaks and documents a conversation mentions, a detail view for
// one, and what to do with it. Loaded only when the command runs, because it needs Pi's TUI
// packages at runtime (the rest of the extension imports types only).
import { getMarkdownTheme } from "@earendil-works/pi-coding-agent";
import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { Markdown, matchesKey, truncateToWidth, visibleWidth } from "@earendil-works/pi-tui";

/** One line of the list: a mentioned yak or farm document, with what the farm knows of it. */
export interface Row {
  kind: "yak" | "doc";
  /** A yak id, or a farm-relative document path. */
  key: string;
  title: string;
  status?: string;
  type?: string;
  priority?: number;
  needs?: string | null;
  mentions: number;
  /** Absolute path of the file, for "open". */
  path: string;
}

/** What the person chose to do once the overlay closes (run by the caller, after Pi has the terminal back). */
export type Action = { kind: "tui"; id: string } | { kind: "open"; path: string } | undefined;

type Paint = (colour: string, text: string) => string;

const GLYPH: Record<string, [string, string]> = {
  shaving: ["●", "warning"],
  hairy: ["○", "muted"],
  shorn: ["✓", "success"],
  dead: ["✗", "error"],
};

/** Open the overlay; resolves with the chosen action, or undefined when it was just closed. */
export function openPicker(
  ctx: ExtensionContext,
  rows: Row[],
  loadDetail: (row: Row) => Promise<string>,
  /** The yaks and documents a piece of Markdown mentions (not the one it is about), for following links. */
  linksOf: (markdown: string, self: string) => Row[],
): Promise<Action> {
  return ctx.ui.custom<Action>(
    (tui, theme, _keybindings, done) => new Picker(tui, theme as unknown as { fg: Paint; bold: (s: string) => string }, rows, loadDetail, linksOf, done),
    { overlay: true, overlayOptions: { anchor: "center", width: "90%", maxHeight: "88%", margin: 1 } },
  );
}

/** One screen of the stack: a list, or the detail of one row of it. Following a link pushes a new one. */
interface Frame {
  title: string;
  rows: Row[];
  sel: number;
  top: number;
  mode: "list" | "detail";
  detailRow?: Row;
  detailMd: string;
  scroll: number;
}

class Picker {
  private frames: Frame[];
  private loading = false;
  private failure = "";
  private cache?: { width: number; lines: string[] };

  constructor(
    private tui: { requestRender: (force?: boolean) => void; terminal?: { rows?: number } },
    private theme: { fg: Paint; bold: (s: string) => string },
    rows: Row[],
    private loadDetail: (row: Row) => Promise<string>,
    private linksOf: (markdown: string, self: string) => Row[],
    private done: (a: Action) => void,
  ) {
    this.frames = [{ title: `yaks mentioned in this conversation (${rows.length})`, rows, sel: 0, top: 0, mode: "list", detailMd: "", scroll: 0 }];
  }

  private get f(): Frame {
    return this.frames[this.frames.length - 1];
  }

  invalidate() {
    this.cache = undefined;
  }

  private height(): number {
    const rows = this.tui.terminal?.rows ?? process.stdout.rows ?? 30;
    return Math.max(10, Math.floor(rows * 0.88) - 2);
  }

  private frame(width: number, title: string, body: string[], hint: string): string[] {
    const t = this.theme;
    const inner = Math.max(10, width - 2);
    const pad = (s: string) => {
      const cut = truncateToWidth(s, inner);
      return cut + " ".repeat(Math.max(0, inner - visibleWidth(cut)));
    };
    const head = truncateToWidth(` ${title} `, inner - 2);
    const top = t.fg("border", "╭") + t.fg("accent", head) + t.fg("border", "─".repeat(Math.max(0, inner - visibleWidth(head))) + "╮");
    const foot = truncateToWidth(` ${hint} `, inner - 2);
    const bottom = t.fg("border", "╰") + t.fg("dim", foot) + t.fg("border", "─".repeat(Math.max(0, inner - visibleWidth(foot))) + "╯");
    return [top, ...body.map((l) => t.fg("border", "│") + pad(l) + t.fg("border", "│")), bottom];
  }

  render(width: number): string[] {
    const inner = Math.max(10, width - 2);
    const room = this.height() - 2; // minus the two border rows
    const f = this.f;
    const t = this.theme;
    if (f.mode === "list") {
      if (f.sel < f.top) f.top = f.sel;
      if (f.sel >= f.top + room) f.top = f.sel - room + 1;
      const body = f.rows.slice(f.top, f.top + room).map((r, i) => {
        const on = f.top + i === f.sel;
        const [glyph, colour] = r.kind === "doc" ? ["▤", "muted"] : (GLYPH[r.status ?? ""] ?? ["·", "muted"]);
        const id = on ? t.bold(r.key) : r.key;
        const needs = r.needs === "human" ? t.fg("warning", " ⚠ awaiting you") : r.needs === "agent" ? t.fg("accent", " → agent") : "";
        const count = r.mentions > 1 ? t.fg("dim", ` ×${r.mentions}`) : "";
        const mark = `${on ? t.fg("accent", "▸") : " "} ${t.fg(colour, glyph)}`;
        return r.kind === "yak"
          ? `${mark} ${id}${" ".repeat(Math.max(1, 13 - visibleWidth(r.key)))}${t.fg("dim", `p${r.priority ?? "?"} ${r.type ?? ""}`.padEnd(11))} ${r.title}${needs}${count}`
          : `${mark} ${t.fg("dim", "doc".padEnd(13))}${on ? t.bold(r.title) : r.title} ${t.fg("dim", r.key)}${count}`;
      });
      const back = this.frames.length > 1 ? "esc back" : "esc close";
      return this.frame(width, f.title, body, `↑↓ move · enter read · t yaks tui · o open file · ${back}`);
    }
    // detail
    if (!this.cache || this.cache.width !== inner - 2) {
      const md = new Markdown(f.detailMd, 1, 0, getMarkdownTheme());
      this.cache = { width: inner - 2, lines: md.render(inner - 2) };
    }
    const lines = this.cache.lines;
    f.scroll = Math.min(f.scroll, Math.max(0, lines.length - room));
    const body = this.loading ? ["  reading…"] : this.failure ? ["  " + t.fg("error", this.failure)] : lines.slice(f.scroll, f.scroll + room);
    const pos = lines.length > room ? ` · ${Math.min(100, Math.round(((f.scroll + room) / lines.length) * 100))}%` : "";
    return this.frame(
      width,
      `${f.detailRow?.key ?? ""} · ${f.detailRow?.title ?? ""}`.slice(0, inner - 4),
      body,
      `↑↓ scroll · space page · tab links · t yaks tui · o open file · esc back${pos}`,
    );
  }

  private move(delta: number) {
    const f = this.f;
    f.sel = Math.max(0, Math.min(f.rows.length - 1, f.sel + delta));
  }

  private openDetail() {
    const f = this.f;
    const row = f.rows[f.sel];
    if (!row) return;
    f.mode = "detail";
    f.detailRow = row;
    f.detailMd = "";
    this.failure = "";
    this.loading = true;
    f.scroll = 0;
    this.cache = undefined;
    this.loadDetail(row)
      .then((md) => {
        f.detailMd = md;
      })
      .catch((e: unknown) => {
        this.failure = e instanceof Error ? e.message : String(e);
      })
      .finally(() => {
        this.loading = false;
        this.cache = undefined;
        this.tui.requestRender();
      });
  }

  /** From a yak's detail: a list of what its text mentions, on top of the stack. */
  private followLinks() {
    const f = this.f;
    if (!f.detailRow || this.loading) return;
    const rows = this.linksOf(f.detailMd, f.detailRow.key);
    if (rows.length === 0) return;
    this.frames.push({ title: `linked from ${f.detailRow.key} (${rows.length})`, rows, sel: 0, top: 0, mode: "list", detailMd: "", scroll: 0 });
    this.cache = undefined;
  }

  /** One level up: detail to its list, a followed list to the detail it came from; false at the bottom. */
  private back(): boolean {
    const f = this.f;
    this.cache = undefined;
    if (f.mode === "detail") {
      f.mode = "list";
      return true;
    }
    if (this.frames.length > 1) {
      this.frames.pop();
      return true;
    }
    return false;
  }

  handleInput(data: string): void {
    const f = this.f;
    const row = f.mode === "detail" ? f.detailRow : f.rows[f.sel];
    if (matchesKey(data, "t") && row?.kind === "yak") return this.done({ kind: "tui", id: row.key });
    if (matchesKey(data, "o") && row) return this.done({ kind: "open", path: row.path });
    if (matchesKey(data, "ctrl+c") || matchesKey(data, "q")) return this.done(undefined);

    if (f.mode === "list") {
      if (matchesKey(data, "escape") || matchesKey(data, "h") || matchesKey(data, "backspace")) {
        if (!this.back()) return this.done(undefined);
      } else if (matchesKey(data, "up") || matchesKey(data, "k")) this.move(-1);
      else if (matchesKey(data, "down") || matchesKey(data, "j")) this.move(1);
      else if (matchesKey(data, "pageUp")) this.move(-(this.height() - 4));
      else if (matchesKey(data, "pageDown")) this.move(this.height() - 4);
      else if (matchesKey(data, "home") || matchesKey(data, "g")) f.sel = 0;
      else if (matchesKey(data, "end") || data === "G") f.sel = f.rows.length - 1;
      else if (matchesKey(data, "enter") || matchesKey(data, "l")) return this.openDetail();
      else return;
    } else {
      const page = this.height() - 4;
      if (matchesKey(data, "escape") || matchesKey(data, "h") || matchesKey(data, "backspace")) this.back();
      else if (matchesKey(data, "tab") || matchesKey(data, "l")) this.followLinks();
      else if (matchesKey(data, "up") || matchesKey(data, "k")) f.scroll = Math.max(0, f.scroll - 1);
      else if (matchesKey(data, "down") || matchesKey(data, "j")) f.scroll += 1;
      else if (matchesKey(data, "pageUp")) f.scroll = Math.max(0, f.scroll - page);
      else if (matchesKey(data, "pageDown") || matchesKey(data, "space")) f.scroll += page;
      else if (matchesKey(data, "home") || matchesKey(data, "g")) f.scroll = 0;
      else if (matchesKey(data, "end") || data === "G") f.scroll = 1e9;
      else return;
    }
    this.tui.requestRender();
  }
}
