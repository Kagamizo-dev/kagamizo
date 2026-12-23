# The public module's team backlog briefs (modules/agents/backlog.nix checks
# them; modules/plan items name the dispatchable ones).
{ ... }:
{
  agents.backlog = {
    "upkeep/trading-public-rust" = {
      kind = "code";
      status = "done";
      brief = ./_backlog/upkeep-trading-public-rust.md;
    };
  };
}
