# The repo module's plan items and owner decisions; modules/plan aggregates
# them (plan.items, plan.decisions) and checks.plan proves the whole coherent.
{ ... }:
{
  plan.items = {
    "identity/frozen-wrappers" = {
      track = "identity";
      order = 21;
      title = "Every wrapper frozen, with a Cedar deny for calls outside its closure";
    };
    "repo/languages" = {
      track = "repo";
      order = 2;
      title = "Burn down the language exceptions";
      backlog = "upkeep/languages-burndown";
    };
    "repo/main-pr" = {
      track = "repo";
      order = 6;
      title = "The pull request into main";
      blocked = "owner-action";
    };
    "repo/papers" = {
      track = "repo";
      order = 1;
      title = "A paper for every module";
      dependsOn = [ "apps/restructure" ];
      backlog = "upkeep/module-papers";
    };
    "repo/perf-cuts" = {
      track = "repo";
      order = 5;
      title = "Perf cuts: migrate's build, the catalog's coverage";
    };
    "repo/secretspec-upstream" = {
      track = "repo";
      order = 4;
      title = "Send the secretspec patch upstream";
    };
    "repo/theorems" = {
      track = "repo";
      order = 3;
      title = "Find theorems by elaborating Lean, not by pattern";
    };
  };
}
