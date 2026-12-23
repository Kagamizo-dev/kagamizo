# The proton module's team backlog briefs (modules/agents/backlog.nix checks
# them; plan items name the dispatchable ones).
{ ... }:
{
  agents.backlog = {
    "upkeep/proton-suite" = {
      kind = "code";
      brief = ./_backlog/upkeep-proton-suite.md;
    };
  };
}
