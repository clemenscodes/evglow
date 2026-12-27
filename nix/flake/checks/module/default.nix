{
  lib,
  nixos,
  self,
  stdenvNoCC,
}:
let
  system = nixos {
    imports = [ self.nixosModules.default ];
    services.evglow = {
      enable = true;
      user = "alice";
      layout = "qwertz";
      deviceNames = [ "xremap" ];
      title = "Counter-Strike 2";
      y = 1860.0;
      height = 300;
    };
    users.users.alice.isNormalUser = true;
    boot.loader.grub.enable = false;
    fileSystems."/" = {
      device = "none";
      fsType = "tmpfs";
    };
    system.stateVersion = "26.05";
  };
  inherit (system) config;
in
stdenvNoCC.mkDerivation {
  name = "module";
  dontUnpack = true;
  dontInstall = true;
  program = lib.getExe' config.services.evglow.finalPackage "evglow";
  accountGroups = config.users.users.alice.extraGroups;
  buildPhase = ''
    runHook preBuild
    require_text() {
      if ! grep --quiet --fixed-strings -- "$1" "$2"; then
        echo "[MODULE] $3"
        cat "$2"
        exit 1
      fi
    }
    if "$program" 2> report.txt; then
      echo "[MODULE] evglow runs without an input device."
      exit 1
    fi
    require_text 'layout = Some("qwertz")' report.txt "the layout does not reach the program."
    require_text 'height = Some(300.0)' report.txt "the height does not reach the program."
    require_text 'title = Counter-Strike 2' report.txt "the title does not reach the program."
    require_text '--device-name "xremap" matched no devices' report.txt "the name of the device does not reach the program."
    echo "$accountGroups" > groups.txt
    require_text input groups.txt "the account is no member of the group input."
    echo "[MODULE] the program reads the config of the module, and its account reads the input devices."
    touch "$out"
    runHook postBuild
  '';
}
