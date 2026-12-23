//! `steam-vm-boot`: the boot benchmark (what `nix run .#steam-vm-boot`
//! runs for the perf record). It prints only the milliseconds to stdout.
fn main() {
    std::process::exit(steam_profile::run(
        steam_profile::Mode::BootTest,
        steam_profile::default_timeout(),
        false,
    ));
}
