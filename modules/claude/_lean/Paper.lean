/-
The claude module's paper: the cloud session's network allowlist declared
as typed host groups and rendered to Claude's Allowed domains list, plus the
pinned session-tools path. Checked by checks.paper-claude
(../../repo/papers.nix).
-/
open Kagamizo.Paper

def paper : Paper := {
  module := "claude",
  title := "The cloud session's tools and network allowlist as code: typed host groups rendered to Claude's allowed-domains list and a pinned session-tools path",
  abstract := "Cloud coding sessions run in an environment whose network limits are set outside the sandbox, and a typo in a pasted allowlist either silently blocks work or silently opens a host. This module declares the cloud environment's network allowlist as typed groups with reasons and hosts, validates every hostname, and renders the enabled hosts one per line for Claude's Allowed domains field alongside the include-defaults choice. It also pins the session tools on PATH through a symlinkJoin built from the repository's own packages, and checks both outputs.",
  authors := ["upkeep"],
  date := "2026-12-23",
  sections := [
    { kind := .purpose,
      body := "The repository's cloud coding sessions run in an external sandbox whose network limits cannot be applied from inside it: the owner pastes an allowed-domains list into the environment's network settings. Hand-maintaining that list across dozens of provider APIs, documentation sites, migration hosts and browser-flow origins invites two failures: a typo that blocks an authorized task, or an over-broad entry that quietly allows the wrong host. This module declares the allowlist as typed groups, each with a reason and a non-empty list of hostnames validated by a Nix type, and renders the enabled hosts deterministically to a paste-ready file. It also pins the CLI tools a cloud session needs on PATH through one symlinkJoin built from the repository's packages, so the session starts with the same versions as the flake.",
      cites := ["claude", "nix"] },
    { kind := .lifecycle,
      body := "Declared: _environment.nix declares network.includeDefaults as a boolean and network.allow as attribute sets of groups with enable, reason and hosts; the domain type accepts a hostname or a wildcard subdomain with a leading star dot. Groups cover the providers, tools, migration, legal, DNS and cache hosts described under data, with globe-data disabled. claude.nix evaluates the module, filters enabled groups, sorts and deduplicates their hosts, writes allowed-domains.txt and builds session-tools. Built: packages claude-allowed-domains and session-tools, each also a check. Run: cat the built allowed-domains file and paste it into Claude's network settings, pairing it with includeDefaults. Changed: edit a group. Retired: remove the group and rebuild.",
      cites := ["nix", "claude"] },
    { kind := .pipeline,
      body := "The module has two checks and a paper. checks.claude-allowed-domains builds the rendered allowed-domains.txt, so the Nix type of every host is evaluated and any malformed hostname fails flake evaluation and the check instead of reaching the settings page. checks.session-tools builds the symlinkJoin of the pinned packages. checks.claude-allowed-domains is the module's named check in the facts, and checks.session-tools exists in the per-system checks as well. checks.paper-claude holds this paper to the module, checks.module-contract holds its meta.nix identity, and the repository language and path checks hold the Nix files. The allowlist cannot apply itself by design: the sandbox's limits are set outside the sandbox, so the output is consumed by the owner pasting it into the Claude environment settings. The .claude/hooks/session-start.sh hook adds the session-tools path in cloud sessions.",
      cites := ["nix", "claude"] },
    { kind := .agents,
      body := "upkeep owns the module: the network option schema, the host groups and their reasons, the rendered file and the session-tools list. security reviews the allowlist because it is the egress boundary of every cloud session: each group carries a reason and comments record why each host is present and when it was verified reachable, while analytics and tracker hosts are deliberately left out of the browser group. review holds the group declarations and the rendered output. The owner performs the external step of pasting the allowed-domains list and ticking the default-list option in Claude's environment settings, since that configuration lives outside the repository and cannot be changed by Nix. No credential is declared or distributed by this module.",
      cites := ["claude"] },
    { kind := .tools,
      body := "The module produces two tools. claude-allowed-domains is a text file with one host per line, exactly the format of Claude's Allowed domains field; wildcard entries keep their leading star dot, and the includeDefaults flag in the declaration tells the owner whether to tick the box that adds the default package-manager list. session-tools is a symlinkJoin over the repository's pass-cli, secretspec, cf, cloudflare-login, bootstrap, signup, infra, registrar, proton, mail, openrouter, cards, brokerage, commit-lint and lang-scan, so the session-start hook puts the repository's own CLIs at their pinned paths on PATH. The group reasons also say which tools use which hosts.",
      cites := ["claude", "nix"] },
    { kind := .data,
      body := "The data is the allowlist declaration. network.includeDefaults is true, covering GitHub releases, R2 storage for OpenTofu state and the NixOS hosts. Each allow group has an enable flag, a reason sentence and a list of hosts. Examples include cloudflare for the API and OAuth device login; proton for pass-cli and secretspec; steam for the store and Web APIs; flights for fare sweeps; youtube for its extractor and media CDNs; icloud for sign-in, content, CloudKit and push websockets; browser for the provider web apps the browser flows drive; outlook for the mailbox; legal for primary legal sources; and banks and bank-links for the institutions and aggregator APIs. Comments record verification dates. No secret or account data is stored.",
      cites := ["claude", "rfc1123"] },
    { kind := .design,
      body := "The design is a small Nix module evaluated with lib.evalModules and rendered by claude.nix. The domain type is a regular expression over labels with an optional wildcard prefix, matching RFC 1123 hostnames and rejecting malformed names, spaces, schemes and paths at evaluation. Groups use a submodule with enable defaulting to true, a required reason and a non-empty list of domains. The renderer keeps enabled groups, concatenates their hosts, applies lib.unique and lib.sort with lib.lessThan, and writes the result with writeText, so the output is deterministic and diff-friendly. session-tools is a symlinkJoin over config.packages entries, which ties the tool set to the same pinned package definitions the rest of the flake builds. The allowlist deliberately has no self-application path.",
      cites := ["nix", "claude", "rfc1123"] },
    { kind := .guarantees,
      body := "The module states no Lean theorems. Its guarantees are evaluation-time: every declared host in every group must match the domain type, so a typo, scheme, port, path or empty label fails evaluation and therefore fails the check build; every group must be non-empty and carry a reason; disabled groups such as globe-data are excluded from the rendered output; the rendered list is sorted and deduplicated, so the same declarations always produce the same file; and both the allowed-domains file and the session-tools link farm are built as checks, proving the module evaluates and the referenced packages exist. includeDefaults is a typed boolean and is rendered only as guidance for the owner's external setting. The module does not claim that the pasted list matches the declaration, because the external settings are outside its control.",
      cites := ["nix", "rfc1123"] },
    { kind := .performance,
      body := "No perf target is declared. The module is pure Nix evaluation plus two trivial derivations: evaluating the groups and their hosts takes milliseconds, writeText writes a file of a few dozen lines, and session-tools is a symlinkJoin that creates symlinks to packages already built by the flake. There is no runtime service, no network probe and no measurement. The size of the allowlist is small enough that the whole module is checked on every flake evaluation, and the cost of a mistake is avoided by type-checking hostnames rather than by benchmarking anything. The comments record reachability checks performed by hand on given dates, but those are evidence for inclusion decisions, not performance targets.",
      cites := ["nix", "claude"] },
    { kind := .priorWork,
      body := "The module builds on Anthropic's Claude Code documentation for cloud sessions and their network access settings, which defines the Allowed domains field and the include-default-list option the rendered file targets. Dolstra's purely functional deployment model and the NixOS module system are the pattern: declare typed options, evaluate them with the module system, and render the result. Nix flakes supply the pinned inputs and per-system outputs from which the packages and checks are built. RFC 1123 defines the hostname syntax that the domain regular expression enforces. The idea of keeping the allowlist in the repository with reasons and verification dates follows the same declarative, auditable approach as the rest of the repository's provider declarations.",
      cites := ["claude", "nix", "nix-modules", "flakes", "rfc1123"] },
    { kind := .gaps,
      body := "Several gaps remain. First, the allowlist cannot apply itself: the owner must paste the rendered file and tick the include-defaults box in Claude's external environment settings, and nothing checks that the pasted list still matches the repository declaration. Second, there is no Lean model or module-specific check beyond building the rendered file; the safety of the list rests on Nix types and review. Third, wildcard entries such as the Proton, YouTube CDN and iCloud wildcards are broader than individual hosts, and some groups combine several services in one list, so least privilege is reviewed by hand rather than computed. Fourth, the session-tools list is maintained manually and is not checked against the set of tools cloud sessions actually invoke. Fifth, globe-data is disabled and some hosts are documented as unreachable from the session's egress.",
      cites := ["claude", "nix"] }
  ],
  citations := [
    { key := "claude", title := "Claude Code documentation", authors := ["Anthropic"], year := 2026, source := .url "https://docs.claude.com/en/docs/claude-code/overview" },
    { key := "nix", title := "The Purely Functional Software Deployment Model", authors := ["Eelco Dolstra"], year := 2006, source := .url "https://edolstra.github.io/pubs/phd-thesis.pdf" },
    { key := "nix-modules", title := "NixOS manual: Writing NixOS modules", authors := ["NixOS contributors"], year := 2026, source := .url "https://nixos.org/manual/nixos/stable/" },
    { key := "flakes", title := "Nix flakes", authors := ["NixOS contributors"], year := 2026, source := .url "https://nix.dev/concepts/flakes" },
    { key := "rfc1123", title := "Requirements for Internet Hosts - Application and Support", authors := ["Robert Braden"], year := 1989, source := .url "https://www.rfc-editor.org/rfc/rfc1123" }
  ],
  theorems := [],
  perf := [],
  checks := ["claude-allowed-domains", "papers", "module-contract"],
  packages := ["claude-allowed-domains"],
  agents := ["upkeep", "security", "review"]
}
