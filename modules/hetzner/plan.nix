# The hetzner module's plan items and owner decisions; modules/plan aggregates
# them (plan.items, plan.decisions) and checks.plan proves the whole coherent.
{ ... }:
{
  plan.items = {
    "agents/host-runner" = {
      track = "agents";
      order = 2;
      title = "The agents' runner on the host";
      status = "done";
      backlog = "upkeep/host-runner";
    };
    "agents/runner-on" = {
      track = "agents";
      order = 5;
      title = "Turn the runner on";
      blocked = "owner-decision";
      decision = "runner";
      dependsOn = [ "agents/credit" ];
    };
    "infra/build-box" = {
      track = "infra";
      order = 4;
      title = "A self-hosted build machine, once CI's times are measured";
      blocked = "owner-decision";
      decision = "build-box";
    };
    "make/sim-runner" = {
      track = "make";
      order = 18;
      title = "Simulations on an hourly dedicated server, created and destroyed within the account's limits, each stage with a timeout";
      dependsOn = [ "make/twin-graph" ];
    };
    "os/machines-contract" = {
      track = "os";
      order = 12;
      title = "A typed contract for every server, container and device";
    };
  };
  plan.decisions = {
    "build-box" = {
      question = "A self-hosted build machine (a priced Hetzner builder), once CI's times are measured?";
    };
  };
}
