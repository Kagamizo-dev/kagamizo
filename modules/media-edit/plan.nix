# The media-edit module's plan items and owner decisions; modules/plan aggregates
# them (plan.items, plan.decisions) and checks.plan proves the whole coherent.
{ ... }:
{
  plan.items = {
    "media/edit-flow" = {
      track = "media";
      order = 4;
      title = "CapCut-shaped non-destructive timeline CLI: tracks, trims, splits, speed, filters, text, audio, render and preview/open";
      status = "active";
    };
    "media/rights" = {
      track = "media";
      order = 7;
      title = "Rights-typed media pool: a license, permitted uses, and a derived-rights rule proved in Lean";
      status = "done";
    };
    "media/videography-grade" = {
      track = "media";
      order = 11;
      title = "Videography-grade timeline: frame-accurate sync, transitions, keyframes, grading, audio mix, captions and delivery presets";
      dependsOn = [ "media/edit-flow" ];
    };
  };
}
