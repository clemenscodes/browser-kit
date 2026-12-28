use crate::storage::entry::Entry;
use crate::storage::entry::key::EntryKey;
use crate::storage::entry::text::EntryText;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EntryReplacement {
    entry: Entry,
}

impl Layer for EntryReplacement {
    type Layer = ApplicationLayer;
}

impl EntryReplacement {
    pub(crate) fn entry(&self) -> &Entry {
        &self.entry
    }
}

impl From<(String, String)> for EntryReplacement {
    fn from((key_text, text): (String, String)) -> Self {
        let entry_key = EntryKey::from(key_text);
        let entry_text = EntryText::from(text);
        let entry = Entry::from((entry_key, entry_text));
        Self { entry }
    }
}
