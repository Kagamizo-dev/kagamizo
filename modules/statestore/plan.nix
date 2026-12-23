# The statestore module's plan items and owner decisions; modules/plan aggregates
# them (plan.items, plan.decisions) and checks.plan proves the whole coherent.
{ ... }:
{
  plan.items = {
    "infra/stale-state" = {
      track = "infra";
      order = 7;
      title = "Delete the old tofu-state notes after the next apply";
    };
  };
}
