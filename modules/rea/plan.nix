# The rea module's plan items and owner decisions; modules/plan aggregates
# them (plan.items, plan.decisions) and checks.plan proves the whole coherent.
{ ... }:
{
  plan.items = {
    "reverse/hardware-specs" = {
      track = "reverse";
      order = 2;
      title = "Our devices' hardware specifications as typed catalogs";
    };
    "reverse/simulations" = {
      track = "reverse";
      order = 3;
      title = "Only the simulations a twin needs, never whole desktop apps";
      dependsOn = [ "make/cad" ];
    };
    "reverse/workbench" = {
      track = "reverse";
      order = 1;
      title = "The workbench and typed subjects";
      status = "done";
    };
  };
}
