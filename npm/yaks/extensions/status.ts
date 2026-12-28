// Pure helpers for the yaks extension for Pi. No Pi imports on purpose: node
// can load and test this file on its own (`node test-extension.mjs`).
//
// Only erasable TypeScript syntax here (no enums, no parameter properties):
// node strips the types itself, and Pi's loader (jiti) compiles the same file.

/** The lowest `yaks api --json` contract number this extension reads. */
export const MIN_CONTRACT = 6;

/** The few keys of a yak row (`--json`) the footer reads. */
export interface Row {
  id?: string;
  needs?: string | null;
  overdue?: boolean;
}

export interface Summary {
  shaving: number;
  awaitingHuman: number;
  awaitingAgent: number;
  overdue: number;
}

/** What the footer shows, from three `--json` lists: `list --status shaving`, `inbox`, `list --due`. */
export function summarize(shaving: Row[], inbox: Row[], due: Row[]): Summary {
  return {
    shaving: shaving.length,
    awaitingHuman: inbox.filter((r) => r.needs === "human").length,
    awaitingAgent: inbox.filter((r) => r.needs === "agent").length,
    // `list --due` also returns shorn recurring yaks (marked `regrows`); only open yaks are `overdue`.
    overdue: due.filter((r) => r.overdue === true).length,
  };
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

/** Parse a `--json` list; throws when it is not an array, so a caller keeps its last good footer. */
export function parseRows(stdout: string): Row[] {
  const v = JSON.parse(stdout);
  if (!Array.isArray(v)) throw new Error("expected a JSON array");
  return v;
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
