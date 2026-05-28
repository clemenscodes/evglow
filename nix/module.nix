self: {
  config,
  lib,
  pkgs,
  ...
}: let
  cfg = config.services.evglow;

  # Build the TOML config file from module options.
  configAttrs =
    {
      port = cfg.port;
      layout = cfg.layout;
      "device-paths" = cfg.devicePaths;
      "device-names" = cfg.deviceNames;
    }
    // lib.optionalAttrs (cfg.class != null) {class = cfg.class;}
    // lib.optionalAttrs (cfg.title != null) {title = cfg.title;}
    // lib.optionalAttrs (cfg.x != null) {x = cfg.x;}
    // lib.optionalAttrs (cfg.y != null) {y = cfg.y;}
    // lib.optionalAttrs (cfg.scale != null) {scale = cfg.scale;}
    // lib.optionalAttrs (cfg.height != null) {inherit (cfg) height;}
    // lib.optionalAttrs (cfg.log != null) {inherit (cfg) log;};

  configFile = (pkgs.formats.toml {}).generate "evglow.toml" configAttrs;

  # Wrap the binary so it always loads the generated config.
  # CLI flags passed by the user still override file values.
  wrappedPackage = pkgs.writeShellScriptBin "evglow" ''
    exec ${cfg.package}/bin/evglow --config ${configFile} "$@"
  '';

  # Kill any running evglow instance and start a fresh one in the background.
  # Useful after a nixos-rebuild that changes the config without a reboot.
  restartScript = pkgs.writeShellApplication {
    name = "evglow-restart";
    runtimeInputs = [wrappedPackage pkgs.procps];
    text = ''
      pkill -x evglow || true
      evglow &
      disown
    '';
  };
in {
  options.services.evglow = {
    enable = lib.mkEnableOption "evglow keyboard visualizer";

    package = lib.mkOption {
      type = lib.types.package;
      default = self.packages.${pkgs.stdenv.hostPlatform.system}.evglow;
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
      default = [];
      example = ["/dev/input/event28"];
      description = "Explicit /dev/input paths to watch (--device-path).";
    };

    deviceNames = lib.mkOption {
      type = lib.types.listOf lib.types.str;
      default = [];
      example = ["xremap"];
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

    x = lib.mkOption {
      type = lib.types.nullOr lib.types.float;
      default = null;
      example = 100.0;
      description = ''
        Horizontal pixel offset of the keyboard widget in the OBS browser source.
        null means 0 (top-left). Set this together with y and scale so OBS can be
        sized to the full scene and the widget is positioned via config.
      '';
    };

    y = lib.mkOption {
      type = lib.types.nullOr lib.types.float;
      default = null;
      example = 900.0;
      description = ''
        Vertical pixel offset of the keyboard widget in the OBS browser source.
        null means 0 (top-left).
      '';
    };

    scale = lib.mkOption {
      type = lib.types.nullOr lib.types.float;
      default = null;
      example = 3.0;
      description = ''
        Scale factor applied to the keyboard widget in the OBS browser source.
        null means 1.0 (no scaling). Useful when the OBS source is sized to a
        4K scene but the widget should appear larger.
      '';
    };

    height = lib.mkOption {
      type = lib.types.nullOr lib.types.int;
      default = null;
      example = 300;
      description = ''
        Target height in pixels for the keyboard widget.
        Overrides scale by computing scale = height / natural_height.
        null means no height override (scale is used instead).
      '';
    };

    log = lib.mkOption {
      type = lib.types.nullOr lib.types.str;
      default = null;
      example = "/tmp/evglow.log";
      description = ''
        Path to a file where log output is appended in addition to stderr.
        Useful when launched via exec-once in Hyprland where stderr is not visible.
        null disables file logging.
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
    users.users.${cfg.user}.extraGroups = ["input"];

    # Install the pre-configured binary and restart helper system-wide.
    environment.systemPackages = [wrappedPackage restartScript];
  };
}
