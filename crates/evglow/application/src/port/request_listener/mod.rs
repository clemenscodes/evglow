use core::error::Error;
use domain_driven_design_application::port::DrivenPort;
use std::net::SocketAddr;

pub trait RequestServer: Send {
    type RequestServerError: Error + Send + Sync + 'static;

    fn socket_address(&self) -> SocketAddr;

    fn try_serve_requests(
        self,
    ) -> impl Future<Output = Result<(), Self::RequestServerError>> + Send;
}

pub trait RequestListener: DrivenPort + Send + Sync {
    type RequestListenerError: Error + Send + Sync + 'static;
    type RequestServer: RequestServer<RequestServerError = Self::RequestListenerError>;

    fn try_open_server(
        &self,
        socket_address: SocketAddr,
    ) -> impl Future<Output = Result<Self::RequestServer, Self::RequestListenerError>> + Send;
}

#[cfg(test)]
pub(crate) mod tests {
    pub(crate) mod fixture {
        use domain_driven_design_application::adapter::Adapter;
        use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
        use domain_driven_design_application::port::{DrivenPort, Port};
        use std::fmt;
        use std::net::SocketAddr;

        #[derive(Clone, Copy, Debug)]
        pub(crate) struct RequestServer {
            socket_address: SocketAddr,
            outcome: Result<(), fmt::Error>,
        }

        impl crate::port::request_listener::RequestServer for RequestServer {
            type RequestServerError = fmt::Error;

            fn socket_address(&self) -> SocketAddr {
                self.socket_address
            }

            async fn try_serve_requests(self) -> Result<(), Self::RequestServerError> {
                self.outcome
            }
        }

        #[derive(Clone, Copy, Debug)]
        pub(crate) struct RequestListener {
            pub(crate) outcome: Result<(), fmt::Error>,
            pub(crate) server_outcome: Result<(), fmt::Error>,
        }

        impl Default for RequestListener {
            fn default() -> Self {
                Self {
                    outcome: Ok(()),
                    server_outcome: Ok(()),
                }
            }
        }

        impl Layer for RequestListener {
            type Layer = InfrastructureLayer;
        }

        impl Adapter for RequestListener {}

        impl Port for RequestListener {}

        impl DrivenPort for RequestListener {}

        impl crate::port::request_listener::RequestListener for RequestListener {
            type RequestListenerError = fmt::Error;
            type RequestServer = RequestServer;

            async fn try_open_server(
                &self,
                socket_address: SocketAddr,
            ) -> Result<Self::RequestServer, Self::RequestListenerError> {
                let server = RequestServer {
                    socket_address,
                    outcome: self.server_outcome,
                };
                self.outcome.map(|()| server)
            }
        }
    }
}
