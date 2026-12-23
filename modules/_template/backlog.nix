# The example module's team backlog briefs (modules/agents/backlog.nix checks
# them; plan items name the dispatchable ones). Briefs are Markdown files in
# _backlog/; the kind must be one the team's lifecycle lets it propose.
{ ... }:
{
  agents.backlog = {
    # "upkeep/example" = {
    #   kind = "code";
    #   brief = ./_backlog/upkeep-example.md;
    # };
  };
}
