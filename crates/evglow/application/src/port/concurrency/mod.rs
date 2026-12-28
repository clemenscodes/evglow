use domain_driven_design_application::port::DrivenPort;

pub trait Concurrency: DrivenPort + Send + Sync {
    fn await_pair<FutureType: Future, NextFutureType: Future>(
        &self,
        future: FutureType,
        next_future: NextFutureType,
    ) -> impl Future<Output = (FutureType::Output, NextFutureType::Output)>;

    fn await_sequence<Task: Future<Output = ()>>(
        &self,
        sequence: impl Iterator<Item = Task>,
    ) -> impl Future<Output = ()>;
}

#[cfg(test)]
pub(crate) mod tests {
    pub(crate) mod fixture {
        use domain_driven_design_application::adapter::Adapter;
        use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
        use domain_driven_design_application::port::{DrivenPort, Port};
        use futures::future::{join, join_all};

        #[derive(Clone, Copy, Debug, Default)]
        pub(crate) struct Concurrency;

        impl Layer for Concurrency {
            type Layer = InfrastructureLayer;
        }

        impl Adapter for Concurrency {}

        impl Port for Concurrency {}

        impl DrivenPort for Concurrency {}

        impl crate::port::concurrency::Concurrency for Concurrency {
            async fn await_pair<FutureType: Future, NextFutureType: Future>(
                &self,
                future: FutureType,
                next_future: NextFutureType,
            ) -> (FutureType::Output, NextFutureType::Output) {
                join(future, next_future).await
            }

            async fn await_sequence<Task: Future<Output = ()>>(
                &self,
                sequence: impl Iterator<Item = Task>,
            ) {
                join_all(sequence).await;
            }
        }
    }
}
