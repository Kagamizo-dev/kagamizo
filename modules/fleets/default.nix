# Fleets: numbered Hetzner projects, each its own provider interface (its own
# root token). Servers are created on demand and labelled with their purpose
# and the day they end; `fleet reap` stops anything past its `until` and
# reports it, and never destroys. There is no OpenTofu state to import: the
# servers' own labels are the record.
#
#   fleet list [N]                 every server in a fleet, with its labels
#   fleet spawn N NAME --type T --until DATE [--image I] [--location L]
#   fleet stop N NAME              graceful shutdown
#   fleet destroy N NAME           delete (asks first)
#   fleet reap [--stop]            report (and with --stop, shut down) servers
#                                  past their until date, across every fleet
{
  lib,
  config,
  inputs,
  ...
}:
let
  inherit (lib) mkOption types;
  cfg = config.fleets;
  secret = import ../_lib/secret.nix;
  cli = import ../_lib/cli.nix {
    inherit lib;
    fx = inputs.nix-effects.lib;
  };
  projects = lib.mapAttrs (n: p: {
    var = "HCLOUD_FLEET_${n}_TOKEN";
    inherit (p) tokenItem;
  }) cfg.projects;
in
{
  imports = [ ./_projects.nix ];

  options.fleets.projects = mkOption {
    type = types.attrsOf (
      types.submodule {
        options.tokenItem = mkOption {
          type = types.str;
          description = "Proton Pass item holding this fleet's project token (its Secret field).";
        };
      }
    );
    default = { };
    description = "Hetzner projects by number; each is its own provider interface with its own root token.";
  };

  config = {
    # One secretspec variable per fleet token, under the fleets profile.
    secrets.profiles = lib.optionalAttrs (cfg.projects != { }) {
      fleets = {
        defaults.providers = [ "root" ];
      }
      // lib.mapAttrs' (
        n: p:
        lib.nameValuePair p.var (secret {
          kind = "api-token";
          issuer = "human:console-credential";
          description = "Hetzner project token for fleet ${n}";
          item = p.tokenItem;
          template = "api-credential";
          field = "Secret";
        })
      ) projects;
    };

    perSystem =
      { pkgs, config, ... }:
      let
        projectsJson = pkgs.writeText "fleets.json" (builtins.toJSON projects);
      in
      {
        packages.fleet = pkgs.writeShellApplication {
          name = "fleet";
          runtimeInputs = [
            config.packages.secretspec
            config.packages.pass-cli
            pkgs.jq
            pkgs.curl
            pkgs.coreutils
            pkgs.gnused
          ];
          text = ''
            export PROTON_PASS_KEY_PROVIDER=''${PROTON_PASS_KEY_PROVIDER:-fs}
            spec=${config.packages.secretspec-toml}
            projects=${projectsJson}
            api=https://api.hetzner.cloud/v1
            today=$(date -u +%F)
            usage="usage: fleet <list [N] | spawn N NAME --type T --until DATE [--image I] [--location L] | stop N NAME | destroy N NAME | reap [--stop]>"

            # The token for one fleet, from its Proton Pass item (never printed).
            token() {
              local var
              var=$(jq -r --arg n "$1" '.[$n].var // empty' "$projects")
              [ -n "$var" ] || { echo "fleet: no fleet $1 declared" >&2; exit 1; }
              secretspec get "$var" --file "$spec" --profile fleets --reason "fleet: the token for fleet $1"
            }

            # A request against one fleet's project, authenticated with its token.
            hcloud() { # FLEET METHOD PATH [BODY]
              local n=$1 method=$2 path=$3 body=''${4:-}
              local tok
              tok=$(token "$n")
              if [ -n "$body" ]; then
                curl -sS -m 60 -f -X "$method" -H "Authorization: Bearer $tok" \
                  -H 'Content-Type: application/json' -d "$body" "$api$path"
              else
                curl -sS -m 60 -f -X "$method" -H "Authorization: Bearer $tok" "$api$path"
              fi
            }

            one() { jq -r '.[0]' <<<"$1"; }

            cmd=''${1:?$usage}
            case "$cmd" in
              list)
                if [ -n "''${2:-}" ]; then fleets=("$2"); else mapfile -t fleets < <(jq -r 'keys[]' "$projects"); fi
                printf '%-3s %-24s %-9s %-12s %-16s %s\n' FLEET NAME STATUS UNTIL IPV4 TYPE
                for n in "''${fleets[@]}"; do
                  hcloud "$n" GET "/servers?per_page=50" |
                    jq -r --arg n "$n" '.servers[] | [$n, .name, .status, (.labels.until // "-"), (.public_net.ipv4.ip // "-"), .server_type.name] | @tsv' |
                    while IFS=$'\t' read -r a b c d e f; do printf '%-3s %-24s %-9s %-12s %-16s %s\n' "$a" "$b" "$c" "$d" "$e" "$f"; done
                done
                ;;
              spawn)
                n=''${2:?$usage} name=''${3:?$usage}
                shift 3
                type=''${HCLOUD_TYPE:-ccx13} image=''${HCLOUD_IMAGE:-ubuntu-24.04} location=''${HCLOUD_LOCATION:-}
                until=""
                while [ $# -gt 0 ]; do
                  case "$1" in
                    --type) type=$2; shift 2 ;;
                    --image) image=$2; shift 2 ;;
                    --location) location=$2; shift 2 ;;
                    --until) until=$2; shift 2 ;;
                    *) echo "fleet spawn: unknown option $1" >&2; exit 2 ;;
                  esac
                done
                [ -n "$until" ] || { echo "fleet spawn: --until DATE is required (the server's life is dated)" >&2; exit 2; }
                body=$(jq -n --arg name "$name" --arg type "$type" --arg image "$image" --arg loc "$location" \
                  --arg until "$until" --arg fleet "$n" \
                  '{name: $name, server_type: $type, image: $image, start_after_create: true,
                    labels: {fleet: $fleet, owner: "mirazo", purpose: $name, until: $until}}
                   + (if $loc == "" then {} else {location: $loc} end)')
                res=$(hcloud "$n" POST "/servers" "$body")
                sid=$(jq -r '.server.id' <<<"$res")
                ip=$(jq -r '.server.public_net.ipv4.ip // empty' <<<"$res")
                echo "fleet $n: created $name (id $sid, ip ''${ip:-pending}) until $until"
                # The root password (when the image has none) goes into Pass, never printed.
                if jq -e '.root_password' >/dev/null 2>&1 <<<"$res"; then
                  printf '%s' "$(jq -r '.root_password' <<<"$res")" |
                    secretspec set "FLEET_''${n}_''${name}_ROOT_PASSWORD" --file "$spec" --profile fleets \
                      --from-file - --reason "fleet spawn: $name root password" >/dev/null 2>&1 &&
                    echo "  root password stored in Proton Pass" || echo "  WARNING: could not store the root password" >&2
                fi
                ;;
              stop | destroy)
                n=''${2:?$usage} name=''${3:?$usage}
                sid=$(hcloud "$n" GET "/servers?name=$name" | jq -r '.servers[0].id // empty')
                [ -n "$sid" ] || { echo "fleet: no server $name in fleet $n" >&2; exit 1; }
                if [ "$cmd" = stop ]; then
                  hcloud "$n" POST "/servers/$sid/actions/shutdown" >/dev/null
                  echo "fleet $n: shutting down $name (id $sid)"
                else
                  printf 'destroy %s (id %s) in fleet %s? [y/N] ' "$name" "$sid" "$n" >&2
                  read -r ans </dev/tty
                  [ "$ans" = y ] || { echo "left alone"; exit 0; }
                  hcloud "$n" DELETE "/servers/$sid" >/dev/null
                  echo "fleet $n: destroyed $name (id $sid)"
                fi
                ;;
              reap)
                stop=0
                [ "''${2:-}" = --stop ] && stop=1
                mapfile -t fleets < <(jq -r 'keys[]' "$projects")
                overdue=0
                for n in "''${fleets[@]}"; do
                  while IFS=$'\t' read -r sid name until status; do
                    [ -n "$sid" ] || continue
                    overdue=$((overdue + 1))
                    if [ "$stop" = 1 ] && [ "$status" = running ]; then
                      hcloud "$n" POST "/servers/$sid/actions/shutdown" >/dev/null
                      echo "fleet $n: $name (id $sid) was due $until — shut down"
                    else
                      echo "fleet $n: $name (id $sid) due $until, status $status"
                    fi
                  done < <(hcloud "$n" GET "/servers?per_page=50" |
                    jq -r --arg today "$today" '.servers[]
                      | select(.labels.until != null and .labels.until < $today)
                      | [.id, .name, .labels.until, .status] | @tsv')
                done
                if [ "$overdue" = 0 ]; then echo "fleet reap: nothing past its date"; else echo "fleet reap: $overdue past its date$([ "$stop" = 1 ] && echo ' (stopped)' || echo ' (report only; --stop to shut down)')"; fi
                ;;
              *) echo "$usage" >&2; exit 2 ;;
            esac
          '';
        };
      };
  };
}
