# The media-gen module's team backlog briefs (modules/agents/backlog.nix checks
# them; modules/plan items name the dispatchable ones).
{ ... }:
{
  agents.backlog = {
    "upkeep/media-models" = {
      kind = "code";
      brief = ./_backlog/upkeep-media-models.md;
    };
  };
}
