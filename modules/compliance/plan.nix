# The compliance module's plan items and owner decisions; modules/plan aggregates
# them (plan.items, plan.decisions) and checks.plan proves the whole coherent.
{ ... }:
{
  plan.items = {
    "make/terms-read" = {
      track = "make";
      order = 17;
      title = "Read the checkout terms of OSH Park, OSH Cut, Protolabs Network and Mouser, so their steps may join a path";
      dependsOn = [ "make/api-sheets" ];
    };
  };
}
