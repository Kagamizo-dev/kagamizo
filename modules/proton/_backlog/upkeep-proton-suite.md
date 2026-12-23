You are the upkeep team, finishing the Proton suite (pass, mail and drive)
across modules/proton, modules/proton-mail and modules/proton-drive. Read
AGENTS.md, each module's files and paper first: the code we author is
Rust, Lean or Nix only, and no new inline-code exception may be added (the
exceptions in modules/repo/_json/language-exceptions.json may only fall).

Goal: every Proton module is strongly typed, has a Lean paper and rules,
is Nix-wrapped with no inline shell left, and has checks that run in
`nix flake check`.

1. modules/proton (Pass: vaults, secretspec, pass-cli). Add
   `_lean/Proton.lean` modelling the three-stage vault pipeline (a vault
   reference is a stage plus an entity; prod/staging/beta) with theorems
   (e.g. every vault reference resolves to a declared stage; no secret is
   referenced in a vault other than the selected stage's), and add
   `_lean/Paper.lean` (all eleven sections, citations, `theorems` exactly
   the Lean file's theorems, real `checks`/`packages`/`agents`; lower
   `modules/repo/_json/paper-baseline.json` by one). Remove the three
   inline-shell markers in `vaults.nix` and `secretspec.nix` by moving
   the `proton` CLI's logic into a Rust crate the Nix calls; delete those
   exceptions and lower `modules/repo/_json/language-baseline.json` by the
   markers removed. Keep `checks.secretspec-toml` green.

2. modules/proton-mail (email). Port `_src/main.go` (all subcommands:
   login, plan, apply, domains, addresses, inventory, label-create,
   archive, filters, filter-create, sender-scan, inbox-purge,
   find-messages, attachment-get) to a Rust crate in `_src`, with serde
   tests for the API shapes and a Lean `Mail.lean` for the declared
   label/filter/domain rules; add `_lean/Paper.lean` (lower the paper
   baseline again); delete `go.mod`, `go.sum`, `main.go` and their `go`/
   `other` exceptions; replace `mail.nix`'s `writeShellApplication` with
   the same `--prefix PATH` makeWrapper pattern modules/dji-import uses,
   remove its inline marker and lower the baseline. Create the four
   declared filters once a mail session is live (`nix run .#mail --
   filter-create`) and finish the running `inbox-purge` (session tooling is
   in /tmp/opencode/mail; never print a secret).

3. modules/proton-drive (Drive). Turn the declared folder taxonomy into a
   typed Rust CLI: `drive plan` lists the rclone `protondrive` remote's
   folders and diffs them against `protonDrive.folders` (the rclone config
   lives in Proton Pass item `rclone-proton-drive-config`; read it through
   secretspec under a new profile, never print it), `drive apply` creates
   the missing folders. Add `_lean/Drive.lean` + `_lean/Paper.lean`, a
   `library.nix` (the module contract check counts it missing), and
   checks; wrap with makeWrapper.

Run the relevant checks (`nix build .#checks.x86_64-linux.paper-proton
.#checks.x86_64-linux.paper-proton-mail
.#checks.x86_64-linux.paper-proton-drive .#checks.x86_64-linux.papers
.#checks.x86_64-linux.languages .#checks.x86_64-linux.languages-ratchet
.#checks.x86_64-linux.module-contract .#checks.x86_64-linux.plan`) and
`nix run .#lang-scan -- check .` until green. Then print the commit
messages you propose and what you could not verify.
