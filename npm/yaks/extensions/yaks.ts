/**
 * yaks for Pi: the farm in Pi's footer, and `/yaks-tui` to open the real yaks TUI.
 *
 * Install: `pi install npm:@j15r/yaks` (this file ships in the launcher package), or try it
 * from a checkout with `pi -e npm/yaks/extensions/yaks.ts`.
 *
 * It reads the farm only through `yaks ... --json` (the contract `yaks api` numbers) and
 * writes nothing. It switches itself off, quietly, when there is nothing to show: no
 * `yaks` on PATH, no farm for this directory, or no UI (print and JSON modes). A yaks
 * older than the contract it reads is the one case it says out loud, once.
 *
 * Also: `/yaks-links` (ctrl+shift+y) lists the yaks and farm documents the conversation mentions,
 * reads one in an overlay, and opens it in the yaks TUI or the default app; and yak ids and the
 * yaks link grammar in Pi's own text become clickable `file:` links (Pi opens only http(s),
 * mailto and file: links itself). Not here yet: the inbox wake, the edit gate.
 */
import { spawn } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import type { ExtensionAPI, ExtensionContext } from "@earendil-works/pi-coding-agent";
import { buildIndex, extractRefs, linkify, type YakIndex } from "./links.ts";
import type { Row } from "./picker.ts";
import {
  formatStatus,
  interpretProbe,
  offMessage,
  parseRows,
  summarize,
  type Probe,
  type Ran,
} from "./status.ts";

const STATUS_KEY = "yaks";
const EXEC_TIMEOUT_MS = 15_000;
/** Re-read the farm this often, so other actors' work shows up; 0 turns it off. */
const POLL_MS = Number(process.env.YAKS_PI_POLL_MS ?? 60_000);
/** Wait this long after a `yaks` command ran in the bash tool, so a burst of them reads once. */
const DEBOUNCE_MS = 250;
/** Make yak ids and the yaks link grammar clickable in Pi's text; `YAKS_PI_LINKS=0` turns it off. */
const LINKS = process.env.YAKS_PI_LINKS !== "0";
/** The key for the embedded yaks view (`YAKS_PI_KEY_VIEW`, `none` for no key); `/yaks-view` always works. */
const KEY_VIEW = process.env.YAKS_PI_KEY_VIEW ?? "ctrl+shift+e";
/** The key for the link picker (`YAKS_PI_KEY_LINKS`, `none` for no key); `/yaks-links` always works. */
const KEY_LINKS = process.env.YAKS_PI_KEY_LINKS ?? "ctrl+shift+y";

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
  let probe: Probe | undefined;
  let enabled = false;
  // Bumped when a session starts or ends: an answer that comes back after that is dropped.
  let generation = 0;
  let running = false;
  let again = false;
  let debounce: ReturnType<typeof setTimeout> | undefined;
  let poll: ReturnType<typeof setInterval> | undefined;
  let yakFlag: boolean | undefined;
  let embedFlag: boolean | undefined;
  // The embedded yaks view while it is open, so a shutdown can stop its child.
  let activeView: { dispose(): void } | undefined;
  // True while a child (the yaks TUI) holds the terminal: Pi is stopped, its event loop is not.
  let handingOff = false;
  let agentSettledDuringHandoff = false;
  let index: YakIndex | undefined;
  const docExists = (rel: string) => !!index && existsSync(join(index.farm, rel));

  async function run(ctx: ExtensionContext, args: string[]): Promise<Ran | undefined> {
    try {
      const r = await pi.exec("yaks", args, { cwd: ctx.cwd, timeout: EXEC_TIMEOUT_MS });
      return { code: r.code, stdout: r.stdout };
    } catch {
      return undefined; // could not start (no such program)
    }
  }

  async function rows(ctx: ExtensionContext, args: string[]) {
    const r = await run(ctx, args);
    if (!r || r.code !== 0) throw new Error(`yaks ${args.join(" ")} failed`);
    return parseRows(r.stdout);
  }

  function paintWith(ctx: ExtensionContext) {
    return (colour: "accent" | "warning" | "error" | "dim", text: string) => ctx.ui.theme.fg(colour, text);
  }

  async function refresh(ctx: ExtensionContext): Promise<void> {
    if (!enabled) return;
    if (running) {
      again = true;
      return;
    }
    running = true;
    const mine = generation;
    try {
      do {
        again = false;
        const [shaving, inbox, due] = await Promise.all([
          rows(ctx, ["list", "--status", "shaving", "--json"]),
          rows(ctx, ["inbox", "--json"]),
          rows(ctx, ["list", "--due", "--json"]),
        ]);
        if (mine !== generation) return;
        ctx.ui.setStatus(STATUS_KEY, formatStatus(summarize(shaving, inbox, due), paintWith(ctx)));
        await loadIndex(ctx);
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

  /** Every yak's file, from `yaks path --all`: the ids the link rewriter and the picker know. */
  async function loadIndex(ctx: ExtensionContext) {
    if (!LINKS && !KEY_LINKS) return;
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
    } catch {
      // nothing to clear in a session that is gone
    }
  }

  async function start(ctx: ExtensionContext) {
    const mine = generation;
    const [api, path] = await Promise.all([run(ctx, ["api", "--json"]), run(ctx, ["path"])]);
    if (mine !== generation) return;
    probe = interpretProbe(api, path);
    if (probe.state === "old") ctx.ui.notify(offMessage(probe), "warning");
    if (probe.state !== "ok") return;
    enabled = true;
    await refresh(ctx);
    if (POLL_MS > 0 && mine === generation) {
      poll = setInterval(() => void refresh(ctx), POLL_MS);
      poll.unref?.();
    }
  }

  pi.on("session_start", (_event, ctx) => {
    stop(ctx);
    if (!ctx.hasUI) return; // print and JSON modes: nothing to draw
    // Not awaited: the probe is two child processes, and the session need not wait for them.
    void start(ctx);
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

  /** `yaks tui --yak <id>` is advertised before it exists (yaks-c701): ask the binary rather than assume. */
  async function supportsYak(ctx: ExtensionContext): Promise<boolean> {
    if (yakFlag === undefined) {
      const r = await run(ctx, ["tui", "--help"]);
      yakFlag = !!r && r.code === 0 && /--yak\b/.test(r.stdout);
    }
    return yakFlag;
  }

  /** Hand the whole terminal to `yaks tui` (on a yak, when this yaks can), and come back. */
  async function runTui(ctx: ExtensionContext, id?: string) {
    if (ctx.mode !== "tui") {
      ctx.ui.notify("The yaks TUI needs Pi's interactive TUI", "warning");
      return;
    }
    if (!enabled) {
      ctx.ui.notify(`yaks: ${offMessage(probe)}`, "warning");
      return;
    }
    const argv = ["tui"];
    if (id) {
      if (await supportsYak(ctx)) argv.push("--yak", id);
      else ctx.ui.notify("This yaks has no `tui --yak <id>` yet: opening the full TUI instead", "info");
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
        const child = spawn("yaks", argv, { stdio: "inherit", cwd: ctx.cwd, env: process.env });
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

  /** Does this `yaks` have `tui --embed` (the stream a Pi overlay can paint)? Ask the binary. */
  async function supportsEmbed(ctx: ExtensionContext): Promise<boolean> {
    if (embedFlag === undefined) {
      const r = await run(ctx, ["tui", "--help"]);
      embedFlag = !!r && r.code === 0 && /--embed\b/.test(r.stdout);
    }
    return embedFlag;
  }

  /**
   * The yaks TUI inside a Pi overlay: `yaks tui --embed` as a child, its styled frames drawn by
   * Pi, Pi's keys forwarded. Pi stays on screen around it and keeps running underneath. Falls
   * back to the full-screen handoff when this yaks has no `--embed`.
   */
  async function runEmbed(ctx: ExtensionContext) {
    if (ctx.mode !== "tui") {
      ctx.ui.notify("The yaks view needs Pi's interactive TUI", "warning");
      return;
    }
    if (!enabled) {
      ctx.ui.notify(`yaks: ${offMessage(probe)}`, "warning");
      return;
    }
    if (!(await supportsEmbed(ctx))) {
      ctx.ui.notify("This yaks has no `tui --embed` yet: opening the full-screen TUI instead", "info");
      return runTui(ctx);
    }
    // Pi's TUI helpers are Pi's own copy (the extension is not given them as a dependency).
    const pt = await import("@earendil-works/pi-tui");
    const { EmbedView } = await import("./embed.ts");
    const reason = await ctx.ui.custom<string>(
      (tui, theme, _kb, done) => {
        const view = new EmbedView({
          command: "yaks",
          args: ["tui", "--embed"],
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
      { overlay: true, overlayOptions: { anchor: "center", width: "94%", maxHeight: "92%" } },
    );
    activeView = undefined;
    if (reason && reason !== "exit" && reason !== "closed") ctx.ui.notify(`yaks view: ${reason}`, "warning");
    schedule(ctx, 0); // the person may have changed things in there
  }

  pi.registerCommand("yaks-view", {
    description: "Open the yaks TUI in an overlay, with Pi still around it (ctrl+] closes it)",
    handler: async (_args, ctx) => runEmbed(ctx),
  });
  if (KEY_VIEW && KEY_VIEW !== "none") {
    pi.registerShortcut(KEY_VIEW as never, {
      description: "Open the yaks TUI in an overlay",
      handler: async (ctx: ExtensionContext) => runEmbed(ctx),
    });
  }

  pi.registerCommand("yaks-tui", {
    description: "Open the yaks TUI full-screen; Pi comes back when you quit it",
    handler: async (args, ctx) => runTui(ctx, args.trim() || undefined),
  });

  // ---- the yaks a conversation mentions ----------------------------------------------

  /** The text of the user's and the assistant's messages on the current branch, oldest first. */
  function transcriptTexts(ctx: ExtensionContext): string[] {
    const out: string[] = [];
    for (const e of ctx.sessionManager.getBranch() as Array<{ type?: string; message?: { role?: string; content?: unknown }; content?: unknown }>) {
      if (e.type === "message" && (e.message?.role === "user" || e.message?.role === "assistant")) out.push(textOf(e.message.content));
      else if (e.type === "custom_message") out.push(textOf(e.content));
    }
    return out.filter(Boolean);
  }

  /** A document's title: the `title:` of its frontmatter, else its file name. */
  function docTitle(abs: string, rel: string): string {
    try {
      const head = readFileSync(abs, "utf8").slice(0, 2000);
      const m = /^title:\s*['"]?(.+?)['"]?\s*$/m.exec(head.startsWith("---") ? head : "");
      if (m) return m[1];
    } catch {
      // unreadable: fall through
    }
    return rel;
  }

  async function openLinks(ctx: ExtensionContext) {
    if (ctx.mode !== "tui") {
      ctx.ui.notify("The link picker needs Pi's interactive TUI", "warning");
      return;
    }
    if (!enabled) {
      ctx.ui.notify(`yaks: ${offMessage(probe)}`, "warning");
      return;
    }
    await loadIndex(ctx);
    if (!index) {
      ctx.ui.notify("yaks: could not read the farm", "warning");
      return;
    }
    const refs = extractRefs(transcriptTexts(ctx), index, docExists).slice(0, 80);
    if (refs.length === 0) {
      ctx.ui.notify("No yaks or farm documents are mentioned in this conversation yet", "info");
      return;
    }

    // What the farm knows of the yaks: one read, the lookup for every row.
    const all = await run(ctx, ["list", "--all", "--json"]);
    const known = new Map<string, { title?: string; status?: string; type?: string; priority?: number; needs?: string | null }>();
    try {
      for (const y of JSON.parse(all?.stdout ?? "[]") as Array<{ id: string }>) known.set(y.id, y as never);
    } catch {
      // titles fall back to the id
    }
    const farm = index.farm;
    const rowFor = (r: { kind: "yak" | "doc"; key: string; mentions: number }): Row => {
      if (r.kind === "yak") {
        const k = known.get(r.key);
        return {
          kind: "yak",
          key: r.key,
          title: k?.title ?? r.key,
          status: k?.status,
          type: k?.type,
          priority: k?.priority,
          needs: k?.needs ?? null,
          mentions: r.mentions,
          path: index!.yaks.get(r.key) ?? "",
        };
      }
      const abs = join(farm, r.key);
      return { kind: "doc", key: r.key, title: docTitle(abs, r.key), mentions: r.mentions, path: abs };
    };
    const rows = refs.map(rowFor);
    const linksOf = (markdown: string, self: string): Row[] =>
      extractRefs([markdown], index!, docExists)
        .filter((r) => r.key !== self)
        .sort((a, b) => a.last - b.last) // in reading order
        .map(rowFor);

    const loadDetail = async (row: Row): Promise<string> => {
      if (row.kind === "doc") {
        const text = readFileSync(row.path, "utf8");
        const m = /^---\n([\s\S]*?)\n---\n?/.exec(text);
        return (m ? "```yaml\n" + m[1] + "\n```\n\n" + text.slice(m[0].length) : text).trim();
      }
      const r = await run(ctx, ["show", row.key, "--json"]);
      if (!r || r.code !== 0) throw new Error(`yaks show ${row.key} failed`);
      const y = JSON.parse(r.stdout) as {
        title: string;
        status: string;
        type?: string;
        priority?: number;
        tags?: string[];
        needs?: string | null;
        parent?: string;
        description?: string;
      };
      const facts = [`**${y.status}**`, y.type, y.priority ? `p${y.priority}` : undefined, y.needs ? `needs: ${y.needs}` : undefined, y.parent ? `parent ${y.parent}` : undefined, y.tags?.length ? y.tags.map((t) => `#${t}`).join(" ") : undefined]
        .filter(Boolean)
        .join(" · ");
      return `# ${y.title}\n\n${facts}\n\n${y.description ?? ""}`.trim();
    };

    const { openPicker } = await import("./picker.ts");
    const action = await openPicker(ctx, rows, loadDetail, linksOf);
    if (action?.kind === "tui") await runTui(ctx, action.id);
    else if (action?.kind === "open" && action.path) openPath(action.path);
  }

  pi.registerCommand("yaks-links", {
    description: "List the yaks and farm documents this conversation mentions; read one, or open it",
    handler: async (_args, ctx) => openLinks(ctx),
  });
  if (KEY_LINKS && KEY_LINKS !== "none") {
    pi.registerShortcut(KEY_LINKS as never, {
      description: "yaks mentioned in this conversation",
      handler: async (ctx: ExtensionContext) => openLinks(ctx),
    });
  }

  // ---- clickable links ---------------------------------------------------------------

  // Pi renders only http(s), mailto, file: and existing relative paths as links, so the yaks
  // grammar (`yaks-3217`, `[x](yaks-3217)`, `[x](/doks/...)`) is plain text until rewritten.
  // Display only: the message in the session and the model's context are unchanged.
  if (LINKS) {
    pi.registerMarkdownTransformer(
      (markdown) => {
        if (!enabled || !index) return markdown;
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
