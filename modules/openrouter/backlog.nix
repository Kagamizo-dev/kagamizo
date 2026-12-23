# The openrouter module's team backlog briefs (modules/agents/backlog.nix checks
# them; modules/plan items name the dispatchable ones).
{ ... }:
{
  agents.backlog = {
    "upkeep/openrouter-topup-flow" = {
      kind = "account-limit";
      brief = ./_backlog/upkeep-openrouter-topup-flow.md;
    };
  };
}
