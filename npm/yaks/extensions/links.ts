// The yaks link grammar, for the Pi extension: find what a conversation mentions, and rewrite
// links so Pi can make them clickable. No Pi imports: node can load and test this file alone
// (`node test-extension.mjs`). Erasable TypeScript syntax only.
//
// Two jobs, one grammar:
//  - `extractRefs`: the yaks and farm documents a list of texts mention, newest first (the
//    link picker).
//  - `linkify`: rewrite Markdown so a yak id, a `[text](yaks-xxxx)` link and a `/doks/...` link
//    become `file:` URLs on the farm's files. Pi renders only http(s), mailto, file: and
//    existing relative paths as clickable links, so that is the one form it can open.

/**
 * Whether to rewrite ids into links at all: not when Pi has said it will not draw hyperlinks (a
 * terminal without OSC 8, tmux that does not forward it). Pi then prints each link as its text and,
 * after it, its target in parentheses, so every `yaks-3217` would grow a `(file:///…/yaks-3217.md)`.
 * Unknown (Pi's capabilities not read yet, or not readable) rewrites, as it always did.
 */
export function shouldLinkify(caps: { hyperlinks?: boolean } | undefined): boolean {
  return caps?.hyperlinks !== false;
}

/** Every yak in the farm: id -> absolute file path (from `yaks path --all`), plus the farm root. */
export interface YakIndex {
  farm: string;
  yaks: Map<string, string>;
}

/** Build the index from the lines `yaks path --all` prints and the farm root `yaks path` prints. */
export function buildIndex(farm: string, pathLines: string): YakIndex {
  const yaks = new Map<string, string>();
  for (const raw of pathLines.split("\n")) {
    const p = raw.trim();
    if (!p.endsWith(".md")) continue;
    const id = p.slice(p.lastIndexOf("/") + 1, -3);
    if (id) yaks.set(id, p);
  }
  return { farm: farm.trim().replace(/\/+$/, ""), yaks };
}

/** What a text mentions: a yak by id, or a farm document by its farm-relative path. */
export interface Ref {
  kind: "yak" | "doc";
  /** A yak id, or a farm-relative path such as `doks/design/x.md`. */
  key: string;
  mentions: number;
  /** Position of the latest mention in the sequence of texts (bigger is newer). */
  last: number;
}

// An id is `<herd>-<4 hex>`; ids from before schema 9 may carry dotted children (`schism-4e01.1`).
const ID_RE = /(?<![A-Za-z0-9_-])([a-z][a-z0-9]*-[0-9a-f]{4}(?:\.[0-9a-z]+)*)(?![A-Za-z0-9_-])/g;
// A farm document: `doks/...`, `sources/...`, `sessions/...` or `<herd>/doks/...`, in `.md`.
const DOC_RE = /(?<![A-Za-z0-9_.-])\/?((?:(?:doks|sources|sessions)|[a-z][a-z0-9]*\/doks)\/[A-Za-z0-9_.\/-]*?[A-Za-z0-9_]\.md)(?![A-Za-z0-9_])/g;

/** The index key an `ID_RE` match names: the match itself, or the longest dotted prefix of it that is a yak (`yaks-3217.md` is `yaks-3217`, a path's tail). */
export function resolveId(match: string, index: YakIndex): string | undefined {
  let s = match;
  for (;;) {
    if (index.yaks.has(s)) return s;
    const dot = s.lastIndexOf(".");
    if (dot < 0) return undefined;
    s = s.slice(0, dot);
  }
}

/**
 * The yaks and farm documents `texts` mention, newest first. `texts` run oldest to newest.
 * A dotted tail that is not part of a yak id (a file extension) is trimmed, and only ids the
 * farm has, and documents `docExists` confirms, are returned.
 */
export function extractRefs(texts: string[], index: YakIndex, docExists: (rel: string) => boolean): Ref[] {
  const found = new Map<string, Ref>();
  let seq = 0;
  const note = (kind: "yak" | "doc", key: string) => {
    const id = `${kind}:${key}`;
    const r = found.get(id) ?? { kind, key, mentions: 0, last: 0 };
    r.mentions++;
    r.last = ++seq;
    found.set(id, r);
  };
  for (const text of texts) {
    // Document paths first, in reading order with ids, by collecting both and sorting by offset.
    const hits: Array<{ at: number; kind: "yak" | "doc"; key: string }> = [];
    for (const m of text.matchAll(ID_RE)) {
      const id = resolveId(m[1], index);
      if (id) hits.push({ at: m.index ?? 0, kind: "yak", key: id });
    }
    for (const m of text.matchAll(DOC_RE)) {
      if (docExists(m[1])) hits.push({ at: m.index ?? 0, kind: "doc", key: m[1] });
    }
    hits.sort((a, b) => a.at - b.at);
    for (const h of hits) note(h.kind, h.key);
  }
  return [...found.values()].sort((a, b) => b.last - a.last);
}

const FILE_URL_SAFE = /[^A-Za-z0-9\-._~\/]/g;

/** A `file:` URL for an absolute path (percent-encoding what a URL cannot hold). */
export function fileUrl(absPath: string): string {
  return "file://" + absPath.replace(FILE_URL_SAFE, (c) => encodeURIComponent(c));
}

/** A link target as the grammar writes it -> a `file:` URL on the farm, or undefined to leave it alone. */
function targetUrl(target: string, index: YakIndex, docExists: (rel: string) => boolean): string | undefined {
  const t = target.trim();
  // A yak: its id, or its stored path `/<herd>/yaks/<s1>/<id>.md`.
  const idMatch = /^(?:\/?[a-z][a-z0-9]*\/yaks\/[0-9a-f]+\/)?([a-z][a-z0-9]*-[0-9a-f]{4}(?:\.[0-9a-z]+)*?)(?:\.md)?(?:#.*)?$/.exec(t);
  if (idMatch) {
    const id = resolveId(idMatch[1], index);
    const p = id && index.yaks.get(id);
    if (p) return fileUrl(p);
  }
  // A farm document: `/doks/x.md` or `doks/x.md`, with an optional anchor.
  const doc = /^\/?((?:(?:doks|sources|sessions)|[a-z][a-z0-9]*\/doks)\/[^#?]*\.md)(?:#.*)?$/.exec(t);
  if (doc && docExists(doc[1])) return fileUrl(`${index.farm}/${doc[1]}`);
  return undefined;
}

/** Split Markdown into code (fenced blocks and inline spans, left alone) and prose (rewritten). */
function splitCode(md: string): Array<{ code: boolean; text: string }> {
  const out: Array<{ code: boolean; text: string }> = [];
  const re = /(^|\n)(```|~~~)[^\n]*\n[\s\S]*?(?:\n\2[^\n]*(?=\n|$)|$)|(`+)[^`\n][\s\S]*?\3(?!`)/g;
  let last = 0;
  for (const m of md.matchAll(re)) {
    const at = (m.index ?? 0) + (m[1] ? m[1].length : 0);
    if (at > last) out.push({ code: false, text: md.slice(last, at) });
    const end = (m.index ?? 0) + m[0].length;
    out.push({ code: true, text: md.slice(at, end) });
    last = end;
  }
  if (last < md.length) out.push({ code: false, text: md.slice(last) });
  return out;
}

/**
 * Rewrite Markdown so the yaks it names are clickable `file:` links. Display only; the input is
 * never changed in place, and anything the index does not know is left exactly as written.
 * Code spans and fenced blocks are not touched.
 */
export function linkify(md: string, index: YakIndex, docExists: (rel: string) => boolean): string {
  if (index.yaks.size === 0 || !md.includes("-") ) return md;
  const prose = (text: string): string => {
    // Existing links first: rewrite the ones whose target is ours, and set every link aside so
    // an id in its text is not linked a second time.
    const keep: string[] = [];
    const stash = (s: string) => `\u0000${keep.push(s) - 1}\u0000`;
    let t = text.replace(/\[([^\]\n]*)\]\(([^)\s]*)\)/g, (m, label: string, target: string) => {
      const url = targetUrl(target, index, docExists);
      return stash(url ? `[${label}](${url})` : m);
    });
    // Bare URLs and autolinks stay as they are.
    t = t.replace(/<[a-z][a-z0-9+.-]*:[^>\s]*>|\bhttps?:\/\/[^\s)>\]]+/gi, (m) => stash(m));
    t = t.replace(ID_RE, (m, raw: string) => {
      const id = resolveId(raw, index);
      if (!id) return m;
      const p = index.yaks.get(id);
      if (!p) return m;
      // Keep any tail the id did not use (`yaks-3217.md` -> link the id, leave `.md`).
      return `[${id}](${fileUrl(p)})${raw.slice(id.length)}`;
    });
    return t.replace(/\u0000(\d+)\u0000/g, (_m, i: string) => keep[Number(i)]);
  };
  return splitCode(md)
    .map((seg) => (seg.code ? seg.text : prose(seg.text)))
    .join("");
}
