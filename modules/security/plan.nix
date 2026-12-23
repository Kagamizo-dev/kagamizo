# The security module's plan items and owner decisions; modules/plan aggregates
# them (plan.items, plan.decisions) and checks.plan proves the whole coherent.
{ ... }:
{
  plan.items = {
    "security/datasets" = {
      track = "security";
      order = 4;
      title = "The scanners' datasets pinned";
    };
    "security/pipeline" = {
      track = "security";
      order = 2;
      title = "Security in every pipeline: code review, advisories, a secret scanner";
      backlog = "security/pipeline";
    };
    "security/radio" = {
      track = "security";
      order = 7;
      title = "Radio testing of our own devices";
      blocked = "hardware";
      dependsOn = [ "kit/purchases" ];
    };
    "security/scheduled-scans" = {
      track = "security";
      order = 3;
      title = "Scheduled scans on the host, typed findings raised as issues";
      dependsOn = [ "security/pipeline" ];
    };
    "security/scope" = {
      track = "security";
      order = 1;
      title = "Our own surfaces typed; the probe effect; scanners carried";
      status = "done";
    };
    "security/tester-tokens" = {
      track = "security";
      order = 5;
      title = "The testers' Access service tokens";
      dependsOn = [ "shell/os-web" ];
    };
    "security/vm-test" = {
      track = "security";
      order = 6;
      title = "A VM test: a scan of the host's loopback gives typed findings";
    };
  };
}
