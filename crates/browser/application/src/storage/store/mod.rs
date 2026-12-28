use crate::storage::StorageError;
use crate::storage::entry::Entry;
use crate::storage::entry::key::EntryKey;
use domain_driven_design_application::port::DrivenPort;

pub trait EntryStore: DrivenPort {
    type EntryStoreError;

    fn try_read_entry(
        &self,
        entry_key: &EntryKey,
    ) -> Result<Entry, StorageError<Self::EntryStoreError>>;

    fn try_save_entry(&self, entry: &Entry) -> Result<(), Self::EntryStoreError>;

    fn try_delete_entry(&self, entry_key: &EntryKey) -> Result<(), Self::EntryStoreError>;
}

#[cfg(any(test, feature = "fixture"))]
pub mod tests {
    pub mod fixture {
        use crate::storage::StorageError;
        use crate::storage::entry::Entry;
        use crate::storage::entry::key::EntryKey;
        use domain_driven_design_application::adapter::Adapter;
        use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
        use domain_driven_design_application::port::{DrivenPort, Port};
        use std::collections::BTreeMap;
        use std::sync::Mutex;

        #[derive(Debug, Default)]
        pub struct EntryStore {
            entries: Mutex<BTreeMap<EntryKey, Entry>>,
        }

        impl Layer for EntryStore {
            type Layer = InfrastructureLayer;
        }

        impl Adapter for EntryStore {}

        impl Port for EntryStore {}

        impl DrivenPort for EntryStore {}

        impl super::super::EntryStore for EntryStore {
            type EntryStoreError = String;

            fn try_read_entry(
                &self,
                entry_key: &EntryKey,
            ) -> Result<Entry, StorageError<Self::EntryStoreError>> {
                let entries = self.entries.lock().unwrap();
                let entry = entries.get(entry_key).cloned();
                let entry_key = entry_key.clone();
                entry.ok_or(StorageError::EntryAbsence { entry_key })
            }

            fn try_save_entry(&self, entry: &Entry) -> Result<(), Self::EntryStoreError> {
                let mut entries = self.entries.lock().unwrap();
                entries.insert(entry.entry_key().clone(), entry.clone());
                Ok(())
            }

            fn try_delete_entry(&self, entry_key: &EntryKey) -> Result<(), Self::EntryStoreError> {
                let mut entries = self.entries.lock().unwrap();
                entries.remove(entry_key);
                Ok(())
            }
        }
    }
}
