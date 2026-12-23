# The rea module's team backlog briefs (modules/agents/backlog.nix checks
# them; modules/plan items name the dispatchable ones).
{ ... }:
{
  agents.backlog = {
    "reverse-engineering/model-registry" = {
      kind = "reverse-engineering";
      brief = ./_backlog/reverse-engineering-model-registry.md;
    };
  };
}
