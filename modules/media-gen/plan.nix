# The media-gen module's plan items and owner decisions; modules/plan aggregates
# them (plan.items, plan.decisions) and checks.plan proves the whole coherent.
{ ... }:
{
  plan.items = {
    "media/model-catalog" = {
      track = "media";
      order = 10;
      title = "An open-weights-only media model catalog with a task-fitness rule, replacing media-gen's closed defaults";
      backlog = "upkeep/media-models";
    };
    "media/multimodal" = {
      track = "media";
      order = 2;
      title = "Images and video: ComfyUI, Janus-Pro, Qwen-Image or FLUX, Wan 2.2";
      blocked = "owner-decision";
      decision = "gpu";
    };
  };
  plan.decisions = {
    "gpu" = {
      question = "GPU for trained models, images and video: serverless (about $20/month, a new card) or a dedicated server later?";
      recommended = "Serverless first.";
    };
  };
}
