use core::time::Duration;
use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use evglow_application::port::pause;
use tokio::time::sleep;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct Pause;

impl Layer for Pause {
    type Layer = InfrastructureLayer;
}

impl Adapter for Pause {}

impl Port for Pause {}

impl DrivenPort for Pause {}

impl pause::Pause for Pause {
    async fn await_interval(&self, interval: Duration) {
        sleep(interval).await;
    }
}

impl From<()> for Pause {
    fn from(_: ()) -> Self {
        Self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use evglow_application::port::pause::Pause as _;
    use std::time::Instant;
    use tokio::runtime::Builder;

    #[test]
    fn a_pause_ends_after_its_interval() {
        let runtime = Builder::new_current_thread().enable_time().build().unwrap();
        let interval = Duration::from_millis(5);
        let instant = Instant::now();

        runtime.block_on(Pause::from(()).await_interval(interval));

        assert!(instant.elapsed() >= interval);
    }
}
