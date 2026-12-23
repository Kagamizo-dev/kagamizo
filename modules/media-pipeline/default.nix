# The open-weight video pipeline: a typed bridge between a shot brief and the
# local engines that approximate Kling 4.5's draft -> final -> audio -> assemble
# flow. The host has no GPU yet (modules/plan item media/multimodal waits on the
# owner's GPU decision), so this module plans and simulates the control flow;
# the real local driver is a declared Gap in its paper.
#
#   media-pipeline engines [--json]        declared open engines and limits
#   media-pipeline plan BRIEF.json [--engine ID] [--out PLAN.json]
#   media-pipeline validate PLAN.json      check the plan's invariants
#   media-pipeline simulate PLAN.json [--out DIR]
#                                          run the plan with synthetic clips
#                                          through ffmpeg, proving the assembly
#   media-pipeline brief-example > BRIEF.json
#
# A brief is one film: target width/height/fps/resolution, total duration and
# ordered shots (prompt, seconds, optional dialogue/sound). The planner picks
# one declared engine, splits any shot longer than the engine's segment cap
# into contiguous segments (the Rust and Lean rules are the same greedy split),
# emits a draft step and a locked final step per segment when the engine has a
# draft tier, marks native audio on the final render when the brief needs it,
# and appends one assemble step over the final renders in order.
#
# Gaps, plainly:
#   - No real local engine driver is wired: LTX-2.5 / MiniMax-H3 / HunyuanVideo
#     1.5 / Wan 2.2 need a GPU and weights. `simulate` exercises the control
#     flow and ffmpeg assembly with synthetic clips; it is not model inference.
#   - Chunking is not yet a substitute for a 45-second single take: every
#     segment boundary loses some motion continuity even with last-frame carry.
#   - Only native-audio engines are accepted when a shot has dialogue or sound;
#     LongCat-Video-Avatar is declared as an audio-conditioned engine but a
#     separate audio-generation + lip-sync stage is not wired yet.
{ lib, config, ... }:
let
  inherit (lib) mkOption types;
  cfg = config.media-pipeline;

  resolution = types.enum [
    "480p"
    "720p"
    "768p"
    "1080p"
    "2k"
    "4k"
  ];

  audioMode = types.enum [
    "native"
    "conditioned"
    "none"
  ];

  engine = types.submodule {
    options = {
      service = mkOption {
        type = types.enum [
          "openrouter"
          "local"
        ];
        default = "local";
        description = "Where the engine is served: OpenRouter's hosted Video API, or a local ComfyUI/GPU harness.";
      };
      model = mkOption {
        type = types.str;
        description = "The OpenRouter model slug for service = openrouter, else the Hugging Face repository id.";
      };
      repository = mkOption {
        type = types.strMatching "[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+";
        description = "The Hugging Face repository that publishes the weights or task card.";
      };
      license = mkOption {
        type = types.str;
        description = "The repository's weight license name, as published.";
      };
      minSeconds = mkOption {
        type = types.ints.positive;
        default = 1;
        description = "The shortest segment this module will ask the engine for.";
      };
      maxSeconds = mkOption {
        type = types.ints.positive;
        description = "The longest segment this module will ask the engine for.";
      };
      defaultSeconds = mkOption {
        type = types.ints.positive;
        description = "The usual segment length when a shot fits; must not exceed maxSeconds.";
      };
      pricePerSecondUsd = mkOption {
        type = types.nullOr types.number;
        default = null;
        description = "Published pay-as-you-go price per output second when service = openrouter; null for local.";
      };
      referenceImagePriceUsd = mkOption {
        type = types.nullOr types.number;
        default = null;
        description = "Published price per reference image when the OpenRouter listing has one; null when unused.";
      };
      resolutions = mkOption {
        type = types.nonEmptyListOf resolution;
        description = "Resolutions the engine is declared to produce, ascending by rank.";
      };
      audio = mkOption {
        type = audioMode;
        description = "native: generates synchronized audio; conditioned: needs an input track; none: silent.";
      };
      draft = mkOption {
        type = types.bool;
        description = "Whether the engine has a cheaper lower-resolution draft tier.";
      };
      note = mkOption {
        type = types.str;
        description = "One line on the engine's practical constraint or provenance.";
      };
    };
  };
in
{
  options.media-pipeline = {
    defaultEngine = mkOption {
      type = types.str;
      default = "minimax-h3-openrouter";
      description = "The engine a plan starts on when --engine is not given: OpenRouter's current best open-weights video model.";
    };
    maxDurationSeconds = mkOption {
      type = types.ints.between 1 600;
      default = 120;
      description = "The longest film a brief may ask for; Kling 4.5's 45 s is below this.";
    };
    outDir = mkOption {
      type = types.str;
      default = "out";
      description = "Where generated files land unless MEDIA_OUT_DIR or --out says otherwise.";
    };
    # The declared open-weight engines, pinned from their Hugging Face cards on
    # 2026-12-22. maxSeconds is this module's conservative segment cap, not a
    # claim that the model cannot run longer; the notes say where the cap came
    # from. Resolutions are only the ones the open local checkpoint can make
    # without a closed module (for example MiniMax-H3's 2K regeneration module
    # is not in the open release).
    engines = mkOption {
      type = types.attrsOf engine;
      default = {
        "minimax-h3-openrouter" = {
          service = "openrouter";
          model = "minimax/hailuo-3";
          repository = "MiniMaxAI/MiniMax-H3";
          license = "MiniMax H3 Community License";
          minSeconds = 5;
          maxSeconds = 15;
          defaultSeconds = 10;
          resolutions = [ "2k" ];
          audio = "native";
          draft = false;
          pricePerSecondUsd = 0.13;
          referenceImagePriceUsd = 0.04;
          note = "OpenRouter's current best open-weights video model: 5-15s, 2K, native stereo audio; list price $0.13/s and $0.04/reference image (captured 2026-12-22); async /api/v1/videos jobs on the hosted harness.";
        };
        "ltx-2.5" = {
          service = "local";
          model = "Lightricks/LTX-2.5";
          repository = "Lightricks/LTX-2.5";
          license = "LTX-2.x Community License";
          minSeconds = 1;
          maxSeconds = 5;
          defaultSeconds = 5;
          resolutions = [
            "480p"
            "720p"
            "1080p"
            "4k"
          ];
          audio = "native";
          draft = true;
          note = "22B joint audio-video model; 121 frames at 24fps is ~5.04s, 4K via spatial upscaler; gated download; local ComfyUI/LTX-2 harness.";
        };
        "minimax-h3" = {
          service = "local";
          model = "MiniMaxAI/MiniMax-H3";
          repository = "MiniMaxAI/MiniMax-H3";
          license = "MiniMax H3 Community License";
          minSeconds = 4;
          maxSeconds = 15;
          defaultSeconds = 10;
          resolutions = [ "768p" ];
          audio = "native";
          draft = false;
          note = "33B dense omni transformer; 4-15s with 32 kHz stereo; local base is 768p, 2K needs a separate upscale; ComfyUI native templates available.";
        };
        "hunyuanvideo-1.5" = {
          service = "local";
          model = "tencent/HunyuanVideo-1.5";
          repository = "tencent/HunyuanVideo-1.5";
          license = "Tencent Hunyuan Community License";
          minSeconds = 1;
          maxSeconds = 5;
          defaultSeconds = 5;
          resolutions = [
            "480p"
            "720p"
            "1080p"
          ];
          audio = "none";
          draft = true;
          note = "8.3B lightweight model, ~14 GB VRAM with offload; 480p/720p plus a few-step 1080p super-resolution; no native audio.";
        };
        "wan-2.2-ti2v-5b" = {
          service = "local";
          model = "Wan-AI/Wan2.2-TI2V-5B";
          repository = "Wan-AI/Wan2.2-TI2V-5B";
          license = "Apache-2.0";
          minSeconds = 1;
          maxSeconds = 5;
          defaultSeconds = 5;
          resolutions = [
            "480p"
            "720p"
          ];
          audio = "none";
          draft = false;
          note = "5B dense TI2V, 720p@24fps, ~24 GB VRAM on a single RTX 4090; most permissive license and largest LoRA ecosystem.";
        };
        "longcat-avatar-1.6" = {
          service = "local";
          model = "meituan-longcat/LongCat-Video-Avatar-1.6";
          repository = "meituan-longcat/LongCat-Video-Avatar-1.6";
          license = "MIT";
          minSeconds = 1;
          maxSeconds = 15;
          defaultSeconds = 10;
          resolutions = [ "720p" ];
          audio = "conditioned";
          draft = false;
          note = "Audio-driven human/lip-sync continuation; requires an input voice track, so it is not a text-to-audio-video engine by itself.";
        };
      };
      description = "Open-weight video engines, their caps, resolutions, audio mode and license.";
    };
  };

  config.perSystem =
    { pkgs, config, ... }:
    let
      # The crate's own binary is the package: no wrapper, so nothing here is
      # shell inside Nix (checks.languages holds every module to that).
      crate =
        (pkgs.rustPlatform.buildRustPackage {
          pname = "media-pipeline";
          version = "0.1.0";
          src = ./_src;
          cargoLock.lockFile = ./_src/Cargo.lock;
          FFMPEG = lib.getExe' pkgs.ffmpeg "ffmpeg";
          FFPROBE = lib.getExe' pkgs.ffmpeg "ffprobe";
          CURL = lib.getExe pkgs.curl;
          # The declared engines and limits, baked in so the binary and this
          # module agree.
          MEDIA_PIPELINE_ENGINES = builtins.toJSON cfg.engines;
          MEDIA_PIPELINE_DEFAULT_ENGINE = cfg.defaultEngine;
          MEDIA_PIPELINE_MAX_SECONDS = toString cfg.maxDurationSeconds;
          MEDIA_PIPELINE_OUT_DIR = cfg.outDir;
          # The tests are checks.media-pipeline.
          doCheck = false;
        }).overrideAttrs
          (old: {
            meta = (old.meta or { }) // {
              mainProgram = "media-pipeline";
              description = "Open-weight video pipeline: shot plan, chunked draft/final stages, audio and assembly";
            };
          });
    in
    {
      packages.media-pipeline = crate;

      # The crate's tests: the splitter mirrors Lean's cases, the 45s brief and
      # the 768p H3 brief plan and validate, a tampered plan is refused, and a
      # synthetic two-segment film simulates through ffmpeg. No network and no
      # model weights are touched.
      checks.media-pipeline =
        (crate.overrideAttrs (_: {
          doCheck = true;
        })).overrideAttrs
          {
            pname = "media-pipeline-tests";
          };

      # The splitter rule and its guarantees, checked by Lean.
      checks.media-pipeline-rules = config.kagamizo.leanCheck {
        name = "media-pipeline-rules";
        source = ./_lean/Pipeline.lean;
        facts = "";
      };
    };
}
