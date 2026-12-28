pub mod entry;
pub mod store;

mod deletion;
mod error;
mod query;
mod replacement;

pub use deletion::EntryDeletion;
pub use error::StorageError;
pub use query::EntryQuery;
pub use replacement::EntryReplacement;

use domain_driven_design_application::application_service::ApplicationService;
use domain_driven_design_application::command::SynchronousCommandHandler;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::SynchronousQueryHandler;
use store::EntryStore;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Storage<EntryStoreType> {
    entry_store: EntryStoreType,
}

impl<EntryStoreType> Layer for Storage<EntryStoreType> {
    type Layer = ApplicationLayer;
}

impl<EntryStoreType> ApplicationService for Storage<EntryStoreType> {}

impl<EntryStoreType: EntryStore> From<EntryStoreType> for Storage<EntryStoreType> {
    fn from(entry_store: EntryStoreType) -> Self {
        Self { entry_store }
    }
}

impl<EntryStoreType: EntryStore>
    SynchronousQueryHandler<EntryQuery<EntryStoreType::EntryStoreError>>
    for Storage<EntryStoreType>
{
    fn resolve_query(
        &self,
        entry_query: EntryQuery<EntryStoreType::EntryStoreError>,
    ) -> Result<String, StorageError<EntryStoreType::EntryStoreError>> {
        let entry_key = entry_query.entry_key();
        self.entry_store
            .try_read_entry(entry_key)
            .map(|entry| entry.entry_text().to_string())
    }
}

impl<EntryStoreType: EntryStore> SynchronousCommandHandler<EntryReplacement>
    for Storage<EntryStoreType>
{
    type Outcome = Result<(), EntryStoreType::EntryStoreError>;

    fn dispatch_command(&self, entry_replacement: EntryReplacement) -> Self::Outcome {
        let entry = entry_replacement.entry();
        self.entry_store.try_save_entry(entry)
    }
}

impl<EntryStoreType: EntryStore> SynchronousCommandHandler<EntryDeletion>
    for Storage<EntryStoreType>
{
    type Outcome = Result<(), EntryStoreType::EntryStoreError>;

    fn dispatch_command(&self, entry_deletion: EntryDeletion) -> Self::Outcome {
        let entry_key = entry_deletion.entry_key();
        self.entry_store.try_delete_entry(entry_key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::entry::key::EntryKey;

    mod fixture {
        use super::*;
        use crate::storage::store::tests::fixture::EntryStore;

        pub(super) fn storage_factory() -> Storage<EntryStore> {
            let storage = Storage::from(EntryStore::default());
            let key_text = String::from("history");
            let text = String::from("position");
            let entry_replacement = EntryReplacement::from((key_text, text));
            storage.dispatch_command(entry_replacement).unwrap();
            storage
        }
    }

    #[test]
    fn a_query_yields_the_text_of_the_entry_with_its_key() {
        let storage = fixture::storage_factory();
        let entry_query = EntryQuery::from(String::from("history"));

        let text = storage.resolve_query(entry_query);

        assert_eq!(text, Ok(String::from("position")));
    }

    #[test]
    fn a_query_for_a_key_without_an_entry_is_an_error() {
        let storage = fixture::storage_factory();
        let entry_query = EntryQuery::from(String::from("theme"));

        let text = storage.resolve_query(entry_query);

        let entry_key = EntryKey::from(String::from("theme"));
        assert_eq!(text, Err(StorageError::EntryAbsence { entry_key }));
    }

    #[test]
    fn a_deletion_removes_the_entry() {
        let storage = fixture::storage_factory();
        let entry_deletion = EntryDeletion::from(String::from("history"));

        storage.dispatch_command(entry_deletion).unwrap();

        let entry_query = EntryQuery::from(String::from("history"));
        let entry_key = EntryKey::from(String::from("history"));
        let text = storage.resolve_query(entry_query);
        assert_eq!(text, Err(StorageError::EntryAbsence { entry_key }));
    }
}
