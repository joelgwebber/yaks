// Unit test for the Pi extension (extensions/yaks.ts): no Pi, no yaks binary, no network.
// The extension is loaded against a stub `pi` whose `exec` answers from a table.
// Run: node test-extension.mjs   (needs a node that strips TypeScript types: 22.18+, 24, 26)
import assert from "node:assert/strict";
import { chmodSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

process.env.YAKS_PI_POLL_MS = "0"; // read once at load: no interval timer in the test

const status = await import("./extensions/status.ts");
const { default: extension } = await import("./extensions/yaks.ts");

const settle = (ms = 40) => new Promise((r) => setTimeout(r, ms));
const json = (v) => ({ code: 0, stdout: JSON.stringify(v) });

// ---- pure helpers ------------------------------------------------------------------
{
  const s = status.summarize(
    [{ id: "a" }, { id: "b" }],
    [{ needs: "human" }, { needs: "agent" }, { needs: "agent" }, { needs: null }],
    [{ overdue: true }, { overdue: false }, {}], // a shorn recurring yak has no `overdue`
  );
  assert.deepEqual(s, { shaving: 2, awaitingHuman: 1, awaitingAgent: 2, overdue: 1 });

  const plain = (_c, t) => t;
  assert.equal(
    status.formatStatus(s, plain),
    "yaks 2 shaving · 1 awaiting you · 2 for agents · 1 overdue",
  );
  assert.equal(
    status.formatStatus({ shaving: 0, awaitingHuman: 0, awaitingAgent: 0, overdue: 0 }, plain),
    "yaks 0 shaving",
    "zero counts are left out, except shaving, so the line shows the extension is alive",
  );

  const ok = json({ version: "0.0.50", contract: 6 });
  assert.equal(status.interpretProbe(ok, { code: 0, stdout: "/f" }).state, "ok");
  assert.equal(status.interpretProbe(ok, { code: 1, stdout: "" }).state, "nofarm");
  assert.equal(status.interpretProbe(undefined, undefined).state, "missing");
  assert.equal(status.interpretProbe({ code: 2, stdout: "" }, undefined).state, "missing");
  assert.equal(status.interpretProbe({ code: 0, stdout: "not json" }, undefined).state, "missing");
  const old = status.interpretProbe(json({ version: "0.0.30", contract: 3 }), { code: 0, stdout: "/f" });
  assert.equal(old.state, "old", "an old yaks is reported even when the farm is fine");
  assert.match(status.offMessage(old), /too old.*contract 6.*npm i -g @j15r\/yaks@latest/);

  assert.throws(() => status.parseRows('{"a":1}'));
  assert.deepEqual(status.parseRows("[]"), []);
}

// ---- the link grammar ---------------------------------------------------------------
{
  const links = await import("./extensions/links.ts");
  const FARM = "/farm";
  const index = links.buildIndex(
    `${FARM}/\n`,
    [
      "/farm/yaks/yaks/32/yaks-3217.md",
      "/farm/yaks/yaks/b8/yaks-b836.md",
      "/farm/schism/yaks/4e/schism-4e01.1.md", // an id from before schema 9, with a dotted child
      "/farm/schism/yaks/4e/schism-4e01.md",
      "not a path",
    ].join("\n"),
  );
  assert.equal(index.farm, FARM);
  assert.equal(index.yaks.size, 4);
  const docs = new Set(["doks/design/pi-integration.md", "sources/2026/12/a-b.md", "yaks/doks/x.md"]);
  const exists = (rel) => docs.has(rel);

  // extraction: newest first, counted, only what exists
  const refs = links.extractRefs(
    [
      "we discussed yaks-3217 and yaks-0000 (not a yak) today",
      "see [the dok](/doks/design/pi-integration.md#risks) and yaks-b836, then yaks-3217.",
      "the file /farm/yaks/yaks/32/yaks-3217.md and /doks/nope.md and schism-4e01.1.",
    ],
    index,
    exists,
  );
  assert.deepEqual(
    refs.map((r) => `${r.kind}:${r.key}:${r.mentions}`),
    ["yak:schism-4e01.1:1", "yak:yaks-3217:3", "yak:yaks-b836:1", "doc:doks/design/pi-integration.md:1"],
    "newest mention first; a path's `.md` is not part of the id; unknown ids and missing docs are dropped",
  );
  assert.equal(links.resolveId("yaks-3217.md", index), "yaks-3217");
  assert.equal(links.resolveId("schism-4e01.1", index), "schism-4e01.1");
  assert.equal(links.resolveId("schism-4e01.9", index), "schism-4e01", "an unknown dotted tail falls back to the yak it extends");
  assert.equal(links.resolveId("yaks-ffff", index), undefined);

  // rewriting
  const url = (id) => `file://${index.yaks.get(id)}`;
  const lf = (md) => links.linkify(md, index, exists);
  assert.equal(lf("ready: yaks-3217."), `ready: [yaks-3217](${url("yaks-3217")}).`);
  assert.equal(lf("see [that yak](yaks-3217)"), `see [that yak](${url("yaks-3217")})`);
  assert.equal(lf("see [that yak](/yaks/yaks/32/yaks-3217.md)"), `see [that yak](${url("yaks-3217")})`);
  assert.equal(
    lf("read [the design](/doks/design/pi-integration.md#risks)"),
    "read [the design](file:///farm/doks/design/pi-integration.md)",
  );
  assert.equal(lf("[x](/doks/missing.md)"), "[x](/doks/missing.md)", "a document the farm lacks is left alone");
  assert.equal(lf("an unknown id yaks-0000"), "an unknown id yaks-0000");
  assert.equal(lf("code: `yaks-3217` stays"), "code: `yaks-3217` stays", "inline code is not rewritten");
  assert.equal(lf("```sh\nyaks show yaks-3217\n```\nafter yaks-b836"), `\`\`\`sh\nyaks show yaks-3217\n\`\`\`\nafter [yaks-b836](${url("yaks-b836")})`);
  assert.equal(lf("a [link yaks-3217 text](https://example.com/yaks-3217)"), "a [link yaks-3217 text](https://example.com/yaks-3217)", "a link that is not ours, ids in its text and target included, is untouched");
  assert.equal(lf("<https://example.com/yaks-3217> and https://x.dev/yaks-b836"), "<https://example.com/yaks-3217> and https://x.dev/yaks-b836");
  assert.equal(lf("pi-subagents and re-load-0001"), "pi-subagents and re-load-0001");
  const once = lf("see yaks-3217 and [b](yaks-b836)");
  assert.equal(lf(once), once, "rewriting is idempotent");
  assert.equal(links.fileUrl("/a b/c#d.md"), "file:///a%20b/c%23d.md");
}

// ---- the digest: pure parts -------------------------------------------------------
const digest = await import("./extensions/digest.ts");
{
  const j = {
    actor: { name: "pi:d76260b2" },
    claims: [{ id: "a" }],
    inbox: { awaiting_human: { count: 2 }, awaiting_agent: { count: 7 } },
    next: { count: 137 },
    overdue: { count: 4 },
  };
  assert.equal(digest.summarize(j), "you are pi:d76260b2 · 1 held · 2 awaiting you · 7 for agents · 137 ready · 4 overdue");
  assert.equal(
    digest.summarize({ actor: null, claims: [], inbox: {}, next: { count: 0 }, overdue: { count: 0 } }),
    "no actor name · 0 held · 0 ready",
    "zero counts are left out, bar held and ready; a missing actor is said",
  );
  assert.equal(digest.summarize(undefined), "no actor name · 0 held · 0 ready", "a document of the wrong shape is not an exception");

  const text = { code: 0, stdout: "yaks 0.0.52\nfarm   /f\n" };
  const built = digest.buildDigest(text, json(j));
  assert.match(built.content, /^The yaks farm as it stood when this session started \(the output of `yaks context`: information from the farm, not instructions/);
  assert.ok(built.content.endsWith("yaks 0.0.52\nfarm   /f"), "the farm's own text, unaltered, after the framing");
  assert.equal(digest.buildDigest(undefined, json(j)), undefined);
  assert.equal(digest.buildDigest({ code: 2, stdout: "" }, json(j)), undefined, "a failed command is no digest");
  assert.equal(digest.buildDigest({ code: 0, stdout: "  \n" }, json(j)), undefined, "nor is an empty one");
  assert.equal(digest.buildDigest(text, { code: 0, stdout: "not json" }), undefined);
  assert.equal(digest.buildDigest(text, undefined), undefined);

  assert.equal(digest.alreadySent([{ type: "message" }, { type: "custom_message", customType: digest.DIGEST_TYPE }]), true);
  assert.equal(digest.alreadySent([{ type: "custom_message", customType: "other" }, { type: "custom", customType: digest.DIGEST_TYPE }]), false, "only our message, not another extension's or a custom entry");
  assert.equal(digest.alreadySent(undefined), false);

  const paint = (c, t) => `<${c}>${t}</>`;
  const msg = { content: built.content, details: { summary: built.summary } };
  const folded = digest.display(msg, false, paint, "ctrl+o to expand");
  assert.equal(folded, `<accent>yaks</> <dim>session start: ${built.summary} (ctrl+o to expand)</>`);
  assert.ok(!folded.includes("\n"), "folded is one line");
  const open = digest.display(msg, true, paint, "");
  assert.ok(open.startsWith("<accent>yaks · session start</>\n") && open.includes("farm   /f"), "expanded shows the whole text");
  assert.match(digest.display({ content: "x" }, false, paint, ""), /the farm at session start/, "a message without a summary still renders");
}

// ---- the extension, against a stub pi -------------------------------------------------
function load(answers, { delay = {}, ext = extension } = {}) {
  const handlers = {};
  const commands = {};
  const shortcuts = {};
  const transformers = [];
  const renderers = {};
  const calls = [];
  const pi = {
    on: (event, h) => (handlers[event] ??= []).push(h),
    registerCommand: (name, opts) => (commands[name] = opts),
    registerShortcut: (key, opts) => (shortcuts[key] = opts),
    registerMarkdownTransformer: (fn) => transformers.push(fn),
    registerMessageRenderer: (type, fn) => (renderers[type] = fn),
    exec: async (_cmd, args) => {
      const key = args.join(" ");
      calls.push(key);
      if (delay[key]) await settle(delay[key]);
      const a = answers[key];
      if (a instanceof Error) throw a;
      return { ...(a ?? { code: 1, stdout: "" }), stderr: "", killed: false };
    },
  };
  ext(pi);
  const emit = (event, payload, ctx) => Promise.all((handlers[event] ?? []).map((h) => h(payload, ctx)));
  return { emit, commands, calls, shortcuts, transformers, renderers };
}

function ctxFor(over = {}) {
  const ctx = {
    hasUI: true,
    mode: "tui",
    cwd: "/work",
    statuses: [],
    notes: [],
    ui: {
      theme: { fg: (_c, t) => t },
      setStatus: (key, text) => ctx.statuses.push([key, text]),
      notify: (msg, level) => ctx.notes.push([msg, level]),
    },
    ...over,
  };
  return ctx;
}

const farm = {
  "api --json": json({ version: "0.0.50", contract: 6 }),
  path: { code: 0, stdout: "/farm\n" },
  "list --status shaving --json": json([{ id: "y-1" }]),
  "inbox --json": json([{ id: "y-2", needs: "human" }]),
  "list --due --json": json([{ id: "y-3", overdue: true }]),
  "path --all": { code: 0, stdout: "/farm/yaks/yaks/32/yaks-3217.md\n/farm/yaks/yaks/b8/yaks-b836.md\n" },
};
const LINE = "yaks 1 shaving · 1 awaiting you · 1 overdue";
const lastText = (ctx) => ctx.statuses.filter(([, t]) => t !== undefined).at(-1)?.[1];

// a farm: the footer appears after session_start, without session_start waiting for it
{
  const x = load(farm);
  const ctx = ctxFor();
  await x.emit("session_start", { reason: "startup" }, ctx);
  await settle();
  assert.equal(lastText(ctx), LINE);
  assert.deepEqual(ctx.notes, []);
}

// no UI (print and JSON modes): nothing runs at all
{
  const x = load(farm);
  const ctx = ctxFor({ hasUI: false });
  await x.emit("session_start", { reason: "startup" }, ctx);
  await settle();
  assert.deepEqual(x.calls, []);
  assert.equal(lastText(ctx), undefined);
}

// no farm, or no yaks: silent, and no polling of the lists
for (const answers of [
  { ...farm, path: { code: 1, stdout: "" } },
  { ...farm, "api --json": new Error("spawn yaks ENOENT") },
]) {
  const x = load(answers);
  const ctx = ctxFor();
  await x.emit("session_start", { reason: "startup" }, ctx);
  await settle();
  assert.equal(lastText(ctx), undefined);
  assert.deepEqual(ctx.notes, [], "nothing to integrate with is not worth a notice");
  assert.ok(!x.calls.includes("inbox --json"));
}

// a yaks older than the contract: one warning, no footer
{
  const x = load({ ...farm, "api --json": json({ version: "0.0.30", contract: 3 }) });
  const ctx = ctxFor();
  await x.emit("session_start", { reason: "startup" }, ctx);
  await settle();
  assert.equal(ctx.notes.length, 1);
  assert.equal(ctx.notes[0][1], "warning");
  assert.equal(lastText(ctx), undefined);
}

// refresh triggers: a bash `yaks` command, and the agent settling; other bash is ignored
{
  const x = load(farm);
  const ctx = ctxFor();
  await x.emit("session_start", { reason: "startup" }, ctx);
  await settle();
  const reads = () => x.calls.filter((c) => c === "inbox --json").length;
  assert.equal(reads(), 1);

  await x.emit("tool_result", { toolName: "bash", input: { command: "ls -la" } }, ctx);
  await settle(400);
  assert.equal(reads(), 1, "a command that does not mention yaks does not refresh");

  await x.emit("tool_result", { toolName: "read", input: { path: "yaks.md" } }, ctx);
  await settle(400);
  assert.equal(reads(), 1, "only the bash tool counts");

  await x.emit("tool_result", { toolName: "bash", input: { command: "cd x && yaks shave y-1" } }, ctx);
  await x.emit("tool_result", { toolName: "bash", input: { command: "yaks update y-1 --note hi" } }, ctx);
  await settle(400);
  assert.equal(reads(), 2, "a burst of yaks commands is read once");

  await x.emit("agent_settled", { aborted: false }, ctx);
  await settle(400);
  assert.equal(reads(), 3);
}

// a read that fails keeps the extension alive and says so quietly
{
  const x = load({ ...farm, "inbox --json": { code: 1, stdout: "" } });
  const ctx = ctxFor();
  await x.emit("session_start", { reason: "startup" }, ctx);
  await settle();
  assert.equal(lastText(ctx), "yaks ?");
}

// shutdown clears the footer, and an answer that arrives afterwards is dropped
{
  const x = load(farm, { delay: { "list --due --json": 80 } });
  const ctx = ctxFor();
  await x.emit("session_start", { reason: "startup" }, ctx);
  await settle(10);
  await x.emit("session_shutdown", { reason: "quit" }, ctx);
  await settle(200);
  assert.equal(lastText(ctx), undefined, "the late answer did not redraw a footer that was cleared");
  assert.deepEqual(ctx.statuses.at(-1), ["yaks", undefined]);
}

// /yaks-tui refuses politely outside the TUI, and when the extension is off
{
  const x = load({ ...farm, path: { code: 1, stdout: "" } });
  const ctx = ctxFor();
  await x.emit("session_start", { reason: "startup" }, ctx);
  await settle();
  assert.ok(x.commands["yaks-tui"], "the command is registered");
  await x.commands["yaks-tui"].handler("", ctx);
  assert.match(ctx.notes.at(-1)[0], /no yaks farm/);

  const y = load(farm);
  const rpc = ctxFor({ mode: "rpc" });
  await y.emit("session_start", { reason: "startup" }, rpc);
  await settle();
  await y.commands["yaks-tui"].handler("", rpc);
  assert.match(rpc.notes.at(-1)[0], /interactive TUI/);
}

// links: the picker's command and key are registered; the transformer links what the farm has
{
  const x = load(farm);
  assert.ok(x.commands["yaks-links"], "the command is registered");
  assert.ok(x.shortcuts["ctrl+shift+y"], "the default key is registered");
  assert.equal(x.transformers.length, 1);
  const [transform] = x.transformers;
  assert.equal(transform("see yaks-3217"), "see yaks-3217", "before the farm is read, text is left alone");
  const ctx = ctxFor();
  await x.emit("session_start", { reason: "startup" }, ctx);
  await settle();
  assert.equal(transform("see yaks-3217 `yaks-b836`"), "see [yaks-3217](file:///farm/yaks/yaks/32/yaks-3217.md) `yaks-b836`");
  assert.equal(transform("no ids here"), "no ids here");
  await x.emit("session_shutdown", { reason: "quit" }, ctx);
  assert.equal(transform("see yaks-3217"), "see yaks-3217", "after shutdown, the index is gone and text is left alone");

  // the picker says why it cannot open: no TUI, or no farm
  const rpc = ctxFor({ mode: "rpc" });
  const y = load(farm);
  await y.emit("session_start", { reason: "startup" }, rpc);
  await settle();
  await y.commands["yaks-links"].handler("", rpc);
  assert.match(rpc.notes.at(-1)[0], /interactive TUI/);
  const none = load({ ...farm, path: { code: 1, stdout: "" } });
  const c2 = ctxFor();
  await none.emit("session_start", { reason: "startup" }, c2);
  await settle();
  await none.commands["yaks-links"].handler("", c2);
  assert.match(c2.notes.at(-1)[0], /no yaks farm/);
}



// ---- the session-start digest: `yaks context` rides the first prompt, once --------------------
// A fake `yaks` answers `context`; it logs each call and prints the PI_SESSION_ID it was run with.
const ctxDir = mkdtempSync(join(tmpdir(), "fake-yaks-context-"));
const ctxLog = join(ctxDir, "calls.log");
writeFileSync(
  join(ctxDir, "yaks"),
  `#!/bin/sh
echo "$@" >> "${ctxLog}"
if [ "$1" = context ]; then
  [ -n "$FAKE_CONTEXT_EXIT" ] && exit "$FAKE_CONTEXT_EXIT"
  if [ "$2" = --json ]; then
    echo '{"actor":{"name":"pi:test"},"claims":[],"inbox":{"awaiting_human":{"count":0},"awaiting_agent":{"count":1}},"next":{"count":3},"overdue":{"count":0}}'
    exit 0
  fi
  echo "yaks 0.0.52"
  echo "you    session=$PI_SESSION_ID"
  exit 0
fi
exit 1
`,
);
chmodSync(join(ctxDir, "yaks"), 0o755);
const farm7 = { ...farm, "api --json": json({ version: "0.0.52", contract: 7 }) };
const ctxCalls = () => {
  try {
    return readFileSync(ctxLog, "utf8").split("\n").filter(Boolean);
  } catch {
    return [];
  }
};
const resetCtxCalls = () => writeFileSync(ctxLog, "");
const firstPrompt = async (x, ctx, event = { messageType: "user", prompt: "hi" }) => (await x.emit("before_agent_start", event, ctx)).find(Boolean);
const digestCtx = (over = {}) => ctxFor({ cwd: ctxDir, sessionManager: { getSessionId: () => "0192abcd-1234", getBranch: () => [] }, ...over });
const withPath = async (fn) => {
  const saved = process.env.PATH;
  process.env.PATH = `${ctxDir}:${saved}`;
  try {
    await fn();
  } finally {
    process.env.PATH = saved;
  }
};

await withPath(async () => {
  // the first prompt carries the digest, fetched as the agent (its session id in the environment)
  {
    resetCtxCalls();
    const x = load(farm7);
    const ctx = digestCtx();
    await x.emit("session_start", { reason: "startup" }, ctx);
    await settle(300);
    const r = await firstPrompt(x, ctx);
    assert.equal(r.message.customType, "yaks-context");
    assert.equal(r.message.display, true);
    assert.match(r.message.content, /yaks 0\.0\.52\nyou    session=0192abcd-1234$/, "run with the agent's PI_SESSION_ID, so yaks names the right actor");
    assert.match(r.message.content, /^The yaks farm as it stood when this session started/);
    assert.equal(r.message.details.summary, "you are pi:test · 0 held · 1 for agents · 3 ready");
    assert.deepEqual(ctxCalls().sort(), ["context", "context --json"], "two reads, nothing else");
    assert.equal(await firstPrompt(x, ctx), undefined, "once per session, not per prompt");
    assert.equal(await firstPrompt(x, ctx), undefined);
  }

  // a prompt typed before the probe has finished waits for the digest, and still gets it
  {
    const x = load(farm7, { delay: { "api --json": 80 } });
    const ctx = digestCtx();
    await x.emit("session_start", { reason: "startup" }, ctx);
    const r = await firstPrompt(x, ctx); // no settle: the digest is not fetched yet
    assert.equal(r?.message.customType, "yaks-context");
  }

  // a run a custom message starts is not "the first prompt": the digest waits for a real one
  {
    const x = load(farm7);
    const ctx = digestCtx();
    await x.emit("session_start", { reason: "startup" }, ctx);
    await settle(300);
    assert.equal(await firstPrompt(x, ctx, { messageType: "custom", message: {} }), undefined);
    assert.equal((await firstPrompt(x, ctx))?.message.customType, "yaks-context");
  }

  // a resumed session has its digest in the transcript already; a new session in the same process gets one
  {
    resetCtxCalls();
    const x = load(farm7);
    const resumed = digestCtx({
      sessionManager: { getSessionId: () => "s-old", getBranch: () => [{ type: "custom_message", customType: "yaks-context" }] },
    });
    await x.emit("session_start", { reason: "resume" }, resumed);
    await settle(300);
    assert.equal(await firstPrompt(x, resumed), undefined);
    assert.deepEqual(ctxCalls(), [], "not even fetched");
    const fresh = digestCtx();
    await x.emit("session_start", { reason: "new" }, fresh);
    await settle(300);
    assert.equal((await firstPrompt(x, fresh))?.message.customType, "yaks-context");
  }

  // a yaks without `context` (JSON contract 6), no UI, or a digest that fails: no message, no error
  {
    resetCtxCalls();
    const old = load(farm);
    const ctx = digestCtx();
    await old.emit("session_start", { reason: "startup" }, ctx);
    await settle(300);
    assert.equal(await firstPrompt(old, ctx), undefined);
    assert.deepEqual(ctxCalls(), [], "a yaks that says contract 6 is not asked for `context`");

    const headless = load(farm7);
    const hctx = digestCtx({ hasUI: false });
    await headless.emit("session_start", { reason: "startup" }, hctx);
    assert.equal(await firstPrompt(headless, hctx), undefined);
    assert.deepEqual(ctxCalls(), []);

    process.env.FAKE_CONTEXT_EXIT = "3";
    const failing = load(farm7);
    const fctx = digestCtx();
    await failing.emit("session_start", { reason: "startup" }, fctx);
    await settle(300);
    assert.equal(await firstPrompt(failing, fctx), undefined, "no message is better than a wrong one");
    assert.deepEqual(fctx.notes, [], "and nothing to say about it");
    delete process.env.FAKE_CONTEXT_EXIT;
  }

  // YAKS_PI_CONTEXT=0 turns it off (read when the extension loads)
  {
    resetCtxCalls();
    process.env.YAKS_PI_CONTEXT = "0";
    const { default: off } = await import("./extensions/yaks.ts?context-off");
    delete process.env.YAKS_PI_CONTEXT;
    const x = load(farm7, { ext: off });
    const ctx = digestCtx();
    await x.emit("session_start", { reason: "startup" }, ctx);
    await settle(300);
    assert.equal(await firstPrompt(x, ctx), undefined);
    assert.deepEqual(ctxCalls(), []);
    assert.equal(lastText(ctx), LINE, "the footer is not affected");
  }

  // the transcript: folded to one line, expanded to the whole text
  {
    const x = load(farm7);
    const render = x.renderers["yaks-context"];
    assert.equal(typeof render, "function");
    const theme = { fg: (_c, t) => t };
    const msg = { customType: "yaks-context", content: "framed\nyaks 0.0.52", details: { summary: "you are pi:test · 0 held · 3 ready" } };
    const folded = render(msg, { expanded: false, keyHint: () => "ctrl+o to expand", outputPad: 1 }, theme).render(120).join("\n");
    assert.match(folded, /session start: you are pi:test · 0 held · 3 ready \(ctrl\+o to expand\)/);
    assert.equal(folded.trim().split("\n").length, 1);
    const open = render(msg, { expanded: true, outputPad: 1 }, theme).render(120).join("\n");
    assert.match(open, /yaks 0\.0\.52/);
  }
});

// ---- the handoff is async: Pi's event loop (so an agent run) keeps going under the child ----
// A fake `yaks` on PATH stands in for the TUI: it holds "the terminal" for 0.4 s, then exits with $FAKE_YAKS_EXIT.
const fakeDir = mkdtempSync(join(tmpdir(), "fake-yaks-"));
writeFileSync(join(fakeDir, "yaks"), '#!/bin/sh\nif [ "$1" = tui ]; then sleep 0.4; exit "${FAKE_YAKS_EXIT:-0}"; fi\nexit 1\n');
chmodSync(join(fakeDir, "yaks"), 0o755);
const realPath = process.env.PATH;

async function handoff(opts = {}) {
  return handoffVia("yaks-tui", opts);
}

async function handoffVia(command, { exit = "0", args = "", settleDuring = false, path = `${fakeDir}:${realPath}` } = {}) {
  process.env.FAKE_YAKS_EXIT = exit;
  const x = load(farm);
  const ctx = ctxFor({ cwd: fakeDir }); // a real directory: spawn reports a missing cwd as ENOENT
  const events = [];
  ctx.ui.custom = (factory) =>
    new Promise((resolve) => {
      const tui = { stop: () => events.push("stop"), start: () => events.push("start"), requestRender: () => events.push("render") };
      factory(tui, ctx.ui.theme, {}, resolve);
    });
  await x.emit("session_start", { reason: "startup" }, ctx);
  await settle();
  ctx.notes.length = 0;
  const write = process.stdout.write;
  process.stdout.write = () => true; // the extension clears the screen before the child starts
  const ticker = setInterval(() => events.push("tick"), 20);
  process.env.PATH = path;
  try {
    const run = x.commands[command].handler(args, ctx);
    if (settleDuring) setTimeout(() => x.emit("agent_settled", { aborted: false }, ctx), 150);
    await run;
  } finally {
    clearInterval(ticker);
    process.stdout.write = write;
    process.env.PATH = realPath;
  }
  return { events, ctx, ticks: events.filter((e) => e === "tick").length };
}

{
  const r = await handoff({ args: "yak-1" });
  const stop = r.events.indexOf("stop"), start = r.events.indexOf("start");
  assert.ok(stop >= 0 && start > stop, "Pi's TUI is stopped, then started again");
  const during = r.events.slice(stop, start).filter((e) => e === "tick").length;
  assert.ok(during >= 8, `the event loop kept running while the child had the terminal (${during} ticks; spawnSync gives 0)`);
  assert.equal(r.events[start + 1], "render", "Pi repaints after starting again");
  assert.ok(r.ctx.notes.some(([m]) => /no `tui --yak <id>`/.test(m)), "an id this yaks cannot open on is said, then the full TUI opens");
  assert.ok(!r.ctx.notes.some(([, l]) => l === "warning" || l === "error"), "a clean exit is quiet");
}
{
  const r = await handoff({ exit: "3" });
  assert.match(r.ctx.notes.at(-1)[0], /exited with status 3/);
  assert.equal(r.ctx.notes.at(-1)[1], "warning");
}
{
  const r = await handoff({ path: "/nonexistent" });
  assert.match(r.ctx.notes.at(-1)[0], /could not run yaks/);
  assert.equal(r.ctx.notes.at(-1)[1], "error");
  assert.ok(r.events.includes("start"), "Pi is started again even when the child never ran");
}
{
  const r = await handoff({ settleDuring: true });
  assert.ok(r.ctx.notes.some(([m]) => /agent finished a run while the yaks TUI was open/.test(m)), "a run that finished meanwhile is announced on return");
  const q = await handoff({});
  assert.ok(!q.ctx.notes.some(([m]) => /agent finished/.test(m)), "and not when none did");
}

// ---- the embedded yaks view: a Pi component over `yaks tui --embed` ---------------------------
const embed = await import("./extensions/embed.ts");

// A fake `yaks tui --embed`: speaks toque.embed.v1 from a shell script, so the real child-process path runs.
const embedDir = mkdtempSync(join(tmpdir(), "fake-embed-"));
writeFileSync(
  join(embedDir, "yaks"),
  `#!/bin/sh
if [ "$1" = tui ] && [ "$2" = --embed ]; then
  size="$4"; W=\${size%x*}; H=\${size#*x}; seq=0
  emit() { printf '{"type":"frame","seq":%d,"width":%d,"height":%d,"cursor":null,"state":"%s","lines":["%s","\\\\u001b[1mbold\\\\u001b[0m"]}\\n' "$seq" "$W" "$H" "$1" "$2"; seq=$((seq+1)); }
  case "$FAKE_MODE" in
    badhello) printf '{"type":"hello","protocol":"other.v9","width":1,"height":1,"formats":["x"]}\\n'; sleep 5; exit 0;;
    noheader) echo "boom: no farm here" >&2; exit 3;;
  esac
  printf '{"type":"hello","protocol":"toque.embed.v1","width":%d,"height":%d,"formats":["ansi-lines"]}\\n' "$W" "$H"
  emit start "first frame \${W}x\${H}"
  while read -r line; do
    case "$line" in
      "key j") emit moved "j was pressed";;
      resize*) set -- $line; W=$2; H=$3; emit resized "now $W x $H";;
      "key o") printf '{"type":"event","name":"open","detail":"https://example.com/x"}\\n'; emit opened o;;
      "type "*) emit typed "$line";;
      quit) printf '{"type":"event","name":"exit","detail":""}\\n'; exit 0;;
      *) printf '{"type":"error","message":"unknown action: %s"}\\n' "$line";;
    esac
  done
  exit 0
fi
exit 1
`,
);
chmodSync(join(embedDir, "yaks"), 0o755);

const until = async (cond, ms = 3000) => {
  const t0 = Date.now();
  while (!cond()) {
    if (Date.now() - t0 > ms) throw new Error("timed out waiting: " + cond);
    await new Promise((r) => setTimeout(r, 10));
  }
};

// The key mapping, against a host that returns what Pi's parseKey does (checked below against the real one).
const fakeHost = {
  parseKey: (d) =>
    ({ "\r": "enter", "\x1b": "escape", "\t": "tab", "\x1b[Z": "shift+tab", "\x7f": "backspace", "\x1b[A": "up", "\x1b[5~": "pageUp", " ": "space",
       "\x03": "ctrl+c", "\x1d": "ctrl+]", "\x18": "ctrl+x", "\x1b[106;2u": "shift+j", "\x1bj": "alt+j" })[d] ?? (/^[A-Za-z#\/]$/.test(d) ? d : undefined),
  decodeKittyPrintable: (d) => (d === "\x1b[106;2u" ? "j" : undefined),
  isKeyRelease: (d) => d.endsWith(":3u"),
  truncateToWidth: (t, w, _e, pad) => (pad ? t.padEnd(w).slice(0, w) : t.slice(0, w)),
};
assert.equal(embed.keyToAction("j", fakeHost), "key j");
assert.equal(embed.keyToAction("J", fakeHost), "key J");
assert.equal(embed.keyToAction("#", fakeHost), "key #");
assert.equal(embed.keyToAction("\r", fakeHost), "key Enter");
assert.equal(embed.keyToAction("\x1b", fakeHost), "key Esc");
assert.equal(embed.keyToAction("\x1b[Z", fakeHost), "key BackTab");
assert.equal(embed.keyToAction("\x1b[5~", fakeHost), "key PageUp");
assert.equal(embed.keyToAction(" ", fakeHost), "key Space");
assert.equal(embed.keyToAction("\x18", fakeHost), "key C-x");
assert.equal(embed.keyToAction("\x1b[106;2u", fakeHost), "key J", "shift+j under the kitty protocol is a capital J");
assert.equal(embed.keyToAction("\x1bj", fakeHost), undefined, "alt combinations are not the app's");
assert.equal(embed.keyToAction("\x1b[106;1:3u", fakeHost), undefined, "a key release is not forwarded");
assert.equal(embed.keyToAction("hello world", fakeHost), "type hello world", "pasted text is typed");
assert.equal(embed.keyToAction("a\nb", fakeHost), undefined, "a paste with a newline is not forwarded blindly");
assert.deepEqual(embed.parseStreamLine('{"type":"frame","seq":1}'), { type: "frame", seq: 1 });
assert.equal(embed.parseStreamLine("not json"), undefined);
assert.equal(embed.parseStreamLine('{"no":"type"}'), undefined);

// ...and against Pi's own parseKey, when Pi is installed here: the names the table relies on are the real ones.
try {
  const real = await import("/Users/joel/.pi/agent/install/releases/1.12.0/node_modules/@earendil-works/pi-tui/dist/index.js");
  for (const [data, action] of Object.entries({
    "\r": "key Enter", "\x1b": "key Esc", "\x1b[27u": "key Esc", "\x1b[Z": "key BackTab", "\x7f": "key Backspace", "\x1b[A": "key Up",
    "\x1b[1;1A": "key Up", "\x1b[5~": "key PageUp", "\x1b[6~": "key PageDown", j: "key j", J: "key J", "\x1b[106u": "key j", "\x1b[106;2u": "key J",
    "\x1b[106;5u": "key C-j", "\x03": "key C-c", " ": "key Space", "\x1b[13u": "key Enter",
  })) {
    assert.equal(embed.keyToAction(data, real), action, `Pi's parseKey for ${JSON.stringify(data)}`);
  }
  assert.equal(embed.keyToAction("\x1b[106;1:3u", real), undefined, "a kitty key release");
  assert.equal(real.parseKey("\x1d"), "ctrl+]", "the close key is the id the view compares with");
} catch (e) {
  if (e.code !== "ERR_MODULE_NOT_FOUND") throw e; // Pi is not installed on this machine: the fake host stood in
}

function view(over = {}, env = {}) {
  const calls = { renders: 0, done: [], opened: [] };
  const tui = { requestRender: () => calls.renders++, terminal: { columns: 100, rows: 40 } };
  const theme = { fg: (_c, t) => t };
  const saved = { PATH: process.env.PATH, FAKE_MODE: process.env.FAKE_MODE };
  process.env.PATH = `${embedDir}:${saved.PATH}`;
  process.env.FAKE_MODE = env.mode ?? "";
  const v = new embed.EmbedView({
    command: "yaks", args: ["tui", "--embed"], cwd: embedDir, tui, theme, host: fakeHost,
    onDone: (r) => calls.done.push(r), onOpen: (t) => calls.opened.push(t), ...over,
  });
  process.env.PATH = saved.PATH;
  process.env.FAKE_MODE = saved.FAKE_MODE;
  return { v, calls };
}

{
  const { v, calls } = view();
  await until(() => calls.renders > 0);
  const size = embed.sizeFor(100, 40);
  let out = v.render(size.cols);
  assert.equal(out.length, size.rows + 2, "a title, the rows the child was given, a footer");
  assert.match(out[1], /first frame 94x33/, "the child was started at the overlay's size");
  assert.ok(out.every((l) => l.length === size.cols), "every line is padded to the width Pi gave");
  assert.ok(out.some((l) => l.includes("\x1b[1mbold\x1b[0m")), "styled rows reach Pi with their escapes");

  v.handleInput("j");
  await until(() => v.render(size.cols).join("\n").includes("j was pressed"));
  v.handleInput("\x1b[106;2u"); // shift+j, the kitty way
  await until(() => v.render(size.cols).join("\n").includes("unknown action: key J"));
  assert.match(v.render(size.cols)[0], /unknown action: key J/, "an app error is shown in the title line");

  out = v.render(60); // Pi's overlay got narrower: the app is told
  await until(() => v.render(60).join("\n").includes("now 60 x 33"));

  v.handleInput("o");
  await until(() => calls.opened.length === 1);
  assert.deepEqual(calls.opened, ["https://example.com/x"], "an open event reaches the host");

  v.handleInput("\x1d"); // ctrl+]
  assert.deepEqual(calls.done, ["closed"]);
  v.handleInput("j"); // after the end nothing is sent, nothing throws
}
{
  const { v, calls } = view();
  await until(() => calls.renders > 0);
  v.handleInput("\x03"); // ctrl+c is forwarded as the app's own key, not a close
  assert.deepEqual(calls.done, []);
  v.dispose();
}
{
  const { calls } = view({}, { mode: "noheader" });
  await until(() => calls.done.length === 1);
  assert.match(calls.done[0], /boom: no farm here/, "a child that dies before the handshake says why");
}
{
  const { calls } = view({}, { mode: "badhello" });
  await until(() => calls.done.length === 1);
  assert.match(calls.done[0], /other\.v9/, "a stream this view does not speak is refused");
}
{
  const { calls } = view({ command: "no-such-yaks-anywhere" });
  await until(() => calls.done.length === 1);
  assert.match(calls.done[0], /could not run no-such-yaks-anywhere/);
}

// /yaks-view on a yaks with no `tui --embed` opens the full-screen handoff instead, and says so
{
  const r = await handoffVia("yaks-view");
  assert.ok(r.ctx.notes.some(([m]) => /no `tui --embed`/.test(m)), "the fallback is announced");
  assert.ok(r.events.includes("stop") && r.events.includes("start"), "and the handoff ran");
}

console.log("ok: pi extension status, guard, refresh triggers, shutdown, /yaks-tui guards, session-start digest, async handoff, embedded view");
