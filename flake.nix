{
  description = "Minimal Rust Wayland shell experiment";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  };

  outputs =
    { self, nixpkgs, ... }:
    let
      system = "x86_64-linux";

      pkgs = import nixpkgs {
        inherit system;
      };

      # amane links these, both when the cli is built and when it builds a shell
      libraries = with pkgs; [
        fontconfig
        freetype
        expat
        wayland
        libxkbcommon
        vulkan-loader
        libpulseaudio
        linux-pam
      ];
    in
    {
      packages.${system} = {
        default = self.packages.${system}.amane-bin;

        amane = pkgs.rustPlatform.buildRustPackage {
          pname = "amane";
          version = "0.1.3";

          src = ./.;

          cargoLock.lockFile = ./Cargo.lock;

          cargoBuildFlags = [
            "-p"
            "amane-cli"
          ];

          # the workspace tests need a running compositor
          doCheck = false;

          nativeBuildInputs = with pkgs; [
            pkg-config
            makeWrapper
          ];

          buildInputs = libraries;

          # the cli runs cargo on the user's config, so it carries its own toolchain;
          # pam is linked by name rather than found through pkg-config, so it needs a search path
          postFixup = with pkgs; ''
            wrapProgram $out/bin/amane \
              --prefix PATH : ${
                lib.makeBinPath [
                  cargo
                  rustc
                  pkg-config
                  stdenv.cc
                ]
              } \
              --prefix PKG_CONFIG_PATH : ${lib.makeSearchPathOutput "dev" "lib/pkgconfig" libraries} \
              --prefix LIBRARY_PATH : ${lib.makeLibraryPath [ linux-pam ]} \
              --prefix LD_LIBRARY_PATH : ${
                lib.makeLibraryPath [
                  vulkan-loader
                  wayland
                ]
              }
          '';
        };

        amane-bin = pkgs.stdenv.mkDerivation (finalAttrs: {
          pname = "amane";
          version = "0.1.3";

          # the finished cli from the release page, so nobody has to compile it
          src = pkgs.fetchurl {
            url = "https://github.com/MystiaFin/amane/releases/download/v${finalAttrs.version}/amane-x86_64-linux.tar.gz";
            hash = "sha256-WfvjWj3dFHFsoEvmiiU77ECA+Rl99UwwgEVU2Gf04qY=";
          };

          sourceRoot = ".";

          nativeBuildInputs = with pkgs; [
            autoPatchelfHook
            makeWrapper
          ];

          buildInputs = [ pkgs.stdenv.cc.cc.lib ];

          installPhase = "install -D amane $out/bin/amane";

          # the cli runs cargo on the user's config, so it carries its own toolchain;
          # pam is linked by name rather than found through pkg-config, so it needs a search path
          postFixup = with pkgs; ''
            wrapProgram $out/bin/amane \
              --prefix PATH : ${
                lib.makeBinPath [
                  cargo
                  rustc
                  pkg-config
                  stdenv.cc
                ]
              } \
              --prefix PKG_CONFIG_PATH : ${lib.makeSearchPathOutput "dev" "lib/pkgconfig" libraries} \
              --prefix LIBRARY_PATH : ${lib.makeLibraryPath [ linux-pam ]} \
              --prefix LD_LIBRARY_PATH : ${
                lib.makeLibraryPath [
                  vulkan-loader
                  wayland
                ]
              }
          '';
        });
      };

      devShells.${system}.default = pkgs.mkShell {
        nativeBuildInputs = with pkgs; [
          rustc
          cargo
          rustfmt
          clippy
          rust-analyzer

          pkg-config
          fontconfig
        ];

        buildInputs = with pkgs; [
          wayland
          wayland-protocols
          libxkbcommon
          vulkan-loader
          libpulseaudio
          linux-pam
        ];

        LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath [
          pkgs.vulkan-loader
          pkgs.wayland
        ];

        packages = with pkgs; [
          wayland-utils
        ];
      };
    };
}
