{ self }:
{
  config,
  lib,
  pkgs,
  ...
}:
let
  inherit (lib)
    filterAttrs
    literalExpression
    mkEnableOption
    mkIf
    mkOption
    types
    ;
  setting = config.services.evglow;
  configFile = (pkgs.formats.toml { }).generate "evglow.toml" (
    filterAttrs (_: value: value != null) {
      inherit (setting)
        port
        layout
        class
        title
        x
        y
        scale
        height
        log
        ;
      device-paths = setting.devicePaths;
      device-names = setting.deviceNames;
    }
  );
  program = pkgs.writeShellScriptBin "evglow" ''
    exec ${setting.package}/bin/evglow --config ${configFile} "$@"
  '';
  restartProgram = pkgs.writeShellApplication {
    name = "evglow-restart";
    runtimeInputs = [
      program
      pkgs.procps
    ];
    text = ''
      pkill -x evglow || true
      evglow &
      disown
    '';
  };
in
{
  options.services.evglow = {
    enable = mkEnableOption "evglow, which shows the pressed keys of the keyboard in the browser";

    package = mkOption {
      type = types.package;
      default = self.packages.${pkgs.stdenv.hostPlatform.system}.evglow;
      defaultText = literalExpression "inputs.evglow.packages.\${system}.evglow";
      description = "The package that contains the program evglow.";
    };

    finalPackage = mkOption {
      type = types.package;
      readOnly = true;
      description = ''
        The program evglow wrapped with the generated config. Start it in
        Hyprland with `exec-once = evglow`.
      '';
    };

    port = mkOption {
      type = types.port;
      default = 7331;
      description = "The port evglow listens on.";
    };

    layout = mkOption {
      type = types.enum [
        "qwerty"
        "qwertz"
      ];
      default = "qwerty";
      description = "The keyboard layout of the page.";
    };

    devicePaths = mkOption {
      type = types.listOf types.str;
      default = [ ];
      example = [ "/dev/input/event28" ];
      description = "The paths of the input devices to watch.";
    };

    deviceNames = mkOption {
      type = types.listOf types.str;
      default = [ ];
      example = [ "xremap" ];
      description = "Every device whose name contains one of these texts is watched, in upper or lower case.";
    };

    class = mkOption {
      type = types.nullOr types.str;
      default = null;
      example = "gamescope";
      description = ''
        A regular expression, as in the window rules of Hyprland. The keys show
        only while the class of the focused window matches it. Together with
        `title` both have to match.
      '';
    };

    title = mkOption {
      type = types.nullOr types.str;
      default = null;
      example = "Counter-Strike 2";
      description = ''
        A regular expression, as in the window rules of Hyprland. The keys show
        only while the title of the focused window matches it. Together with
        `class` both have to match.
      '';
    };

    x = mkOption {
      type = types.nullOr types.float;
      default = null;
      example = 100.0;
      description = "The horizontal offset of the keyboard in pixels in the browser source of OBS. The default is 0.";
    };

    y = mkOption {
      type = types.nullOr types.float;
      default = null;
      example = 900.0;
      description = "The vertical offset of the keyboard in pixels in the browser source of OBS. The default is 0.";
    };

    scale = mkOption {
      type = types.nullOr types.float;
      default = null;
      example = 3.0;
      description = "The scale of the keyboard in the browser source of OBS. The default is 1.";
    };

    height = mkOption {
      type = types.nullOr types.int;
      default = null;
      example = 300;
      description = "The height of the keyboard in pixels in the browser source of OBS. It overrides `scale`.";
    };

    log = mkOption {
      type = types.nullOr types.str;
      default = null;
      example = "/tmp/evglow.log";
      description = "The file the log is appended to in addition to stderr.";
    };

    user = mkOption {
      type = types.str;
      example = "alice";
      description = "The account that runs evglow. It becomes a member of the group `input`.";
    };
  };

  config = mkIf setting.enable {
    services.evglow.finalPackage = program;
    users.users.${setting.user}.extraGroups = [ "input" ];
    environment.systemPackages = [
      program
      restartProgram
    ];
  };
}
