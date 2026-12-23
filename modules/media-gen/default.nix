# Generative media: OpenRouter's image, video and audio endpoints as one typed
# tool, and the MCP server an agent calls it through.
#
#   media-gen mcp                      the server (stdio JSON-RPC)
#   media-gen image <prompt>           POST /api/v1/images — one response
#   media-gen audio <prompt>           POST /chat/completions — SSE only
#   media-gen video <prompt>           POST /api/v1/videos — a job
#   media-gen poll  <job_id>           GET  /api/v1/videos/{id}
#   media-gen mux   <video> <audio>    ffmpeg: the two combined
#   media-gen models [kind]            the catalog, no tokens spent
#
# The three kinds do not share a shape — one response, a job, a stream — which
# is the whole reason the module exists: a harness can hold at most one of them
# natively, and this holds all three. Every type in ./_src/src/lib.rs comes from
# a response captured from the API and kept in ./_src/fixtures/; a field that
# moves upstream fails `checks.media-gen`, so no shape here is a guess.
#
# Transport is curl, pinned below and baked into the binary (CURL, FFMPEG,
# FFPROBE, MPV), the way ../media bakes in the ffmpeg it runs. The key is
# $OPENROUTER_API_KEY, else the one `pi /login` stored
# (~/.pi/agent/auth.json); nothing is read from a terminal.
#
# Gaps, plainly:
#   - The default video model is now OpenRouter's current best open-weights
#     video model, MiniMax H3 (`minimax/hailuo-3`), instead of the Gemini Omni
#     endpoints that answered `HTTP 400: Storage is off for this project`.
#     The async submit/poll path is the same one the OpenRouter Video API
#     documents; it has not been smoke-tested live here because a submission
#     spends credit, so `submit_video` still keeps a permissive job shape.
#   - `animate` (keyframes plus minterpolate) is not ported from the prototype:
#     it is a loop over `image` plus one ffmpeg call, and belongs in the
#     pipeline that wants it, not here.
{ lib, config, ... }:
let
  inherit (lib) mkOption types;
  cfg = config.media-gen;
in
{
  options.media-gen = {
    defaultImage = mkOption {
      type = types.str;
      default = "google/gemini-nano-banana-3";
      description = "The image model `media-gen image` starts on.";
    };
    defaultAudio = mkOption {
      type = types.str;
      default = "google/lyria-3-clip-preview";
      description = "The audio model `media-gen audio` starts on.";
    };
    defaultVideo = mkOption {
      type = types.str;
      default = "minimax/hailuo-3";
      description = "The video model `media-gen video` submits to (OpenRouter's current best open-weights video model, MiniMax H3).";
    };
    outDir = mkOption {
      type = types.str;
      default = "out";
      description = "Where generated files land, unless MEDIA_OUT_DIR says otherwise.";
    };

    # The capture settings a preset names, typed so a wrong value fails
    # evaluation and names the field. The words are the same ones the CLI and the
    # MCP tool accept (../_src/src/capture.rs parses all three the same way).
    presets = mkOption {
      type = types.attrsOf (
        types.submodule {
          options = {
            resolution = mkOption {
              type = types.enum [
                "720p"
                "1080p"
                "2.7k"
                "4k"
                "vertical"
                "4k-portrait"
              ];
              description = "Frame size.";
            };
            fps = mkOption {
              type = types.enum [
                "24"
                "25"
                "30"
                "48"
                "60"
                "120"
              ];
              description = "Frame rate. It sets the frame count, never the length.";
            };
            durationSeconds = mkOption {
              type = types.ints.between 1 120;
              description = "Clip length, which the tool hits exactly by holding or trimming.";
            };
            motion = mkOption {
              type = types.enum [
                "smooth"
                "blend"
                "hold"
              ];
              default = "smooth";
              description = "How the frames between keyframes are made.";
            };
            style = mkOption {
              type = types.enum [
                "stylized"
                "photoreal"
              ];
              default = "stylized";
              description = "The content style: stylized needs far fewer keyframes than photoreal, which decides the price.";
            };
            quality = mkOption {
              type = types.enum [
                "draft"
                "standard"
                "high"
                "master"
              ];
              default = "standard";
              description = "Encode quality.";
            };
          };
        }
      );
      default = {
        web = {
          resolution = "1080p";
          fps = "30";
          durationSeconds = 8;
        };
        cinematic = {
          resolution = "4k";
          fps = "24";
          durationSeconds = 15;
          quality = "master";
        };
        reel = {
          resolution = "vertical";
          fps = "30";
          durationSeconds = 15;
          quality = "high";
        };
        timelapse = {
          resolution = "4k";
          fps = "24";
          durationSeconds = 10;
          motion = "hold";
        };
        slowmo = {
          resolution = "2.7k";
          fps = "120";
          durationSeconds = 6;
          quality = "high";
        };
      };
      description = "Named capture presets, rendered into the binary.";
    };
  };

  config.perSystem =
    { pkgs, ... }:
    let
      # The declared defaults, baked in so the binary and this module agree.
      # No wrapper: the crate's own binary is the package, so nothing here is
      # shell inside Nix (checks.languages holds every module to that).
      crate =
        (pkgs.rustPlatform.buildRustPackage {
          pname = "media-gen";
          version = "0.1.0";
          src = ./_src;
          cargoLock.lockFile = ./_src/Cargo.lock;
          CURL = lib.getExe pkgs.curl;
          FFMPEG = lib.getExe' pkgs.ffmpeg "ffmpeg";
          FFPROBE = lib.getExe' pkgs.ffmpeg "ffprobe";
          MPV = lib.getExe pkgs.mpv;
          MEDIA_GEN_DEFAULT_IMAGE = cfg.defaultImage;
          MEDIA_GEN_DEFAULT_AUDIO = cfg.defaultAudio;
          MEDIA_GEN_DEFAULT_VIDEO = cfg.defaultVideo;
          # The presets as data: declared here, parsed by capture.rs.
          MEDIA_GEN_PRESETS = builtins.toJSON cfg.presets;
          MEDIA_GEN_OUT_DIR = cfg.outDir;
          # The tests are checks.media-gen.
          doCheck = false;
        }).overrideAttrs
          (old: {
            meta = (old.meta or { }) // {
              mainProgram = "media-gen";
              description = "Generative media through OpenRouter, and its MCP server";
            };
          });
    in
    {
      packages.media-gen = crate;

      # The crate's tests: every fixture parses into its type with
      # `deny_unknown_fields`, the SSE frames split the way the stream does, and
      # base64 survives a round trip. They spend no tokens.
      checks.media-gen =
        (crate.overrideAttrs (_: {
          doCheck = true;
        })).overrideAttrs
          {
            pname = "media-gen-tests";
          };
    };
}
