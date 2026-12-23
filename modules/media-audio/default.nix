# Open-source audio analysis, stem separation and edits for the media pool
# (modules/media-audio). Everything it runs is open source and pinned by Nix:
#
#   media-audio analyze MANIFEST --id ID [--out DIR] [--json]
#       probe, loudness, tempo, onsets, key, fingerprint, spectrogram and
#       waveform; writes DIR/<id>/analysis.json and two images
#   media-audio stems MANIFEST --id ID [--model M] [--stems a,b] [--out DIR]
#       separate the entry into stems with the pinned demucs-rs (HTDemucs v4)
#   media-audio edit MANIFEST --id ID --out FILE
#       [--section START-END] [--tempo X] [--pitch N] [--gain DB]
#       trim, time-stretch, pitch-shift and/or change gain
#   media-audio show MANIFEST --id ID [--json]
#   media-audio models
#
# The manifest is the media-pool/v1 document media-yt writes. Every run is
# held to the entry's rights: `analysis` for analyze, `personal-derivative`
# for stems and edits; a derived file's rights are the source's narrowed, and
# ./_lean/Rights.lean proves the narrowing cannot add a use. No closed model
# is used: the separators are demucs-rs (Apache-2.0, HTDemucs v4 weights) and
# the analyzers are aubio, keyfinder, chromaprint, rubberband and ffmpeg.
#
# Gaps, plainly: the analyzers' outputs are facts about a recording, not the
# recording, so only analysis.json and the images are kept; the media and the
# stems stay under a gitignored out/. demucs-rs downloads its weights from
# Hugging Face on first use and runs on Vulkan (the Yoga's Intel iGPU) or a
# software fallback; the automated check never runs it, because a model
# download is not a build gate.
{ lib, config, ... }:
let
  inherit (lib) mkOption types;
  cfg = config.media-audio;
in
{
  options.media-audio = {
    outDir = mkOption {
      type = types.str;
      default = "out";
      description = "Where analysis documents, images and stems land unless --out or MEDIA_OUT_DIR says otherwise.";
    };
    defaultStemModel = mkOption {
      type = types.enum [
        "htdemucs"
        "htdemucs_6s"
        "htdemucs_ft"
      ];
      default = "htdemucs";
      description = "The demucs-rs model a separation starts on: balanced, six-stem, or fine-tuned.";
    };
  };

  config.perSystem =
    { pkgs, config, ... }:
    let
      crate =
        (pkgs.rustPlatform.buildRustPackage {
          pname = "media-audio";
          version = "0.1.0";
          src = ./_src;
          cargoLock.lockFile = ./_src/Cargo.lock;
          # The pinned open tools, baked in so the binary and this module
          # cannot disagree.
          FFMPEG = lib.getExe' pkgs.ffmpeg "ffmpeg";
          FFPROBE = lib.getExe' pkgs.ffmpeg "ffprobe";
          AUBIOTRACK = lib.getExe' pkgs.aubio "aubiotrack";
          AUBIOONSET = lib.getExe' pkgs.aubio "aubioonset";
          KEYFINDER = lib.getExe' pkgs.keyfinder-cli "keyfinder-cli";
          FPCALC = lib.getExe' pkgs.chromaprint "fpcalc";
          DEMUCS = lib.getExe' pkgs.demucs-rs "demucs";
          RUBBERBAND = lib.getExe' pkgs.rubberband "rubberband";
          SOX = lib.getExe' pkgs.sox "sox";
          MEDIA_AUDIO_OUT_DIR = cfg.outDir;
          MEDIA_AUDIO_DEFAULT_STEM_MODEL = cfg.defaultStemModel;
          # The tests are checks.media-audio.
          doCheck = false;
        }).overrideAttrs
          (old: {
            meta = (old.meta or { }) // {
              mainProgram = "media-audio";
              description = "Open-source audio analysis, demucs-rs stems and ffmpeg/rubberband edits over the media pool";
            };
          });
    in
    {
      packages.media-audio = crate;

      # The crate's tests: the pool reader and the rights gate, the ffmpeg
      # parsers, the argument builders, and an analyze over a synthetic tone
      # with the pinned ffmpeg. No model download and no network.
      checks.media-audio =
        (crate.overrideAttrs (_: {
          doCheck = true;
        })).overrideAttrs
          {
            pname = "media-audio-tests";
          };

      # The derived-rights rule, checked by Lean.
      checks.media-audio-rules = config.kagamizo.leanCheck {
        name = "media-audio-rules";
        source = ./_lean/Rights.lean;
        facts = "";
      };
    };
}
