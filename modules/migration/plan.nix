# The migration module's plan items and owner decisions; modules/plan aggregates
# them (plan.items, plan.decisions) and checks.plan proves the whole coherent.
{ ... }:
{
  plan.items = {
    "migration/chase" = {
      track = "migration";
      order = 3;
      title = "Chase's Pass item and the iCloud app password";
      blocked = "owner-action";
    };
    "migration/credit-report" = {
      track = "migration";
      order = 4;
      title = "Read the credit report for each card's fate";
    };
    "migration/easy-switch" = {
      track = "migration";
      order = 1;
      title = "Easy Switch imports, then the subscription tally";
      blocked = "owner-action";
    };
    "migration/icloud" = {
      track = "migration";
      order = 2;
      title = "iCloud exports into Proton Drive on the host";
      blocked = "owner-action";
      dependsOn = [ "media/drive-hop" ];
    };
  };
}
