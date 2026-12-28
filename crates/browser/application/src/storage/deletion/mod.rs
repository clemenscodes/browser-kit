use crate::storage::entry::key::EntryKey;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EntryDeletion {
    entry_key: EntryKey,
}

impl Layer for EntryDeletion {
    type Layer = ApplicationLayer;
}

impl EntryDeletion {
    pub(crate) fn entry_key(&self) -> &EntryKey {
        &self.entry_key
    }
}

impl From<String> for EntryDeletion {
    fn from(text: String) -> Self {
        let entry_key = EntryKey::from(text);
        Self { entry_key }
    }
}
