pub mod entry;
pub mod severity;

use domain_driven_design_application::port::DrivenPort;
use entry::JournalEntry;

pub trait Journal: DrivenPort + Send + Sync {
    fn write_entry(&self, entry: &JournalEntry<'_>);
}

#[cfg(test)]
pub(crate) mod tests {
    pub(crate) mod fixture {
        use crate::port::journal::entry::JournalEntry;
        use domain_driven_design_application::adapter::Adapter;
        use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
        use domain_driven_design_application::port::{DrivenPort, Port};
        use std::sync::{Arc, Mutex};

        #[derive(Clone, Debug, Default)]
        pub(crate) struct Journal {
            texts: Arc<Mutex<Vec<String>>>,
        }

        impl Layer for Journal {
            type Layer = InfrastructureLayer;
        }

        impl Adapter for Journal {}

        impl Port for Journal {}

        impl DrivenPort for Journal {}

        impl Journal {
            pub(crate) fn texts(&self) -> Vec<String> {
                self.texts.lock().unwrap().clone()
            }
        }

        impl crate::port::journal::Journal for Journal {
            fn write_entry(&self, entry: &JournalEntry<'_>) {
                let text = entry.to_string();
                self.texts.lock().unwrap().push(text);
            }
        }
    }
}
