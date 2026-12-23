# The governance module's plan items and owner decisions; modules/plan aggregates
# them (plan.items, plan.decisions) and checks.plan proves the whole coherent.
{ ... }:
{
  plan.items = {
    "apps/orca-verify" = {
      track = "apps";
      order = 9;
      title = "Verify Orca runs each team as its own user; mint the swarm tokens";
      dependsOn = [ "apps/team-vaults" ];
    };
    "apps/team-per-app" = {
      track = "apps";
      order = 3;
      title = "A charter and a team for every app";
      dependsOn = [ "apps/restructure" ];
    };
    "identity/host-principal" = {
      track = "identity";
      order = 20;
      title = "The host as a Cedar principal; audit records agents can read";
    };
    "identity/lean-calls" = {
      track = "identity";
      order = 22;
      title = "Lean types for every CLI call, Rust types from them, the Cedar base layer in Lean";
    };
    "identity/old-swarms" = {
      track = "identity";
      order = 13;
      title = "Delete the six old swarm agents before 2026-11-21";
      blocked = "owner-action";
    };
  };
}
