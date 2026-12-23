# The proton module's plan items and owner decisions; modules/plan aggregates
# them (plan.items, plan.decisions) and checks.plan proves the whole coherent.
{ ... }:
{
  plan.items = {
    "apps/team-vaults" = {
      track = "apps";
      order = 4;
      title = "A Proton Pass vault and token per team, not per entity";
      dependsOn = [ "apps/team-per-app" ];
    };
    "identity/automation-blob" = {
      track = "identity";
      order = 24;
      title = "Automation-written values in one typed Pass item";
    };
    "identity/totp-in-pass" = {
      track = "identity";
      order = 8;
      title = "Proton Pass's authenticator codes the default second factor";
      dependsOn = [ "identity/sign-in-types" ];
    };
    "identity/undeclared-logins" = {
      track = "identity";
      order = 12;
      title = "Declare the remaining Pass logins (Jingzo, Kagamizo)";
    };
  };
}
