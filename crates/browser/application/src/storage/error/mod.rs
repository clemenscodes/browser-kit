use crate::storage::entry::key::EntryKey;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum StorageError<EntryStoreError> {
    EntryAbsence { entry_key: EntryKey },
    EntryStore { error: EntryStoreError },
}

impl<EntryStoreError> Layer for StorageError<EntryStoreError> {
    type Layer = ApplicationLayer;
}

impl<EntryStoreError: fmt::Display> fmt::Display for StorageError<EntryStoreError> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EntryAbsence { entry_key } => {
                write!(formatter, "the store has no entry with the key {entry_key}")
            }
            Self::EntryStore { error } => write!(formatter, "the store failed: {error}"),
        }
    }
}

impl<EntryStoreError: fmt::Debug + fmt::Display> core::error::Error
    for StorageError<EntryStoreError>
{
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_absence_of_an_entry_names_its_key() {
        let entry_key = EntryKey::from(String::from("history"));
        let error: StorageError<String> = StorageError::EntryAbsence { entry_key };

        let text = error.to_string();

        assert_eq!(text, "the store has no entry with the key history");
    }

    #[test]
    fn an_error_of_the_store_reads_as_that_error() {
        let error = StorageError::EntryStore {
            error: "the quota is exceeded",
        };

        let text = error.to_string();

        assert_eq!(text, "the store failed: the quota is exceeded");
    }
}
