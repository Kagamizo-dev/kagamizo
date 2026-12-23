# The plan module's team backlog briefs (modules/agents/backlog.nix checks
# them; modules/plan items name the dispatchable ones).
{ ... }:
{
  agents.backlog = {
    "design/project-board" = {
      kind = "page";
      brief = ./_backlog/design-project-board.md;
    };
  };
}
