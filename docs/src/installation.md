# Installation

Amane comes as one command, `amane`. The command carries a full copy of the library inside it. It builds your shell from your config folder, so you never set up a Cargo project yourself.

## NixOS

The repository is a flake. Its package wraps `amane` with everything it needs at build time (cargo, rustc, pkg-config, and the system libraries), so there's nothing else to install.

To try it without installing:

```sh
nix run github:MystiaFin/amane -- new
```

To install it for your user:

```sh
nix profile install github:MystiaFin/amane
```

By default, `amane` is built from source. There's also the option to use the pre-built binary, built by the GitHub CI, through installing `amane-bin` instead.

To install it system-wide, add it to your flake inputs:

```nix
{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    amane = {
      url = "github:MystiaFin/amane";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { nixpkgs, amane, ... }: {
    nixosConfigurations.your-host = nixpkgs.lib.nixosSystem {
      system = "x86_64-linux";
      modules = [
        ./configuration.nix
        {
          environment.systemPackages = [ amane.packages.x86_64-linux.default ];
        }
      ];
    };
  };
}
```

Replace `your-host` with your host's name, then rebuild.

The `follows` line builds Amane with your system's nixpkgs, so it uses the same glibc as your graphics driver. Without it, the shell can fail to find your GPU.

## Other distributions

You need a Rust toolchain, a C compiler, `pkg-config`, and these libraries with their development headers:

| Library | Debian / Ubuntu | Arch |
|---|---|---|
| Wayland | `libwayland-dev` | `wayland` |
| xkbcommon | `libxkbcommon-dev` | `libxkbcommon` |
| fontconfig | `libfontconfig1-dev` | `fontconfig` |
| Vulkan loader | `libvulkan1` | `vulkan-icd-loader` |
| PulseAudio client | `libpulse-dev` | `libpulse` |
| PAM | `libpam0g-dev` | `pam` |

Then download the compiled command (x86_64 only):

```sh
mkdir -p ~/.local/bin
curl -fL https://github.com/MystiaFin/amane/releases/latest/download/amane-x86_64-linux.tar.gz | tar -xz -C ~/.local/bin
```

Make sure `~/.local/bin` is on your `PATH`.

The `amane` command runs `cargo` every time it builds your shell, so keep the Rust toolchain and the libraries installed.

### Building from source

To build the command yourself instead, clone the repo and run `install.sh`:

```sh
git clone https://github.com/MystiaFin/amane
cd amane
./install.sh
```

It installs the system libraries with pacman, apt or dnf, then runs `cargo install --path cli`. If your distro uses another package manager, the script stops and lists what to install yourself. After that, run `cargo install --path cli`.

`cargo install` puts `amane` in `~/.cargo/bin`. Make sure that folder is on your `PATH`.

## Updating

The library is copied into the `amane` command when the command is built. To get a newer Amane, update the command itself:

- NixOS: `nix profile upgrade amane`, or update the flake input and rebuild.
- Downloaded: run the download command again.
- Built from source: `git pull` in the clone, then run `cargo install --path cli` again.

The next `amane compile` or `amane dev` rebuilds your shell with the new library.
