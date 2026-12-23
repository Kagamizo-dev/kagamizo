# Fares, as a grid: the cheapest fare across several origins, destinations and
# days, from whichever endpoints answer from here.
#
#   flights scan --from IST,SAW --to AMM,AQJ --date 2027-01-14 --dates 7
#   flights providers          what each endpoint needs, and whether it is set
#   flights probe              which endpoints answer from here
#
# The question is a grid, not a route: a corridor without a dominant low-cost
# carrier cannot be priced by asking one airline, and "cheapest" is a property
# of the whole grid (which airport, which day) rather than of one query.
#
# Two layers, deliberately separate. Reference data says which airports even
# serve the corridor (./_json/routes-turkey-jordan.json, derived from
# OpenFlights, which is stale and misses the low-cost carriers entirely); fares
# come only from endpoints that answer. No open data set carries prices — the
# schedule is public and the fare is not — so the module never pretends
# otherwise: a route the reference data knows and no provider prices is
# reported as no offers, not as a guess.
#
# Transport is curl, pinned below and baked in as FLIGHTS_CURL, the way
# ../media-gen bakes in the ffmpeg it runs. The crate has no dependencies, so
# nothing here is a supply chain and `cargo build --offline` works.
#
# Gaps, plainly:
#   - Coverage follows the key. Without SERPAPI_KEY only Ryanair's fare finder
#     answers, and it does not fly Türkiye–Jordan at all, so that corridor
#     needs the key. ./_src/fixtures/serpapi-flights.json is transcribed from
#     the documented response shape rather than captured, which is the one
#     fixture here that has not been seen live.
#   - Ryanair's fare finder sweeps destinations but only quotes non-stop fares,
#     so a connecting cheap answer never appears for it.
#   - Carrier names differ by source: Ryanair gives a code ("FR"), Google gives
#     a name ("Royal Jordanian"). The report prints whichever it got.
#   - No theorem yet: the selector is held by its property tests
#     (./_src/src/select.rs), not by a Lean proof. "The cheapest of a route
#     never exceeds any offer on it" is the first theorem this module owes.
{ lib, config, ... }:
let
  inherit (lib) mkOption types;
  cfg = config.flights;

  # IATA codes are three upper-case letters. A typo fails evaluation and names
  # the field, before anything is fetched.
  code = types.strMatching "[A-Z]{3}";
in
{
  options.flights = {
    currency = mkOption {
      type = types.strMatching "[A-Z]{3}";
      default = "EUR";
      description = "The currency every endpoint is asked for. Nothing converts between currencies.";
    };
    jobs = mkOption {
      type = types.ints.between 1 32;
      default = 8;
      description = "How many grid points are in flight at once. Raise it only as far as the endpoints tolerate.";
    };
    top = mkOption {
      type = types.ints.between 1 200;
      default = 8;
      description = "How many of the cheapest offers the first table shows.";
    };
    presets = mkOption {
      type = types.attrsOf (
        types.submodule {
          options = {
            origins = mkOption {
              type = types.listOf code;
              description = "Where the scan starts.";
            };
            destinations = mkOption {
              type = types.listOf code;
              description = "Where it may end.";
            };
          };
        }
      );
      default = {
        turkey-jordan = {
          origins = [
            "IST"
            "SAW"
            "ESB"
            "AYT"
            "ADB"
          ];
          destinations = [
            "AMM"
            "AQJ"
          ];
        };
      };
      description = "Named grids, baked in so the module and the tool agree on them.";
    };
  };

  config.perSystem =
    { pkgs, ... }:
    let
      # The crate's own binary is the package: no wrapper, so nothing here is
      # shell inside Nix (checks.languages holds every module to that).
      crate =
        (pkgs.rustPlatform.buildRustPackage {
          pname = "flights";
          version = "0.1.0";
          src = ./_src;
          cargoLock.lockFile = ./_src/Cargo.lock;
          FLIGHTS_CURL = lib.getExe pkgs.curl;
          # The declared defaults, baked in so the binary and this module agree.
          FLIGHTS_CURRENCY = cfg.currency;
          FLIGHTS_JOBS = toString cfg.jobs;
          FLIGHTS_TOP = toString cfg.top;
          FLIGHTS_PRESETS = builtins.toJSON cfg.presets;
          # The crate's tests are checks.flights.
          doCheck = false;
        }).overrideAttrs
          (old: {
            meta = (old.meta or { }) // {
              mainProgram = "flights";
              description = "Cheapest fares across a grid of airports and days";
            };
          });
    in
    {
      packages.flights = crate;

      # The crate's tests: every fixture parses into its type, the selector is
      # cheapest-first and total, the date window walks months and leap years,
      # and the fanout keeps input order. They touch no network.
      checks.flights =
        (crate.overrideAttrs (_: {
          doCheck = true;
        })).overrideAttrs
          {
            pname = "flights-tests";
          };
    };
}
