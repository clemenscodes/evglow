{
  lib,
  craneLib,
  udev,
  pkg-config,
}: let
  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      (craneLib.fileset.commonCargoSources ../.)
      (lib.fileset.fileFilter (file: file.hasExt "html") ../.)
    ];
  };

  inherit (craneLib.crateNameFromCargoToml {inherit src;}) pname version;

  commonArgs = {
    inherit pname version src;
    strictDeps = true;
    doCheck = false;
    buildInputs = [udev];
    nativeBuildInputs = [pkg-config];
  };

  cargoArtifacts = craneLib.buildDepsOnly commonArgs;
in
  craneLib.buildPackage (
    commonArgs
    // {
      inherit cargoArtifacts;
      CARGO_BUILD_RUSTFLAGS = "-C strip=symbols";
      # Expose build intermediates so flake.nix can reuse them for checks
      # without rebuilding deps a second time.
      passthru = {inherit src commonArgs cargoArtifacts;};
    }
  )
