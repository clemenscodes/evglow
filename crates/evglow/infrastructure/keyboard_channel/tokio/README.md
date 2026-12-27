# evglow_infrastructure_keyboard_channel_tokio

The port `KeyboardChannel` as an actor of tokio that owns the keyboard. A subscription begins with a snapshot and then receives every event. A subscription that lags receives a new snapshot, so it never shows a key that is released.
