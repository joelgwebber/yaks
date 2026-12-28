local bold = rex.tui.style{ bold = true }
local Board = rex.block_type{
  name = "demo.mini.board", title = "Agents" }

Board.on["terminal.program_status_changed"] =
function(self, ev)
  self.state[ev.record.app] = ev.record
end

function Board:draw(frame)
  local y = 1
  for app, now in pairs(self.state) do
    frame:print(1, y, bold(app), " ", now.state, " ", now.msg)
    y = y + 1
  end
end
