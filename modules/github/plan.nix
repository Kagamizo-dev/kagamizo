# The github module's plan items and owner decisions; modules/plan aggregates
# them (plan.items, plan.decisions) and checks.plan proves the whole coherent.
{ ... }:
{
  plan.items = {
    "agents/github-matrix" = {
      track = "agents";
      order = 7;
      title = "GitHub's events in the teams' rooms";
      dependsOn = [ "agents/matrix-bots" ];
    };
    "identity/github-app-key" = {
      track = "identity";
      order = 15;
      title = "Confirm the GitHub App page was opened and its key reached the host";
      blocked = "owner-action";
    };
    "identity/github-board" = {
      track = "identity";
      order = 17;
      title = "GitHub Projects and the organisation's settings from the bootstrap runner";
    };
    "identity/github-orgs" = {
      track = "identity";
      order = 14;
      title = "Three GitHub organisations, the Claude app on each";
      blocked = "owner-action";
    };
    "identity/github-state" = {
      track = "identity";
      order = 16;
      title = "Apply github-state for the new issues";
    };
  };
}
