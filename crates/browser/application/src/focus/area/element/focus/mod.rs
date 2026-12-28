use browser_core_focus_ring::element::focus_presence::FocusPresence;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum ElementFocus {
    Presence,
    Absence,
}

impl Layer for ElementFocus {
    type Layer = ApplicationLayer;
}

impl From<ElementFocus> for FocusPresence {
    fn from(element_focus: ElementFocus) -> Self {
        match element_focus {
            ElementFocus::Presence => Self::Presence,
            ElementFocus::Absence => Self::Absence,
        }
    }
}
