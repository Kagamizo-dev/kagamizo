# The media-yt module's plan items and owner decisions; modules/plan aggregates
# them (plan.items, plan.decisions) and checks.plan proves the whole coherent.
{ ... }:
{
  plan.items = {
    "media/yt-provider" = {
      track = "media";
      order = 5;
      title = "YouTube provider via yt-dlp: search, metadata, formats, download and direct stream URLs";
      status = "active";
    };
  };
}
