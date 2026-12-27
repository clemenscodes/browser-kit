mod element_presence;

pub use element_presence::ElementPresence;

use crate::focus::scope::FocusScope;
use crate::focus::selector::Selector;
use browser_core_focus_ring::FocusRing;
use browser_core_focus_ring::element::RingElement;
use domain_driven_design_core::port::DrivenPort;

pub trait FocusArea: DrivenPort {
    type FocusAreaError;

    fn try_read_focus_ring(
        &self,
        focus_scope: &FocusScope,
    ) -> Result<FocusRing, Self::FocusAreaError>;

    fn try_focus_ring_element(
        &self,
        focus_scope: &FocusScope,
        ring_element: RingElement,
    ) -> Result<ElementPresence, Self::FocusAreaError>;

    fn try_focus_element(
        &self,
        selector: &Selector,
    ) -> Result<ElementPresence, Self::FocusAreaError>;
}
