# evglow_infrastructure_request_listener_axum

The port `RequestListener` over HTTP. `/` serves the page, `/config` the overlay as JSON, and `/ws` is a WebSocket that begins with a snapshot and sends every event of the keyboard as JSON.
