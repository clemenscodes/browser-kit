pub mod key;
pub mod text;

use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use key::EntryKey;
use text::EntryText;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Entry {
    entry_key: EntryKey,
    entry_text: EntryText,
}

impl Layer for Entry {
    type Layer = ApplicationLayer;
}

impl Entry {
    pub fn entry_key(&self) -> &EntryKey {
        &self.entry_key
    }

    pub fn entry_text(&self) -> &EntryText {
        &self.entry_text
    }
}

impl From<(EntryKey, EntryText)> for Entry {
    fn from((entry_key, entry_text): (EntryKey, EntryText)) -> Self {
        Self {
            entry_key,
            entry_text,
        }
    }
}

#[cfg(any(test, feature = "fixture"))]
pub mod tests {
    #[cfg(test)]
    use super::*;

    pub mod fixture {
        use crate::storage::entry::Entry;
        use crate::storage::entry::key::EntryKey;
        use crate::storage::entry::text::EntryText;

        pub fn entry_factory() -> Entry {
            let entry_key = EntryKey::from(String::from("history"));
            let entry_text = EntryText::from("position=0,0\n".repeat(500));
            Entry::from((entry_key, entry_text))
        }
    }

    #[test]
    fn an_entry_contains_its_key_and_its_text() {
        let entry_key = EntryKey::from(String::from("history"));
        let entry_text = EntryText::from("position=0,0\n".repeat(500));

        let entry = fixture::entry_factory();

        assert_eq!(entry.entry_key(), &entry_key);
        assert_eq!(entry.entry_text(), &entry_text);
    }
}
