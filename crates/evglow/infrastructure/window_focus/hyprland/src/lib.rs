mod document;
mod error;
mod event_line;
mod stream;

pub use error::HyprlandError;
pub use stream::WindowStream;

use document::WindowDocument;
use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use evglow_application::port::window_focus;
use evglow_application::port::window_focus::WindowFocusError;
use evglow_application::port::window_focus::record::WindowRecord;
use std::env;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::UnixStream;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct WindowFocus {
    maybe_directory: Option<PathBuf>,
}

impl Layer for WindowFocus {
    type Layer = InfrastructureLayer;
}

impl Adapter for WindowFocus {}

impl Port for WindowFocus {}

impl DrivenPort for WindowFocus {}

impl WindowFocus {
    const REQUEST: &'static [u8] = b"j/activewindow";
    const REQUEST_SOCKET: &'static str = ".socket.sock";
    const EVENT_SOCKET: &'static str = ".socket2.sock";

    fn try_compose_path(&self, socket: &str) -> Result<PathBuf, WindowFocusError<HyprlandError>> {
        self.maybe_directory
            .as_ref()
            .map(|runtime_directory| runtime_directory.join(socket))
            .ok_or(WindowFocusError::Absence)
    }

    async fn try_request_window(path: &Path) -> Result<WindowRecord, HyprlandError> {
        let mut socket = UnixStream::connect(path).await?;
        let mut bytes = Vec::new();
        let transmission = socket.write_all(Self::REQUEST).await;
        let reception = socket.read_to_end(&mut bytes).await;
        transmission.and(reception).map_err(HyprlandError::from)?;
        serde_json::from_slice::<WindowDocument>(&bytes)
            .map(WindowRecord::from)
            .map_err(HyprlandError::from)
    }
}

impl window_focus::WindowFocus for WindowFocus {
    type ConnectionError = HyprlandError;
    type WindowStream = WindowStream;

    async fn try_read_window(
        &self,
    ) -> Result<WindowRecord, WindowFocusError<Self::ConnectionError>> {
        let path = self.try_compose_path(Self::REQUEST_SOCKET)?;
        Self::try_request_window(&path)
            .await
            .map_err(|error| WindowFocusError::Connection { error })
    }

    async fn try_open_stream(
        &self,
    ) -> Result<Self::WindowStream, WindowFocusError<Self::ConnectionError>> {
        let path = self.try_compose_path(Self::EVENT_SOCKET)?;
        UnixStream::connect(path)
            .await
            .map(WindowStream::from)
            .map_err(|error| {
                let error = HyprlandError::from(error);
                WindowFocusError::Connection { error }
            })
    }
}

impl From<(Option<OsString>, Option<OsString>)> for WindowFocus {
    fn from((maybe_runtime, maybe_signature): (Option<OsString>, Option<OsString>)) -> Self {
        let maybe_directory = maybe_runtime
            .zip(maybe_signature)
            .map(|(runtime, signature)| PathBuf::from(runtime).join("hypr").join(signature));
        Self { maybe_directory }
    }
}

impl From<()> for WindowFocus {
    fn from(_: ()) -> Self {
        let maybe_runtime = env::var_os("XDG_RUNTIME_DIR");
        let maybe_signature = env::var_os("HYPRLAND_INSTANCE_SIGNATURE");
        Self::from((maybe_runtime, maybe_signature))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use evglow_application::port::window_focus::{WindowFocus as _, WindowStream as _};
    use fixture::{WindowFocusFixture, window_factory};
    use tokio::runtime::Builder;

    mod fixture {
        use super::*;
        use std::env::temp_dir;
        use std::fs::{create_dir_all, remove_dir_all};
        use std::process;
        use tokio::net::UnixListener;
        use tokio::spawn;

        pub fn window_factory(class: &str, title: &str) -> WindowRecord {
            WindowRecord::from((String::from(class), String::from(title)))
        }

        pub struct WindowFocusFixture {
            pub window_focus: WindowFocus,
            runtime_path: PathBuf,
        }

        impl From<(&str, &'static [u8], &'static [u8])> for WindowFocusFixture {
            fn from((name, window_text, events): (&str, &'static [u8], &'static [u8])) -> Self {
                let runtime_path = temp_dir().join(format!("evglow-{name}-{}", process::id()));
                let maybe_runtime = Some(OsString::from(&runtime_path));
                let maybe_signature = Some(OsString::from("signature"));
                let window_focus = WindowFocus::from((maybe_runtime, maybe_signature));
                let runtime_directory = runtime_path.join("hypr/signature");
                create_dir_all(&runtime_directory).unwrap();
                let request_listener = UnixListener::bind(runtime_directory.join(".socket.sock"))
                    .unwrap();
                let event_listener = UnixListener::bind(runtime_directory.join(".socket2.sock"))
                    .unwrap();
                spawn(async move {
                    let mut socket = request_listener.accept().await.unwrap().0;
                    let mut request = [0; 14];
                    socket.read_exact(&mut request).await.unwrap();
                    assert_eq!(&request, b"j/activewindow");
                    socket.write_all(window_text).await.unwrap();
                });
                spawn(async move {
                    let mut socket = event_listener.accept().await.unwrap().0;
                    socket.write_all(events).await.unwrap();
                });
                Self {
                    window_focus,
                    runtime_path,
                }
            }
        }

        impl Drop for WindowFocusFixture {
            fn drop(&mut self) {
                remove_dir_all(&self.runtime_path).unwrap();
            }
        }
    }

    #[test]
    fn the_window_and_every_next_window_are_read_from_the_sockets() {
        let runtime = Builder::new_current_thread().enable_io().build().unwrap();

        runtime.block_on(async {
            let window_text = br#"{"class": "gamescope", "title": "a \"title\"", "pid": 7}"#;
            let events = b"workspace>>2\nactivewindow>>firefox,Mail, 2 >> 1\nactivewindow>>,\n";
            let window_focus_fixture = WindowFocusFixture::from((
                "windows",
                window_text.as_slice(),
                events.as_slice(),
            ));
            let window_focus = &window_focus_fixture.window_focus;
            let window = window_focus.try_read_window().await.unwrap();
            let mut window_stream = window_focus.try_open_stream().await.unwrap();
            let next_window = window_stream.try_read_window().await.unwrap();
            let empty_window = window_stream.try_read_window().await.unwrap();
            let error = window_stream.try_read_window().await.unwrap_err();

            assert_eq!(window, window_factory("gamescope", r#"a "title""#));
            assert_eq!(next_window, window_factory("firefox", "Mail, 2 >> 1"));
            assert_eq!(empty_window, window_factory("", ""));
            assert!(matches!(error, HyprlandError::Closure));
        });
    }

    #[test]
    fn a_text_that_is_no_window_is_an_error() {
        let runtime = Builder::new_current_thread().enable_io().build().unwrap();

        runtime.block_on(async {
            let window_focus_fixture = WindowFocusFixture::from((
                "texts",
                b"unknown request".as_slice(),
                b"\xFF\n".as_slice(),
            ));
            let window_focus = &window_focus_fixture.window_focus;
            let error = window_focus.try_read_window().await.unwrap_err();
            let mut window_stream = window_focus.try_open_stream().await.unwrap();
            let stream_error = window_stream.try_read_window().await.unwrap_err();

            assert!(matches!(
                error,
                WindowFocusError::Connection {
                    error: HyprlandError::Document { .. }
                }
            ));
            assert!(matches!(stream_error, HyprlandError::Socket { .. }));
        });
    }

    #[test]
    fn a_compositor_that_ends_during_a_request_is_an_error() {
        let runtime = Builder::new_current_thread().enable_io().build().unwrap();

        runtime.block_on(async {
            let path = env::temp_dir().join(format!("evglow-reset-{}", std::process::id()));
            let listener = tokio::net::UnixListener::bind(&path).unwrap();
            let request = WindowFocus::try_request_window(&path);
            let closure = async { drop(listener.accept().await.unwrap()) };
            let (outcome, ()) = futures::join!(request, closure);

            std::fs::remove_file(&path).unwrap();
            assert!(outcome.is_err());
        });
    }

    #[test]
    fn an_absent_socket_is_an_error_of_the_connection() {
        let runtime = Builder::new_current_thread().enable_io().build().unwrap();
        let maybe_directory = Some(PathBuf::from("/dev/null"));
        let window_focus = WindowFocus { maybe_directory };

        let window_error = runtime.block_on(window_focus.try_read_window());
        let open_error = runtime.block_on(window_focus.try_open_stream());

        assert!(matches!(
            window_error,
            Err(WindowFocusError::Connection { .. })
        ));
        assert!(matches!(
            open_error,
            Err(WindowFocusError::Connection { .. })
        ));
    }

    #[test]
    fn a_session_without_a_signature_has_no_compositor() {
        let runtime = Builder::new_current_thread().enable_io().build().unwrap();
        let maybe_runtime = Some(OsString::from("/run/user/1000"));
        let window_focus = WindowFocus::from((maybe_runtime, None));

        let window_error = runtime.block_on(window_focus.try_read_window());
        let open_error = runtime.block_on(window_focus.try_open_stream());

        assert!(matches!(window_error, Err(WindowFocusError::Absence)));
        assert!(matches!(open_error, Err(WindowFocusError::Absence)));
    }

    #[test]
    fn the_environment_names_the_directory_of_the_sockets() {
        let expectation = env::var_os("XDG_RUNTIME_DIR")
            .and(env::var_os("HYPRLAND_INSTANCE_SIGNATURE"))
            .is_some();

        let window_focus = WindowFocus::from(());

        assert_eq!(window_focus.maybe_directory.is_some(), expectation);
    }
}
