# The northwest module's plan items and owner decisions; modules/plan aggregates
# them (plan.items, plan.decisions) and checks.plan proves the whole coherent.
{ ... }:
{
  plan.items = {
    "bank/northwest-catalog" = {
      track = "bank";
      order = 19;
      title = "Northwest's live tool list read from its server; the signature tools";
      dependsOn = [ "identity/northwest-cli" ];
    };
    "bank/registered-agent" = {
      track = "bank";
      order = 7;
      title = "Northwest as the bank's registered agent: its documents and mail read into the app";
      dependsOn = [ "identity/northwest-cli" ];
    };
    "identity/northwest-cli" = {
      track = "identity";
      order = 19;
      title = "Northwest's CLI sign-in (an OAuth client that supports loopback)";
      blocked = "upstream";
    };
  };
}
