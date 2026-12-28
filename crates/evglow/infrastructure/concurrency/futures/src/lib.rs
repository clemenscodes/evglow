use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use evglow_application::port::concurrency;
use futures::future::{join, join_all};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct Concurrency;

impl Layer for Concurrency {
    type Layer = InfrastructureLayer;
}

impl Adapter for Concurrency {}

impl Port for Concurrency {}

impl DrivenPort for Concurrency {}

impl concurrency::Concurrency for Concurrency {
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

impl From<()> for Concurrency {
    fn from(_: ()) -> Self {
        Self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::cell::Cell;
    use evglow_application::port::concurrency::Concurrency as _;
    use futures::channel::oneshot;
    use futures::executor::block_on;

    #[test]
    fn the_second_of_a_pair_runs_while_the_first_waits_for_it() {
        let (sender, receiver) = oneshot::channel();

        let concurrency = Concurrency::from(());
        let outcomes = block_on(concurrency.await_pair(receiver, async { sender.send(7) }));

        assert_eq!(outcomes, (Ok(7), Ok(())));
    }

    #[test]
    fn every_task_of_a_sequence_ends() {
        let count = Cell::new(0);
        let sequence = (0..3).map(|_| async { count.set(count.get() + 1) });

        block_on(Concurrency.await_sequence(sequence));

        assert_eq!(count.get(), 3);
    }
}
