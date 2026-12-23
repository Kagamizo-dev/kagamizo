# The DJI drone card as a declared import: the included files on the card
# (by extension: MP4 video, JPG photos, the MISC thumbnails and database;
# never the LRF proxies) are copied to the Desktop, held to their source
# SHA-256, written as manifest.json, and synced by rclone to Proton Drive
# (drive.path) and the private R2 bucket mirazo-media (r2.bucket/r2.prefix).
#
#   dji-import status
#       the declared card, destination, extension lists and targets
#   dji-import import [--no-drive] [--no-r2]
#       copy, hash-verify, manifest, upload and check each copy
#   dji-import upload [--no-drive] [--no-r2]
#       verify the destination against its manifest, then upload and check
#       (no card read: retry a failed upload without copying again)
#   dji-import verify [DIR]
#       hold DIR (default: the declared destination) to its manifest.json
#
# The card's mount, the Desktop destination and the private staging
# directory are declared in paths.runState (modules/paths); the binary is
# built with them as compile-time constants, calls secretspec for the
# rclone Proton Drive config and the derived R2 keys, asks
# governance-authorize before reaching Proton or Cloudflare, and invokes
# rclone as a pinned subprocess. The bucket is an OpenTofu resource of the
# Cloudflare layer (./default.nix's layer, merged in ../cloudflare/infra.nix).
#
# Gaps, plainly: the card must be mounted by the desktop's automounter
# (no automount here); the rclone protondrive remote is beta, so a 54 GB
# upload is slow and retried by rerunning the copy; the manifest is
# written from the destination after the copy, so a tampered file is
# caught by `dji-import verify` rather than during the upload.
{ lib, config, ... }:
let
  inherit (lib) mkOption types;
  cfg = config.djiImport;
  top = config;
  secret = import ../_lib/secret.nix;

  ext = types.strMatching "[a-z0-9]+";
  remotePath = types.addCheck (types.strMatching "[A-Za-z0-9][A-Za-z0-9 /_.-]*") (
    s: !(lib.hasInfix ".." s)
  );
in
{
  options.djiImport = {
    source = mkOption {
      type = types.submodule {
        options = {
          label = mkOption {
            type = types.strMatching "[A-Z0-9-]+";
            default = "4A21-0000";
            description = "The card's exFAT volume label, as mounted under /run/media/user.";
          };
          include = mkOption {
            type = types.listOf ext;
            default = [
              "mp4"
              "jpg"
              "thm"
              "scr"
              "db"
            ];
            description = "Extensions copied off the card (case is ignored).";
          };
          exclude = mkOption {
            type = types.listOf ext;
            default = [ "lrf" ];
            description = "Extensions left on the card even when an include rule would take them.";
          };
        };
      };
      default = { };
      description = "The card: its label, the extensions copied and the ones left behind.";
    };
    destination = mkOption {
      type = types.str;
      readOnly = true;
      description = "The Desktop folder the copy lands in (paths.runState.dji-import-dest).";
    };
    drive = mkOption {
      type = types.submodule {
        options = {
          remote = mkOption {
            type = types.strMatching "[a-z][a-z0-9-]*";
            default = "proton-drive";
            description = "The rclone remote of the owner's Proton Drive.";
          };
          path = mkOption {
            type = remotePath;
            default = "Media/Videos/DJI/2026-11";
            description = "The folder on Proton Drive the footage lands in.";
          };
        };
      };
      default = { };
      description = "Where on Proton Drive the copy goes.";
    };
    r2 = mkOption {
      type = types.submodule {
        options = {
          bucket = mkOption {
            type = types.strMatching "[a-z0-9][a-z0-9-]*";
            default = "mirazo-media";
            description = "The private R2 bucket the copy goes to.";
          };
          prefix = mkOption {
            type = types.strMatching "[A-Za-z0-9][A-Za-z0-9/_-]*";
            default = "dji/2026-11";
            description = "The key prefix under the bucket.";
          };
          location = mkOption {
            # R2's location hints, from the provider's docs.
            type = types.enum [
              "apac"
              "eeur"
              "enam"
              "weur"
              "wnam"
              "oc"
            ];
            default = "enam";
            description = "The bucket's location hint.";
          };
          endpoint = mkOption {
            type = types.str;
            readOnly = true;
            description = "The bucket's S3 API endpoint, from cloudflare.accountId.";
          };
        };
      };
      default = { };
      description = "Where in R2 the copy goes.";
    };
    layer = mkOption {
      type = types.raw;
      readOnly = true;
      description = "The media bucket, for the Cloudflare OpenTofu layer.";
    };
  };

  config = {
    djiImport = {
      destination = config.paths.runState.dji-import-dest.path;
      r2.endpoint = "https://${config.cloudflare.checked.accountId}.r2.cloudflarestorage.com";
      layer.resource.cloudflare_r2_bucket.media = {
        account_id = config.cloudflare.checked.accountId;
        name = cfg.r2.bucket;
        inherit (cfg.r2) location;
      };
    };

    paths.runState = {
      dji-import-card = {
        root = "run";
        segments = [
          "media"
          "user"
          "4A21-0000"
        ];
        kind = "mount";
        why = "the DJI microSD card's exFAT mount point on the Yoga (label 4A21-0000)";
      };
      dji-import-dest = {
        root = "home";
        segments = [
          "user"
          "Desktop"
          "DJI-2026-11-29"
        ];
        kind = "dir";
        why = "the Desktop folder dji-import copies the card's included files into";
      };
      dji-import-private = {
        root = "tmp";
        segments = [ "dji-import" ];
        kind = "dir";
        why = "the mode-700 directory dji-import stages rclone.conf in during a run, removed after";
      };
    };

    accounts.demands = [
      {
        account = "cloudflare";
        product = "r2";
        need = true;
        why = "dji-import: the private mirazo-media R2 bucket";
      }
    ];

    secrets.profiles.dji = {
      defaults.providers = [ "root" ];
      RCLONE_PROTON_DRIVE_CONFIG =
        secret {
          kind = "oauth-session";
          issuer = "automation:dji-import";
          needs = [ "approve-sign-in" ];
          description = "rclone's protondrive remote (the owner's Proton Drive session)";
          item = "rclone-proton-drive-config";
        }
        // {
          required = false;
        };
      R2_ACCESS_KEY_ID = secret {
        kind = "identifier";
        issuer = "automation:bootstrap";
        description = "The root token's id: R2's S3 access key id";
        item = "r2-cache-access-key-id";
      };
      R2_SECRET_ACCESS_KEY = secret {
        kind = "api-token";
        issuer = "automation:bootstrap";
        description = "SHA-256 of the root token: R2's S3 secret access key";
        item = "r2-cache-secret-access-key";
      };
    };

    governance.actions.dji = {
      import = {
        effect = "write";
        description = "Copy the DJI card's included files to the Desktop, manifest them and upload them to Proton Drive and R2";
        command = "dji-import import";
      };
      verify = {
        effect = "read";
        description = "Hold the DJI footage copy to its manifest";
        command = "dji-import verify";
      };
      status = {
        effect = "read";
        description = "Print the DJI import's declared card, destination and targets";
        command = "dji-import status";
      };
    };

    perSystem =
      { pkgs, config, ... }:
      let
        mkCrate =
          check:
          (pkgs.rustPlatform.buildRustPackage {
            pname = if check then "dji-import-tests" else "dji-import";
            version = "0.1.0";
            src = ./_src;
            cargoLock.lockFile = ./_src/Cargo.lock;
            # The declaration, baked in as compile-time constants so the
            # binary and the Nix module cannot disagree.
            DJI_IMPORT_CARD = top.paths.runState.dji-import-card.path;
            DJI_IMPORT_DEST = top.paths.runState.dji-import-dest.path;
            DJI_IMPORT_PRIVATE_DIR = top.paths.runState.dji-import-private.path;
            DJI_IMPORT_INCLUDE = builtins.toJSON cfg.source.include;
            DJI_IMPORT_EXCLUDE = builtins.toJSON cfg.source.exclude;
            DJI_IMPORT_LABEL = cfg.source.label;
            DJI_IMPORT_R2_ENDPOINT = cfg.r2.endpoint;
            DJI_IMPORT_R2_BUCKET = cfg.r2.bucket;
            DJI_IMPORT_R2_PREFIX = cfg.r2.prefix;
            DJI_IMPORT_DRIVE_REMOTE = cfg.drive.remote;
            DJI_IMPORT_DRIVE_PATH = cfg.drive.path;
            DJI_IMPORT_SECRETSPEC = lib.getExe config.packages.secretspec;
            DJI_IMPORT_SECRETSPEC_FILE = config.packages.secretspec-toml;
            DJI_IMPORT_PROFILE = "dji";
            DJI_IMPORT_GOVERNANCE = lib.getExe config.packages.governance-authorize;
            DJI_IMPORT_RCLONE = lib.getExe config.packages.rclone;
            nativeBuildInputs = [ pkgs.makeWrapper ];
            # The tools stay on PATH for secretspec (pass-cli) and the
            # subprocesses; the binary itself uses the pinned paths above.
            postInstall = ''
              wrapProgram $out/bin/dji-import \
                --prefix PATH : ${
                  lib.makeBinPath [
                    config.packages.pass-cli
                    config.packages.secretspec
                    config.packages.governance-authorize
                    config.packages.rclone
                    pkgs.coreutils
                  ]
                } \
                --set-default PROTON_PASS_KEY_PROVIDER fs
            '';
            doCheck = check;
            meta = {
              mainProgram = "dji-import";
              description = "The DJI drone card as a declared import: copy, manifest, sync to Proton Drive and R2";
            };
          });
      in
      {
        packages = {
          dji-import = mkCrate false;
        };

        # The crate's tests: the selection rule, the manifest round trip,
        # and the copy's verification and resume.
        checks.dji-import = mkCrate true;

        # Lean: the rule the Rust selects by, and the declared lists.
        checks.dji-import-rules = config.kagamizo.leanCheck {
          name = "dji-import-rules";
          source = ./_lean/DjiImport.lean;
          facts = ''
            open Kagamizo.DjiImport

            def declaredInclude : List String := ${builtins.toJSON cfg.source.include}
            def declaredExclude : List String := ${builtins.toJSON cfg.source.exclude}

            example : selected declaredInclude declaredExclude "MP4" = true := by native_decide
            example : selected declaredInclude declaredExclude "JPG" = true := by native_decide
            example : selected declaredInclude declaredExclude "LRF" = false := by native_decide
            example : declaredExclude.contains (normExt "LRF") = true := by native_decide
            example : declaredInclude.contains (normExt "MP4") = true := by native_decide
          '';
        };
      };
  };
}
