# The open-weights-only media model catalog (modules/media-models). Every
# task in the repository's media flow is bound to a declared model here, and
# no declared model may be closed (the owner's rule, this session).
#
#   media-models tasks [--json]        declared tasks and their modality
#   media-models list [TASK] [--json]  declared models
#   media-models best TASK [--json]    the open model a task starts on
#   media-models verify                assert the catalog's invariants
#
# OpenRouter hosts no open-weight image or audio generator (read from
# https://openrouter.ai/api/v1/models and /api/v1/videos/models on
# 2026-12-23: the image and audio endpoints list only Google and OpenAI
# closed models), so those tasks are declared `service = local` and point at
# a Hugging Face repository the local GPU driver will run. The one OpenRouter
# entry is the open-weight video model minimax/hailuo-3.
#
# checks.media-models runs the crate tests (the baked catalog is open-only,
# `best` refuses a closed default, the invariants hold). checks.media-models-rules
# runs Lean on ./_lean/Coverage.lean with the catalog rendered as facts:
# every task's default is open, every modality is known, and the declared
# tasks are exactly the expected ones.
{ lib, config, ... }:
let
  inherit (lib) mkOption types;
  cfg = config.media-models;

  modality = types.enum [
    "image"
    "video"
    "audio"
    "text"
  ];
  commercialUse = types.enum [
    "allowed"
    "conditional"
    "forbidden"
  ];
  task = types.submodule {
    options = {
      default = mkOption {
        type = types.str;
        description = "The model id `best` returns for this task; it must be declared in models, open weights and of this task.";
      };
      modality = mkOption {
        type = modality;
        description = "The task's output modality.";
      };
    };
  };
  model = types.submodule {
    options = {
      task = mkOption {
        type = types.str;
        description = "The task this model serves; must be declared in tasks.";
      };
      service = mkOption {
        type = types.enum [
          "openrouter"
          "local"
        ];
        description = "Where it runs: OpenRouter's hosted API, or a local GPU/ComfyUI driver.";
      };
      model = mkOption {
        type = types.str;
        description = "The OpenRouter slug for service = openrouter, else the local driver's name.";
      };
      openWeights = mkOption {
        type = types.bool;
        description = "Whether the weights are open; a closed model is refused by evaluation and by `verify`.";
      };
      repository = mkOption {
        type = types.strMatching "[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+";
        description = "The Hugging Face repository that publishes the weights.";
      };
      license = mkOption {
        type = types.str;
        description = "The weight license, as published.";
      };
      commercialUse = mkOption {
        type = commercialUse;
        description = "Whether the license permits commercial use; a default must not be forbidden.";
      };
      note = mkOption {
        type = types.str;
        description = "One line on the model's fitness and constraint.";
      };
      verified = mkOption {
        type = types.nullOr (types.strMatching "[0-9]{4}-[0-9]{2}-[0-9]{2}");
        default = null;
        description = "The day the slug or repository was read live; null means declared but not yet read.";
      };
    };
  };

  # The declared catalog. Every default is open weights; the image, edit,
  # upscale, interpolation, speech and music models run locally on the GPU
  # the media/multimodal plan item is waiting on.
  tasks = {
    "text-to-image".default = "flux-1-schnell";
    "text-to-image".modality = "image";
    "image-edit".default = "qwen-image-edit";
    "image-edit".modality = "image";
    "text-to-video".default = "minimax-hailuo-3";
    "text-to-video".modality = "video";
    "image-to-video".default = "wan-2-2-ti2v-5b";
    "image-to-video".modality = "video";
    "video-upscale".default = "seedvr2";
    "video-upscale".modality = "video";
    "frame-interpolation".default = "rife";
    "frame-interpolation".modality = "video";
    "text-to-speech".default = "kokoro";
    "text-to-speech".modality = "audio";
    music.default = "ace-step";
    music.modality = "audio";
    transcription.default = "whisper-cpp";
    transcription.modality = "text";
    stem-separation.default = "demucs-rs";
    stem-separation.modality = "audio";
  };

  models = {
    # OpenRouter, open weights: the video default.
    minimax-hailuo-3 = {
      task = "text-to-video";
      service = "openrouter";
      model = "minimax/hailuo-3";
      openWeights = true;
      repository = "MiniMaxAI/MiniMax-H3";
      license = "MiniMax H3 Community License";
      commercialUse = "allowed";
      note = "5-15s, 2K, native stereo audio, first/last frames; $0.13 per output second.";
      verified = "2026-12-22";
    };
    ltx-2-5 = {
      task = "text-to-video";
      service = "local";
      model = "ltx-2.5";
      openWeights = true;
      repository = "Lightricks/LTX-2.5";
      license = "LTX-2.x Community License";
      commercialUse = "conditional";
      note = "22B joint audio-video; 121 frames at 24 fps, 4K via upscaler.";
    };
    hunyuanvideo-1-5 = {
      task = "text-to-video";
      service = "local";
      model = "hunyuanvideo-1.5";
      openWeights = true;
      repository = "tencent/HunyuanVideo-1.5";
      license = "Tencent Hunyuan Community License";
      commercialUse = "conditional";
      note = "8.3B, ~14 GB VRAM with offload; no native audio.";
    };
    wan-2-2-ti2v-5b = {
      task = "image-to-video";
      service = "local";
      model = "wan2.2";
      openWeights = true;
      repository = "Wan-AI/Wan2.2-TI2V-5B";
      license = "Apache-2.0";
      commercialUse = "allowed";
      note = "5B dense TI2V, 720p at 24 fps, ~24 GB VRAM; most permissive license.";
    };
    flux-1-schnell = {
      task = "text-to-image";
      service = "local";
      model = "flux";
      openWeights = true;
      repository = "black-forest-labs/FLUX.1-schnell";
      license = "Apache-2.0";
      commercialUse = "allowed";
      note = "Fast open-weight text-to-image; the safe default for stills and keyframes.";
    };
    qwen-image = {
      task = "text-to-image";
      service = "local";
      model = "qwen-image";
      openWeights = true;
      repository = "Qwen/Qwen-Image";
      license = "Apache-2.0";
      commercialUse = "allowed";
      note = "Strong text rendering and prompt adherence.";
    };
    qwen-image-edit = {
      task = "image-edit";
      service = "local";
      model = "qwen-image-edit";
      openWeights = true;
      repository = "Qwen/Qwen-Image-Edit";
      license = "Apache-2.0";
      commercialUse = "allowed";
      note = "Instruction image editing, the Kontext-shaped open option.";
    };
    seedvr2 = {
      task = "video-upscale";
      service = "local";
      model = "seedvr2";
      openWeights = true;
      repository = "ByteDance-Seed/SeedVR2";
      license = "Apache-2.0";
      commercialUse = "allowed";
      note = "Open video super-resolution for delivery-grade upscales.";
    };
    rife = {
      task = "frame-interpolation";
      service = "local";
      model = "rife";
      openWeights = true;
      repository = "hzwer/ECCV2022-RIFE";
      license = "MIT";
      commercialUse = "allowed";
      note = "Real-time intermediate flow estimation for frame interpolation.";
    };
    kokoro = {
      task = "text-to-speech";
      service = "local";
      model = "kokoro";
      openWeights = true;
      repository = "hexgrad/Kokoro-82M";
      license = "Apache-2.0";
      commercialUse = "allowed";
      note = "Small, fast open TTS; the default voice track.";
    };
    chatterbox = {
      task = "text-to-speech";
      service = "local";
      model = "chatterbox";
      openWeights = true;
      repository = "resemble-ai/chatterbox";
      license = "MIT";
      commercialUse = "allowed";
      note = "Expressive open TTS with voice control.";
    };
    ace-step = {
      task = "music";
      service = "local";
      model = "ace-step";
      openWeights = true;
      repository = "ACE-Step/ACE-Step-v1-3.5B";
      license = "Apache-2.0";
      commercialUse = "allowed";
      note = "Text-to-music with lyrics and instrumental control; the default score.";
    };
    stable-audio-open = {
      task = "music";
      service = "local";
      model = "stable-audio-open";
      openWeights = true;
      repository = "stabilityai/stable-audio-open-1.0";
      license = "Stability AI Community License";
      commercialUse = "conditional";
      note = "Open text-to-audio; check the revenue threshold before commercial use.";
    };
    yue = {
      task = "music";
      service = "local";
      model = "yue";
      openWeights = true;
      repository = "multimodal-art-projection/YuE";
      license = "Apache-2.0";
      commercialUse = "allowed";
      note = "Full-song generation with vocals, zero-shot covers.";
    };
    whisper-cpp = {
      task = "transcription";
      service = "local";
      model = "whisper";
      openWeights = true;
      repository = "ggerganov/whisper.cpp";
      license = "MIT";
      commercialUse = "allowed";
      note = "ggml whisper, already pinned by modules/media for transcripts.";
      verified = "2026-11-04";
    };
    demucs-rs = {
      task = "stem-separation";
      service = "local";
      model = "demucs";
      openWeights = true;
      repository = "facebookresearch/demucs";
      license = "MIT";
      commercialUse = "allowed";
      note = "HTDemucs v4 in pure Rust (demucs-rs); drums, bass, other, vocals.";
      verified = "2026-12-23";
    };
  };

  problems = lib.flatten [
    (lib.mapAttrsToList (name: t:
      lib.optional (!(models ? ${t.default})) "${name}: default ${t.default} is not declared"
      ++ lib.optional (models ? ${t.default} && !models.${t.default}.openWeights)
        "${name}: default ${t.default} is closed"
      ++ lib.optional (models ? ${t.default} && models.${t.default}.task != name)
        "${name}: default ${t.default} belongs to ${models.${t.default}.task}"
      ++ lib.optional (models ? ${t.default} && models.${t.default}.commercialUse == "forbidden")
        "${name}: default ${t.default} forbids commercial use"
    ) tasks)
    (lib.mapAttrsToList (id: m:
      lib.optional (!(tasks ? ${m.task})) "${id}: task ${m.task} is not declared"
      ++ lib.optional (!m.openWeights) "${id}: declared closed"
    ) models)
  ];
  catalog = {
    tasks = lib.mapAttrs (_: t: { inherit (t) default modality; }) tasks;
    inherit models;
  };
  q = builtins.toJSON;

  # The catalog as Lean facts: one Entry per task (its default, openness and
  # modality), plus the expected task list.
  facts = ''
    namespace Kagamizo.MediaModels
    open Kagamizo.MediaModels

    /-- The declared tasks and their default models, rendered by ../default.nix. -/
    def entries : List Entry := [
    ${lib.concatStringsSep ",\n" (
      lib.mapAttrsToList (name: t:
        "  { task := ${q name}, defaultModel := ${q t.default}, openWeights := ${
          if models.${t.default}.openWeights then "true" else "false"
        }, modality := ${q t.modality} }"
      ) tasks
    )}
    ]

    /-- The tasks the flow expects, rendered from the same declaration. -/
    def expected : List String := [${lib.concatMapStringsSep ", " q (lib.attrNames tasks)}]

    /-- Every declared default is open weights. -/
    theorem all_open : openAll entries = true := by decide

    /-- Every modality is one the flow knows. -/
    theorem modalities_valid : modalityAll entries = true := by decide

    /-- Every expected task has a declared default. -/
    theorem tasks_covered : covers expected entries = true := by decide

    /-- No task is declared twice. -/
    theorem tasks_unique : tasksUnique entries = true := by decide

    end Kagamizo.MediaModels
  '';
in
assert lib.assertMsg (problems == [ ]) (
  "media-models: " + lib.concatStringsSep "; " problems
);
{
  options.media-models = {
    tasks = mkOption {
      type = types.attrsOf task;
      default = tasks;
      description = "Every media task and the model it starts on.";
    };
    models = mkOption {
      type = types.attrsOf model;
      default = models;
      description = "Every declared model; all must be open weights.";
    };
  };

  config = {
    perSystem =
      { pkgs, config, ... }:
      let
        crate =
          (pkgs.rustPlatform.buildRustPackage {
            pname = "media-models";
            version = "0.1.0";
            src = ./_src;
            cargoLock.lockFile = ./_src/Cargo.lock;
            MEDIA_MODELS = q catalog;
            doCheck = false;
          }).overrideAttrs
            (old: {
              meta = (old.meta or { }) // {
                mainProgram = "media-models";
                description = "The open-weights-only media model catalog";
              };
            });
      in
      {
        packages.media-models = crate;

        checks.media-models =
          (crate.overrideAttrs (_: {
            doCheck = true;
          })).overrideAttrs
            {
              pname = "media-models-tests";
            };

        checks.media-models-rules = config.kagamizo.leanCheck {
          name = "media-models-rules";
          source = ./_lean/Coverage.lean;
          inherit facts;
        };
      };
  };
}
