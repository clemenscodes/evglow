{
  inputs = {
    nixpkgs = {
      url = "github:NixOS/nixpkgs/nixos-unstable";
    };
    flake-parts = {
      url = "github:hercules-ci/flake-parts";
    };
    crane = {
      url = "github:ipetkov/crane";
    };
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs = {
        nixpkgs = {
          follows = "nixpkgs";
        };
      };
    };
  };

  outputs = {
    self,
    nixpkgs,
    flake-parts,
    crane,
    rust-overlay,
    ...
  } @ inputs: let
    system = "x86_64-linux";

    pkgs = import nixpkgs {
      inherit system;
      overlays = [(import rust-overlay)];
    };

    inherit (pkgs) lib;

    rustToolchain = pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;

    craneLib = (crane.mkLib pkgs).overrideToolchain rustToolchain;

    src = lib.fileset.toSource {
      root = ./.;
      fileset = lib.fileset.unions [
        (craneLib.fileset.commonCargoSources ./.)
        (lib.fileset.fileFilter (file: file.hasExt "html") ./.)
      ];
    };

    inherit (craneLib.crateNameFromCargoToml {inherit src;}) pname version;

    args = {
      inherit pname version src cargoArtifacts;
      strictDeps = true;
      doCheck = false;
      buildInputs = with pkgs; [
        udev
      ];
      nativeBuildInputs = with pkgs; [pkg-config];
    };

    cargoArtifacts = craneLib.buildDepsOnly args;

    evglow = craneLib.buildPackage (args
      // {
        CARGO_BUILD_RUSTFLAGS = "-C strip=symbols";
      });
  in
    flake-parts.lib.mkFlake {inherit inputs;} {
      systems = [system];
      perSystem = {
        config,
        system,
        ...
      }: {
        formatter = pkgs.alejandra;

        checks = {
          fmt = craneLib.cargoFmt {inherit src;};

          clippy = craneLib.cargoClippy (args
            // {
              inherit cargoArtifacts;
              cargoClippyExtraArgs = "--all-targets -- --deny warnings";
            });
        };

        packages = {
          default = evglow;
          inherit evglow;
        };

        devShells.default = craneLib.devShell {
          checks = self.checks.${system};
          buildInputs = with pkgs; [udev];
          nativeBuildInputs = with pkgs; [
            pkg-config
            rust-analyzer
            cargo-watch
            evtest
            websocat
          ];
          RUST_SRC_PATH = "${rustToolchain}/lib/rustlib/src/rust/library";
          RUST_BACKTRACE = 1;
        };
      };
    };

  nixConfig = {
    extra-substituters = [
      "https://nix-community.cachix.org"
      "https://clemenscodes.cachix.org"
    ];
    extra-trusted-public-keys = [
      "nix-community.cachix.org-1:mB9FSh9qf2dCimDSUo8Zy7bkq5CX+/rkCWyvRCYg3Fs="
      "clemenscodes.cachix.org-1:yEwW1YgttL2xdsyfFDz/vv8zZRhRGMeDQsKKmtV1N18="
    ];
  };
}
