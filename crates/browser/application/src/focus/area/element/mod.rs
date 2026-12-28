mod focus;
mod presence;

pub use focus::ElementFocus;
pub use presence::ElementPresence;

use browser_core_focus_ring::FocusRing;
use browser_core_focus_ring::element::RingElement;
use browser_core_focus_ring::element::focus_presence::FocusPresence;
use browser_core_focus_ring::element::tab_index::TabIndex;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct AreaElement {
    tab_index: i32,
    element_focus: ElementFocus,
}

impl Layer for AreaElement {
    type Layer = ApplicationLayer;
}

impl From<(i32, ElementFocus)> for AreaElement {
    fn from((tab_index, element_focus): (i32, ElementFocus)) -> Self {
        Self {
            tab_index,
            element_focus,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AreaElements {
    elements: Vec<AreaElement>,
}

impl Layer for AreaElements {
    type Layer = ApplicationLayer;
}

impl FromIterator<AreaElement> for AreaElements {
    fn from_iter<Elements: IntoIterator<Item = AreaElement>>(elements: Elements) -> Self {
        let elements = elements.into_iter().collect();
        Self { elements }
    }
}

impl From<AreaElements> for FocusRing {
    fn from(area_elements: AreaElements) -> Self {
        let AreaElements { elements } = area_elements;
        elements
            .into_iter()
            .enumerate()
            .map(|(element_index, area_element)| {
                let tab_index = TabIndex::from(area_element.tab_index);
                let focus_presence = FocusPresence::from(area_element.element_focus);
                RingElement::from((element_index, tab_index, focus_presence))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use browser_core_focus_ring::direction::FocusDirection;

    #[test]
    fn the_index_of_an_element_counts_the_elements_the_ring_leaves_out() {
        let elements = [
            AreaElement::from((0, ElementFocus::Presence)),
            AreaElement::from((-1, ElementFocus::Absence)),
            AreaElement::from((0, ElementFocus::Absence)),
        ];
        let area_elements = AreaElements::from_iter(elements);

        let focus_ring = FocusRing::from(area_elements);

        let ring_element = focus_ring.try_resolve_next_element(FocusDirection::Forward);
        assert_eq!(ring_element.unwrap().element_index(), 2);
    }
}
