# The proton-drive module's plan items and owner decisions; modules/plan aggregates
# them (plan.items, plan.decisions) and checks.plan proves the whole coherent.
{ ... }:
{
  plan.items = {
    "media/drive-hop" = {
      track = "media";
      order = 1;
      title = "The Proton Drive hop on the host";
    };
    "identity/proton-drive-suite" = {
      track = "identity";
      order = 28;
      title = "Proton Drive as code: typed drive plan/apply reconciling the declared tree with rclone, Lean rules, paper and library entry";
    };
  };
}
