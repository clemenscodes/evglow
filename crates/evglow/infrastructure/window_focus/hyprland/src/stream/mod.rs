use crate::error::HyprlandError;
use crate::event_line::EventLine;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use evglow_application::port::window_focus;
use evglow_application::port::window_focus::record::WindowRecord;
use tokio::io::{AsyncBufReadExt, BufReader, Lines};
use tokio::net::UnixStream;

#[derive(Debug)]
pub struct WindowStream {
    lines: Lines<BufReader<UnixStream>>,
}

impl Layer for WindowStream {
    type Layer = InfrastructureLayer;
}

impl window_focus::WindowStream for WindowStream {
    type ConnectionError = HyprlandError;

    async fn try_read_window(&mut self) -> Result<WindowRecord, Self::ConnectionError> {
        loop {
            let maybe_text = self.lines.next_line().await?;
            let event_line = maybe_text
                .map(EventLine::from)
                .ok_or(HyprlandError::Closure)?;
            if let Some(window) = event_line.maybe_window() {
                return Ok(window);
            }
        }
    }
}

impl From<UnixStream> for WindowStream {
    fn from(socket: UnixStream) -> Self {
        let lines = BufReader::new(socket).lines();
        Self { lines }
    }
}
