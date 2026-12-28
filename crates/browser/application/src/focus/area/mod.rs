pub mod element;

use crate::focus::scope::FocusScope;
use crate::focus::selector::Selector;
use domain_driven_design_application::port::DrivenPort;
use element::{AreaElements, ElementPresence};

pub trait FocusArea: DrivenPort {
    type FocusAreaError;

    fn try_read_area_elements(
        &self,
        focus_scope: &FocusScope,
    ) -> Result<AreaElements, Self::FocusAreaError>;

    fn try_focus_area_element(
        &self,
        focus_scope: &FocusScope,
        element_index: usize,
    ) -> Result<ElementPresence, Self::FocusAreaError>;

    fn try_focus_element(
        &self,
        selector: &Selector,
    ) -> Result<ElementPresence, Self::FocusAreaError>;
}
