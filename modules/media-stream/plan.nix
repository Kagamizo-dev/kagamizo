# The media-stream module's plan items and owner decisions; modules/plan aggregates
# them (plan.items, plan.decisions) and checks.plan proves the whole coherent.
{ ... }:
{
  plan.items = {
    "media/streaming" = {
      track = "media";
      order = 6;
      title = "Camera/phone ingest and local HLS/HTTP review streaming with open-in-player";
      status = "active";
    };
  };
}
