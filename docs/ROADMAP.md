# Roadmap

This document states the finished product and nothing else: no history, no progress and no dates.

## Goal

evglow shows the pressed keys of a keyboard to the viewers of a stream. It reads the keys from the
Linux kernel, serves a page that OBS shows over a scene, and shows no key while a window is focused
that the person who streams did not accept.

## Requirements

- It reads every keyboard of hardware on its own, and any other input device by its path or a part of
  its name, such as the virtual device of a remapper.
- It serves the page, the overlay and a WebSocket with every event of the keyboard, so another program
  can show the keys in its own way.
- A viewer begins with a snapshot, connects again on its own, and never shows a key that is released.
- With a filter by the class or the title of the focused window no key reaches a viewer while the
  window does not match. An error of the config ends the program and never turns the filter off.
- The page shows the layouts `qwerty` and `qwertz` at a set position and size.
- The module of NixOS sets every option and starts from the session of Hyprland, without a service
  manager.
- The product ships for `x86_64-unknown-linux-gnu`.

## Approach

One family of crates, `evglow`. Its core contains the keys, the keyboard, the devices, the windows and
the overlay. Its application broadcasts the keyboard and lists the devices. An adapter fills every
port: evdev, the sockets of Hyprland, axum, tokio, futures, tracing, TOML and regular expressions. Its one
presentation is the program `evglow`.
