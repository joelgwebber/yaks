-- Claims markdown, accepts only files inside a yaks farm, declines the rest (the viewer takes those).
local Doc = rex.block_type{
  name = "dev.yaks.doc", title = "Yaks doc",
  open = { { types = { "text/markdown" } } },
}
function Doc:create() self.state.items = self.state.items or {} end
function Doc:draw(frame)
  frame:print(1, 1, "yaks doc: ", (self.state.items[1] or "(nothing)"))
end
Doc.methods.open = {
  description = "Show a yaks farm document; decline anything else.",
  args = { items = "table" },
  run = function(self, args)
    local item = args.items and args.items[1]
    if item and string.find(item, "/doks/", 1, true) then
      self.state.items = args.items
      return {}
    end
    return { declined = true }
  end,
}
