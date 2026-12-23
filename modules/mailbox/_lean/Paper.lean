/-
The mailbox module's paper: Proton Mail Bridge over IMAP and SMTP on the
loopback, the scoped reader for confirmation links and mailbox cards, the
recurring-charge tally and owner-approved notice batches, and the Lean rule
that no card may send.
Checked by checks.paper-mailbox (../../repo/papers.nix).
-/
open Kagamizo.Paper

def paper : Paper := {
  module := "mailbox",
  title := "Proton Mail over Bridge: scoped confirmation links, expiring mailbox cards, a recurring-charge tally and owner-approved notices",
  abstract := "Accounts need the confirmation links and receipts that arrive by mail, yet handing an agent the whole mailbox would expose every message the owner has. This module runs Proton Mail Bridge headless on the loopback with its vault key and session kept in Proton Pass, and reads mail only under declared scopes: a provider's sender domains, hosts and path for a confirmation link, a mailbox card that names one address, its admitted senders, allowed fields and last day, a recurring-charge tally written to a private file, and notice batches sent only after the owner approves their SHA-256 digest. Lean proves that no card may send and that every card is delivered and held by the entity it serves.",
  authors := ["upkeep"],
  date := "2026-12-23",
  sections := [
    { kind := .purpose,
      body := "Signing up for a service or approving a bank login often waits on one link in an email, and the owner's books need the receipts, renewal notices and bills buried in years of mail. A general mail reader gives an agent far more than that: every sender, every body and the ability to write in the owner's name. The module makes the mailbox usable through narrow declared scopes. Proton Mail Bridge serves the Proton account over loopback IMAP and SMTP, and the mailbox program reads from it only what a declaration admits: a provider's confirmation link, a card's addressed and sender-limited mail, or an aggregate tally, while sending remains an owner-approved batch.",
      cites := ["proton-bridge", "rfc3501"] },
    { kind := .lifecycle,
      body := "Declared: mailbox.senders.<provider> gives the sender domains, allowed link hosts and optional path prefix; mailbox.cards.<card> gives an address on a declared domain, admitted sender domains, allowed capabilities, the one holder team and the last day; mailbox.approvedBatches lists SHA-256 digests of notice batches the owner approved. Built: a Rust crate baked with the cards JSON, a keychain stand-in named pass, and wrappers that set a private HOME and read secretspec profile proton-bridge. Run: login signs Bridge in with the Proton login item's password and 2FA code, then read, link, senders, recurring, notices, draft or send use the stored session. Changed: a card or sender declaration and a rebuild. Retired: deleting the card stops its holder's scope; deleting the module removes the service.",
      cites := ["nix", "proton-bridge", "rfc6238"] },
    { kind := .pipeline,
      body := "checks.mailbox compiles the crate's tests and runs a Nix check that scans main.rs for every command and flag sent to Bridge and requires each to be declared in bridgeCommands and bridgeFlags against the pinned Bridge catalog; it also exercises the keychain stand-in and its secretspec stub, proving the vault key reaches Proton Pass while the local store keeps only empty markers and other entries are refused. checks.mailbox-cards renders the declared cards as Lean facts after Cards.lean and decides sound cards. checks.paper-mailbox holds this paper; languages, languages-ratchet, paths, paths-scan, plan and secretspec-toml hold the tree, paths, plan and secret declarations. The live mailbox is never touched in CI.",
      cites := ["lean", "nix", "rfc3501"] },
    { kind := .agents,
      body := "upkeep owns the Rust driver, the cards and the Lean model, and security reviews the boundary because Bridge exposes the entire mailbox to the machine once signed in and its info output carries the IMAP password. review holds the card rule and the approval digest because a scope error leaks mail or a bad batch sends in the owner's name. accounting-jingzo holds the first card, receipts@jingzo.org, for receipts, renewals and bills until 2027-01-31, and may read headers and bodies and draft replies but not send. Governance actions split login (session), inventory, recurring and read-card (read), and send (write); every wrapper calls governance-authorize before running the driver.",
      cites := ["proton-bridge", "rfc6238", "nix"] },
    { kind := .tools,
      body := "mailbox login starts Bridge with --cli, disables autoupdates and telemetry, and signs in with the login item's password and TOTP or owner-entered code. link returns only the newest https link on a declared host and path from declared sender domains to the account's address, in the last N minutes, on stdout. senders prints per-domain counts and subject flags from headers only. recurring fetches headers in 500-message chunks and bodies only for subjects that look like charges, writing a JSON tally to a mode-600 file and printing counts only. read writes the messages a card admits to a mode-600 file and prints the count. draft appends a reply from the card's address to someone who wrote to it into a batch file. notices builds cancellation notices for tally entries marked cancel; send transmits a batch only when its SHA-256 is in approvedBatches, logging Message-IDs.",
      cites := ["rfc3501", "rfc5321", "rfc5322", "sha256"] },
    { kind := .data,
      body := "Inputs are the account declarations in accounts.held that have a login email and a mailbox sender declaration, the sender and card options, and the owner's mail served by Bridge. A card's data is its address, admitted sender domains (a subdomain counts), may list (headers, bodies, draft, send), holder and until date; the reader emits one JSON object per admitted message with from, date, subject and optionally a body truncated at 20,000 characters. The recurring tally holds merchant domain, kind (bill, subscription, receipt), cadence, charge count, dates, last amount, per-month estimate, cards, recipient addresses, up to three cancel links stripped of query tokens, and human contacts; the decisions file adds keep, cancel or null. Notice batches are JSON arrays of from, to, subject and body.",
      cites := ["rfc5322", "sha256", "proton-bridge"] },
    { kind := .design,
      body := "Lean's Cards.lean models May, Card and the predicates unique, cardOk and sound: each card is delivered to a declared mailbox or catch-all, its holder serves the domain owner, its may list is non-empty and lacks send, and no two cards share an address. Rust's cards.rs mirrors that boundary at runtime: admits checks expiry, recipient headers, sender domains with a dot boundary and the card's may list; view releases bodies only when the card allows them; draft accepts only a reply to a sender in the card's read output, a one-line subject and a bounded body. Bridge runs under a private HOME with a cleared environment and only the pass stand-in on PATH; lib.rs isolates the caller's secretspec environment under Bridge and stages secrets through files in a mode-700 directory.",
      cites := ["lean", "nix", "rfc3501", "sha256"] },
    { kind := .guarantees,
      body := "no_card_sends: in any sound set of cards, no card's may list contains send, so a card holder cannot send mail until sending within a card's limits is built and proved; mail leaves only as a batch whose SHA-256 the owner recorded in mailbox.approvedBatches. holder_serves_the_owner: every sound card's holder serves the entity that owns its address domain, so mail is not handed across entities. card_is_delivered: every sound card's address lands in a declared mailbox or catch-all, so a card never points at an address nothing reads. The Rust tests additionally hold the reader to expiry, exact-address matching, sender-subdomain and look-alike rejection, body gating and reply-only drafting; the Nix check holds Bridge invocations to the declared catalog.",
      cites := ["lean", "sha256"] },
    { kind := .performance,
      body := "One perf target is declared: mailbox-build, kind build, attribute packages.x86_64-linux.mailbox-run. It is the cargo release build of the IMAP reader and keychain stand-in, with crates locked by Cargo.lock; the number moves with the dependency set and especially native-tls and OpenSSL linking, not with mailbox size. Runtime work is not a perf target: Bridge syncs the mailbox before IMAP serves it, read_card fetches only the UIDs matching the card's address in 200-message chunks, recurring fetches headers in 500-message chunks and bodies only for charge-like subjects in 100-message chunks, and the Lean card decision is trivial over a handful of cards. The crate tests and the Nix keychain check take seconds.",
      cites := ["lean", "nix", "rfc3501"] },
    { kind := .priorWork,
      body := "The module builds on IMAP as specified in RFC 3501 and SMTP as specified in RFC 5321, with message headers parsed under RFC 5322 and mailparse; Proton Mail Bridge is the upstream local bridge that turns the Proton account into those standard protocols, and its own documentation describes the CLI and keychain model this module pins. TOTP follows RFC 6238 for the login item's second factor. The approved-batch digest uses SHA-256 as standardized in FIPS 180-4. Nix's purely functional deployment model pins Bridge and the crate, and Lean 4 makes the card boundary a kernel-checked theorem rather than a comment; the keychain stand-in follows the pass-store layout Docker's credential helper uses.",
      cites := ["rfc3501", "rfc5321", "rfc5322", "rfc6238", "proton-bridge", "sha256", "nix", "lean"] },
    { kind := .gaps,
      body := "Four gaps remain. First, no card may send and cards cannot be handed out by agents yet: the plan item apps/agent-mail is blocked on the owner's decision between Proton business SMTP and a Cloudflare-routed subdomain, and sending is only owner-approved notice batches. Second, Bridge serves the whole mailbox to the machine, so the scope lives in the reader rather than in the account; a bug in the reader is the boundary, which is why the cards are small and the check holds the declared commands. Third, login still needs the owner for a 2FA code or human verification, and accounts with a separate mailbox password or a security key are refused rather than supported. Fourth, recurring classification is heuristic over subjects and bodies and its tally is only as good as the merchant mail.",
      cites := ["rfc3501", "rfc5321", "proton-bridge"] }
  ],
  citations := [
    { key := "lean", title := "The Lean 4 Theorem Prover and Programming Language", authors := ["Leonardo de Moura", "Sebastian Ullrich"], year := 2021, source := .doi "10.1007/978-3-030-79876-5_37" },
    { key := "nix", title := "The Purely Functional Software Deployment Model", authors := ["Eelco Dolstra"], year := 2006, source := .url "https://edolstra.github.io/pubs/phd-thesis.pdf" },
    { key := "rfc3501", title := "RFC 3501: INTERNET MESSAGE ACCESS PROTOCOL - VERSION 4rev1", authors := ["Mark Crispin"], year := 2003, source := .url "https://www.rfc-editor.org/rfc/rfc3501" },
    { key := "rfc5321", title := "RFC 5321: Simple Mail Transfer Protocol", authors := ["John Klensin"], year := 2008, source := .url "https://www.rfc-editor.org/rfc/rfc5321" },
    { key := "rfc5322", title := "RFC 5322: Internet Message Format", authors := ["Peter W. Resnick"], year := 2008, source := .url "https://www.rfc-editor.org/rfc/rfc5322" },
    { key := "rfc6238", title := "RFC 6238: TOTP: Time-Based One-Time Password Algorithm", authors := ["David M'Raihi", "Salah Machani", "Johan Rydell", "David Pei", "Frank Hoornaert"], year := 2011, source := .url "https://www.rfc-editor.org/rfc/rfc6238" },
    { key := "proton-bridge", title := "Proton Mail Bridge documentation", authors := ["Proton AG"], year := 2026, source := .url "https://proton.me/support/bridge" },
    { key := "sha256", title := "FIPS PUB 180-4: Secure Hash Standard (SHS)", authors := ["National Institute of Standards and Technology"], year := 2015, source := .doi "10.6028/NIST.FIPS.180-4" }
  ],
  theorems := ["no_card_sends", "holder_serves_the_owner", "card_is_delivered"],
  perf := ["mailbox-build"],
  checks := ["mailbox", "mailbox-cards", "paper-mailbox", "languages", "languages-ratchet", "paths", "paths-scan", "plan", "secretspec-toml"],
  packages := ["mailbox", "mailbox-inner", "mailbox-run"],
  agents := ["upkeep", "review", "security", "accounting-jingzo"]
}
