# A CapCut-shaped, non-destructive timeline editor as a typed CLI and Nix
# module (modules/media-edit): project JSON, tracks, clips, trims, splits,
# speed, colour filters, overlays, text, audio mixing and an ffmpeg renderer.
#
#   media-edit init FILM.json --width 1920 --height 1080 --fps 30 --duration 10s
#   media-edit add-video FILM.json --track v1 --source clip.mp4 --at 0s --duration 4s
#   media-edit add-audio FILM.json --track a1 --source music.mp3 --at 0s --duration 10s
#   media-edit add-text  FILM.json --track t1 --text "Title" --at 1s --duration 3s
#   media-edit trim|move|speed|split|remove ...
#   media-edit inspect FILM.json [--json]
#   media-edit render FILM.json --out out/film.mp4 [--quality draft|standard|high]
#
# The project file is the source of truth and is edited in place; rendering
# never mutates it. The renderer builds one ffmpeg filter_complex_script from
# the typed model, composites video tracks in declared order (first video
# track is the base), mixes every video/audio clip's audio, draws text clips
# with the pinned DejaVu font, and encodes H.264/AAC. The crate's tests render
# a synthetic multi-track project and probe the result; no network is used.
#
# Gaps, plainly: keyframed transforms/effects, masks, chroma key, speed ramps,
# auto-captions, and the drag/drop GUI of CapCut are not modelled yet; this is
# the non-destructive edit/render core behind that workflow.
{ lib, config, ... }:
let
  inherit (lib) mkOption types;
  cfg = config.media-edit;
in
{
  options.media-edit = {
    outDir = mkOption {
      type = types.str;
      default = "out";
      description = "Where renders land unless --out or MEDIA_OUT_DIR says otherwise.";
    };
    defaultQuality = mkOption {
      type = types.enum [
        "draft"
        "standard"
        "high"
      ];
      default = "standard";
      description = "The default x264 quality tier for `media-edit render`.";
    };
  };

  config.perSystem =
    { pkgs, ... }:
    let
      crate =
        (pkgs.rustPlatform.buildRustPackage {
          pname = "media-edit";
          version = "0.1.0";
          src = ./_src;
          cargoLock.lockFile = ./_src/Cargo.lock;
          FFMPEG = lib.getExe' pkgs.ffmpeg "ffmpeg";
          FFPROBE = lib.getExe' pkgs.ffmpeg "ffprobe";
          DEJAVU = "${pkgs.dejavu_fonts}/share/fonts/truetype/DejaVuSans-Bold.ttf";
          XDG_OPEN = lib.getExe' pkgs.xdg-utils "xdg-open";
          MEDIA_EDIT_OUT_DIR = cfg.outDir;
          MEDIA_EDIT_DEFAULT_QUALITY = cfg.defaultQuality;
          # The tests are checks.media-edit.
          doCheck = false;
        }).overrideAttrs
          (old: {
            meta = (old.meta or { }) // {
              mainProgram = "media-edit";
              description = "CapCut-shaped non-destructive timeline editor and ffmpeg renderer";
            };
          });
    in
    {
      packages.media-edit = crate;
      checks.media-edit =
        (crate.overrideAttrs (_: {
          doCheck = true;
        })).overrideAttrs
          {
            pname = "media-edit-tests";
          };
    };
}
