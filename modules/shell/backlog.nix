# The shell module's team backlog briefs (modules/agents/backlog.nix checks
# them; modules/plan items name the dispatchable ones).
{ ... }:
{
  agents.backlog = {
    "upkeep/shell-web" = {
      kind = "code";
      status = "active";
      brief = ./_backlog/upkeep-shell-web.md;
    };
    "design/account-dashboards" = {
      kind = "page";
      brief = ./_backlog/design-account-dashboards.md;
    };
    "design/settings-layout" = {
      kind = "page";
      brief = ./_backlog/design-settings-layout.md;
    };
  };
}
