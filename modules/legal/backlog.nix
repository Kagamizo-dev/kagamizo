# The legal module's team backlog briefs (modules/agents/backlog.nix checks
# them; modules/plan items name the dispatchable ones).
{ ... }:
{
  agents.backlog = {
    "upkeep/deterministic-legal-record" = {
      kind = "code";
      brief = ./_backlog/upkeep-deterministic-legal-record.md;
    };
  };
}
