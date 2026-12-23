# The Steam lifecycle as one typed, agent-friendly CLI: store search, app
# details, deals and featured shelves from the public store API, and the
# account's library and profile from the Web API. Every command is one row of
# the action table below, and that table is the single source for the Rust
# binary, the Cedar action set and the Lean model.
#
#   steamctl.actions.<name> = { effect; endpoint; needsKey; keyVar; description; }
#   steamctl.endpoints.<name> = URL template with {placeholders}
#   steamctl.deployments     the ways the Steam lifecycle runs (bare metal,
#                            the VM, and the host app) — each with a session
#
#   nix run .#steamctl -- schema            the action table and endpoints
#   nix run .#steamctl -- search "hades ii"
#   nix run .#steamctl -- app 1145350
#   nix run .#steamctl -- deals --limit 10
#   nix run .#steamctl -- featured
#   nix run .#steamctl -- library          (needs the Web API key + SteamID)
#   nix run .#steamctl -- player
#
# checks.steamctl       the crate's tests (JSON reader, endpoints, models)
# checks.steamctl-rules Lean (./_lean/Steamctl.lean): every action is a read,
#                       every key-bearing action names a declared secret, and
#                       every deployment target has a session
{ lib, config, ... }:
let
  inherit (lib) mkOption types;
  cfg = config.steamctl;
  q = builtins.toJSON;

  # kebab-case (Nix) to the Lean constructor (camelCase).
  camel =
    s:
    let
      parts = lib.splitString "-" s;
    in
    lib.head parts
    + lib.concatMapStrings (p: lib.toUpper (lib.substring 0 1 p) + lib.substring 1 (-1) p) (
      lib.tail parts
    );

  action = types.submodule {
    options = {
      effect = mkOption {
        type = types.enum [
          "read"
          "write"
          "spend"
          "session"
        ];
        description = "What the command does; every one is a read today.";
      };
      endpoint = mkOption {
        type = types.enum (lib.attrNames cfg.endpoints);
        description = "The endpoint template it reads.";
      };
      needsKey = mkOption {
        type = types.bool;
        default = false;
        description = "Whether it needs the account's Web API key.";
      };
      keyVar = mkOption {
        type = types.enum ([ "" ] ++ cfg.keyVars);
        default = "";
        description = "The secret variable carrying the key, when needsKey.";
      };
      description = mkOption { type = types.str; };
    };
  };

  deployment = types.submodule {
    options = {
      name = mkOption { type = types.str; };
      kind = mkOption {
        type = types.enum [
          "bare-metal"
          "vm"
          "host-app"
        ];
      };
      runs = mkOption {
        type = types.str;
        description = "The command or configuration it runs.";
      };
      session = mkOption {
        type = types.bool;
        description = "Whether it opens a Steam session.";
      };
      gpu = mkOption {
        type = types.bool;
        description = "Whether it uses a real GPU (no passthrough needed).";
      };
      why = mkOption { type = types.str; };
    };
  };

  facts = ''

    namespace Kagamizo.Steamctl

    def actions : List Action := [
    ${lib.concatStringsSep ",\n" (
      lib.mapAttrsToList (
        n: a:
        "  { name := ${q n}, effect := .${a.effect}, needsKey := ${lib.boolToString a.needsKey}, keyVar := ${q a.keyVar}, endpoint := ${q a.endpoint} }"
      ) cfg.actions
    )}
    ]

    def keys : List String := ${q cfg.keyVars}

    def deployments : List Deployment := [
    ${lib.concatMapStringsSep ", " (
      d:
      "{ name := ${q d.name}, kind := .${camel d.kind}, session := ${lib.boolToString d.session}, gpu := ${lib.boolToString d.gpu} }"
    ) cfg.deployments}
    ]

    theorem actions_read_only : actions.all (·.effect == .read) = true := by decide +kernel
    theorem keys_declared : actions.all (fun a => !a.needsKey || keys.contains a.keyVar) = true := by decide +kernel
    theorem deployments_have_sessions : deployments.all (·.session) = true := by decide +kernel

    end Kagamizo.Steamctl
  '';
in
{
  options.steamctl = {
    regions = mkOption {
      type = types.listOf (types.strMatching "[a-z]{2}");
      default = [
        "us"
        "gb"
        "de"
        "fr"
        "tr"
        "br"
        "jp"
        "in"
        "au"
        "ca"
      ];
      description = "The countries `steamctl regions` prices, as ISO 3166-1 alpha-2 codes.";
    };
    keyVars = mkOption {
      type = types.listOf types.str;
      default = [
        "STEAM_WEB_API_KEY"
        "STEAM_ID"
      ];
      description = "The secret variables the Web API reads use.";
    };
    endpoints = mkOption {
      type = types.attrsOf (types.strMatching "https://.+");
      default = {
        storesearch = "https://store.steampowered.com/api/storesearch/?term={q}&l=en&cc={cc}";
        appdetails = "https://store.steampowered.com/api/appdetails?appids={appid}&cc={cc}&l=en";
        featured = "https://store.steampowered.com/api/featuredcategories?cc={cc}&l=en";
        ownedgames = "https://api.steampowered.com/IPlayerService/GetOwnedGames/v1/?key={key}&steamid={steamid}&include_appinfo=1&include_played_free_games=1&format=json";
        playersummaries = "https://api.steampowered.com/ISteamUser/GetPlayerSummaries/v2/?key={key}&steamids={steamid}&format=json";
        deckcompat = "https://store.steampowered.com/saleaction/ajaxgetdeckappcompatibilityreport?nAppID={appid}";
        protondb = "https://www.protondb.com/api/v1/reports/summaries/{appid}.json";
      };
      description = "The endpoint templates, with {placeholders}.";
    };
    actions = mkOption {
      type = types.attrsOf action;
      default = {
        search = {
          effect = "read";
          endpoint = "storesearch";
          description = "Search the store by name; appids, prices and platforms";
        };
        app = {
          effect = "read";
          endpoint = "appdetails";
          description = "One app's store record: name, price, release, genres, platforms";
        };
        deals = {
          effect = "read";
          endpoint = "featured";
          description = "The store's current specials, with discount and price";
        };
        featured = {
          effect = "read";
          endpoint = "featured";
          description = "Top sellers, new releases, specials and coming soon";
        };
        library = {
          effect = "read";
          endpoint = "ownedgames";
          needsKey = true;
          keyVar = "STEAM_WEB_API_KEY";
          description = "The account's owned games and playtime";
        };
        player = {
          effect = "read";
          endpoint = "playersummaries";
          needsKey = true;
          keyVar = "STEAM_WEB_API_KEY";
          description = "The account's public profile summary";
        };
        meta = {
          effect = "read";
          endpoint = "appdetails";
          description = "Full metadata: languages (with full audio), categories, genres, controller support, minimum and recommended requirements (PC and Linux), Metacritic, review count, content descriptors";
        };
        deck = {
          effect = "read";
          endpoint = "deckcompat";
          description = "Steam Deck and SteamOS compatibility: verified, playable or unsupported, with the store's own test results";
        };
        proton = {
          effect = "read";
          endpoint = "protondb";
          description = "ProtonDB's summary of how the game runs under Proton on Linux: tier, confidence, score and report count";
        };
        regions = {
          effect = "read";
          endpoint = "appdetails";
          description = "The same app priced in every declared region (steamctl.regions)";
        };
      };
      description = "Every command the CLI exposes, typed by effect and endpoint.";
    };
    deployments = mkOption {
      type = types.listOf deployment;
      default = [
        {
          name = "steam-profile";
          kind = "bare-metal";
          runs = "nixosConfigurations.steam-profile";
          session = true;
          gpu = true;
          why = "the whole system on the machine: X11, LightDM and Steam Big Picture, with 32-bit graphics";
        }
        {
          name = "steam-vm";
          kind = "vm";
          runs = "nix run .#steam-vm";
          session = true;
          gpu = true;
          why = "the same profile booted in QEMU with virtio-gl, for testing before installing";
        }
        {
          name = "steam";
          kind = "host-app";
          runs = "nix run .#steam";
          session = true;
          gpu = true;
          why = "Steam as an app on a host that imports modules/steam (32-bit graphics and the tuning)";
        }
      ];
      description = "Every deployment target of the Steam lifecycle.";
    };
  };

  config = {
    # One action table, three consumers: the CLI, Cedar and Lean.
    governance.actions.steam = lib.mapAttrs' (
      n: a:
      lib.nameValuePair n {
        inherit (a) effect description;
        command = "steamctl ${n}";
      }
    ) cfg.actions;

    perSystem =
      { pkgs, config, ... }:
      let
        table = pkgs.writeText "steamctl-actions.json" (
          builtins.toJSON {
            actions = lib.mapAttrsToList (n: a: {
              name = n;
              inherit (a)
                effect
                needsKey
                keyVar
                endpoint
                description
                ;
            }) cfg.actions;
            endpoints = lib.mapAttrsToList (n: url: {
              name = n;
              inherit url;
            }) cfg.endpoints;
            regions = cfg.regions;
          }
        );
        crate =
          (pkgs.rustPlatform.buildRustPackage {
            pname = "steamctl";
            version = "0.1.0";
            src = ./_src;
            cargoLock.lockFile = ./_src/Cargo.lock;
            STEAMCTL_TABLE = "${table}";
            STEAMCTL_CURL = lib.getExe pkgs.curl;
            STEAMCTL_GOVERNANCE = lib.getExe config.packages.governance-authorize;
            STEAMCTL_SECRETSPEC = lib.getExe config.packages.secretspec;
            STEAMCTL_SPEC = "${config.packages.secretspec-toml}";
            STEAMCTL_PROFILE = "steam";
            STEAMCTL_ACCOUNT = "steam-mirazo";
            doCheck = false;
          }).overrideAttrs
            (old: {
              meta = (old.meta or { }) // {
                mainProgram = "steamctl";
                description = "The Steam lifecycle as one typed, agent-friendly CLI";
              };
            });
      in
      {
        packages.steamctl = crate;

        checks = {
          steamctl =
            (crate.overrideAttrs (_: {
              doCheck = true;
            })).overrideAttrs
              {
                pname = "steamctl-tests";
              };

          steamctl-rules = config.kagamizo.leanCheck {
            name = "steamctl-rules";
            source = ./_lean/Steamctl.lean;
            inherit facts;
          };
        };
      };
  };
}
