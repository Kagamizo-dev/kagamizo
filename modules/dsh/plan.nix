# The dsh module's plan items and owner decisions; modules/plan aggregates
# them (plan.items, plan.decisions) and checks.plan proves the whole coherent.
{ ... }:
{
  plan.items = {
    "agents/dsh-sandbox" = {
      track = "agents";
      order = 9;
      title = "dsh's shell under a dynamic user, reaching only declared hosts";
    };
  };
}
