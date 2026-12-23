# The browser module's team backlog briefs (modules/agents/backlog.nix checks
# them; modules/plan items name the dispatchable ones).
{ ... }:
{
  agents.backlog = {
    "browser/engine-and-aliases" = {
      kind = "browser-flow";
      brief = ./_backlog/browser-engine-and-aliases.md;
    };
  };
}
