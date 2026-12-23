# The ci module's plan items and owner decisions; modules/plan aggregates
# them (plan.items, plan.decisions) and checks.plan proves the whole coherent.
{ ... }:
{
  plan.items = {
    "infra/ci-rust" = {
      track = "infra";
      order = 3;
      title = "CI declared in Rust: the hand-written workflows, host settings in OpenTofu";
    };
    "infra/host-ci" = {
      track = "infra";
      order = 1;
      title = "Confirm checks.jingzo-host is green in CI";
    };
    "os/vm-boot-tests" = {
      track = "os";
      order = 2;
      title = "Boot tests in CI for every NixOS image (the Yoga's USB image, the Pi's SD image)";
    };
  };
}
