# evglow

The NixOS module `nixosModules.evglow`, which is `nixosModules.default` as well. A host enables it with
`services.evglow.enable` and names the account that runs the program in `services.evglow.user`.

- The options become a file of the config, and `evglow` on the `PATH` is the program wrapped with it.
  A flag on the command line still takes precedence over the file.
- `evglow-restart` ends the running program and starts it again, for a change of the config without a
  new session.
- The account becomes a member of the group `input`, which may read `/dev/input`.
- `services.evglow.finalPackage` is the wrapped program, for a module that starts it, such as the
  session of Hyprland.

The filter by `class` and `title` needs `HYPRLAND_INSTANCE_SIGNATURE` and `XDG_RUNTIME_DIR` in the
environment of the program. A start through `exec-once` of Hyprland provides both.
