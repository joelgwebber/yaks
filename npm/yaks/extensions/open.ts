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

/** An answer of `yaks goto --json`: what a completion offers. */
export interface GotoHit {
  kind: string;
  /** A yak's id, a document's farm path, a view's key. */
  key: string;
  title?: string;
  /** A yak's status, a document's type; none for a view. */
  status?: string | null;
  /** What `yaks open` takes: the id, `/path`, a view's name. */
  link: string;
}

/** The rows `yaks goto --json` printed; an empty list when it did not parse. */
export function parseHits(stdout: string): GotoHit[] {
  try {
    const v = JSON.parse(stdout);
    if (!Array.isArray(v)) return [];
    return v
      .filter((x) => x && typeof x.link === "string" && typeof x.key === "string" && typeof x.kind === "string")
      .map((x) => ({ kind: x.kind, key: x.key, title: typeof x.title === "string" ? x.title : undefined, status: typeof x.status === "string" ? x.status : null, link: x.link }));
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

/** What completing a target asks. Both are `yaks goto`: the lookup is yaks', and so is its ranking. */
export interface Known {
  /** The yaks and documents the conversation mentions, newest mention first. */
  mentioned: ReadonlyArray<{ kind: "yak" | "doc"; key: string }>;
  /** The best answers to `text` (`yaks goto <text>`), views whose name starts with it first. */
  find(text: string, limit: number, kinds?: readonly string[]): Promise<GotoHit[]>;
  /** These links, with their titles, in this order (`yaks goto --ids`). */
  describe(links: readonly string[]): Promise<GotoHit[]>;
}

const MAX_ITEMS = 14;

const PLACE_HELP: Readonly<Record<Place, string>> = {
  split: "a split beside Pi (tmux, Rex, or your own command)",
  full: "the whole terminal; Pi steps aside",
  overlay: "over the conversation, inside Pi (experimental)",
};

/**
 * The completions of what has been typed after `/yaks `: the yaks and documents the conversation
 * mentions first (newest first), then what `yaks goto` ranks best for it: views whose name starts
 * with it, then yaks and documents by id or path, title and tags. Earlier words of the line stay as
 * typed.
 */
export async function complete(prefix: string, known: Known): Promise<Item[] | null> {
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
  const links = known.mentioned.map((m) => (m.kind === "doc" ? `/${m.key}` : m.key));
  // Under three letters: the views, not "the best yaks" (`goto` matches a title word from one
  // letter, and "in" would offer fourteen arbitrary yaks). From three: whatever `goto` ranks first.
  const [described, found] = await Promise.all([
    links.length ? known.describe(links) : Promise.resolve([] as GotoHit[]),
    known.find(q, MAX_ITEMS, q.length >= 3 ? undefined : ["view"]),
  ]);
  const byLink = new Map(described.map((h) => [h.link, h] as const));

  const out: Item[] = [];
  const seen = new Set<string>();
  const push = (link: string, label: string, description: string | undefined) => {
    if (seen.has(link) || out.length >= MAX_ITEMS) return;
    seen.add(link);
    out.push({ value: join(link), label, description });
  };
  const describeHit = (h: GotoHit) =>
    h.kind === "view" ? `the ${h.link} view` : `${h.title ?? h.kind}${h.status ? ` (${h.status})` : ""}`;
  // A mention needs its words: from three letters, a title word by prefix ("in" is an id or a view).
  const queryWords = q.split(/\s+/).filter(Boolean);
  const titleHas = (title: string | undefined) => {
    if (!title || q.length < 3) return false;
    const have = title.toLowerCase().split(/[^\p{L}\p{N}]+/u).filter(Boolean);
    return queryWords.every((w) => have.some((h) => h.startsWith(w)));
  };

  for (const link of links) {
    const h = byLink.get(link);
    if (!q || link.toLowerCase().includes(q) || titleHas(h?.title)) {
      push(link, link, h ? `${describeHit(h)} · mentioned` : "mentioned");
    }
  }
  for (const h of found) push(h.link, h.link, describeHit(h));
  return out.length ? out : null;
}
