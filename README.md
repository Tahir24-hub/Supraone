<div align="center">

# SUPRA Client

**An open-source Minecraft client and launcher built on the OneClient codebase.**

A customized launcher experience with Minecraft instance management, mod browsing, and client features.

</div>

> **Upstream and license notice:** SUPRA Client is based on [Polyfrost/OneLauncher](https://github.com/Polyfrost/OneLauncher) and retains its GPL-3.0-only license. This project is not an official Polyfrost product. See [LICENSE](LICENSE) and [ATTRIBUTION.md](ATTRIBUTION.md) for license and third-party notices. If you distribute modified binaries, comply with GPL-3.0 source and notice requirements.

## Building

The project is a Rust workspace and currently targets Rust 1.97 or later.

```sh
# Run the launcher
cargo run -p oneclient_app

# Build a release binary
cargo build -p oneclient_app --release
```

## Packaging

Install cargo-packager, then build and package for your current platform:

```sh
cargo install cargo-packager --locked
cargo build --release -p oneclient_app
cargo packager --release -p oneclient_app --formats <targets>
```

Supported packaging targets depend on the operating system and the upstream packaging configuration.

## Project status

SUPRA Client is under active rebranding and customization. Some internal Rust crate names and upstream components may still retain their original OneClient names while compatibility and build stability are preserved.
