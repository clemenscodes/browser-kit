pub mod focus_presence;
pub mod tab_index;

use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use focus_presence::FocusPresence;
use tab_index::TabIndex;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct RingElement {
    element_index: usize,
    tab_index: TabIndex,
    focus_presence: FocusPresence,
}

impl Layer for RingElement {
    type Layer = DomainLayer;
}

impl ValueObject for RingElement {}

impl RingElement {
    pub fn element_index(&self) -> usize {
        self.element_index
    }

    pub fn tab_index(&self) -> TabIndex {
        self.tab_index
    }

    pub fn focus_presence(&self) -> FocusPresence {
        self.focus_presence
    }
}

impl From<(usize, TabIndex, FocusPresence)> for RingElement {
    fn from((element_index, tab_index, focus_presence): (usize, TabIndex, FocusPresence)) -> Self {
        Self {
            element_index,
            tab_index,
            focus_presence,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_element_contains_its_index_its_tab_index_and_its_focus() {
        let tab_index = TabIndex::from(0);

        let ring_element = RingElement::from((3, tab_index, FocusPresence::Presence));

        assert_eq!(ring_element.element_index(), 3);
        assert_eq!(ring_element.tab_index(), tab_index);
        assert_eq!(ring_element.focus_presence(), FocusPresence::Presence);
    }
}
