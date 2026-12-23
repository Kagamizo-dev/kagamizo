# The proton-mail module's plan items and owner decisions; modules/plan aggregates
# them (plan.items, plan.decisions) and checks.plan proves the whole coherent.
{ ... }:
{
  plan.items = {
    "apps/team-addresses" = {
      track = "apps";
      order = 5;
      title = "An address per team, a Pass alias; the mailbox wrapper shows a team only its mail";
      dependsOn = [ "apps/team-per-app" ];
    };
    "identity/mail-agents" = {
      track = "identity";
      order = 5;
      title = "Mail agents per domain: statements, W-2s, alerts and confirmations read from the mailboxes into the apps, each team only its alias";
      dependsOn = [ "apps/team-addresses" ];
    };
  };
}
