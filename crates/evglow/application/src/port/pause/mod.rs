use core::time::Duration;
use domain_driven_design_application::port::DrivenPort;

pub trait Pause: DrivenPort + Send + Sync {
    fn await_interval(&self, interval: Duration) -> impl Future<Output = ()> + Send;
}

#[cfg(test)]
pub(crate) mod tests {
    pub(crate) mod fixture {
        use core::time::Duration;
        use domain_driven_design_application::adapter::Adapter;
        use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
        use domain_driven_design_application::port::{DrivenPort, Port};

        #[derive(Clone, Copy, Debug, Default)]
        pub(crate) struct Pause;

        impl Layer for Pause {
            type Layer = InfrastructureLayer;
        }

        impl Adapter for Pause {}

        impl Port for Pause {}

        impl DrivenPort for Pause {}

        impl crate::port::pause::Pause for Pause {
            async fn await_interval(&self, _: Duration) {}
        }
    }
}
