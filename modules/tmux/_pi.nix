# The Pi coding agent package used by the harness and images: pinned 1.10.0
# (nixpkgs' locked revision still carries 0.75.4, which has no `pi auth`).
# Imported wherever the package is needed; the binary path is fixed in the
# harness so status, auth and agent all run the same store build.
{ pkgs }:
pkgs.callPackage ./_package/pi-coding-agent.nix { }
