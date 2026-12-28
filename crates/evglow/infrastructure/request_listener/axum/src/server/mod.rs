use crate::error::RequestListenerError;
use axum::Router;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use evglow_application::port::request_listener;
use futures::TryFutureExt;
use std::net::SocketAddr;
use tokio::net::TcpListener;

#[derive(Debug)]
pub struct RequestServer {
    listener: TcpListener,
    router: Router,
    socket_address: SocketAddr,
}

impl Layer for RequestServer {
    type Layer = InfrastructureLayer;
}

impl request_listener::RequestServer for RequestServer {
    type RequestServerError = RequestListenerError;

    fn socket_address(&self) -> SocketAddr {
        self.socket_address
    }

    fn try_serve_requests(
        self,
    ) -> impl Future<Output = Result<(), Self::RequestServerError>> + Send {
        let Self {
            listener, router, ..
        } = self;
        axum::serve(listener, router)
            .into_future()
            .map_err(RequestListenerError::from)
    }
}

impl From<(TcpListener, Router, SocketAddr)> for RequestServer {
    fn from((listener, router, socket_address): (TcpListener, Router, SocketAddr)) -> Self {
        Self {
            listener,
            router,
            socket_address,
        }
    }
}
