# The yoga-c940 module's plan items and owner decisions; modules/plan aggregates
# them (plan.items, plan.decisions) and checks.plan proves the whole coherent.
{ ... }:
{
  plan.items = {
    "os/lean-iso" = {
      track = "os";
      order = 1;
      title = "Bring the Yoga ISO under 2 GB so main promotes it to stable again";
      blocked = "owner-decision";
      decision = "lean-iso";
    };
    "os/sd-probe" = {
      track = "os";
      order = 11;
      title = "Flash an SD or USB image from the Yoga or the phone and probe a device of ours";
    };
    "os/yoga-boot" = {
      track = "os";
      order = 3;
      title = "Boot the Yoga from its USB image and run the shell on its screen";
      blocked = "hardware";
    };
  };
  plan.decisions = {
    "first-device" = {
      question = "Which device is the first deployment and test target?";
      answer = "A laptop or PC on NixOS stable, the Yoga first (2026-11-07).";
    };
    "lean-iso" = {
      question = "The Yoga ISO is about 3.5 GB, over GitHub's 2 GB release limit (Ghidra and OpenJDK, clang and llvm, Wine, ZAP, trivy, nuclei, QtWebEngine). Keep a lean base ISO (shell, desktop, Firefox, CLIs) and load the reverse-engineering and security workbench on demand from the host's cache, or publish the full ISO another way?";
    };
  };
}
