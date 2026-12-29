/**
 * Opening the yaks TUI from Pi (yaks-588c, yaks-28d3): what to open, and where.
 *
 * The extension chooses the placement; yaks draws the content. A request is a target (a yak, a
 * note, a dok, a view, or nothing for the whole TUI) and, optionally, a placement; the TUI gets the
 * target as `--open <link>` or `--view <name>`. Where it shows is the first placement of the
 * person's list that applies here:
 *
 *   pane        a split of the multiplexer Pi runs in (tmux, Rex, or the person's own command):
 *               the conversation reflows and the native TUI has the whole pane
 *   overlay     inside Pi, over the conversation, the TUI's frames painted by Pi
 *   fullscreen  Pi steps aside and the TUI takes the terminal
 *
 * This file is the pure part: no Pi imports, so `node test-extension.mjs` loads it alone.
 */

export type Placement = "pane" | "overlay" | "fullscreen";

export const PLACEMENTS: readonly Placement[] = ["pane", "overlay", "fullscreen"];

/** The order tried when the person has not said: beside Pi if there is somewhere, else over it. */
export const DEFAULT_ORDER: readonly Placement[] = ["pane", "overlay", "fullscreen"];

/**
 * The placement list a setting names: `overlay,fullscreen`, in order. Unknown words are dropped;
 * an empty or missing setting is the default; `none` is the empty list (nothing opens).
 */
export function parseOrder(setting: string | undefined): Placement[] {
  const text = (setting ?? "").trim().toLowerCase();
  if (!text) return [...DEFAULT_ORDER];
  if (text === "none" || text === "off") return [];
  const out: Placement[] = [];
  for (const word of text.split(/[\s,]+/)) {
    const p = PLACEMENTS.find((x) => x === word);
    if (p && !out.includes(p)) out.push(p);
  }
  return out.length ? out : [...DEFAULT_ORDER];
}

/** What a `/yaks` line asks for. */
export interface Request {
  /** The yak, note, dok or view; `undefined` opens the whole TUI. */
  target?: string;
  /** Where, when the line says (`--in pane`). */
  in?: Placement;
}

/** The request a `/yaks` argument line makes, or what is wrong with it. */
export function parseRequest(args: string): Request | { error: string } {
  const words = args.trim().split(/\s+/).filter(Boolean);
  const req: Request = {};
  for (let i = 0; i < words.length; i++) {
    const w = words[i];
    if (w === "--in" || w.startsWith("--in=")) {
      const value = w === "--in" ? words[++i] : w.slice("--in=".length);
      const p = PLACEMENTS.find((x) => x === value?.toLowerCase());
      if (!p) return { error: `--in takes ${PLACEMENTS.join(", ")}${value ? ` (not "${value}")` : ""}` };
      req.in = p;
    } else if (w.startsWith("--")) {
      return { error: `unknown option ${w}` };
    } else if (req.target === undefined) {
      req.target = w;
    } else {
      return { error: `one target at a time (got "${req.target}" and "${w}")` };
    }
  }
  return req;
}

/** A view as `yaks view list --json` gives it. */
export interface ViewInfo {
  name: string;
  key: string;
}

/** A view's name as people type it: lowercase, without the built-ins' leading icon. */
export function plainName(name: string): string {
  return name.replace(/^[^\p{L}\p{N}]+/u, "").trim().toLowerCase();
}

/** The views `yaks view list --json` printed; an empty list when it did not parse. */
export function parseViews(stdout: string): ViewInfo[] {
  try {
    const v = JSON.parse(stdout);
    if (!Array.isArray(v)) return [];
    return v
      .filter((x) => x && typeof x.name === "string" && typeof x.key === "string")
      .map((x) => ({ name: x.name as string, key: x.key as string }));
  } catch {
    return [];
  }
}

/** Words that name a view though no view is called that. */
const VIEW_ALIASES: Readonly<Record<string, string>> = { overdue: "due" };

/** What a target is, and so which flag the TUI gets it by. */
export type Target = { kind: "tui" } | { kind: "view"; name: string } | { kind: "open"; link: string };

/** A view when the word names one (its name or key, any case, icon or not), else a link. */
export function classify(target: string | undefined, views: readonly ViewInfo[]): Target {
  const word = (target ?? "").trim();
  if (!word) return { kind: "tui" };
  const lower = word.toLowerCase();
  const wanted = VIEW_ALIASES[lower] ?? lower;
  const hit = views.find((v) => plainName(v.name) === wanted || v.key.toLowerCase() === wanted);
  return hit ? { kind: "view", name: hit.key } : { kind: "open", link: word };
}

/** The arguments of `yaks` for a target. */
export function tuiArgv(t: Target): string[] {
  switch (t.kind) {
    case "view":
      return ["tui", "--view", t.name];
    case "open":
      return ["tui", "--open", t.link];
    default:
      return ["tui"];
  }
}

/** A word quoted for `sh`. */
export function shellQuote(word: string): string {
  return /^[A-Za-z0-9_@%+=:,./-]+$/.test(word) ? word : `'${word.replace(/'/g, `'\\''`)}'`;
}

/** What to run to put `yaks <argv>` in a split beside Pi. */
export interface PaneCommand {
  program: string;
  args: string[];
  /** tmux: it prints the new pane's id, which a later open can respawn instead of splitting again. */
  tmux?: boolean;
}

/** The environment a pane command reads. */
export interface PaneEnv {
  TMUX?: string;
  REX_BLOCK?: string;
  /** The person's own: `{cmd}` is where the quoted command goes (`zellij run --direction right -- {cmd}`). */
  YAKS_PI_PANE_CMD?: string;
  /** The share of the split the new pane gets, in percent (default 40). */
  YAKS_PI_PANE_PERCENT?: string;
}

/**
 * The command that opens `yaks <argv>` in a pane beside Pi, or `undefined` when there is nowhere to
 * put one. The person's template wins; then tmux when Pi is in it (it is the innermost, even in
 * Rex); then Rex.
 */
export function paneCommand(env: PaneEnv, cwd: string, argv: readonly string[]): PaneCommand | undefined {
  const percent = Math.min(80, Math.max(15, Number.parseInt(env.YAKS_PI_PANE_PERCENT ?? "", 10) || 40));
  const line = ["yaks", ...argv].map(shellQuote).join(" ");
  const template = env.YAKS_PI_PANE_CMD?.trim();
  if (template) {
    const full = template.includes("{cmd}") ? template.replace("{cmd}", () => line) : `${template} ${line}`;
    return { program: "sh", args: ["-c", full] };
  }
  if (env.TMUX) {
    return {
      program: "tmux",
      tmux: true,
      args: ["split-window", "-h", "-l", `${percent}%`, "-c", cwd, "-P", "-F", "#{pane_id}", line],
    };
  }
  if (env.REX_BLOCK) {
    return {
      program: "rex",
      args: ["split", "--split=right", "--ratio", String(percent), "-b", env.REX_BLOCK, "--", "yaks", ...argv],
    };
  }
  return undefined;
}

/** What can be used here, as the extension finds out. */
export interface Available {
  pane: boolean;
  overlay: boolean;
  fullscreen: boolean;
}

/** The placement to use: the one asked for if it applies, else the first of the order that does. */
export function choose(order: readonly Placement[], can: Available, asked?: Placement): Placement | undefined {
  if (asked) return can[asked] ? asked : undefined;
  return order.find((p) => can[p]);
}

/** A completion as Pi's editor takes it. */
export interface Item {
  value: string;
  label: string;
  description?: string;
}

/** What completing a target knows. */
export interface Known {
  /** The yaks and documents the conversation mentions, newest mention first. */
  mentioned: ReadonlyArray<{ kind: "yak" | "doc"; key: string }>;
  /** Every yak: id to title and status, once read (empty until then). */
  titles: ReadonlyMap<string, { title?: string; status?: string }>;
  views: readonly ViewInfo[];
}

const MAX_ITEMS = 14;

const PLACEMENT_HELP: Readonly<Record<Placement, string>> = {
  pane: "a split beside Pi (tmux, Rex, or YAKS_PI_PANE_CMD)",
  overlay: "over the conversation, inside Pi",
  fullscreen: "the whole terminal; Pi steps aside",
};

/**
 * The completions of what has been typed after `/yaks `: the yaks and documents the conversation
 * mentions first (newest first), then the views, then other yaks whose id starts with it or whose
 * title has all its words. Earlier words of the line stay as typed.
 */
export function complete(prefix: string, known: Known): Item[] | null {
  const words = prefix.split(/\s+/);
  const current = words[words.length - 1] ?? "";
  const fixed = words.slice(0, -1).join(" ");
  const join = (v: string) => (fixed ? `${fixed} ${v}` : v);
  const previous = words[words.length - 2];

  if (previous === "--in") {
    const items = PLACEMENTS.filter((p) => p.startsWith(current.toLowerCase())).map((p) => ({
      value: join(p),
      label: p,
      description: PLACEMENT_HELP[p],
    }));
    return items.length ? items : null;
  }
  if (current.startsWith("-")) {
    return "--in".startsWith(current)
      ? [{ value: join("--in "), label: "--in", description: "where: pane, overlay or fullscreen" }]
      : null;
  }

  const q = current.toLowerCase();
  const out: Item[] = [];
  const seen = new Set<string>();
  const push = (key: string, label: string, description: string | undefined) => {
    if (seen.has(key) || out.length >= MAX_ITEMS) return;
    seen.add(key);
    out.push({ value: join(key), label, description });
  };
  // Title words by prefix, from three letters: "in" is an id or a view, not every title with "in" in it.
  const queryWords = q.split(/\s+/).filter(Boolean);
  const titleHas = (title: string | undefined) => {
    if (!title || q.length < 3) return false;
    const have = title.toLowerCase().split(/[^\p{L}\p{N}]+/u).filter(Boolean);
    return queryWords.every((w) => have.some((h) => h.startsWith(w)));
  };
  const titleOf = (id: string) => {
    const t = known.titles.get(id);
    return t?.title ? `${t.title}${t.status ? ` (${t.status})` : ""}` : undefined;
  };

  for (const m of known.mentioned) {
    const key = m.kind === "doc" ? `/${m.key}` : m.key;
    if (!q || key.toLowerCase().includes(q) || (m.kind === "yak" && titleHas(known.titles.get(m.key)?.title))) {
      push(key, key, m.kind === "yak" ? `${titleOf(m.key) ?? "yak"} · mentioned` : "dok · mentioned");
    }
  }
  for (const v of known.views) {
    const name = plainName(v.name);
    if (!q || name.startsWith(q)) push(name, name, `the ${name} view`);
  }
  if (q) {
    for (const [id, t] of known.titles) {
      if (out.length >= MAX_ITEMS) break;
      if (id.startsWith(q) || titleHas(t.title)) push(id, id, titleOf(id));
    }
  }
  return out.length ? out : null;
}
