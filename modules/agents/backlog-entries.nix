# The agents module's team backlog briefs (modules/agents/backlog.nix checks
# them; modules/plan items name the dispatchable ones).
{ ... }:
{
  agents.backlog = {
    "upkeep/account-links" = {
      kind = "code";
      brief = ./_backlog/upkeep-account-links.md;
    };
    "upkeep/matrix-bots" = {
      kind = "code";
      brief = ./_backlog/upkeep-matrix-bots.md;
    };
  };
}
