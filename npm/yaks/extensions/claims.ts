/**
 * What this session is working on (yaks-02cb): the yaks its actor holds (`claims` of
 * `yaks context --json`), as a few lines in a widget above the editor. A widget reflows the
 * conversation, as an overlay cannot, and it takes no rows at all when the session holds nothing.
 *
 * The pure part: no Pi imports. Run as the agent, so the actor is the one the agent's own `yaks`
 * commands write as (`pi:<id>`); a session that names itself with `--as` holds yaks under that name
 * and shows none here.
 */

/** A yak the session holds, as `context --json` gives it. */
export interface Claim {
  id: string;
  title: string;
  /** The time of the newest note on it, RFC 3339. */
  last?: string;
}

/** The claims of a parsed `yaks context --json`, newest note first; empty when it is not that. */
export function claimsOf(v: unknown): Claim[] {
  const claims = (v as { claims?: unknown } | null)?.claims;
  if (!Array.isArray(claims)) return [];
  return (claims as Array<{ id?: unknown; title?: unknown; last_note?: unknown }>)
    .filter((c) => c && typeof c.id === "string")
    .map((c) => ({ id: c.id as string, title: typeof c.title === "string" ? c.title : "", last: typeof c.last_note === "string" ? c.last_note : undefined }))
    .sort((a, b) => (b.last ?? "").localeCompare(a.last ?? ""));
}

/** The claims of the text of `yaks context --json`. */
export function parseClaims(stdout: string): Claim[] {
  try {
    return claimsOf(JSON.parse(stdout));
  } catch {
    return [];
  }
}

/** How long ago, as people say it: `just now`, `5m ago`, `2h ago`, `3d ago`. */
export function ago(iso: string | undefined, now: number): string {
  const t = iso ? Date.parse(iso) : NaN;
  if (!Number.isFinite(t)) return "";
  const s = Math.max(0, Math.floor((now - t) / 1000));
  if (s < 45) return "just now";
  const m = Math.round(s / 60);
  if (m < 60) return `${m}m ago`;
  const h = Math.round(m / 60);
  if (h < 36) return `${h}h ago`;
  return `${Math.round(h / 24)}d ago`;
}

const cut = (s: string, max: number) => (s.length <= max ? s : `${s.slice(0, Math.max(0, max - 1)).trimEnd()}…`);

/**
 * The widget's lines: one per yak (the most recently noted first), at most `max`, and a `+N more`
 * line for the rest. Empty for no claims, which clears the widget.
 */
export function claimLines(
  claims: readonly Claim[],
  now: number,
  paint: (colour: "accent" | "dim", text: string) => string,
  max = 3,
  titleWidth = 64,
): string[] {
  const lines = claims.slice(0, max).map((c) => {
    const when = ago(c.last, now);
    return ` ${paint("accent", c.id)}  ${cut(c.title, titleWidth)}${when ? paint("dim", `  · note ${when}`) : ""}`;
  });
  if (claims.length > max) lines.push(paint("dim", ` +${claims.length - max} more (yaks sheds)`));
  return lines;
}
