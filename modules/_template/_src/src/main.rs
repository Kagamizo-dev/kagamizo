//! The example module's binary: prints the message Nix baked in at build
//! time (EXAMPLE_MESSAGE, set in default.nix), so the declaration and the
//! running program cannot disagree.

fn main() {
    println!("example: {}", env!("EXAMPLE_MESSAGE"));
}
