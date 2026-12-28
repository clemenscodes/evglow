# evglow

A Linux-native keyboard visualizer that reads key events from the kernel through **evdev** and broadcasts them over a WebSocket. Its page shows the pressed keys on a keyboard and works as a browser source of OBS.

Reading the keys needs no compositor. The filter by the focused window needs **Hyprland**, because it reads the focused window from its socket. Without Hyprland every key is broadcast, and the log states it.

```
Physical keyboard
      │  /dev/input/eventN  (evdev)
      ▼
  [ evglow ]
      │
      ├── http://localhost:7331        built-in keyboard UI (OBS browser source)
      └── ws://localhost:7331/ws       raw event stream for custom frontends
```

---

## Features

- **Input from the kernel**: reads `/dev/input/event*` through evdev, without X11 or Wayland
- **Remappers**: finds the virtual device of xremap by its name with `--device-name xremap`
- **Config file**: every flag has a key in a file of TOML, and a flag wins over the file
- **WebSocket**: a stream of JSON for an overlay of your own in any language
- **QWERTY and QWERTZ**: a transparent page, ready for OBS
- **Privacy** _(requires Hyprland)_: shows no key while another window is focused, so no password and no private message reaches your stream
- **NixOS module**: `nixosModules.evglow` writes the config and wraps the program, so `exec-once = evglow` works in Hyprland

---

## Quick start

### With Nix

```bash
# run directly
nix run github:clemenscodes/evglow

# or enter the dev shell
nix develop
cargo run -- --list-devices
```

### From source

```bash
git clone https://github.com/clemenscodes/evglow
cd evglow
nix develop
cargo build --release
```

### Permissions

evglow reads from `/dev/input/`. Either run with `sudo` or add your user to the `input` group (preferred):

```bash
sudo usermod -aG input $USER
# log out and back in
```

---

## Usage

```
evglow [OPTIONS]

Options:
  -c, --config <PATH>       Path to a TOML config file. CLI flags take precedence.
      --device-path <PATH>  Watch this exact /dev/input path (repeatable)
      --device-name <NAME>  Watch devices whose name contains NAME (repeatable, case-insensitive)
  -l, --list-devices        Print all input devices and exit
  -p, --port <PORT>         Port to listen on [default: 7331]
  -L, --layout <LAYOUT>     Keyboard layout for the UI: qwerty, qwertz [default: qwerty]
      --class <PATTERN>     Only show keys when the focused window class matches (Hyprland)
      --title <PATTERN>     Only show keys when the focused window title matches (Hyprland)
      --x <PX>              Horizontal pixel offset of the keyboard widget [default: 0]
      --y <PX>              Vertical pixel offset of the keyboard widget [default: 0]
      --scale <FACTOR>      Scale factor for the keyboard widget [default: 1.0]
      --height <PX>         Height of the keyboard widget, overrides --scale
      --log <PATH>          Append the log to this file in addition to stderr
  -h, --help                Print help
```

### Typical invocations

**Every key of every keyboard of hardware:**

```bash
evglow --layout qwertz
```

**With xremap or another key remapper:**

xremap grabs the physical keyboard exclusively, so point evglow at its virtual output device by name:

```bash
evglow --device-name xremap --layout qwertz
```

Or find and use the explicit path:

```bash
evglow --list-devices
evglow --device-path /dev/input/event28 --layout qwertz
```

**Only while the game is focused (Hyprland), such as CS2 in Gamescope:**

```bash
evglow \
  --device-name xremap \
  --layout qwertz \
  --class gamescope \
  --title "Counter-Strike 2"
```

Key events are suppressed whenever a window that does not match both filters is focused. The keyboard stays visible but no keys glow.

### Config file

Every flag can be set in a file of TOML, and a flag wins over the file. A file that is not readable or contains a wrong value ends the program with an error, so a mistake never turns the filter off.

```toml
# ~/.config/evglow/config.toml
port = 7331
layout = "qwertz"
device-names = ["xremap"]
class = "gamescope"
title = "Counter-Strike 2"

# The position of the keyboard in a source as large as the scene of OBS.
x = 0.0        # horizontal pixel offset from top-left
y = 900.0      # vertical pixel offset from top-left
scale = 3.0    # scale multiplier (e.g. 3 makes the widget visible on 4K)
```

```bash
evglow --config ~/.config/evglow/config.toml
```

---

## OBS setup

### A source as large as the scene (recommended)

Size the browser source to your full scene resolution and let evglow handle positioning:

1. Add a **Browser Source** in OBS.
2. Set the URL to `http://127.0.0.1:7331`.
3. Set width/height to your **full scene resolution** (e.g. 3840 x 2160 for 4K).
4. Position the source at **0 / 0**, so it covers the entire scene.
5. Control where the keyboard widget appears and how large it is via the config:

```toml
x = 0.0      # pixels from left edge
y = 900.0    # pixels from top edge
scale = 3.0  # scale multiplier
```

From then on, change the position and the scale in the config and restart evglow.

### A source as large as the keyboard

Set width/height to roughly **800 x 220** and drag the source into position in OBS.

The overlay auto-reconnects if evglow restarts. The background of the page is transparent.

For a standalone browser preview (dark background, centered), append `?standalone`:

```
http://127.0.0.1:7331/?standalone
```

---

## WebSocket protocol

Connect to `ws://localhost:7331/ws`. All messages are JSON.

The page `crates/evglow/infrastructure/request_listener/axum/assets/index.html` is a complete client, and a starting point for your own.

### Messages sent by the server

| `type` | Fields | Description |
| --- | --- | --- |
| `snapshot` | `keys: string[]` | Every pressed key. It is the first message, and it is sent again when privacy ends and when a client lags behind. |
| `press` | `key: string` | A key was pressed. |
| `release` | `key: string` | A key was released. |
| `privacy` | none | The filter rejects the focused window, and no key is pressed any more. |

Key names match the Linux evdev `KeyCode` debug representation: `KEY_A`, `KEY_LEFTSHIFT`, `KEY_SPACE`, `KEY_102ND`, etc.

### Example session

```
{"type":"snapshot","keys":["KEY_LEFTSHIFT"]}
{"type":"press","key":"KEY_A"}
{"type":"release","key":"KEY_A"}
{"type":"release","key":"KEY_LEFTSHIFT"}
{"type":"privacy"}
{"type":"snapshot","keys":[]}
```

### Minimal JS client

```js
const ws = new WebSocket("ws://localhost:7331/ws");
const pressed = new Set();

ws.onmessage = ({ data }) => {
  const msg = JSON.parse(data);
  if (msg.type === "snapshot") {
    pressed.clear();
    msg.keys.forEach((k) => pressed.add(k));
  } else if (msg.type === "press") {
    pressed.add(msg.key);
  } else if (msg.type === "release") {
    pressed.delete(msg.key);
  } else if (msg.type === "privacy") {
    pressed.clear();
  }
  console.log("pressed:", [...pressed]);
};
```

### With websocat

```bash
websocat ws://127.0.0.1:7331/ws
```

---

## HTTP endpoints

| Endpoint | Description |
| --- | --- |
| `GET /` | the page with the keyboard |
| `GET /ws` | the WebSocket |
| `GET /config` | the overlay for the page, `{"layout":"qwertz","x":0.0,"y":0.0,"scale":1.0,"height":null}` |

---

## Privacy mode

With `--class` or `--title` evglow reads the focused window from Hyprland. With both, both have to match. A pattern is a **regular expression**, as in the window rules of Hyprland, and matches any part of the text, so `Counter-Strike 2` is enough.

While the focused window does not match:

- every viewer receives `{"type":"privacy"}` and shows no key
- no stroke reaches a viewer, and none is stored

When it matches again, every viewer receives an empty snapshot and then every stroke.

After an error of the connection evglow connects again and reads the focused window anew. In a session without Hyprland, where `HYPRLAND_INSTANCE_SIGNATURE` is not set, the filter is off, every key is broadcast, and the log states it.

---

## Keyboard layouts

| `--layout` | Description                                                                     |
| ---------- | ------------------------------------------------------------------------------- |
| `qwerty`   | Standard US QWERTY                                                              |
| `qwertz`   | German QWERTZ without function keys: Y and Z swapped, Ö Ä Ü ß and the key `<` (`KEY_102ND`) |

The layout only affects which label is shown on each key in the built-in UI. The evdev key codes in the WebSocket stream are always physical-position based (`KEY_Y` is always the physical Y position regardless of layout).

---

## Architecture

The crates below `crates/evglow` follow `docs/ARCHITECTURE.md`: `core` contains the keys, the keyboard, the devices, the windows and the overlay, `application` the use cases and their ports, `infrastructure` an adapter for evdev, Hyprland, axum, tokio, futures, tracing, TOML and regular expressions, and `presentation/command_line` the program. The book of every crate is under its `docs`.

---

## NixOS

Import the module in your flake:

```nix
{
  inputs.evglow.url = "github:clemenscodes/evglow";

  outputs = { self, evglow, nixpkgs, ... }: {
    nixosConfigurations.your-host = nixpkgs.lib.nixosSystem {
      modules = [
        evglow.nixosModules.evglow
        {
          services.evglow = {
            enable = true;
            user   = "alice";
            layout = "qwertz";

            deviceNames = [ "xremap" ];

            # Show keys only in CS2 (requires Hyprland)
            class = "gamescope";
            title = "Counter-Strike 2";

            # The position in a source as large as the scene of OBS
            x     = 0.0;
            y     = 900.0;
            scale = 3.0;
          };
        }
      ];
    };
  };
}
```

The module:

1. Writes the config from your options
2. Wraps the binary so it always loads that config with `--config`
3. Adds the wrapped program and `evglow-restart` to `environment.systemPackages`
4. Adds `user` to the `input` group

Then in `hyprland.conf`:

```
exec-once = evglow
```

A flag on the command line still wins over the config of the module.

---

## Development

```bash
nix develop
cargo run -- --list-devices
moon ci --downstream deep --include-relations   # the gate
```

`CLAUDE.md` and the documents in `docs` state the rules of the repository. The tests of `device_hub/evdev` create virtual devices and need `/dev/uinput`, so the pure checks of that crate run in a virtual machine and need `kvm`.
