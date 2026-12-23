/-
The migration module's paper: leaving providers as a typed account plan,
pinned exporters with sessions in Proton Pass, a SHA-256 manifest on every
export, a LUKS staging volume on the host, and the Lean rule that an
account may close only when every class is verified and every dependant
moved.
Checked by checks.paper-migration (../../repo/papers.nix).
-/
open Kagamizo.Paper

def paper : Paper := {
  module := "migration",
  title := "Leaving providers, typed: classes and dependants per account, pinned exporters with manifests, and a Lean rule for closing an account",
  abstract := "Closing an online account is safe only when every kind of data it holds has been exported and verified somewhere else, and every login, autopay, deposit, two-factor key and subscription that depends on it has moved. This module types each retiring account's classes with their export method, destination, verification and state, and its dependants with where each goes; Nix evaluation and Lean both enforce that an account is closed only when all classes are verified and all dependants are done. Pinned icloudpd, rclone and pyicloud runners export photos, drive, notes and reminders with sessions from Proton Pass, each ending in a SHA-256 manifest, and the host runs them into a LUKS staging volume.",
  authors := ["upkeep"],
  date := "2026-12-23",
  sections := [
    { kind := .purpose,
      body := "Leaving iCloud, Google, Outlook or a bank means more than downloading a zip: the account is referenced by other logins, bills, direct deposits and two-factor keys, and a closed account breaks whatever was still pointed at it. The module makes the exit a typed plan per account and product. Each data class states how it is exported, where it goes (Proton Mail, Contacts, Calendar, Drive, Pass, ledger, inventory, re-declared or deliberately nowhere), how the copy is verified and how far it has got. Each dependant states its kind, what it is and where it moves. A closed account is then a checked claim rather than an assumption, and the export runners turn the plan's rows into manifests a later verify can hold.",
      cites := ["nix", "proton-drive"] },
    { kind := .lifecycle,
      body := "Declared in migration.sources.<account>: optional product when only one product is left, classes with export, destination, verify and state, dependants with kind, what, movedTo and done, and closed. Evaluation requires the account to exist in accounts.held, to be retiring or name a product, to use only known class names and destinations, to use only declared operations human steps, and forbids closed before every class is verified or every dependant is done. Built: migration-facts Lean text, migration-python with pyicloud and tinyhtml, and the migrate runner with pinned icloudpd 1.32.3, rclone and the export script. Run: migrate login, photos, drive, notes, reminders and verify; on jingzo-host systemd runs the classes nightly into the LUKS staging volume. Changed: a declaration and a rebuild. Retired: closing the account is a human step after the rule passes.",
      cites := ["nix", "icloudpd", "rclone"] },
    { kind := .pipeline,
      body := "checks.migration concatenates Migration.lean with the rendered declarations and runs Lean, deciding declared_closable, so no declared account is closed before it is emptied. checks.paper-migration holds this paper; languages, languages-ratchet, paths, paths-scan, plan, secretspec-toml and operations-boundary hold the tree, paths, plan, secrets and boundary. Evaluation also asserts the plan's shape. On jingzo-host, migration-staging finds the single Hetzner volume, opens or formats it with LUKS using a key stored in the host's Proton Pass profile, mounts it at /var/lib/migration/staging, and migration-export runs each configured class then migrate verify; the systemd timer fires daily at 02:10 and catches up after downtime. Both units stay idle and say so until the host's Proton Pass token file exists.",
      cites := ["lean", "nix", "systemd"] },
    { kind := .agents,
      body := "upkeep owns the schema, the Rust runner and the host units; security reviews the boundary because the Apple ID password, trusted sessions and the staging volume key pass through the runner and the staging volume holds the owner's whole archive. review holds the close rule and the manifest verification because a premature close loses data and a weak verify hides a corrupt copy. The owner performs the human steps (requesting exports, handling the device, approving sign-ins), and migrate's wrapper asks governance-authorize for each action: apple:icloudpd-sign-in and apple:rclone-sign-in are sessions, apple:export-photos, export-files, export-notes and export-reminders are reads, and verify needs no grant because it reads only the local copy. The host's runner uses its delegated profile and a host token; Cedar has no host principal yet.",
      cites := ["nix", "sha256", "systemd"] },
    { kind := .tools,
      body := "migrate login icloudpd restores its cookie jar from Proton Pass, runs auth-only mode with the password piped from the login item and Apple's code relayed through a FIFO, and saves the cookies back. login rclone creates the iclouddrive remote with rclone obscure and rclone config create in non-interactive JSON mode, answering only the 2FA question from the FIFO and refusing unmapped questions, then stores the config. photos runs icloudpd for originals and XMP sidecars under year/month folders with two threads. drive runs rclone copy with checksum and four transfers, then rclone check one-way, then lsjson to compare counts and bytes. notes and reminders run pinned pyicloud through _export.py: archival HTML with attachments, or one JSON per list. verify checks every file's size and SHA-256 against manifest.json and reports extra, missing, changed or mis-counted entries.",
      cites := ["icloudpd", "rclone", "pyicloud", "sha256"] },
    { kind := .data,
      body := "The declarations describe five accounts: apple-mirazo with classes archive, mail, contacts, calendars, photos, files, notes, reminders, passwords, passkeys, totp, health, messages, subscriptions and purchases plus five dependants; google-mirazo with mail, contacts, calendars, photos, files, passwords, totp and subscriptions; outlook-mirazo and outlook-jingzo with mail, contacts, calendars and subscriptions; and chase-mirazo for its checking product with statements and transactions plus four dependants. Classes are fixed to seventeen names and destinations to nine. Each export writes files plus manifest.json with class, tool, source metadata, count, total bytes and per-file path, bytes and SHA-256. Sessions are base64 tarballs in Proton Pass, and the host profile holds STAGING_LUKS_KEY; the repository stores no personal data.",
      cites := ["sha256", "rclone", "nix", "proton-drive"] },
    { kind := .design,
      body := "Lean's Migration.lean models State (declared, exported, imported, verified), Destination and Dependant, and Source with emptied and closedRightly: not closed, or every class verified and every dependant done. Nix types the same shape, checks the declaration rules at evaluation and renders the sources as Lean facts. The Rust runner keeps secrets in Zeroizing strings, restores session directories as base64 tarballs into a mode-700 private directory, stages updates through files rather than command lines, and runs child tools detached with setsid so password prompts fall back to stdin. Manifests are sorted walks of the export directory; verify compares the set of files both ways and checks count, bytes and hashes. The host side formats the staging volume once with LUKS and mounts it only when the key is readable.",
      cites := ["lean", "nix", "sha256", "rclone"] },
    { kind := .guarantees,
      body := "closed_verified: if a declared source is closed rightly and its closed flag is true, then every class in its classes list is in the verified state. closed_dependants_moved: under the same hypotheses, every dependant in its dependants list has done set to true. Together they say no account can be declared closed while any class is unverified or any login, autopay, deposit, 2FA or subscription remains unmoved. The check decides declared_closable over all rendered declarations, so the current plan satisfies the rule, and Nix evaluation separately asserts the rule and the class and human-step names. The Rust verify command checks every file in an export against its manifest, and drive also compares its manifest count and bytes with rclone's source listing, so an export cannot silently drop objects.",
      cites := ["lean", "sha256", "rclone"] },
    { kind := .performance,
      body := "Two perf targets are declared, both kind build. migrate-build is packages.x86_64-linux.migrate-run, the cargo release build of the runner with crates vendored by Nix; its time moves with the dependency set and codegen settings rather than with data. migration-lean is checks.x86_64-linux.migration, Lean deciding closedRightly over the declared sources; its time moves with the number of sources, classes and dependants, currently five accounts. Neither export throughput nor verification time is a perf target. In practice the exports are network and disk bound: icloudpd runs two threads, rclone copies with four transfers and one-minute stats, and the host's verify hashes every exported file once more. The host timer runs at 02:10 daily and is persistent across downtime.",
      cites := ["lean", "nix", "rclone"] },
    { kind := .priorWork,
      body := "The module composes mature export tools: icloudpd downloads iCloud Photos originals with sidecars, rclone copies and checks iCloud Drive through its iclouddrive backend, and pyicloud exposes Notes and Reminders through its Python API; each is pinned to a release and built with the repository's Nix overlay. The manifest-and-verify pattern follows the checksummed file-list tradition of rsync's algorithm and integrity checking, and SHA-256 is NIST's hash standard, as used by the repository's other import and migration tools. Proton Drive is the archive destination, with structured data going to the Proton app it belongs in. Nix's purely functional deployment pins the tools and declarations, systemd schedules the host runs, and Lean 4 makes the closing rule a kernel-checked theorem.",
      cites := ["icloudpd", "rclone", "pyicloud", "rsync", "sha256", "proton-drive", "nix", "systemd", "lean"] },
    { kind := .gaps,
      body := "Four gaps remain. First, the host's Proton Pass token file is not delivered by anything yet, so the staging and export units stay idle on jingzo-host; a short-lived personal access token at /var/lib/kagamizo/host-token is planned. Second, Cedar has no host principal, so the host runner's authorization rests on its delegated profile and token rather than a governance grant. Third, several classes are human steps or not yet automated: mail uses Proton Easy Switch or imapsync with the owner's approval, contacts and calendars use vdirsyncer, health and messages need device exports, and passwords, passkeys and TOTP are re-declared rather than moved. Fourth, the plan's Chase, credit-report, Easy Switch and iCloud items are blocked on owner actions, and verify proves an export matches its manifest but not that the source was complete beyond tool counts.",
      cites := ["rclone", "icloudpd", "systemd", "sha256"] }
  ],
  citations := [
    { key := "lean", title := "The Lean 4 Theorem Prover and Programming Language", authors := ["Leonardo de Moura", "Sebastian Ullrich"], year := 2021, source := .doi "10.1007/978-3-030-79876-5_37" },
    { key := "nix", title := "The Purely Functional Software Deployment Model", authors := ["Eelco Dolstra"], year := 2006, source := .url "https://edolstra.github.io/pubs/phd-thesis.pdf" },
    { key := "sha256", title := "FIPS PUB 180-4: Secure Hash Standard (SHS)", authors := ["National Institute of Standards and Technology"], year := 2015, source := .doi "10.6028/NIST.FIPS.180-4" },
    { key := "rclone", title := "rclone documentation", authors := ["rclone contributors"], year := 2026, source := .url "https://rclone.org/docs/" },
    { key := "icloudpd", title := "icloudpd: iCloud Photos Downloader", authors := ["icloud-photos-downloader contributors"], year := 2026, source := .url "https://github.com/icloud-photos-downloader/icloud_photos_downloader" },
    { key := "pyicloud", title := "pyicloud: A Python wrapper around Apple's iCloud services", authors := ["picklepete and contributors"], year := 2026, source := .url "https://github.com/picklepete/pyicloud" },
    { key := "rsync", title := "The rsync algorithm", authors := ["Andrew Tridgell", "Paul Mackerras"], year := 1996, source := .url "https://rsync.samba.org/tech_report/" },
    { key := "proton-drive", title := "Proton Drive documentation", authors := ["Proton AG"], year := 2026, source := .url "https://proton.me/support/drive" },
    { key := "systemd", title := "systemd.timer documentation", authors := ["systemd project"], year := 2026, source := .url "https://www.freedesktop.org/software/systemd/man/latest/systemd.timer.html" }
  ],
  theorems := ["closed_verified", "closed_dependants_moved"],
  perf := ["migrate-build", "migration-lean"],
  checks := ["migration", "paper-migration", "languages", "languages-ratchet", "paths", "paths-scan", "plan", "secretspec-toml", "operations-boundary"],
  packages := ["migration-facts", "migration-python"],
  agents := ["upkeep", "review", "security"]
}
