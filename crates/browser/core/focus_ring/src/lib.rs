#![no_std]

extern crate alloc;

pub mod direction;
pub mod element;

mod error;

pub use error::FocusRingError;

use alloc::vec::Vec;
use direction::FocusDirection;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use element::RingElement;
use element::focus_presence::FocusPresence;
use element::tab_index::TabIndex;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FocusRing {
    ring_elements: Vec<RingElement>,
}

impl Layer for FocusRing {
    type Layer = DomainLayer;
}

impl ValueObject for FocusRing {}

impl FromIterator<RingElement> for FocusRing {
    fn from_iter<Elements: IntoIterator<Item = RingElement>>(elements: Elements) -> Self {
        let ring_elements = elements
            .into_iter()
            .filter(|ring_element| ring_element.tab_index() >= TabIndex::default())
            .collect();
        Self { ring_elements }
    }
}

impl FocusRing {
    pub fn try_resolve_next_element(
        &self,
        focus_direction: FocusDirection,
    ) -> Result<RingElement, FocusRingError> {
        let element_count = self.ring_elements.len();
        let maybe_focus_index = self
            .ring_elements
            .iter()
            .position(|ring_element| ring_element.focus_presence() == FocusPresence::Presence);
        let element_index = match maybe_focus_index {
            None => 0,
            Some(focus_index) => match focus_direction {
                FocusDirection::Forward => (focus_index + 1) % element_count,
                FocusDirection::Backward => (focus_index + element_count - 1) % element_count,
            },
        };
        self.ring_elements
            .get(element_index)
            .copied()
            .ok_or(FocusRingError::ElementAbsence)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod fixture {
        use super::*;

        pub(super) fn focus_ring_factory(focus_index: usize) -> FocusRing {
            let tab_indexes = [0, -1, 0, 0];
            FocusRing::from_iter(tab_indexes.into_iter().enumerate().map(
                |(element_index, index)| {
                    let tab_index = TabIndex::from(index);
                    let focus_presence = match element_index == focus_index {
                        true => FocusPresence::Presence,
                        false => FocusPresence::Absence,
                    };
                    RingElement::from((element_index, tab_index, focus_presence))
                },
            ))
        }
    }

    #[test]
    fn the_focus_moves_forward_past_an_element_the_tab_key_never_reaches() {
        let focus_ring = fixture::focus_ring_factory(0);

        let ring_element = focus_ring.try_resolve_next_element(FocusDirection::Forward);

        assert_eq!(ring_element.unwrap().element_index(), 2);
    }

    #[test]
    fn the_focus_moves_forward_from_the_last_element_to_the_first() {
        let focus_ring = fixture::focus_ring_factory(3);

        let ring_element = focus_ring.try_resolve_next_element(FocusDirection::Forward);

        assert_eq!(ring_element.unwrap().element_index(), 0);
    }

    #[test]
    fn the_focus_moves_backward_past_an_element_the_tab_key_never_reaches() {
        let focus_ring = fixture::focus_ring_factory(2);

        let ring_element = focus_ring.try_resolve_next_element(FocusDirection::Backward);

        assert_eq!(ring_element.unwrap().element_index(), 0);
    }

    #[test]
    fn the_focus_moves_backward_from_the_first_element_to_the_last() {
        let focus_ring = fixture::focus_ring_factory(0);

        let ring_element = focus_ring.try_resolve_next_element(FocusDirection::Backward);

        assert_eq!(ring_element.unwrap().element_index(), 3);
    }

    #[test]
    fn a_ring_without_the_focus_starts_with_its_first_element() {
        let focus_ring = fixture::focus_ring_factory(1);

        let ring_element = focus_ring.try_resolve_next_element(FocusDirection::Backward);

        assert_eq!(ring_element.unwrap().element_index(), 0);
    }

    #[test]
    fn a_ring_without_elements_is_an_error() {
        let focus_ring = FocusRing::from_iter([]);

        let ring_element = focus_ring.try_resolve_next_element(FocusDirection::Forward);

        assert_eq!(ring_element, Err(FocusRingError::ElementAbsence));
    }
}
