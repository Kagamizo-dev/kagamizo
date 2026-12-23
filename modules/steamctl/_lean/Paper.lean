/-
The steamctl module's paper: the Steam lifecycle as one typed CLI.
Checked by checks.paper-steamctl (modules/repo/papers.nix).
-/
open Kagamizo.Paper

def paper : Paper := {
  module := "steamctl",
  title := "The Steam lifecycle as one typed CLI: store, deals, library and profile as a stable JSON surface an agent can index",
  abstract := "steamctl is the Steam lifecycle as one command-line surface: store search, app details, deals and featured shelves read from the public store API, and the account's library and public profile read from the Web API with a key kept in Proton Pass. Every command is one row of a declared action table that Nix renders into the Rust binary, the Cedar action set and the Lean model, so the three cannot drift. Lean proves the surface only reads, that every key it uses is a declared secret, and that every deployment target of the Steam lifecycle opens a session on a real GPU.",
  authors := ["upkeep", "review"],
  date := "2026-12-23",
  sections := [
    { kind := .purpose,
      body := "Steam's own client answers a person, not an agent: the store, the shelves, the library and the profile live behind a 32-bit client, a web page, and a Web API whose answers are shaped for Valve's UI. An agent that wants to know what is on sale, what an app costs in a country, or what the owner already owns has no stable surface to ask. steamctl is that surface: one CLI whose every command is typed, whose every answer is our own JSON, and whose access is declared once and checked by Cedar and Lean. It complements the client (modules/steam): the client plays, steamctl indexes.",
      cites := ["steam-web-api", "steam-tui"] },
    { kind := .lifecycle,
      body := "Declared: steamctl.actions.<name> = { effect; endpoint; needsKey; keyVar; description; }, steamctl.endpoints.<name> (URL templates with {placeholders}) and steamctl.deployments (bare metal, the VM, the host app, each with a session and a GPU) in steamctl.nix. Built: packages.steamctl from ./_src, with the action table, curl, governance-authorize, secretspec and the generated secretspec.toml baked in. Run: `nix run .#steamctl -- <command>`; the public reads need no key, the library and player reads re-execute under `secretspec run --profile steam`. Changed: a new command is one row of the table plus its arm in the Rust; the Lean model and the Cedar actions follow from the table. Retired: removing a row removes the command, the action and the proof obligation together.",
      cites := ["steam-web-api", "lean4"] },
    { kind := .pipeline,
      body := "checks.steamctl runs the crate's tests: the JSON reader round-trips and refuses malformed input, endpoints fill and refuse a missing placeholder, and each typed model reads a captured shape of Steam's answer. checks.steamctl-rules renders the action table, the key variables and the deployments as Lean facts and has the kernel decide actions_read_only, keys_declared and deployments_have_sessions. checks.paper-steamctl holds this paper to the module, checks.languages and checks.paths-scan hold the files to Rust and to declared paths, and checks.governance-cedar holds every steamctl action to the Cedar policy. Live reads were confirmed from the session: search, app, deals and the typed missing-key error for library.",
      cites := ["lean4", "steam-web-api"] },
    { kind := .agents,
      body := "upkeep owns the surface: the action table, the JSON reader, the typed models and the endpoints. review holds every change to the table and the models to the checks. Agents call the CLI under governance: each command is a read action on steam-mirazo, granted to the person who controls that entity; the base policy forbids an agent spending, destroying or signing in, so an agent can browse and index but never buy, and the surface has no purchase command at all. The owner's only manual step in this module is creating the Web API key once, in Steam's own console, which is a declared console-credential gap.",
      cites := ["steam-web-api"] },
    { kind := .tools,
      body := "The module builds one program, `steamctl`, and exposes it as nix run .#steamctl. Its commands are schema (the action table and endpoints as JSON), search QUERY, app APPID, meta APPID (languages with full audio, categories, genres, controller support, minimum and recommended requirements for PC and Linux, Metacritic, review count, content descriptors), deck APPID (Steam Deck and SteamOS compatibility with the store's own test results), proton APPID (ProtonDB's tier, confidence and report count), regions APPID (the same app priced in each declared country), deals, featured, library and player, each taking --limit, --cc or --steamid where they apply. Transport is curl, pinned by Nix and baked in as a constant, the way ../media-gen pins ffmpeg; the JSON is read by the crate's own reader, so the crate has no dependencies. Governance is governance-authorize, baked in and run before every command but schema. Secrets are secretspec, which resolves the Web API key and the SteamID from Proton Pass under the steam profile and hands them to the child process only.",
      cites := ["steam-tui", "steam-web-api"] },
    { kind := .data,
      body := "The data is the answer surface: for a search, each hit's appid, name, price in the currency's smallest unit with the discount computed, and the three platforms; for a meta read, the languages Steam lists (each marked full-audio or not), categories, genres, controller support, the minimum and recommended requirements as plain lines for PC and Linux, Metacritic, the review count and the content descriptors; for a deck read, the verified, playable or unsupported rating with the store's own test results; for a proton read, ProtonDB's tier, best and trending tier, confidence, score and report count; for a regions read, the same app's price in each declared country; for an app, its store record with price, release, genres, metacritic and platforms; for a deal, the appid, name, discount, original and final price; for the library, the owned games with playtime in minutes and hours; for the player, the SteamID64, name, profile URL and state. The action table and the endpoint templates are data too, rendered from Nix. Nothing personal is stored: the key and the SteamID live in Proton Pass, and the repository holds only their names and the item titles they are read from.",
      cites := ["steam-web-api"] },
    { kind := .design,
      body := "Lean (Steamctl.lean) models an Action (name, effect, key requirement, key variable, endpoint) and a Deployment (name, kind, session, GPU), and states the rules: readOnly, keysDeclared, and a soundness predicate over the three. Rust (./_src) splits the JSON reader (json.rs), the typed records (model.rs), the endpoints and errors (api.rs) and the command surface (lib.rs, main.rs); the action table is read at startup from the JSON Nix baked in, so adding a command does not change the binary's shape. Nix types the actions, endpoints and deployments, derives the Cedar actions from the same table, and bakes curl, governance, secretspec and the spec path in as constants; no shell wrapper is involved, which is also what the language rule asks.",
      cites := ["lean4", "steam-tui"] },
    { kind := .guarantees,
      body := "checks.steamctl-rules decides actions_read_only, keys_declared and deployments_have_sessions for the declared table. The structural theorems in Steamctl.lean explain them: read_only_no_spend proves a read-only surface contains no spending action, read_only_no_session proves it contains no sign-in action (that belongs to the profile's own governed action), key_var_declared proves a key-bearing command names a variable in the declared key list, so no key is read from an undeclared name, and deployment_gpu proves every deployment target carries a real GPU, so no target needs a passthrough to open Steam. Together they make the surface's promise checkable: browse and index freely, never spend, never sign in, and run on the machine's own graphics.",
      cites := ["lean4"] },
    { kind := .performance,
      body := "No perf target is declared for this module. The costs that matter are the network and the parser, not the binary: one curl per command, twenty-five seconds' timeout, and a single pass of the JSON reader over the answer; the crate has no dependencies and builds in seconds. Measured in the session: a search answered in about a second including curl, a deals read the same, an app read the same; the library read stops at the typed missing-key error before any request. What would move it is Steam's own latency and the size of the answer, not this code; a perf target for a rehearsed answer is a gap.",
      cites := ["steam-web-api"] },
    { kind := .priorWork,
      body := "steam-tui showed that Steam's surface can be driven from a terminal: it reads the store and the library and draws them, which is the proof that a CLI over Steam is useful. This module takes the opposite shape on purpose: not a drawn interface but a typed JSON surface an agent can index, with the action table declared once and checked by Lean and Cedar. Valve's Steam Web API documentation is the source for the endpoints, their parameters and the shapes this module reads; Valve's Deck compatibility review is the source of the verified, playable and unsupported categories the deck command reports, and ProtonDB is the community record of how a game actually runs under Proton, which the proton command summarises rather than guessing. Freedesktop's basedir convention is the reason the key and the SteamID live in Proton Pass rather than in a config file, the same rule the repository's paths module enforces. Lean 4 makes the surface's promises kernel-checked rather than documented.",
      cites := ["steam-tui", "steam-web-api", "deck-compat", "protondb", "lean4"] },
    { kind := .gaps,
      body := "The library and player reads need a Steam Web API key the owner creates once at steamcommunity.com/dev/apikey; until then they stop at a typed error naming the item, and the key is declared optional in the steam secretspec profile. api.steampowered.com answered HTTP 403 from this session's egress, so the two key-bearing reads are unverified live here and must be tried from the owner's machine. The metadata reads are held to captured answers: the appdetails, Deck and ProtonDB responses for Hades II are committed in ./_src/fixtures and parsed by the tests, so a moved field fails the build; the Steam Deck report and ProtonDB are read from endpoints Valve and the ProtonDB community publish, not from a contract. Regions read only the price a country's store shows, not regional restrictions. Purchases, wishlist and review writes are deliberately absent: the surface is read-only by proof, and a purchase would need a spend action, a card and the owner's approval. Achievements, friend lists, workshop items and per-game performance numbers (frame rates) are not wrapped; the requirements text and ProtonDB tier are the evidence available. The CLI is JSON over stdio; an MCP server for agents that speak it is a gap.",
      cites := ["steam-web-api", "steam-tui"] }
  ],
  citations := [
    { key := "steam-web-api", title := "Steam Web API documentation", authors := ["Valve Corporation"], year := 2025,
      source := .url "https://steamcommunity.com/dev" },
    { key := "steam-tui", title := "steam-tui: a TUI for the Steam store and library", authors := ["Rekka"], year := 2024,
      source := .url "https://github.com/Rekka-1/steam-tui" },
    { key := "deck-compat", title := "Steam Deck Compatibility Review", authors := ["Valve Corporation"], year := 2025,
      source := .url "https://www.steamdeck.com/en/verified" },
    { key := "protondb", title := "ProtonDB: crowd-sourced Linux and Proton compatibility reports", authors := ["ProtonDB contributors"], year := 2025,
      source := .url "https://www.protondb.com" },
    { key := "lean4", title := "The Lean 4 Theorem Prover and Programming Language", authors := ["Leonardo de Moura", "Sebastian Ullrich"], year := 2021,
      source := .doi "10.1007/978-3-030-79876-5_37" }
  ],
  theorems := ["read_only_no_spend", "read_only_no_session", "key_var_declared", "deployment_gpu"],
  perf := [],
  checks := ["steamctl", "steamctl-rules", "paper-steamctl"],
  packages := ["steamctl"],
  agents := ["upkeep", "review"]
}
