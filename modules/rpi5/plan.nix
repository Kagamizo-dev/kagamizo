# The rpi5 module's plan items and owner decisions; modules/plan aggregates
# them (plan.items, plan.decisions) and checks.plan proves the whole coherent.
{ ... }:
{
  plan.items = {
    "os/box64" = {
      track = "os";
      order = 10;
      title = "box64 or FEX on the Pi, once its kernel's page size is checked";
      blocked = "hardware";
    };
    "os/pi-serving-test" = {
      track = "os";
      order = 9;
      title = "Test the Pi serving the shell to the phone (.local, tether or hotspot)";
      blocked = "hardware";
    };
  };
}
