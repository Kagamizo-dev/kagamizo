/-
The Steam profile (modules/steam/steam.nix): the tuning the dedicated NixOS
profile must carry, and the startup properties its VM variant must keep.
Nix renders `profile : Tuning` and `vm : Vm` after this file and Lean decides
`Tuning.complete profile` and `Vm.fast vm` by the kernel.
-/
namespace Kagamizo.Steam

/-- What the Steam profile enables and tunes. `swappiness` and `maxMapCount`
are the kernel's `vm.swappiness` and `vm.max_map_count`; `splitLockOff` is
`split_lock_detect=off` on the kernel command line. -/
structure Tuning where
  steam : Bool
  gamescope : Bool
  gamemode : Bool
  mangohud : Bool
  protontricks : Bool
  graphics32 : Bool
  bigPicture : Bool
  swappiness : Nat
  maxMapCount : Nat
  splitLockOff : Bool
  deriving DecidableEq, Repr

/-- The gaming session and its tools: Steam, gamescope, gamemode, MangoHud,
protontricks, 32-bit graphics, and Big Picture as the default session. -/
def Tuning.gaming (t : Tuning) : Bool :=
  t.steam && t.gamescope && t.gamemode && t.mangohud && t.protontricks &&
  t.graphics32 && t.bigPicture

/-- The tuning that keeps games responsive: low swap pressure, enough memory
mappings for Proton titles, and split-lock detection off. -/
def Tuning.lowLatency (t : Tuning) : Bool :=
  decide (t.swappiness ≤ 10) && decide (t.maxMapCount ≥ 2147483642) &&
  t.splitLockOff

/-- Everything the profile promises. -/
def Tuning.complete (t : Tuning) : Bool := t.gaming && t.lowLatency

/-- The VM variant's startup choices. -/
structure Vm where
  directBoot : Bool
  hostStore : Bool
  rootTmpfs : Bool
  writableStore : Bool
  forceAccel : Bool
  guestAgent : Bool
  memoryMb : Nat
  cores : Nat
  graphics : Bool
  deriving DecidableEq, Repr

/-- A fast VM boots the kernel directly, shares the host store read-only,
keeps its root in RAM, forces hardware acceleration, skips the guest agent,
has a graphics device and enough memory and cores. -/
def Vm.fast (v : Vm) : Bool :=
  v.directBoot && v.hostStore && v.rootTmpfs && !v.writableStore &&
  v.forceAccel && !v.guestAgent && v.graphics &&
  decide (v.memoryMb ≥ 4096) && decide (v.cores ≥ 2)

/-- A complete profile has the gaming session. -/
theorem complete_gaming (t : Tuning) (h : t.complete = true) : t.gaming = true := by
  simp_all [Tuning.complete]

/-- A complete profile has the low-latency kernel tuning. -/
theorem complete_lowLatency (t : Tuning) (h : t.complete = true) : t.lowLatency = true := by
  simp_all [Tuning.complete]

/-- A complete profile enables Steam itself: the first promise is never
optional, so any later change that drops it fails `complete`. -/
theorem complete_implies_steam (t : Tuning) (h : t.complete = true) : t.steam = true := by
  have g := complete_gaming t h
  simp_all [Tuning.gaming]

/-- A fast VM boots the kernel directly (no bootloader stage). -/
theorem fast_directBoot (v : Vm) (h : v.fast = true) : v.directBoot = true := by
  simp_all [Vm.fast]

/-- A fast VM keeps its root in RAM and never writes the host store. -/
theorem fast_rootInRam (v : Vm) (h : v.fast = true) : v.rootTmpfs = true ∧ v.writableStore = false := by
  simp_all [Vm.fast]

/-- A fast VM skips the guest agent and has a graphics device, so the
graphical target is reached without a daemon that the test does not use. -/
theorem fast_noAgent (v : Vm) (h : v.fast = true) : v.guestAgent = false ∧ v.graphics = true := by
  simp_all [Vm.fast]

end Kagamizo.Steam
