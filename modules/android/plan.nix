# The android module's plan items and owner decisions; modules/plan aggregates
# them (plan.items, plan.decisions) and checks.plan proves the whole coherent.
{ ... }:
{
  plan.items = {
    "os/android-twin-test" = {
      track = "os";
      order = 8;
      title = "A CI boot test of the phone's twin with our parameters";
      dependsOn = [ "os/grapheneos-params" ];
    };
    "os/fdroid-store" = {
      track = "os";
      order = 7;
      title = "Our own F-Droid repository of vetted, accountless apps, built by Nix";
    };
    "os/grapheneos-image" = {
      track = "os";
      order = 4;
      title = "GrapheneOS's stable factory image wrapped in Nix: pinned by hash, signature checked, flashing wrapped";
    };
    "os/grapheneos-params" = {
      track = "os";
      order = 5;
      title = "The phone's settings, permissions and default apps declared, applied at first boot";
      dependsOn = [ "os/grapheneos-image" ];
    };
    "os/pixel-flash" = {
      track = "os";
      order = 6;
      title = "Flash our image onto the Pixel and relock the bootloader with our key";
      blocked = "owner-decision";
      decision = "pixel-adb";
      dependsOn = [ "os/grapheneos-params" ];
    };
  };
  plan.decisions = {
    "grapheneos" = {
      question = "Build GrapheneOS ourselves, or wrap its own stable image?";
      answer = "Wrap GrapheneOS's own stable image in Nix (2026-11-07).";
    };
    "ios" = {
      question = "Support iOS?";
      answer = "No (2026-11-07): it needs another account; Android, Linux and the browser only.";
    };
    "pixel-adb" = {
      question = "Is attaching the real Pixel over USB for flashing and provisioning a declared human step?";
      recommended = "Yes: flashing our GrapheneOS image needs it once.";
    };
  };
}
