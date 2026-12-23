# The repo module's team backlog briefs (modules/agents/backlog.nix checks
# them; modules/plan items name the dispatchable ones).
{ ... }:
{
  agents.backlog = {
    "upkeep/module-papers" = {
      kind = "code";
      brief = ./_backlog/upkeep-module-papers.md;
    };
    "upkeep/languages-burndown" = {
      kind = "code";
      brief = ./_backlog/upkeep-languages-burndown.md;
    };
  };
}
