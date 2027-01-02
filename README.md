<p align="center">
  <img src="amane.svg" alt="amane logo" width="128">
</p>

<h1 align="center">amane</h1>

<p align="center">
  <img src="https://img.shields.io/badge/version-0.1.4-de7979" alt="version 0.1.4">
  <img src="https://img.shields.io/badge/status-experimental-7c1f1f" alt="status: experimental">
  <img src="https://img.shields.io/badge/rust-2024_edition-16151d?logo=rust&logoColor=white" alt="rust 2024 edition">
</p>

Amane is a Rust library for building Wayland desktop shells, like bars, panels and launchers. You write your shell in plain Rust, and the `amane` CLI builds and runs it for you. And it's 🚀⚡️BBLAAAZZINGGLYY FAST⚡️🚀 (so funny)

Keep in mind, Amane is still early (0.1) and experimental, so things will break and change.

## Documentation

The full guide is at [mystiafin.github.io/amane](https://mystiafin.github.io/amane/). It walks you from your first shell through layout, widgets, input and animation, plus the built-in services for audio, network, bluetooth, notifications and workspaces.

## Installation

You need a Wayland compositor that supports wlr-layer-shell, for example niri, Hyprland or Sway. GNOME doesn't support it, so Amane won't work there.

### NixOS

```sh
nix profile install github:MystiaFin/amane
```

### Other distributions

Install Rust and the [system libraries](https://mystiafin.github.io/amane/installation.html#other-distributions) first, Amane needs both to build your shell. Then download the CLI (x86_64 only):

```sh
mkdir -p ~/.local/bin
curl -fL https://github.com/MystiaFin/amane/releases/latest/download/amane-x86_64-linux.tar.gz | tar -xz -C ~/.local/bin
```

Make sure `~/.local/bin` is on your `PATH`.

### In your own Rust project

If you don't want the CLI, add Amane from [crates.io](https://crates.io/crates/amane) to your own project:

```sh
cargo add amane
```

You still need the system libraries above. Then `cargo run` starts your shell like any other Rust program.

The [installation page](https://mystiafin.github.io/amane/installation.html) also covers NixOS flakes, building from source and updating.

## Discussions
The GitHub discussions page is open. <br />
And the Discord server also exist. https://discord.gg/6SN7zaZnSQ
