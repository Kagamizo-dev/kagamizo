# The kit module's plan items and owner decisions; modules/plan aggregates
# them (plan.items, plan.decisions) and checks.plan proves the whole coherent.
{ ... }:
{
  plan.items = {
    "kit/endurance-perf" = {
      track = "kit";
      order = 7;
      title = "A perf target for field endurance";
    };
    "kit/glasses-session" = {
      track = "kit";
      order = 6;
      title = "A session on the Pi's own screen";
      blocked = "hardware";
      dependsOn = [ "kit/purchases" ];
    };
    "kit/measure" = {
      track = "kit";
      order = 5;
      title = "Measure mass and draw on the owner's own devices";
      blocked = "hardware";
    };
    "kit/problems" = {
      track = "kit";
      order = 3;
      title = "Name the failing fact in the kit's proof";
    };
    "kit/purchases" = {
      track = "kit";
      order = 2;
      title = "Price the proposals; the power bank first";
      blocked = "owner-decision";
      decision = "kit-purchases";
    };
    "kit/thermal-radio-ports" = {
      track = "kit";
      order = 4;
      title = "Thermal limits, radio regulations and the ports between items";
    };
    "kit/typed" = {
      track = "kit";
      order = 1;
      title = "The kit typed and proved";
      status = "done";
    };
    "make/body-measurements" = {
      track = "make";
      order = 7;
      title = "The owner's body measurements (ISO 8559-1) for the outfit's sizes";
      blocked = "owner-action";
      dependsOn = [ "make/outfit-spec" ];
    };
    "make/outfit-quotes" = {
      track = "make";
      order = 12;
      title = "Quotes for the two outfits";
      dependsOn = [
        "make/outfit-spec"
        "make/quotes"
      ];
    };
    "make/outfit-spec" = {
      track = "make";
      order = 6;
      title = "The outfit as a twin: the kit's slots as pockets, the fabric's requirements, its care";
      status = "active";
    };
  };
  plan.decisions = {
    "inventory" = {
      question = "What goes into the twin's inventory first, and do photos stay in Proton Drive?";
    };
    "kit-purchases" = {
      question = "Which kit proposals to price, the endurance to prove, and the power bank first?";
      recommended = "Price the bank first; eight hours.";
    };
  };
}
