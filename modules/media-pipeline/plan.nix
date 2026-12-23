# The media-pipeline module's plan items and owner decisions; modules/plan aggregates
# them (plan.items, plan.decisions) and checks.plan proves the whole coherent.
{ ... }:
{
  plan.items = {
    "media/oss-video-flow" = {
      track = "media";
      order = 3;
      title = "OpenRouter best open-weights video flow (MiniMax H3): plan, chunked renders, native audio, OpenRouter harness and assembly";
      status = "active";
    };
  };
}
