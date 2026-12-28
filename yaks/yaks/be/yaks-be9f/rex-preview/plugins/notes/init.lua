local Notes = rex.block_type{
  name = "demo.notes.list", title = "Notes" }

function Notes:create()
  self.state.notes = self.state.notes or {}
end

function Notes:draw(frame)
  frame:list{ items = self.state.notes }
end

Notes.methods.add = {
  description = "Add a note.",
  args = { text = "string" },
  run = function(self, args)
    table.insert(self.state.notes, args.text)
    return { count = #self.state.notes }
  end,
}
