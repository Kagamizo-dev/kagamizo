# The experian module's plan items and owner decisions; modules/plan aggregates
# them (plan.items, plan.decisions) and checks.plan proves the whole coherent.
{ ... }:
{
  plan.items = {
    "bank/credit-file" = {
      track = "bank";
      order = 33;
      title = "The credit file read from Experian: every line, its limit and status, every inquiry";
    };
    "identity/credit-bureaus" = {
      track = "identity";
      order = 18;
      title = "Experian's email, alerts and freezes at the three bureaus";
      blocked = "owner-action";
    };
  };
}
