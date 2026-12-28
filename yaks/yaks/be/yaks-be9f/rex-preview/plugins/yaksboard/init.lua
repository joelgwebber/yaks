-- A yaks board block: what is shaving, what waits on a person, what waits on an agent.
-- Reads the farm through `yaks ... --json`; the only write is the `answer` method.
local bold  = rex.tui.style{ bold = true }
local warn  = rex.tui.style{ fg = "yellow", bold = true }
local dim   = rex.tui.style{ dim = true }

local Yaks = rex.block_type{ name = "dev.yaks.board", title = "Yaks" }

local function yaks(args, cwd)
  local argv = { "yaks" }
  for _, a in ipairs(args) do argv[#argv + 1] = a end
  local r, err = rex.exec(argv, { cwd = cwd, timeout = 15 })
  if not r then return nil, err end
  if r.code ~= 0 then return nil, (r.stderr or "yaks failed") end
  return r.stdout
end

local function rows(args, cwd)
  local out, err = yaks(args, cwd)
  if not out then return nil, err end
  return rex.json.decode(out)
end

function Yaks:load()
  local cwd = self.state.cwd or os.getenv("YAKS_BOARD_CWD") or "/Users/joel/src/yaks"
  self.state.cwd = cwd
  local shaving, e1 = rows({ "list", "--status", "shaving", "--json" }, cwd)
  local inbox, e2 = rows({ "inbox", "--json" }, cwd)
  if not shaving or not inbox then self.state.err = e1 or e2; return end
  self.state.err = nil
  self.state.shaving, self.state.inbox = shaving, inbox
end

function Yaks:create()
  self.state.shaving = self.state.shaving or {}
  self.state.inbox = self.state.inbox or {}
  self:load()
end

function Yaks:draw(frame)
  local s = self.state
  local y = 1
  frame:print(1, y, bold("yaks"), "  ", dim(s.cwd or ""), "   ", dim("last event: " .. (s.last_event or "none")))
  y = y + 1
  if s.err then frame:print(1, y, warn("error: "), s.err); return end
  frame:print(1, y + 1, bold("Shaving ("), bold(tostring(#s.shaving)), bold(")"))
  y = y + 2
  for _, r in ipairs(s.shaving) do
    y = y + 1
    frame:print(1, y, r.id, "  ", r.title or "")
  end
  y = y + 2
  frame:print(1, y, bold("Inbox ("), bold(tostring(#s.inbox)), bold(")"))
  for _, r in ipairs(s.inbox) do
    y = y + 1
    local who = (r.needs == "human") and warn("human ") or dim("agent ")
    frame:print(1, y, who, r.id, "  ", r.title or "")
  end
end

Yaks.methods.refresh = {
  description = "Read the farm again.",
  args = {},
  run = function(self, args)
    self:load()
    return { shaving = #self.state.shaving, inbox = #self.state.inbox }
  end,
}

Yaks.methods.answer = {
  description = "Answer a yak that awaits a human: yaks answer <id> --note <text>.",
  args = { id = "string", note = "string" },
  run = function(self, args)
    local out, err = yaks({ "answer", args.id, "--note", args.note }, self.state.cwd)
    if not out then return { ok = false, error = err } end
    self:load()
    return { ok = true }
  end,
}

-- another block reports a program status (OSC 7501): an agent started, asked, finished. Re-read the farm.
Yaks.on["terminal.program_status_changed"] = function(self, ev)
  self.state.last_event = (ev.record and ev.record.app or "?") .. " " .. (ev.record and ev.record.state or "?")
  self:load()
end

function Yaks.keys:r()
  self:load()
end

Yaks.methods.use = {
  description = "Read another farm: the directory of a checkout.",
  args = { cwd = "string" },
  run = function(self, args)
    self.state.cwd = args.cwd
    self:load()
    return { cwd = args.cwd, shaving = #self.state.shaving, inbox = #self.state.inbox }
  end,
}
