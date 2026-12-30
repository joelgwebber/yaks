// Pure helpers for the yaks extension for Pi. No Pi imports on purpose: node
// can load and test this file on its own (`node test-extension.mjs`).
//
// Only erasable TypeScript syntax here (no enums, no parameter properties):
// node strips the types itself, and Pi's loader (jiti) compiles the same file.

/**
 * The lowest `yaks api --json` contract number this extension reads: 8 is `yaks open`, `yaks context`
 * and `yaks goto`. An older yaks is not worked around; the message says to update it.
 */
export const MIN_CONTRACT = 8;

export interface Summary {
  shaving: number;
  awaitingHuman: number;
  awaitingAgent: number;
  overdue: number;
}

const count = (v: unknown): number => (typeof v === "number" && Number.isFinite(v) ? v : 0);

/**
 * What the footer shows, from the one read `yaks context --json --limit 0`: the yaks this session
 * holds and those others hold are the shaving ones, and the inbox and overdue counts are the farm's.
 * `undefined` when it is not the document it should be, so a caller keeps its last good footer.
 */
export function summarizeContext(j: unknown): Summary | undefined {
  const c = j as { claims?: unknown; shaving_others?: unknown; inbox?: Record<string, { count?: unknown }>; overdue?: { count?: unknown } } | null;
  if (!c || typeof c !== "object" || !Array.isArray(c.claims) || !c.inbox || !c.overdue) return undefined;
  return {
    shaving: c.claims.length + count(c.shaving_others),
    awaitingHuman: count(c.inbox.awaiting_human?.count),
    awaitingAgent: count(c.inbox.awaiting_agent?.count),
    overdue: count(c.overdue.count),
  };
}

/** The JSON of `yaks context --json`, or `undefined` when it is not JSON. */
export function parseContext(stdout: string): unknown {
  try {
    return JSON.parse(stdout);
  } catch {
    return undefined;
  }
}

export type Colour = "accent" | "warning" | "error" | "dim";
export type Paint = (colour: Colour, text: string) => string;

/** One footer line: `yaks 3 shaving · 1 awaiting you · 2 for agents · 1 overdue` (zero counts are left out, bar shaving). */
export function formatStatus(s: Summary, paint: Paint): string {
  const parts = [paint(s.shaving > 0 ? "accent" : "dim", `${s.shaving} shaving`)];
  if (s.awaitingHuman > 0) parts.push(paint("warning", `${s.awaitingHuman} awaiting you`));
  if (s.awaitingAgent > 0) parts.push(paint("accent", `${s.awaitingAgent} for agents`));
  if (s.overdue > 0) parts.push(paint("error", `${s.overdue} overdue`));
  return paint("dim", "yaks ") + parts.join(paint("dim", " · "));
}

/** The result of one child process, as `pi.exec` reports it. */
export interface Ran {
  code: number;
  stdout: string;
}

export type Probe =
  | { state: "ok"; version: string; contract: number }
  | { state: "missing" } // no `yaks` on PATH, or it did not answer `api`
  | { state: "old"; version: string; contract: number } // `yaks api` is older than MIN_CONTRACT
  | { state: "nofarm" }; // `yaks path` found no farm for this directory

/**
 * Decide from `yaks api --json` and `yaks path` whether to switch on. `undefined` is a
 * command that could not run at all.
 */
export function interpretProbe(api: Ran | undefined, path: Ran | undefined): Probe {
  if (!api || api.code !== 0) return { state: "missing" };
  let version = "?";
  let contract = 0;
  try {
    const j = JSON.parse(api.stdout);
    version = String(j.version ?? "?");
    contract = Number(j.contract ?? 0);
  } catch {
    // A yaks too old to have `api` prints an error and exits non-zero; garbage on a zero exit is just as unusable.
    return { state: "missing" };
  }
  if (contract < MIN_CONTRACT) return { state: "old", version, contract };
  if (!path || path.code !== 0) return { state: "nofarm" };
  return { state: "ok", version, contract };
}

/** Why the extension is off, for `/yaks-tui` to say when asked. */
export function offMessage(p: Probe | undefined): string {
  switch (p?.state) {
    case "old":
      return `yaks ${p.version} is too old for this extension (it reads JSON contract ${MIN_CONTRACT}, this yaks says ${p.contract}): npm i -g @j15r/yaks@latest`;
    case "nofarm":
      return "no yaks farm for this directory (yaks init starts one)";
    case "missing":
      return "yaks is not on PATH";
    default:
      return "yaks is not ready yet";
  }
}
