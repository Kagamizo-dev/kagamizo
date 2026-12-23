# The plan module's plan items and owner decisions; modules/plan aggregates
# them (plan.items, plan.decisions) and checks.plan proves the whole coherent.
{ ... }:
{
  plan.items = {
    "plan/issues-from-plan" = {
      track = "plan";
      order = 2;
      title = "GitHub issues and the board rendered from the plan";
      dependsOn = [ "plan/planning-app" ];
    };
    "plan/module-todos" = {
      track = "plan";
      order = 4;
      title = "To-dos and handoffs live in the plan, each team backlog and each module paper";
      dependsOn = [ "plan/planning-app" ];
    };
    "plan/planning-app" = {
      track = "plan";
      order = 1;
      title = "The planning app: one typed plan, the source of truth";
      status = "active";
    };
    "plan/project-board" = {
      track = "plan";
      order = 3;
      title = "A board view of the plan, laid out like Linear";
      blocked = "credit";
      dependsOn = [ "plan/issues-from-plan" ];
      backlog = "design/project-board";
    };
  };
}
