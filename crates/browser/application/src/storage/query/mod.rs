use crate::storage::StorageError;
use browser_core_entry::key::EntryKey;
use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use domain_driven_design_core::query::Query;
use std::marker::PhantomData;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EntryQuery<EntryStoreError> {
    entry_key: EntryKey,
    error: PhantomData<EntryStoreError>,
}

impl<EntryStoreError> Layer for EntryQuery<EntryStoreError> {
    type Layer = ApplicationLayer;
}

impl<EntryStoreError> Query for EntryQuery<EntryStoreError> {
    type Output = Result<String, StorageError<EntryStoreError>>;
}

impl<EntryStoreError> EntryQuery<EntryStoreError> {
    pub(crate) fn entry_key(&self) -> &EntryKey {
        &self.entry_key
    }
}

impl<EntryStoreError> From<String> for EntryQuery<EntryStoreError> {
    fn from(text: String) -> Self {
        let entry_key = EntryKey::from(text);
        let error = PhantomData;
        Self { entry_key, error }
    }
}
