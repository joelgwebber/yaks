import { spawn, spawnSync } from "node:child_process";
import { appendFileSync, writeFileSync } from "node:fs";
const LOG = "/tmp/probe/hb.log";
const stamp = (k: string) => appendFileSync(LOG, `${k} ${Date.now()}\n`);
export default function (pi: any) {
  let hb: any;
  pi.on("session_start", () => { writeFileSync(LOG, ""); hb = setInterval(() => stamp("hb"), 100); });
  pi.on("session_shutdown", () => clearInterval(hb));
  pi.on("message_update", () => stamp("msg"));
  async function handoff(ctx: any, mode: "sync" | "async", msg: string) {
    stamp(`start-${mode}`);
    await ctx.ui.custom((tui: any, _t: any, _k: any, done: any) => {
      tui.stop();
      process.stdout.write("\x1b[2J\x1b[H");
      const args = ["-c", `echo "${msg}"; sleep 6`];
      if (mode === "sync") {
        spawnSync("sh", args, { stdio: "inherit" });
        tui.start(); tui.requestRender(true); stamp(`end-${mode}`); done(0);
      } else {
        const c = spawn("sh", args, { stdio: "inherit" });
        c.on("close", () => { tui.start(); tui.requestRender(true); stamp(`end-${mode}`); done(0); });
      }
      return { render: () => [], invalidate() {} };
    });
  }
  pi.registerShortcut("alt+i", { description: "probe: sync handoff", handler: (ctx: any) => handoff(ctx, "sync", "CHILD (spawnSync) has the terminal, opened by a hotkey") });
  pi.registerShortcut("alt+u", { description: "probe: async handoff", handler: (ctx: any) => handoff(ctx, "async", "CHILD (async spawn) has the terminal, opened by a hotkey") });
  pi.registerShortcut("alt+t", { description: "probe: yaks tui, async", handler: async (ctx: any) => {
    stamp("start-yaks-tui-async");
    await ctx.ui.custom((tui: any, _t: any, _k: any, done: any) => {
      tui.stop(); process.stdout.write("\x1b[2J\x1b[H");
      const c = spawn("yaks", ["tui"], { stdio: "inherit", cwd: "/Users/joel/src/yaks" });
      c.on("close", (code) => { tui.start(); tui.requestRender(true); stamp("end-yaks-tui-async"); done(code); });
      return { render: () => [], invalidate() {} };
    });
  } });
  pi.registerProvider("mock", { name: "Mock", baseUrl: "http://127.0.0.1:9931/v1", apiKey: "x", api: "openai-completions",
    models: [{ id: "slow", name: "Slow mock", reasoning: false, input: ["text"], cost: { input: 0, output: 0, cacheRead: 0, cacheWrite: 0 }, contextWindow: 32000, maxTokens: 4096 }] });
}
