# The research module's plan items and owner decisions; modules/plan aggregates
# them (plan.items, plan.decisions) and checks.plan proves the whole coherent.
{ ... }:
{
  plan.items = {
    "research/publishing" = {
      track = "research";
      order = 1;
      title = "Where research is published";
      blocked = "owner-decision";
      decision = "publishing";
    };
    "research/publishing-targets" = {
      track = "research";
      order = 2;
      title = "The publishing targets as declared accounts";
      dependsOn = [ "research/publishing" ];
    };
    "research/verso" = {
      track = "research";
      order = 3;
      title = "Papers rendered with Verso; strategy papers off Typst";
    };
  };
  plan.decisions = {
    "publishing" = {
      question = "Where research is published: arXiv (whose account), or self-hosted papers?";
    };
  };
}
