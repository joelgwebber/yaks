/**
 * The extension's own settings: what is Pi's alone. Everything about *where* yaks opens
 * (split or full-terminal, direction, size, reuse) is yaks' own config (`open:` in
 * `~/.config/yaks/config.yaml`, read by `yaks open`), so every host behaves the same.
 *
 * They live under a `yaks` key in Pi's settings, per user and per project (Pi deep-merges the
 * project's over the user's, and keeps unknown keys when it rewrites the file):
 *
 * ```json
 * { "yaks": { "poll": 60, "digest": true, "widget": true, "links": true, "key": "ctrl+shift+e" } }
 * ```
 *
 * A `YAKS_PI_*` variable overrides one setting for one session. No Pi imports: pure.
 */

export interface Settings {
  /** Re-read the farm this often, in milliseconds; 0 turns the timer off. */
  pollMs: number;
  /** Put `yaks context` in the first prompt of a session. */
  digest: boolean;
  /** The few lines above the editor naming the yaks this session holds. */
  widget: boolean;
  /** Make yak ids and the yaks link forms clickable. */
  links: boolean;
  /** A key for `/yaks` (a Pi key id such as `ctrl+shift+e`); none by default. */
  key?: string;
}

export const DEFAULTS: Settings = { pollMs: 60_000, digest: true, widget: true, links: true };

type Env = Record<string, string | undefined>;

const bool = (v: unknown, fallback: boolean): boolean => (typeof v === "boolean" ? v : fallback);

/** The settings from Pi's `yaks` key (whatever it holds) and the environment. Never throws. */
export function readSettings(raw: unknown, env: Env = {}): Settings {
  const o = raw && typeof raw === "object" && !Array.isArray(raw) ? (raw as Record<string, unknown>) : {};
  const s: Settings = {
    pollMs: typeof o.poll === "number" && Number.isFinite(o.poll) && o.poll >= 0 ? Math.round(o.poll * 1000) : DEFAULTS.pollMs,
    digest: bool(o.digest, DEFAULTS.digest),
    widget: bool(o.widget, DEFAULTS.widget),
    links: bool(o.links, DEFAULTS.links),
    key: typeof o.key === "string" && o.key.trim() && o.key.trim() !== "none" ? o.key.trim() : undefined,
  };
  if (env.YAKS_PI_POLL_MS !== undefined && env.YAKS_PI_POLL_MS !== "" && Number.isFinite(Number(env.YAKS_PI_POLL_MS))) s.pollMs = Math.max(0, Number(env.YAKS_PI_POLL_MS));
  if (env.YAKS_PI_CONTEXT === "0") s.digest = false;
  if (env.YAKS_PI_WIDGET === "0") s.widget = false;
  if (env.YAKS_PI_LINKS === "0") s.links = false;
  if (env.YAKS_PI_KEY !== undefined && env.YAKS_PI_KEY !== "") s.key = env.YAKS_PI_KEY === "none" ? undefined : env.YAKS_PI_KEY;
  return s;
}
