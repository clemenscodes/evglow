mod error;

pub use error::WindowFocusError;

use core::error::Error;
use domain_driven_design_core::port::DrivenPort;
use evglow_core_window::Window;

pub trait WindowStream: Send {
    type ConnectionError: Error + Send + Sync + 'static;

    fn try_read_window(
        &mut self,
    ) -> impl Future<Output = Result<Window, Self::ConnectionError>> + Send;
}

pub trait WindowFocus: DrivenPort + Send + Sync {
    type ConnectionError: Error + Send + Sync + 'static;
    type WindowStream: WindowStream<ConnectionError = Self::ConnectionError>;

    fn try_read_window(
        &self,
    ) -> impl Future<Output = Result<Window, WindowFocusError<Self::ConnectionError>>> + Send;

    fn try_open_stream(
        &self,
    ) -> impl Future<Output = Result<Self::WindowStream, WindowFocusError<Self::ConnectionError>>> + Send;
}

#[cfg(test)]
pub(crate) mod tests {
    pub(crate) mod fixture {
        use crate::port::window_focus::WindowFocusError;
        use domain_driven_design_core::adapter::Adapter;
        use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
        use domain_driven_design_core::port::{DrivenPort, Port};
        use evglow_core_window::Window;
        use std::fmt;
        use std::sync::Mutex;
        use std::vec;

        #[derive(Clone, Debug)]
        pub(crate) struct WindowStream {
            windows: vec::IntoIter<Window>,
        }

        impl crate::port::window_focus::WindowStream for WindowStream {
            type ConnectionError = fmt::Error;

            async fn try_read_window(&mut self) -> Result<Window, Self::ConnectionError> {
                self.windows.next().ok_or(fmt::Error)
            }
        }

        #[derive(Debug)]
        pub(crate) struct WindowFocus {
            windows: Vec<Window>,
            streams: Mutex<vec::IntoIter<Vec<Window>>>,
        }

        impl Layer for WindowFocus {
            type Layer = InfrastructureLayer;
        }

        impl Adapter for WindowFocus {}

        impl Port for WindowFocus {}

        impl DrivenPort for WindowFocus {}

        impl From<(Vec<Window>, Vec<Vec<Window>>)> for WindowFocus {
            fn from((windows, streams): (Vec<Window>, Vec<Vec<Window>>)) -> Self {
                let streams = Mutex::new(streams.into_iter());
                Self { windows, streams }
            }
        }

        impl crate::port::window_focus::WindowFocus for WindowFocus {
            type ConnectionError = fmt::Error;
            type WindowStream = WindowStream;

            async fn try_read_window(
                &self,
            ) -> Result<Window, WindowFocusError<Self::ConnectionError>> {
                self.windows
                    .first()
                    .cloned()
                    .ok_or(WindowFocusError::Connection { error: fmt::Error })
            }

            async fn try_open_stream(
                &self,
            ) -> Result<Self::WindowStream, WindowFocusError<Self::ConnectionError>> {
                let windows = self
                    .streams
                    .lock()
                    .unwrap()
                    .next()
                    .ok_or(WindowFocusError::Absence)?
                    .into_iter();
                Ok(WindowStream { windows })
            }
        }
    }
}
