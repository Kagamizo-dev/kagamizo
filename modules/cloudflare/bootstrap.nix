# The single Cloudflare account token (`cloudflare-root-token`) holds every
# permission the modules use; no per-view tokens are minted any more.
#
#   bootstrap check   the token verifies and the account offers every required
#                     permission group; when the token can read itself, its
#                     policies must cover them all
#   bootstrap r2      derive the cache's R2 S3 keys from the token (key id =
#                     token id, secret = SHA-256 of the token value) and store
#                     them in the cache profile
#
# Values never reach the terminal: they go from secretspec into the
# environment, and back into secretspec on stdin.
{
  config,
  lib,
  inputs,
  ...
}:
let
  top = config;
  cloudflare = config.cloudflare.checked;
  inherit (cloudflare) accountId;
  cli = import ../_lib/cli.nix {
    inherit lib;
    fx = inputs.nix-effects.lib;
  };
  required = config.cloudflare.requiredGroups;
in
{
  perSystem =
    { pkgs, config, ... }:
    {
      packages.bootstrap = pkgs.writeShellApplication {
        name = "bootstrap";
        runtimeInputs = [
          config.packages.cf
          config.packages.pass-cli
          config.packages.secretspec
          pkgs.jq
          pkgs.coreutils
        ];
        text = builtins.seq top.accounts.checked ''
          usage="usage: bootstrap <check|r2>"
          export CLOUDFLARE_ACCOUNT_ID=${accountId}
          export PROTON_PASS_KEY_PROVIDER=''${PROTON_PASS_KEY_PROVIDER:-fs}
          spec=${config.packages.secretspec-toml}
          required=${lib.escapeShellArg (builtins.toJSON required)}

          token=''${CLOUDFLARE_API_TOKEN:-}
          if [ -z "$token" ]; then
            token=$(secretspec get CLOUDFLARE_ROOT_TOKEN --file "$spec" --profile cloudflare-root \
              --reason "bootstrap: the root token" 2>/dev/null) || true
          fi
          [ -n "$token" ] || { echo "bootstrap: no cloudflare root token in the vault (cloudflare-root-token)" >&2; exit 1; }
          export CLOUDFLARE_API_TOKEN="$token"

          result() { jq -c '.result // .'; }
          items() { jq -c 'if type == "array" then . else .result end'; }
          verifyToken() {
            local out
            if out=$(${cli.cf "accounts tokens verify" { }} 2>/dev/null); then
              jq -c '.result // .' <<<"$out"
              return 0
            fi
            # A user-scoped token (`cfut_`) verifies at the user endpoint.
            if out=$(${cli.cf "user tokens verify" { }} 2>/dev/null); then
              jq -c '.result // .' <<<"$out"
              return 0
            fi
            echo "bootstrap: the Cloudflare root token is rejected by both the account and user verify endpoints" >&2
            exit 1
          }
          tokenId() { jq -r '.id // empty' <<<"$1"; }

          case "''${1:-check}" in
            check)
              v=$(verifyToken)
              echo "token: $(jq -r '.status // "unknown"' <<<"$v")"
              groups=$(${cli.cf "accounts tokens permission-groups list" { }} 2>/dev/null | items || true)
              [ -n "$groups" ] || groups=$(${
                cli.cf "user tokens permission-groups list" { }
              } 2>/dev/null | items || true)
              missing=$(jq -rn --argjson g "$groups" --argjson r "$required" '
                [$r.zone[], $r.account[]] | unique[] | . as $n
                | select(($g | any(.name == $n)) | not) | "  \($n)"')
              if [ -n "$missing" ]; then
                printf 'Cloudflare offers no such account-token permission groups:\n%s\n' "$missing" >&2
                exit 1
              fi
              n=$(jq -rn --argjson r "$required" '[$r.zone[], $r.account[]] | unique | length')
              echo "permission groups: all $n resolve"
              id=$(tokenId "$v")
              if [ -n "$id" ]; then
                got=$(${
                  cli.cf "accounts tokens get" { token-id.shell = "$id"; }
                } 2>/dev/null | result || true)
                if [ -n "$got" ] && jq -e '.policies' >/dev/null 2>&1 <<<"$got"; then
                  have=$(jq -r '[.policies[]?.permission_groups[]? | if type == "object" then .name else . end] | unique[]' <<<"$got")
                  miss=$(comm -23 \
                    <(jq -rn --argjson r "$required" '[$r.zone[], $r.account[]] | unique[]' | sort) \
                    <(printf '%s\n' "$have" | sort))
                  if [ -n "$miss" ]; then
                    printf 'the token is missing these permission groups:\n%s\n' "$miss" >&2
                    exit 1
                  fi
                  echo "policies: all $n groups held"
                else
                  echo "policies: not readable with this token (skipped)"
                fi
              fi
              ;;
            r2)
              v=$(verifyToken)
              id=$(tokenId "$v")
              [ -n "$id" ] || { echo "bootstrap: the token verify answer carried no id" >&2; exit 1; }
              printf %s "$id" | secretspec set R2_ACCESS_KEY_ID --file "$spec" --profile cache \
                --from-file - --reason "bootstrap r2: cache access key id" >/dev/null
              printf %s "$token" | sha256sum | cut -d' ' -f1 | tr -d '\n' |
                secretspec set R2_SECRET_ACCESS_KEY --file "$spec" --profile cache \
                --from-file - --reason "bootstrap r2: cache secret access key" >/dev/null
              echo "stored the R2 S3 keys derived from the root token in profile cache"
              ;;
            *)
              echo "$usage" >&2
              exit 2
              ;;
          esac
        '';
      };
    };
}
