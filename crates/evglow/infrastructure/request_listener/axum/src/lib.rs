mod document;
mod error;
mod exchange;
mod server;

pub use error::RequestListenerError;
pub use server::RequestServer;

use axum::extract::State;
use axum::extract::ws::WebSocketUpgrade;
use axum::response::{Html, Response};
use axum::routing::get;
use axum::{Json, Router};
use document::overlay::OverlayDocument;
use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use evglow_application::port::keyboard_channel::KeyboardChannel;
use evglow_application::port::request_listener;
use evglow_application::setting::overlay::record::OverlayRecord;
use exchange::EventExchange;
use std::net::SocketAddr;
use tokio::net::TcpListener;

#[derive(Clone, Debug)]
pub struct RequestListener<ChannelType> {
    keyboard_channel: ChannelType,
    overlay_record: OverlayRecord,
}

impl<ChannelType> Layer for RequestListener<ChannelType> {
    type Layer = InfrastructureLayer;
}

impl<ChannelType> Adapter for RequestListener<ChannelType> {}

impl<ChannelType> Port for RequestListener<ChannelType> {}

impl<ChannelType> DrivenPort for RequestListener<ChannelType> {}

impl<ChannelType: KeyboardChannel + Clone + 'static> RequestListener<ChannelType> {
    const PAGE: &'static str = include_str!("../assets/index.html");

    fn compose_router(&self) -> Router {
        Router::new()
            .route("/", get(Self::show_page))
            .route("/config", get(Self::show_overlay))
            .route("/ws", get(Self::open_socket))
            .with_state(self.clone())
    }

    async fn show_page() -> Html<&'static str> {
        Html(Self::PAGE)
    }

    async fn show_overlay(State(listener): State<Self>) -> Json<OverlayDocument> {
        let document = OverlayDocument::from(listener.overlay_record);
        Json(document)
    }

    async fn open_socket(State(listener): State<Self>, upgrade: WebSocketUpgrade) -> Response {
        upgrade.on_upgrade(async move |socket| {
            let exchange = EventExchange::from(socket);
            let Err(error) = exchange.try_send_events(&listener.keyboard_channel).await;
            tracing::debug!(target: "evglow", "{error}");
        })
    }
}

impl<ChannelType: KeyboardChannel + Clone + 'static> request_listener::RequestListener
    for RequestListener<ChannelType>
{
    type RequestListenerError = RequestListenerError;
    type RequestServer = RequestServer;

    async fn try_open_server(
        &self,
        socket_address: SocketAddr,
    ) -> Result<Self::RequestServer, Self::RequestListenerError> {
        let router = self.compose_router();
        let listener = TcpListener::bind(socket_address).await.map_err(|error| {
            RequestListenerError::Socket {
                socket_address,
                error,
            }
        })?;
        let server_address = listener.local_addr().unwrap_or(socket_address);
        Ok(RequestServer::from((listener, router, server_address)))
    }
}

impl<ChannelType> From<(ChannelType, OverlayRecord)> for RequestListener<ChannelType> {
    fn from((keyboard_channel, overlay_record): (ChannelType, OverlayRecord)) -> Self {
        Self {
            keyboard_channel,
            overlay_record,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use evglow_application::port::device_hub::stroke::StrokeRecord;
    use evglow_application::port::keyboard_channel::signal::ChannelSignal;
    use evglow_application::port::request_listener::{RequestListener as _, RequestServer as _};
    use fixture::{
        ChannelFixture, Subscription, listener_factory, overlay_factory, response_factory,
    };
    use futures::{SinkExt, StreamExt};
    use tokio::runtime::{Builder, Handle};
    use tokio::spawn;
    use tokio_tungstenite::connect_async;
    use tokio_tungstenite::tungstenite::Message;

    mod fixture {
        use super::*;
        use evglow_application::port::keyboard_channel;
        use evglow_application::port::keyboard_channel::event::ViewerEvent;
        use evglow_application::setting::overlay::OverlaySetting;
        use evglow_infrastructure_keyboard_channel_tokio::KeyboardChannel;
        use std::fmt;
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        use tokio::net::TcpStream;

        #[derive(Clone, Copy, Debug)]
        pub struct Subscription;

        impl keyboard_channel::Subscription for Subscription {
            type SubscriptionError = fmt::Error;

            async fn try_read_event(&mut self) -> Result<ViewerEvent, Self::SubscriptionError> {
                Err(fmt::Error)
            }
        }

        #[derive(Clone, Copy, Debug)]
        pub struct ChannelFixture {
            pub subscription_outcome: Result<Subscription, fmt::Error>,
        }

        impl Layer for ChannelFixture {
            type Layer = InfrastructureLayer;
        }

        impl Adapter for ChannelFixture {}

        impl Port for ChannelFixture {}

        impl DrivenPort for ChannelFixture {}

        impl keyboard_channel::KeyboardChannel for ChannelFixture {
            type KeyboardChannelError = fmt::Error;
            type Subscription = Subscription;

            async fn try_dispatch_signal(
                &self,
                _: ChannelSignal,
            ) -> Result<(), Self::KeyboardChannelError> {
                Err(fmt::Error)
            }

            async fn try_open_subscription(
                &self,
            ) -> Result<Self::Subscription, Self::KeyboardChannelError> {
                self.subscription_outcome
            }
        }

        pub fn overlay_factory() -> OverlayRecord {
            let layout_name = Some(String::from("qwertz"));
            let setting = OverlaySetting::from((
                layout_name,
                None,
                Some(1860.0),
                None,
                Some(300.0),
            ));
            setting.try_compose_overlay().unwrap()
        }

        pub fn listener_factory() -> RequestListener<KeyboardChannel> {
            let keyboard_channel = KeyboardChannel::from(&Handle::current());
            RequestListener::from((keyboard_channel, overlay_factory()))
        }

        pub async fn response_factory(socket_address: SocketAddr, path: &str) -> String {
            let mut stream = TcpStream::connect(socket_address).await.unwrap();
            let request = format!(
                "GET {path} HTTP/1.1\r\nHost: evglow\r\nConnection: close\r\n\r\n"
            );
            stream.write_all(request.as_bytes()).await.unwrap();
            let mut response = String::new();
            stream.read_to_string(&mut response).await.unwrap();
            response
        }
    }

    #[test]
    fn a_socket_without_a_channel_closes() {
        let runtime = Builder::new_current_thread().enable_all().build().unwrap();
        let outcomes = [Err(std::fmt::Error), Ok(Subscription)];

        runtime.block_on(async {
            for subscription_outcome in outcomes {
                let keyboard_channel = ChannelFixture {
                    subscription_outcome,
                };
                let listener = RequestListener::from((keyboard_channel, overlay_factory()));
                let server = listener
                    .try_open_server(SERVER_ADDRESS.into())
                    .await
                    .unwrap();
                let address = format!("ws://{}/ws", server.socket_address());
                spawn(server.try_serve_requests());
                let mut socket = connect_async(address).await.unwrap().0;
                let message = socket.next().await.unwrap();

                assert!(message.is_err());
            }
        });
    }

    const SERVER_ADDRESS: ([u8; 4], u16) = ([127, 0, 0, 1], 0);

    #[test]
    fn the_page_and_the_overlay_are_served() {
        let runtime = Builder::new_current_thread().enable_all().build().unwrap();

        runtime.block_on(async {
            let listener = listener_factory();
            let server = listener
                .try_open_server(SERVER_ADDRESS.into())
                .await
                .unwrap();
            let socket_address = server.socket_address();
            spawn(server.try_serve_requests());
            let page = response_factory(socket_address, "/").await;
            let overlay = response_factory(socket_address, "/config").await;

            assert!(page.contains("content-type: text/html"));
            assert!(page.ends_with("</html>\n"));
            assert!(overlay.contains("content-type: application/json"));
            let document = r#"{"layout":"qwertz","x":0.0,"y":1860.0,"scale":1.0,"height":300.0}"#;
            assert!(overlay.ends_with(document));
        });
    }

    #[test]
    fn a_socket_receives_the_snapshot_and_every_event_until_it_closes() {
        let runtime = Builder::new_current_thread().enable_all().build().unwrap();

        runtime.block_on(async {
            let listener = listener_factory();
            let server = listener
                .try_open_server(SERVER_ADDRESS.into())
                .await
                .unwrap();
            let address = format!("ws://{}/ws", server.socket_address());
            spawn(server.try_serve_requests());
            let mut socket = connect_async(address).await.unwrap().0;
            let snapshot = socket.next().await.unwrap().unwrap();
            let key_name = String::from("KEY_A");
            let press_record = StrokeRecord::Press {
                key_name: key_name.clone(),
            };
            let release_record = StrokeRecord::Release { key_name };
            let signals = [press_record, release_record]
                .map(|stroke_record| ChannelSignal::Stroke { stroke_record });
            let [press_signal, release_signal] = signals;
            let keyboard_channel = &listener.keyboard_channel;
            keyboard_channel
                .try_dispatch_signal(press_signal.clone())
                .await
                .unwrap();
            let press = socket.next().await.unwrap().unwrap();
            socket.send(Message::Close(None)).await.unwrap();
            drop(socket);
            for signal in [release_signal, press_signal.clone(), press_signal] {
                keyboard_channel.try_dispatch_signal(signal).await.unwrap();
                tokio::time::sleep(std::time::Duration::from_millis(5)).await;
            }

            let snapshot_text = r#"{"keys":[],"type":"snapshot"}"#;
            assert_eq!(snapshot, Message::text(snapshot_text));
            let press_text = r#"{"key":"KEY_A","type":"press"}"#;
            assert_eq!(press, Message::text(press_text));
        });
    }

    #[test]
    fn a_port_in_use_is_an_error() {
        let runtime = Builder::new_current_thread().enable_all().build().unwrap();

        runtime.block_on(async {
            let listener = listener_factory();
            let server = listener
                .try_open_server(SERVER_ADDRESS.into())
                .await
                .unwrap();
            let socket_address = server.socket_address();
            let outcome = listener.try_open_server(socket_address).await;

            let text = outcome.unwrap_err().to_string();
            assert!(text.starts_with(&format!("cannot listen on {socket_address}: ")));
        });
    }
}
