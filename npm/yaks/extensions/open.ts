/**
 * Opening the yaks TUI from Pi (yaks-588c, yaks-28d3, yaks-7088): the request line, and completion.
 *
 * Where and how to open (the multiplexer, the direction, reusing the pane, validating the target)
 * is `yaks open`'s: one implementation, configured in the person's own `~/.config/yaks/config.yaml`,
 * the same for every host. What stays here is what is Pi's: reading a `/yaks` line, and the
 * overlay, which only Pi can draw.
 *
 * This file is the pure part: no Pi imports, so `node test-extension.mjs` loads it alone.
 */

/** Where a `/yaks` line can ask for it: the first two are `yaks open`'s, the overlay is Pi's. */
export type Place = "split" | "full" | "overlay";

export const PLACES: readonly Place[] = ["split", "full", "overlay"];

/** What a `/yaks` line asks for. */
export interface Request {
  /** The yak, note, dok or view; `undefined` opens the whole TUI. */
  target?: string;
  /** Where, when the line says (`--in split`); otherwise yaks' config decides. */
  in?: Place;
  /** `--dir`, passed to `yaks open` as typed (it validates it). */
  dir?: string;
  /** `--size`, passed to `yaks open` as typed. */
  size?: string;
}

/** Words that were placements in 0.0.52. */
const OLD_NAMES: Readonly<Record<string, Place>> = { pane: "split", fullscreen: "full" };

/** The request a `/yaks` argument line makes, or what is wrong with it. */
export function parseRequest(args: string): Request | { error: string } {
  const words = args.trim().split(/\s+/).filter(Boolean);
  const req: Request = {};
  const value = (i: number, w: string, flag: string): [string | undefined, number] =>
    w === flag ? [words[i + 1], i + 1] : [w.slice(flag.length + 1), i];
  for (let i = 0; i < words.length; i++) {
    const w = words[i];
    const flag = ["--in", "--dir", "--size"].find((f) => w === f || w.startsWith(`${f}=`));
    if (flag) {
      const [v, next] = value(i, w, flag);
      i = next;
      if (!v) return { error: `${flag} needs a value` };
      if (flag === "--in") {
        const p = PLACES.find((x) => x === v.toLowerCase()) ?? OLD_NAMES[v.toLowerCase()];
        if (!p) return { error: `--in takes ${PLACES.join(", ")} (not "${v}")` };
        req.in = p;
      } else if (flag === "--dir") req.dir = v;
      else req.size = v;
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

const PLACE_HELP: Readonly<Record<Place, string>> = {
  split: "a split beside Pi (tmux, Rex, or your own command)",
  full: "the whole terminal; Pi steps aside",
  overlay: "over the conversation, inside Pi (experimental)",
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
    const items = PLACES.filter((p) => p.startsWith(current.toLowerCase())).map((p) => ({
      value: join(p),
      label: p,
      description: PLACE_HELP[p],
    }));
    return items.length ? items : null;
  }
  if (current.startsWith("-")) {
    return "--in".startsWith(current)
      ? [{ value: join("--in "), label: "--in", description: "where: split, full or overlay" }]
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
