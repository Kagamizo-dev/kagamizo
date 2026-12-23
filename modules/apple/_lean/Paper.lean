/-
The apple module's paper: the retiring Apple ID and iCloud account, and the
icloud CLI that signs in with a relayed code, inventories what the account
holds for the migration, and keeps the trusted session in Proton Pass.
Checked by checks.paper-apple (../../repo/papers.nix).
-/
open Kagamizo.Paper

def paper : Paper := {
  module := "apple",
  title := "Apple and iCloud, being left: a retiring account declaration and a CLI that signs in with a relayed code, inventories what iCloud holds, and keeps the session in Proton Pass",
  abstract := "The owner is leaving Apple: the Apple ID is already a Proton address, and what remains is to empty iCloud and close the account. This module declares apple-mirazo as a retiring account on the iCloud plan with its capabilities and evidence, then wraps the pinned pyicloud library in an icloud CLI that signs in with a password piped from Proton Pass and a 2FA code relayed through a FIFO, keeps the trusted session in the vault, and inventories storage, photos, contacts, calendars, notes, reminders, Drive and Hide My Email relays for the migration.",
  authors := ["upkeep"],
  date := "2026-12-23",
  sections := [
    { kind := .purpose,
      body := "Apple holds an iPhone's account, iCloud storage, photos, contacts, calendars, notes, reminders, Drive files and the Hide My Email relays behind which other logins live. Before the account can be closed, everything that must move has to be known: how much storage each media kind uses, how many photos and contacts exist, which calendars, reminder lists and Drive entries are present, and especially every Hide My Email relay because those addresses are the logins that must move first. This module declares the Apple account and its iCloud plan in the accounts framework, and provides the icloud command that performs the sign-in and the inventory read through the pinned pyicloud client, using an app-specific password for the IMAP, CardDAV and CalDAV migration tools and keeping a trusted session so later reads need no new code.",
      cites := ["privacy", "app-specific", "pyicloud"] },
    { kind := .lifecycle,
      body := "Declared: account.nix gives apple role platform, capabilities dataCopy, appSpecificPasswords and passwordExportOnIphone with sources, the iCloud plan billed as a subscription, and held account apple-mirazo owned by mirazo with status retiring, a pending payment note and login item Apple at zachariah.oshodi@protonmail.com. icloud.nix declares the icloud secrets profile with ICLOUD_APP_PASSWORD in mirazo-logins and ICLOUD_SESSION in mirazo-sessions, and actions apple:sign-in and apple:inventory. Built: the icloud shell application wrapping migration-python, pass-cli, secretspec, governance-authorize, coreutils, gnutar and gzip, built only while migration.checked succeeds. Run: icloud login then icloud inventory OUT.json. Changed: the account declaration or a pinned pyicloud version. Retired: delete the account once migration.sources.apple-mirazo is empty and it is closed.",
      cites := ["nix", "privacy"] },
    { kind := .pipeline,
      body := "The module has no check of its own; it participates in the repository pipeline through evaluation and the migration module. The icloud package body is prefixed with builtins.seq top.migration.checked, so the wrapper only builds while the migration declarations cover the retiring account. The account declaration is checked by the accounts module against its plan, login address and payment rules. checks.secretspec-toml holds the icloud profile's secret shapes, checks.module-contract holds the module identity, and checks.papers holds this paper. The Apple and iCloud hosts are declared in the claude module's network allowlist so a cloud session can perform the sign-in and inventory. The actual login and inventory run by hand on a machine where the owner can receive the Apple code, because the second factor is deliberately human.",
      cites := ["nix", "pyicloud"] },
    { kind := .agents,
      body := "upkeep owns the module: the account declaration, the secrets profile, the governance actions and the icloud wrapper and Python helper. security reviews it because the wrapper handles the account password and a trusted iCloud session: the password is piped from pass-cli on stdin and never printed or stored, the session is tarred, base64 encoded and saved through secretspec into the owner's Proton Pass vault, the temporary work directory is mode 700 and removed by trap, and the governance actions require authorization before sign-in or inventory. review holds the declaration and the inventory schema. The owner performs the human steps: creating the app-specific password in Apple's account settings and reading the 2FA code off a trusted device into the relay FIFO.",
      cites := ["privacy", "app-specific"] },
    { kind := .tools,
      body := "icloud login runs governance-authorize for apple:sign-in, restores any stored session into a private cookie directory, creates a mode-600 FIFO at ICLOUD_CODE_FIFO or /tmp/icloud-2fa-code, reads the password from the Proton Pass login item and pipes it to _icloud.py login, then saves the trusted session back to the vault. icloud inventory runs governance-authorize for apple:inventory, restores the session, reads the password the same way and writes a JSON report to OUT.json, printing only counts and storage usage. Inside _icloud.py, pyicloud starts with authentication disabled, a ProxiedWebSocket routes Apple's trusted-device push websocket through HTTPS_PROXY using a CONNECT tunnel, and validate checks an SMS code with the mode it was requested with, falling back to the trusted-device endpoint once if needed. Each inventory service is guarded so one failure does not hide the rest.",
      cites := ["pyicloud", "privacy"] },
    { kind := .data,
      body := "The declaration data is the Apple account: provider apple, plan icloud, owner mirazo, status retiring, payment pending on the owner's own card until closure, login item Apple and Proton address zachariah.oshodi@protonmail.com. The secrets are an app-specific password item of kind api-token from a human console credential, optional, used by imapsync and vdirsyncer for IMAP, CardDAV and CalDAV, and a trusted iCloud session of kind oauth-session stored as base64 tar.gz of pyicloud's cookies. The inventory output is OUT.json kept by the owner: storage used and total bytes and bytes by media, photo count, contacts count, calendar titles, notes count, reminder list titles, Drive root listing, and every Hide My Email relay with label, note, address and active flag. No password, cookie or inventory is stored in the repository.",
      cites := ["privacy", "app-specific", "protonpass"] },
    { kind := .design,
      body := "The module has two layers. The Nix layer declares the account through the shared accounts module, declares the two secrets, and exposes sign-in and inventory as governance actions with effects session and read. The icloud shell application owns the flow: a private temporary directory, a restore function that runs secretspec so the session expands there, a save function that writes the session to Proton Pass, and a dispatch that authorizes, runs Python isolated, and cleans up. The Python helper adapts the pinned pyicloud to this environment: it replaces the trusted-device bridge's websocket factory with a proxy-aware subclass, asks Apple for a code when 2FA is required, falls back to SMS if the device prompt cannot start, validates the code with the correct mode, trusts the session, and guards every inventory call so partial failures are reported as error objects.",
      cites := ["pyicloud", "nix", "app-specific"] },
    { kind := .guarantees,
      body := "The module states no Lean theorems. Its wrapper enforces: the icloud package only builds while migration.checked holds; both commands call governance-authorize before touching the account; the password is read from pass-cli and passed on stdin, never printed or written to disk; the temporary directory is mode 700 and removed on exit; the trusted session is only stored through secretspec in the owner's vault; the code FIFO is mode 600 and removed after login; the inventory JSON stays in the path the owner chooses while stdout prints only summary counts; and each inventory section is guarded so one error becomes an error field rather than aborting the report.",
      cites := ["pyicloud", "protonpass"] },
    { kind := .performance,
      body := "No perf target is declared. Sign-in and inventory are network bound: pyicloud authenticates to Apple, may wait for a code from the owner's device or SMS, and then queries storage, photos, contacts, calendars, notes, reminders, Drive and Hide My Email one after another. The trusted session is restored at the start of each run and saved at the end so a later inventory needs no second factor while Apple trusts the session. The wrapper adds negligible local work: one tar and base64 pass over the cookie directory. The migration's larger transfers use the separate app-specific password with imapsync and vdirsyncer rather than this command, so the module measures nothing and has no timing budget.",
      cites := ["pyicloud", "app-specific"] },
    { kind := .priorWork,
      body := "pyicloud is the client library this module wraps, and its trusted-device bridge is the mechanism the proxy-aware websocket subclass adapts. Apple's Data and Privacy portal is where a full copy of the account's data is requested, one of the plan's declared capabilities. Apple's support documentation on app-specific passwords is the basis for using IMAP, CardDAV and CalDAV with an app-specific credential, and those three protocols are specified in RFC 3501 for IMAP, RFC 4791 for CalDAV and RFC 6352 for CardDAV. Dolstra's purely functional deployment model is why the account, secrets and governance actions are declared in Nix rather than in a script, and Proton Pass is the vault that holds the login item, the app-specific password item and the trusted session.",
      cites := ["pyicloud", "privacy", "app-specific", "imap", "caldav", "carddav", "nix", "protonpass"] },
    { kind := .gaps,
      body := "Several gaps remain. First, the module has no Lean model or module-specific Lean check; its guarantees are in the wrapper and the Python helper. Second, the retiring account depends on the migration module emptying it, and the app-specific password is still a human console credential the owner must create and paste; the trusted session is optional and expires, requiring another owner code. Third, the pinned pyicloud has protocol quirks worked around in _icloud.py, including the SMS validation mode and the proxied trusted-device websocket, so a library upgrade must revisit those adapters. Fourth, inventory reads only the Drive root directory listing rather than walking every file, and does not download content. Fifth, there is no automated test of the icloud command against Apple, so a live sign-in remains a manual smoke step.",
      cites := ["pyicloud", "privacy"] }
  ],
  citations := [
    { key := "privacy", title := "Apple Data and Privacy", authors := ["Apple Inc."], year := 2026, source := .url "https://privacy.apple.com/" },
    { key := "app-specific", title := "How to use app-specific passwords", authors := ["Apple Inc."], year := 2026, source := .url "https://support.apple.com/en-us/102654" },
    { key := "pyicloud", title := "pyicloud: A Python wrapper for Apple's iCloud API", authors := ["picklepete", "pyicloud contributors"], year := 2026, source := .url "https://github.com/picklepete/pyicloud" },
    { key := "imap", title := "INTERNET MESSAGE ACCESS PROTOCOL - VERSION 4rev1", authors := ["Mark Crispin"], year := 2003, source := .url "https://www.rfc-editor.org/rfc/rfc3501" },
    { key := "caldav", title := "Calendaring Extensions to WebDAV (CalDAV)", authors := ["Cyrus Daboo"], year := 2007, source := .url "https://www.rfc-editor.org/rfc/rfc4791" },
    { key := "carddav", title := "vCard Extensions to WebDAV (CardDAV)", authors := ["Cyrus Daboo"], year := 2011, source := .url "https://www.rfc-editor.org/rfc/rfc6352" },
    { key := "nix", title := "The Purely Functional Software Deployment Model", authors := ["Eelco Dolstra"], year := 2006, source := .url "https://edolstra.github.io/pubs/phd-thesis.pdf" },
    { key := "protonpass", title := "Proton Pass documentation", authors := ["Proton AG"], year := 2026, source := .url "https://proton.me/support/pass" }
  ],
  theorems := [],
  perf := [],
  checks := ["module-contract", "papers", "secretspec-toml"],
  packages := [],
  agents := ["upkeep", "security", "review"]
}
