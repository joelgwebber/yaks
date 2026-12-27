// A mock OpenAI-compatible endpoint: streams one token per second for 20 s.
import http from "node:http";
const log = (m) => console.log(`${Date.now()} ${m}`);
http.createServer((req, res) => {
  let body = ""; req.on("data", (d) => (body += d));
  req.on("end", () => {
    if (!req.url.includes("chat/completions")) { res.writeHead(404); return res.end(); }
    log("request " + req.method + " " + req.url);
    res.writeHead(200, { "content-type": "text/event-stream", "cache-control": "no-cache" });
    const chunk = (delta, finish = null, extra = {}) =>
      res.write("data: " + JSON.stringify({ id: "m1", object: "chat.completion.chunk", created: 1, model: "slow", choices: [{ index: 0, delta, finish_reason: finish }], ...extra }) + "\n\n");
    chunk({ role: "assistant", content: "" });
    let n = 0;
    const t = setInterval(() => {
      n++; chunk({ content: `tick${n} ` }); log("sent tick " + n);
      if (n >= 20) { clearInterval(t); chunk({}, "stop"); res.write("data: " + JSON.stringify({ id: "m1", object: "chat.completion.chunk", created: 1, model: "slow", choices: [], usage: { prompt_tokens: 5, completion_tokens: 20, total_tokens: 25 } }) + "\n\ndata: [DONE]\n\n"); res.end(); log("done"); }
    }, 1000);
    res.on("close", () => { clearInterval(t); log("client closed"); });
  });
}).listen(9931, "127.0.0.1", () => log("mock listening"));
