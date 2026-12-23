# The security module's team backlog briefs (modules/agents/backlog.nix checks
# them; modules/plan items name the dispatchable ones).
{ ... }:
{
  agents.backlog = {
    "security/pipeline" = {
      kind = "security-check";
      brief = ./_backlog/security-pipeline.md;
    };
  };
}
