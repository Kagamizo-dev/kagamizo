# YouTube (and any declared source host) as a typed media provider through
# the pinned `yt-dlp`, the bridge from the web into the repository's edit and
# pipeline tools (modules/media-edit, modules/media-pipeline, modules/media).
#
#   media-yt providers [--json]      declared providers and their hosts
#   media-yt info URL [--json]       one video/playlist's typed metadata
#   media-yt formats URL [--json]    every format yt-dlp reports
#   media-yt download URL [--out DIR] [--quality Q] [--audio-only]
#                                    save media into the pipeline's media pool
#   media-yt ingest URL --pool DIR [--audio-only] [--write-info-json]
#                                    download media + sidecars and record them
#                                    in DIR/media-pool.json with a rights record
#   media-yt url URL [--quality Q]   direct media URL(s) for ffmpeg/mpv
#
# `ingest` writes the `media-pool/v1` document the audio, edit, pipeline and
# stream tools read. Each entry carries a rights record (license, permitted
# uses, whether commercial use or redistribution are allowed); media-yt.defaultRights
# is the profile applied when no flag overrides it, and the rights rule is
# proved in ./_lean/Pool.lean. Nothing copyrighted is committed: the pool and
# its media live under a gitignored `out/`.
#
# The provider boundary is checked before any network call: a URL's host is
# accepted only when it matches a host declared here (exact, or `*.suffix`
# for a proper subdomain), and Lean proves the gate's witnesses
# (./_lean/Provider.lean). yt-dlp is upstream, pinned by Nix and invoked as a
# subprocess with arguments, never through a shell; no cookie, password or
# account is read. `checks.media-yt` runs the crate's parser and host tests
# over a metadata fixture captured from yt-dlp 2026.12.12; it spends no
# network and downloads no media.
#
# Gaps, plainly: live YouTube behavior can change upstream faster than a Nix
# pin (yt-dlp is updated in nixpkgs); playlists are passed through when asked
# but the typed Info describes one entry; no upload/account action is declared,
# which is deliberate — this provider only reads public media.
{ lib, config, ... }:
let
  inherit (lib) mkOption types;
  cfg = config.media-yt;

  domain = types.strMatching "(\\*\\.)?([a-z0-9]([a-z0-9-]*[a-z0-9])?\\.)+[a-z]{2,}";

  provider = types.submodule {
    options = {
      hosts = mkOption {
        type = types.nonEmptyListOf domain;
        description = "Hosts this provider may contact; exact or *.suffix.";
      };
    };
  };
in
{
  options.media-yt = {
    outDir = mkOption {
      type = types.str;
      default = "out";
      description = "Where downloads land unless --out or MEDIA_OUT_DIR says otherwise.";
    };
    poolDir = mkOption {
      type = types.str;
      default = "out/pool";
      description = "Where `media-yt ingest` writes media-pool.json and its media, unless --pool or MEDIA_YT_POOL_DIR says otherwise.";
    };
    defaultRights = mkOption {
      type = types.submodule {
        options = {
          license = mkOption {
            type = types.enum [
              "all-rights-reserved"
              "public-domain"
              "cc0"
              "cc-by"
              "cc-by-sa"
              "cc-by-nc"
              "cc-by-nc-sa"
              "unknown"
            ];
            description = "The source's license as published. A NonCommercial license forbids commercial use by construction.";
          };
          rightsHolder = mkOption {
            type = types.nullOr types.str;
            default = null;
            description = "Who holds the rights, when known.";
          };
          termsUrl = mkOption {
            type = types.nullOr types.str;
            default = null;
            description = "A page stating the terms, when known.";
          };
          allowedUses = mkOption {
            type = types.listOf (
              types.enum [
                "analysis"
                "personal-derivative"
                "commercial"
                "redistribution"
              ]
            );
            default = [
              "analysis"
              "personal-derivative"
            ];
            description = "What the source may be used for. The two booleans below must agree with this list.";
          };
          commercialAllowed = mkOption {
            type = types.bool;
            default = false;
            description = "Whether a commercial use is permitted; must match whether allowedUses contains commercial.";
          };
          redistributionAllowed = mkOption {
            type = types.bool;
            default = false;
            description = "Whether redistributing the media or a derivative is permitted.";
          };
          attribution = mkOption {
            type = types.nullOr types.str;
            default = null;
            description = "A required attribution string, when the license asks for one.";
          };
          notes = mkOption {
            type = types.nullOr types.str;
            default = null;
            description = "Why this profile; recorded beside the entry.";
          };
        };
      };
      default = {
        # The safe default: an ordinary published recording, readable for
        # analysis and for private derivative work, never sold or reshared.
        license = "all-rights-reserved";
        allowedUses = [
          "analysis"
          "personal-derivative"
        ];
        commercialAllowed = false;
        redistributionAllowed = false;
        notes = "Default profile: a published recording kept private (the repository is public, so the media is never committed).";
      };
      description = "The rights profile `ingest` applies when no flag overrides it (media-yt ingest --license/--use/--commercial/--redistribute).";
    };
    defaultProvider = mkOption {
      type = types.enum [ "youtube" ];
      default = "youtube";
      description = "The provider documented as default; URLs are auto-matched to their provider.";
    };
    defaultQuality = mkOption {
      type = types.enum [
        "best"
        "1080p"
        "720p"
        "480p"
        "audio"
      ];
      default = "1080p";
      description = "The cap a download starts at when --quality is not given.";
    };
    providers = mkOption {
      type = types.attrsOf provider;
      default = {
        youtube = {
          hosts = [
            "youtube.com"
            "*.youtube.com"
            "youtu.be"
            "youtube-nocookie.com"
            "*.youtube-nocookie.com"
            "*.googlevideo.com"
            "*.ytimg.com"
            "*.ggpht.com"
            "*.googleusercontent.com"
            "youtubei.googleapis.com"
          ];
        };
      };
      description = "Declared media providers and their host allowlist.";
    };
  };

  config.perSystem =
    { pkgs, config, ... }:
    let
      crate =
        (pkgs.rustPlatform.buildRustPackage {
          pname = "media-yt";
          version = "0.1.0";
          src = ./_src;
          cargoLock.lockFile = ./_src/Cargo.lock;
          YT_DLP = lib.getExe pkgs.yt-dlp;
          FFMPEG = lib.getExe' pkgs.ffmpeg "ffmpeg";
          # The declared providers and defaults, baked in so the binary and
          # the module cannot disagree.
          MEDIA_YT_PROVIDERS = builtins.toJSON cfg.providers;
          MEDIA_YT_DEFAULT_PROVIDER = cfg.defaultProvider;
          MEDIA_YT_DEFAULT_QUALITY = cfg.defaultQuality;
          MEDIA_YT_OUT_DIR = cfg.outDir;
          MEDIA_YT_POOL_DIR = cfg.poolDir;
          MEDIA_YT_DEFAULT_RIGHTS = builtins.toJSON cfg.defaultRights;
          # The tests are checks.media-yt.
          doCheck = false;
        }).overrideAttrs
          (old: {
            meta = (old.meta or { }) // {
              mainProgram = "media-yt";
              description = "YouTube as a typed provider through pinned yt-dlp";
            };
          });
    in
    {
      packages.media-yt = crate;

      checks.media-yt =
        (crate.overrideAttrs (_: {
          doCheck = true;
        })).overrideAttrs
          {
            pname = "media-yt-tests";
          };

      # The host gate (Provider.lean) and the pool's rights rule (Pool.lean),
      # compiled together: both are namespace Kagamizo.MediaYt.
      checks.media-yt-rules = config.kagamizo.leanCheck {
        name = "media-yt-rules";
        source = ./_lean/Provider.lean;
        facts = builtins.readFile ./_lean/Pool.lean;
      };
    };
}
