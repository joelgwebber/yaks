/**
 * yaks for Pi: the farm in Pi's footer, `/yaks` to open the real yaks TUI, and a digest for the agent.
 *
 * Install: `pi install npm:@j15r/yaks` (this file ships in the launcher package), or try it from a
 * checkout with `pi -e npm/yaks/extensions/yaks.ts`. It runs the `yaks` on PATH, and needs the
 * current one (JSON contract 8): an older yaks is said to be too old, once, and the extension is off.
 *
 * `/yaks [yak | dok | view] [--in split|full|overlay] [--dir ..] [--size ..]` opens the TUI on what
 * you name. *Where* is `yaks open`'s, from your own `open:` config (a split of tmux or Rex that the
 * next open replaces, or this terminal): the extension only hands over Pi's terminal for `full` and
 * draws the opt-in `overlay`. `/yaks ` completes from the yaks and doks the conversation mentions.
 *
 * The footer and the few lines above the editor naming the yaks this session holds are one read,
 * `yaks context --json --limit 0`, made as the agent. The first prompt of a session carries `yaks
 * context` as a message, folded to a line in the transcript. Yak ids and the yaks link forms in Pi's
 * own text become clickable `file:` links where Pi draws links. The extension's own settings are a
 * `yaks` key in Pi's settings (`settings.ts`); it reads the farm only through `yaks ... --json`.
 */
import { execFile, spawn } from "node:child_process";
import { existsSync } from "node:fs";
import { join } from "node:path";
import type { ExtensionAPI, ExtensionContext } from "@earendil-works/pi-coding-agent";
import { alreadySent, buildDigest, DIGEST_TYPE, display, type Digest } from "./digest.ts";
import { buildIndex, extractRefs, linkify, shouldLinkify, type YakIndex } from "./links.ts";
import { claimLines, claimsOf } from "./claims.ts";
import { complete, parseRequest, parseViews, type Place, type ViewInfo } from "./open.ts";
import { readSettings, type Settings } from "./settings.ts";
import {
  formatStatus,
  interpretProbe,
  offMessage,
  parseContext,
  summarizeContext,
  type Probe,
  type Ran,
} from "./status.ts";

const STATUS_KEY = "yaks";
const EXEC_TIMEOUT_MS = 15_000;
/** Wait this long after a `yaks` command ran in the bash tool, so a burst of them reads once. */
const DEBOUNCE_MS = 250;
const WIDGET_KEY = "yaks";
/** The first prompt waits at most this long for the digest; past it, the session goes on without. */
const DIGEST_WAIT_MS = 4_000;

/** Open a file or URL with the system's opener, the way Pi opens a clicked link. */
function openPath(target: string) {
  const [cmd, args] =
    process.platform === "darwin"
      ? ["open", [target]]
      : process.platform === "win32"
        ? ["rundll32", ["url.dll,FileProtocolHandler", target]]
        : ["xdg-open", [target]];
  spawn(cmd, args, { stdio: "ignore", detached: true, cwd: "/" })
    .on("error", () => {})
    .unref();
}

/** The text of a message's content: a string, or the text parts of a list (thinking and tool calls left out). */
function textOf(content: unknown): string {
  if (typeof content === "string") return content;
  if (!Array.isArray(content)) return "";
  return content
    .filter((p): p is { type: string; text: string } => !!p && (p as { type?: string }).type === "text" && typeof (p as { text?: unknown }).text === "string")
    .map((p) => p.text)
    .join("\n");
}

export default function (pi: ExtensionAPI) {
  /** Pi's own `yaks` settings key (user and project, merged), whatever it holds. */
  const settingsOf = (): unknown => {
    try {
      return (pi as unknown as { getSettings?: () => { yaks?: unknown } }).getSettings?.()?.yaks;
    } catch {
      return undefined;
    }
  };
  let cfg: Settings = readSettings(settingsOf(), process.env);
  let probe: Probe | undefined;
  let enabled = false;
  // Bumped when a session starts or ends: an answer that comes back after that is dropped.
  let generation = 0;
  let running = false;
  let again = false;
  let debounce: ReturnType<typeof setTimeout> | undefined;
  let poll: ReturnType<typeof setInterval> | undefined;
  // The newest context: argument completion is asked for without one.
  let current: ExtensionContext | undefined;
  // An event that may have added yaks wants the id index read again; the minute's poll does not.
  let wantIndex = false;
  // For completion: every yak's title (read once, in the background) and the views.
  let titles = new Map<string, { title?: string; status?: string }>();
  let titlesAt = 0;
  let views: ViewInfo[] | undefined;
  // The embedded yaks view while it is open, so a shutdown can stop its child.
  let activeView: { dispose(): void } | undefined;
  // True while a child (the yaks TUI) holds the terminal: Pi is stopped, its event loop is not.
  let handingOff = false;
  let agentSettledDuringHandoff = false;
  let index: YakIndex | undefined;
  // The session-start digest: fetched while the session starts, sent with the first prompt.
  let digestReady: Promise<Digest | undefined> = Promise.resolve(undefined);
  let digestSent = false;
  // Pi's text component, for the digest's renderer: loaded once the session has started.
  let TextCtor: (new (text: string, paddingX: number, paddingY: number) => unknown) | undefined;
  // Whether Pi will draw hyperlinks here (its own terminal detection); unknown until read.
  let hyperlinks: boolean | undefined;
  const docExists = (rel: string) => !!index && existsSync(join(index.farm, rel));

  async function run(ctx: ExtensionContext, args: string[]): Promise<Ran | undefined> {
    try {
      const r = await pi.exec("yaks", args, { cwd: ctx.cwd, timeout: EXEC_TIMEOUT_MS });
      return { code: r.code, stdout: r.stdout };
    } catch {
      return undefined; // could not start (no such program)
    }
  }

  /**
   * Run `yaks` as the agent's own shell would. Pi puts the session id in the bash tool's
   * environment and yaks names the actor from it (`pi:<id>`); this process does not have it,
   * so a `yaks context` run with `pi.exec` would say the agent is the human who started Pi.
   */
  function runAsAgent(ctx: ExtensionContext, args: string[]): Promise<Ran | undefined> {
    let id: string | undefined;
    try {
      id = ctx.sessionManager?.getSessionId?.();
    } catch {
      // no session to name
    }
    const env = id ? { ...process.env, PI_SESSION_ID: id } : process.env;
    return new Promise((resolve) => {
      execFile("yaks", args, { cwd: ctx.cwd, env, timeout: EXEC_TIMEOUT_MS, maxBuffer: 4 << 20 }, (err, stdout) => {
        const code = (err as { code?: unknown } | null)?.code;
        if (err && typeof code !== "number") return resolve(undefined); // could not start, or timed out
        resolve({ code: err ? (code as number) : 0, stdout: String(stdout) });
      });
    });
  }

  async function fetchDigest(ctx: ExtensionContext): Promise<Digest | undefined> {
    const [text, json] = await Promise.all([runAsAgent(ctx, ["context"]), runAsAgent(ctx, ["context", "--json"])]);
    return buildDigest(text, json);
  }

  function paintWith(ctx: ExtensionContext) {
    return (colour: "accent" | "warning" | "error" | "dim", text: string) => ctx.ui.theme.fg(colour, text);
  }

  /**
   * The footer and the widget from one read: `yaks context --json --limit 0`, run as the agent (its
   * actor is `pi:<id>`, so `claims` are what this session holds). `reindex` also re-reads the yak
   * ids the link rewriting and completion know, which only an event that may have added yaks needs.
   */
  async function refresh(ctx: ExtensionContext, reindex = true): Promise<void> {
    if (!enabled) return;
    wantIndex ||= reindex;
    if (running) {
      again = true;
      return;
    }
    running = true;
    const mine = generation;
    try {
      do {
        again = false;
        const r = await runAsAgent(ctx, ["context", "--json", "--limit", "0"]);
        if (mine !== generation) return;
        const j = r && r.code === 0 ? parseContext(r.stdout) : undefined;
        const summary = summarizeContext(j);
        if (!summary) throw new Error("yaks context failed");
        ctx.ui.setStatus(STATUS_KEY, formatStatus(summary, paintWith(ctx)));
        applyWidget(ctx, j);
        if (wantIndex) {
          wantIndex = false;
          await loadIndex(ctx);
        }
      } while (again && mine === generation);
    } catch {
      // A read failed (farm mid-sync, schema newer than this yaks): keep the old line, dimmed.
      if (mine === generation) {
        try {
          ctx.ui.setStatus(STATUS_KEY, ctx.ui.theme.fg("dim", "yaks ?"));
        } catch {
          // the session went away under us
        }
      }
    } finally {
      running = false;
    }
  }

  /** What this session holds, above the editor: its `claims`, from the read the footer made. */
  function applyWidget(ctx: ExtensionContext, j: unknown): void {
    if (!cfg.widget) return;
    const lines = claimLines(claimsOf(j), Date.now(), (c, t) => ctx.ui.theme.fg(c, t));
    try {
      ctx.ui.setWidget(WIDGET_KEY, lines.length ? lines : undefined);
    } catch {
      // no widget surface (RPC mode)
    }
  }

  /** Every yak's file, from `yaks path --all`: the ids the link rewriter and `/yaks` completion know. */
  async function loadIndex(ctx: ExtensionContext) {
    const [root, all] = await Promise.all([run(ctx, ["path"]), run(ctx, ["path", "--all"])]);
    if (root?.code === 0 && all?.code === 0) index = buildIndex(root.stdout, all.stdout);
  }

  function schedule(ctx: ExtensionContext, delay = DEBOUNCE_MS) {
    if (!enabled) return;
    if (debounce) clearTimeout(debounce);
    debounce = setTimeout(() => {
      debounce = undefined;
      void refresh(ctx);
    }, delay);
    debounce.unref?.();
  }

  function stop(ctx?: ExtensionContext) {
    generation++;
    enabled = false;
    again = false;
    if (debounce) clearTimeout(debounce);
    if (poll) clearInterval(poll);
    debounce = poll = undefined;
    index = undefined;
    try {
      ctx?.ui.setStatus(STATUS_KEY, undefined);
      ctx?.ui.setWidget(WIDGET_KEY, undefined);
    } catch {
      // nothing to clear in a session that is gone
    }
  }

  /** `settleDigest` is this session's: every way out of here settles it, so no prompt waits on it forever. */
  async function start(ctx: ExtensionContext, settleDigest: (d: Digest | undefined) => void) {
    let digestPending = true;
    try {
      const mine = generation;
      const [api, path] = await Promise.all([run(ctx, ["api", "--json"]), run(ctx, ["path"])]);
      if (mine !== generation) return;
      probe = interpretProbe(api, path);
      if (probe.state === "old") ctx.ui.notify(offMessage(probe), "warning");
      if (probe.state !== "ok") return;
      enabled = true;
      // For `/yaks` completion: ready before the first menu asks for them (background, not awaited).
      void loadTitles(ctx);
      void loadViews(ctx);
      if (cfg.digest && !digestSent) {
        digestPending = false; // the fetch settles it
        void fetchDigest(ctx).then((d) => settleDigest(mine === generation ? d : undefined));
      }
      await refresh(ctx);
      if (cfg.pollMs > 0 && mine === generation) {
        poll = setInterval(() => void refresh(ctx, false), cfg.pollMs);
        poll.unref?.();
      }
    } finally {
      if (digestPending) settleDigest(undefined);
    }
  }

  pi.on("session_start", (_event, ctx) => {
    stop(ctx);
    cfg = readSettings(settingsOf(), process.env);
    current = ctx;
    views = undefined;
    titlesAt = 0;
    let settleDigest: (d: Digest | undefined) => void = () => {};
    digestReady = new Promise((resolve) => (settleDigest = resolve));
    // A resumed or reloaded session already has its digest in the transcript.
    try {
      digestSent = alreadySent(ctx.sessionManager?.getBranch?.() as { type?: string; customType?: string }[] | undefined);
    } catch {
      digestSent = false;
    }
    if (!ctx.hasUI) return settleDigest(undefined); // print and JSON modes: nothing to draw
    import("@earendil-works/pi-tui").then(
      (m) => {
        TextCtor = m.Text;
        try {
          hyperlinks = m.getCapabilities?.().hyperlinks;
        } catch {
          // keep rewriting
        }
      },
      () => {},
    );
    // Not awaited: the probe is two child processes, and the session need not wait for them.
    void start(ctx, settleDigest);
  });

  // The first prompt of a session carries the digest, once. The wait is bounded: a slow yaks
  // costs the digest, never the prompt.
  pi.on("before_agent_start", async (event) => {
    if (digestSent || (event as { messageType?: string }).messageType === "custom") return;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const giveUp = new Promise<undefined>((resolve) => {
      timer = setTimeout(() => resolve(undefined), DIGEST_WAIT_MS);
      timer.unref?.();
    });
    const d = await Promise.race([digestReady, giveUp]);
    clearTimeout(timer);
    if (!d || digestSent) return;
    digestSent = true;
    return { message: { customType: DIGEST_TYPE, content: d.content, display: true, details: { summary: d.summary } } };
  });

  pi.registerMessageRenderer?.(DIGEST_TYPE, (message, options, theme) => {
    const hint = options.expanded ? "" : (options.keyHint?.("app.tools.expand", "to expand") ?? "");
    const text = display(message, options.expanded, (c, t) => theme.fg(c, t), hint);
    if (TextCtor) return new TextCtor(text, options.outputPad ?? 1, 0) as never;
    return { render: (width: number) => text.split("\n").map((l) => l.slice(0, width)), invalidate() {} } as never;
  });

  pi.on("session_shutdown", (_event, ctx) => {
    activeView?.dispose(); // an open yaks view has a child process
    activeView = undefined;
    stop(ctx);
  });

  // The agent has finished a run: it may have shaved, noted or asked.
  pi.on("agent_settled", (_event, ctx) => {
    if (handingOff) agentSettledDuringHandoff = true;
    schedule(ctx);
  });

  // The agent ran a `yaks` command in the bash tool, wherever in the command line.
  pi.on("tool_result", (event, ctx) => {
    if (event.toolName !== "bash") return;
    const command = (event.input as { command?: unknown } | undefined)?.command;
    if (typeof command === "string" && /\byaks\b/.test(command)) schedule(ctx);
  });

  /** Hand the whole terminal to `<exe> <argv>` (`tui`, or `tui --open <link>`), and come back. */
  async function runTui(ctx: ExtensionContext, argv: string[], exe: string) {
    if (ctx.mode !== "tui") {
      ctx.ui.notify("The yaks TUI needs Pi's interactive TUI", "warning");
      return;
    }
    if (!enabled) {
      ctx.ui.notify(`yaks: ${offMessage(probe)}`, "warning");
      return;
    }

    // Hand the whole terminal to the child: stop Pi's TUI, run the child with the terminal
    // inherited, start Pi's TUI again. Async, as Pi's own external-editor handoff is
    // (`dist/modes/interactive/external-editor.js`: "Do not use spawnSync here"): the event loop
    // keeps running, so an agent run, the model stream and our own timers carry on underneath.
    // Pi does not draw while stopped, and has paused its stdin, so the child owns the keyboard.
    handingOff = true;
    agentSettledDuringHandoff = false;
    let done: { status: number | null; signal?: string | null; error?: Error } | undefined;
    try {
      done = await ctx.ui.custom<{ status: number | null; signal?: string | null; error?: Error }>((tui, _theme, _kb, finish) => {
        tui.stop();
        process.stdout.write("\x1b[2J\x1b[H");
        let over = false;
        const end = (r: { status: number | null; signal?: string | null; error?: Error }) => {
          if (over) return; // 'error' and 'close' can both fire
          over = true;
          tui.start();
          tui.requestRender(true);
          finish(r);
        };
        const child = spawn(exe, argv, { stdio: "inherit", cwd: ctx.cwd, env: process.env });
        child.on("error", (error) => end({ status: null, error }));
        child.on("close", (status, signal) => end({ status, signal }));
        return { render: () => [], invalidate: () => {} };
      });
    } finally {
      handingOff = false;
    }

    if (done?.error) ctx.ui.notify(`could not run yaks: ${done.error.message}`, "error");
    else if (done && done.status !== 0) ctx.ui.notify(`yaks tui exited with ${done.signal ? `signal ${done.signal}` : `status ${done.status}`}`, "warning");
    // Pi did not draw while the child had the terminal: say what happened meanwhile.
    if (agentSettledDuringHandoff) ctx.ui.notify("The agent finished a run while the yaks TUI was open", "info");
    schedule(ctx, 0); // the person may have changed things in there
  }

  /**
   * The yaks TUI inside a Pi overlay: `yaks tui --embed` as a child, its styled frames drawn by
   * Pi, Pi's keys forwarded. Pi stays on screen around it and keeps running underneath. An
   * experiment: opt-in with `/yaks --in overlay`, as a panel on the right.
   */
  async function runEmbed(ctx: ExtensionContext, argv: string[], exe: string) {
    if (ctx.mode !== "tui") {
      ctx.ui.notify("The yaks view needs Pi's interactive TUI", "warning");
      return;
    }
    if (!enabled) {
      ctx.ui.notify(`yaks: ${offMessage(probe)}`, "warning");
      return;
    }
    // Pi's TUI helpers are Pi's own copy (the extension is not given them as a dependency).
    const pt = await import("@earendil-works/pi-tui");
    const { EmbedView } = await import("./embed.ts");
    const reason = await ctx.ui.custom<string>(
      (tui, theme, _kb, done) => {
        const view = new EmbedView({
          command: exe,
          args: [...argv, "--embed"],
          layout: "side",
          cwd: ctx.cwd,
          tui: tui as never,
          theme: theme as never,
          host: pt as never,
          onDone: done,
          onOpen: openPath,
        });
        activeView = view;
        return view as never;
      },
      { overlay: true, overlayOptions: { anchor: "top-right", width: "42%", maxHeight: "100%" } },
    );
    activeView = undefined;
    if (reason && reason !== "exit" && reason !== "closed") ctx.ui.notify(`yaks view: ${reason}`, "warning");
    schedule(ctx, 0); // the person may have changed things in there
  }

  // ---- /yaks: what to open, and where ---------------------------------------------------

  /** The text of the user's and the assistant's messages on the current branch, oldest first. */
  function transcriptTexts(ctx: ExtensionContext): string[] {
    const out: string[] = [];
    for (const e of ctx.sessionManager.getBranch() as Array<{ type?: string; message?: { role?: string; content?: unknown }; content?: unknown }>) {
      if (e.type === "message" && (e.message?.role === "user" || e.message?.role === "assistant")) out.push(textOf(e.message.content));
      // The session-start digest names yaks of its own (what is ready, what is overdue): they are
      // not what the conversation is about, and Pi stores it after the first prompt, so it would
      // rank above what was typed.
      else if (e.type === "custom_message" && (e as { customType?: string }).customType !== DIGEST_TYPE) out.push(textOf(e.content));
    }
    return out.filter(Boolean);
  }

  /** The views of the farm, read once. */
  async function loadViews(ctx: ExtensionContext): Promise<ViewInfo[]> {
    if (!views) {
      const r = await run(ctx, ["view", "list", "--json"]);
      views = r && r.code === 0 ? parseViews(r.stdout) : [];
    }
    return views;
  }

  /** Every yak's title and status, for completion: one read of the farm, at most a minute old. */
  async function loadTitles(ctx: ExtensionContext): Promise<void> {
    if (Date.now() - titlesAt < 60_000) return;
    titlesAt = Date.now();
    const r = await run(ctx, ["list", "--all", "--json"]);
    if (!r || r.code !== 0) return;
    try {
      const next = new Map<string, { title?: string; status?: string }>();
      for (const y of JSON.parse(r.stdout) as Array<{ id: string; title?: string; status?: string }>) next.set(y.id, { title: y.title, status: y.status });
      titles = next;
    } catch {
      // keep the old ones
    }
  }

  /** What `yaks open --json` says it did (or, with `--dry-run`, would). */
  interface Opened {
    placement: "split" | "full";
    opened: boolean;
    /** What to run, when `yaks open` left it to us (`full`, or an overlay). */
    argv: string[];
    /** This yaks, by absolute path: what Pi runs, not whichever `yaks` is first on a PATH. */
    exe: string;
  }

  /** Run `yaks open <args> --json` in Pi's directory, in Pi's own environment (it reads $TMUX, $REX_BLOCK, the terminal). */
  function yaksOpen(ctx: ExtensionContext, args: string[]): Promise<{ ok: true; v: Opened } | { ok: false; error: string }> {
    return new Promise((resolve) => {
      execFile("yaks", ["open", ...args, "--json"], { cwd: ctx.cwd, env: process.env, timeout: EXEC_TIMEOUT_MS, maxBuffer: 1 << 20 }, (err, stdout, stderr) => {
        if (err) {
          const text = String(stderr || err.message).split("\n").find((l) => l.trim()) ?? "yaks open failed";
          return resolve({ ok: false, error: text.replace(/^error:\s*/, "") });
        }
        try {
          resolve({ ok: true, v: JSON.parse(String(stdout)) as Opened });
        } catch {
          resolve({ ok: false, error: "yaks open answered something that is not JSON" });
        }
      });
    });
  }

  /**
   * `/yaks [target] [--in split|full|overlay] [--dir ..] [--size ..]`. Where and how is `yaks open`'s
   * (the person's `open:` config: a split in tmux or Rex, replacing its pane, or this terminal); Pi
   * does what only Pi can: hand over its own terminal for `full`, and draw the overlay.
   */
  async function openTarget(ctx: ExtensionContext, line: string, forced?: Place) {
    if (!enabled) {
      ctx.ui.notify(`yaks: ${offMessage(probe)}`, "warning");
      return;
    }
    const req = parseRequest(line);
    if ("error" in req) {
      ctx.ui.notify(`/yaks: ${req.error}`, "warning");
      return;
    }
    const place = req.in ?? forced;
    const flags = [...(req.target ? [req.target] : []), ...(req.dir ? ["--dir", req.dir] : []), ...(req.size ? ["--size", req.size] : [])];
    if (place === "overlay") {
      // Only Pi can draw this; yaks checks the target and says what to run.
      if (ctx.mode !== "tui") {
        ctx.ui.notify("The overlay needs Pi's interactive TUI", "warning");
        return;
      }
      const r = await yaksOpen(ctx, [...flags, "--in", "full", "--dry-run"]);
      if (!r.ok) {
        ctx.ui.notify(r.error, "warning");
        return;
      }
      return runEmbed(ctx, r.v.argv, r.v.exe);
    }
    const r = await yaksOpen(ctx, [...flags, ...(place ? ["--in", place] : [])]);
    if (!r.ok) {
      ctx.ui.notify(r.error, "warning");
      return;
    }
    if (r.v.opened) return; // a split: the multiplexer has it
    // This terminal: Pi steps aside.
    await runTui(ctx, r.v.argv, r.v.exe);
  }

  pi.registerCommand("yaks", {
    description: "Open the yaks TUI: /yaks [yak | dok | view] [--in split|full] [--dir right|below|..]",
    getArgumentCompletions: async (prefix: string) => {
      const ctx = current;
      if (!ctx || !enabled) return null;
      let mentioned: Array<{ kind: "yak" | "doc"; key: string }> = [];
      try {
        if (index) mentioned = extractRefs(transcriptTexts(ctx), index, docExists).map((r) => ({ kind: r.kind, key: r.key }));
      } catch {
        // no transcript yet
      }
      // Titles and views arrive the first time and stay: this first menu has the mentions only.
      void loadTitles(ctx);
      return complete(prefix, { mentioned, titles, views: await loadViews(ctx) });
    },
    handler: async (args, ctx) => openTarget(ctx, args),
  });
  if (cfg.key) {
    pi.registerShortcut(cfg.key as never, {
      description: "Open the yaks TUI (/yaks)",
      handler: async (ctx: ExtensionContext) => openTarget(ctx, ""),
    });
  }

  // ---- clickable links ---------------------------------------------------------------

  // Pi renders only http(s), mailto, file: and existing relative paths as links, so the yaks
  // grammar (`yaks-3217`, `[x](yaks-3217)`, `[x](/doks/...)`) is plain text until rewritten.
  // Display only: the message in the session and the model's context are unchanged.
  {
    pi.registerMarkdownTransformer(
      (markdown) => {
        if (!cfg.links || !enabled || !index || !shouldLinkify({ hyperlinks })) return markdown;
        try {
          return linkify(markdown, index, docExists);
        } catch {
          return markdown;
        }
      },
      // The person's and the model's text, and custom messages (a sub-agent's report arrives as one).
      { messageTypes: ["user", "assistant", "custom"] },
    );
  }
}
