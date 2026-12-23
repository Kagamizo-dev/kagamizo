# The media-audio module's plan items and owner decisions; modules/plan aggregates
# them (plan.items, plan.decisions) and checks.plan proves the whole coherent.
{ ... }:
{
  plan.items = {
    "media/audio-analysis" = {
      track = "media";
      order = 8;
      title = "Audio analysis, demucs-rs stems and ffmpeg/rubberband edits over the typed media pool";
      status = "done";
    };
    "media/stems-fallback" = {
      track = "media";
      order = 12;
      title = "A CPU stem-separation fallback (ONNX audio-separator, no wgpu) for hosts where demucs-rs loses its Vulkan device";
    };
  };
}
