# The hetzner module's team backlog briefs (modules/agents/backlog.nix checks
# them; modules/plan items name the dispatchable ones).
{ ... }:
{
  agents.backlog = {
    "upkeep/host-runner" = {
      kind = "code";
      status = "done";
      brief = ./_backlog/upkeep-host-runner.md;
    };
  };
}
