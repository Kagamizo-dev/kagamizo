# The flights module's plan items and owner decisions; modules/plan aggregates
# them (plan.items, plan.decisions) and checks.plan proves the whole coherent.
{ ... }:
{
  plan.items = {
    "data/flight-data" = {
      track = "data";
      order = 11;
      title = "Flight data as a typed source, to pick each continent's hub by its airport";
    };
  };
}
