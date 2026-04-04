self:
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.services.evglow;

  # Build the TOML config file from module options.
  configAttrs = {
    port = cfg.port;
    layout = cfg.layout;
    "device-paths" = cfg.devicePaths;
    "device-names" = cfg.deviceNames;
  }
  // lib.optionalAttrs (cfg.class != null) { class = cfg.class; }
  // lib.optionalAttrs (cfg.title != null) { title = cfg.title; };

  configFile = (pkgs.formats.toml { }).generate "evglow.toml" configAttrs;

  # Wrap the binary so it always loads the generated config.
  # CLI flags passed by the user still override file values.
  wrappedPackage = pkgs.writeShellScriptBin "evglow" ''
    exec ${cfg.package}/bin/evglow --config ${configFile} "$@"
  '';
in
{
  options.services.evglow = {
    enable = lib.mkEnableOption "evglow keyboard visualizer";

    package = lib.mkOption {
      type = lib.types.package;
      default = self.packages.${pkgs.system}.evglow;
      defaultText = lib.literalExpression "inputs.evglow.packages.\${system}.evglow";
      description = "The evglow package to use.";
    };

    finalPackage = lib.mkOption {
      type = lib.types.package;
      readOnly = true;
      description = ''
        The evglow binary pre-configured with the generated TOML config file.
        Add this to your PATH (e.g. via environment.systemPackages or
        home.packages) and use it in Hyprland with:

        `exec-once = evglow`
      '';
    };

    port = lib.mkOption {
      type = lib.types.port;
      default = 7331;
      description = "Port evglow listens on.";
    };

    layout = lib.mkOption {
      type = lib.types.enum [
        "qwerty"
        "qwertz"
      ];
      default = "qwerty";
      description = "Keyboard layout displayed in the built-in UI.";
    };

    devicePaths = lib.mkOption {
      type = lib.types.listOf lib.types.str;
      default = [ ];
      example = [ "/dev/input/event28" ];
      description = "Explicit /dev/input paths to watch (--device-path).";
    };

    deviceNames = lib.mkOption {
      type = lib.types.listOf lib.types.str;
      default = [ ];
      example = [ "xremap" ];
      description = "Device name substrings to match (--device-name). Case-insensitive.";
    };

    class = lib.mkOption {
      type = lib.types.nullOr lib.types.str;
      default = null;
      example = "gamescope";
      description = ''
        Only show keys when the focused window class matches this regex pattern.
        Uses the same regex syntax as Hyprland window rules.
        Combine with title for an AND filter. Requires Hyprland IPC (--class).
      '';
    };

    title = lib.mkOption {
      type = lib.types.nullOr lib.types.str;
      default = null;
      example = "Counter-Strike 2";
      description = ''
        Only show keys when the focused window title matches this regex pattern.
        Uses the same regex syntax as Hyprland window rules.
        Combine with class for an AND filter. Requires Hyprland IPC (--title).
      '';
    };

    user = lib.mkOption {
      type = lib.types.str;
      description = ''
        User account evglow runs as.
        The user is added to the 'input' group automatically so it can
        read from /dev/input.
        For Hyprland privacy mode the process must also have
        HYPRLAND_INSTANCE_SIGNATURE and XDG_RUNTIME_DIR in its environment,
        which is the case when launched via exec-once in hyprland.conf.
      '';
      example = "alice";
    };
  };

  config = lib.mkIf cfg.enable {
    services.evglow.finalPackage = wrappedPackage;

    # Ensure the configured user can read /dev/input devices.
    users.users.${cfg.user}.extraGroups = [ "input" ];

    # Install the pre-configured binary system-wide so it is in PATH.
    environment.systemPackages = [ wrappedPackage ];
  };
}
