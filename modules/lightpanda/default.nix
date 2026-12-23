# Lightpanda, the headless browser built for agents, wrapped as a sandboxed
# browser rather than a general-purpose one.
#
#   sandbox-browser fetch <url> --host <pattern> [--dump markdown|html|...]
#   sandbox-browser run <flow.txt | ->      typed MCP-driven browser flow
#   sandbox-browser check <flow.txt | ->    parse and check hosts, no browser
#
# Upstream is a pinned, unmodified release binary (AGPL-3.0, Zig, its own V8 +
# libcurl inside), patched by Nix to run on NixOS. Our code is the Rust crate
# in ./_src: a host allowlist, private-network rule, typed flow language and a
# small stdio MCP client. The engine is started with private networks blocked
# (loopback only when a flow declares a loopback host) and every navigation is
# checked before and after it runs, so a flow cannot leave its declared hosts.
#
# Gaps, plainly:
#   - The engine has no allowlist flag of its own; the boundary is our Rust
#     wrapper plus Lightpanda's block-private-networks flag. DNS answers that
#     resolve to loopback when no loopback host is declared are still blocked
#     by the engine; a redirect to another public host is caught by the
#     post-step URL check (after the request may already have happened).
{ lib, ... }:
let
  version = "1.0.10";
in
{
  config.perSystem =
    { pkgs, ... }:
    let
      asset =
        if pkgs.stdenv.hostPlatform.isAarch64 then
          "lightpanda-aarch64-linux"
        else
          "lightpanda-x86_64-linux";
      hash =
        if pkgs.stdenv.hostPlatform.isAarch64 then
          "sha256-PkgyTynoiU43eU8y1habj1ppu77aR0Q4n4UR8M5sEmA="
        else
          "sha256-crLQK53t29Fo6a717ldjb9AWWFQT0m9tWEbUiUQ0PoI=";

      lightpanda = pkgs.stdenvNoCC.mkDerivation {
        pname = "lightpanda";
        inherit version;
        src = pkgs.fetchurl {
          url = "https://github.com/lightpanda-io/browser/releases/download/${version}/${asset}";
          inherit hash;
        };
        dontUnpack = true;
        nativeBuildInputs = [ pkgs.autoPatchelfHook ];
        buildInputs = [ pkgs.glibc ];
        installPhase = "install -Dm755 $src $out/bin/lightpanda";
        meta = {
          description = "The headless browser built from scratch for AI agents and automation";
          homepage = "https://lightpanda.io";
          license = lib.licenses.agpl3Only;
          mainProgram = "lightpanda";
          platforms = lib.platforms.linux;
        };
      };

      crate =
        (pkgs.rustPlatform.buildRustPackage {
          pname = "sandbox-browser";
          version = "0.1.0";
          src = ./_src;
          cargoLock.lockFile = ./_src/Cargo.lock;
          SANDBOX_LIGHTPANDA = lib.getExe lightpanda;
          # The crate's tests are checks.lightpanda.
          doCheck = false;
        }).overrideAttrs
          (old: {
            meta = (old.meta or { }) // {
              mainProgram = "sandbox-browser";
              description = "A typed, host-bounded wrapper around Lightpanda's headless browser";
            };
          });
    in
    {
      packages.lightpanda = lightpanda;
      packages.sandbox-browser = crate;

      # The crate's tests and the loopback automation check: empty, selectable
      # markdown, clicking a button, filling a field, pressing Enter, and the
      # host allowlist refusing a URL outside the flow's hosts.
      checks.lightpanda =
        (crate.overrideAttrs (_: {
          doCheck = true;
        })).overrideAttrs
          {
            pname = "sandbox-browser-tests";
          };
    };
}
