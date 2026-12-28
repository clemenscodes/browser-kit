mod direction;

pub use direction::MovementDirection;

use crate::focus::scope::FocusScope;
use crate::focus::selector::Selector;
use browser_core_focus_ring::direction::FocusDirection;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FocusMovement {
    focus_scope: FocusScope,
    focus_direction: FocusDirection,
}

impl Layer for FocusMovement {
    type Layer = ApplicationLayer;
}

impl FocusMovement {
    pub(crate) fn focus_scope(&self) -> &FocusScope {
        &self.focus_scope
    }

    pub(crate) fn focus_direction(&self) -> FocusDirection {
        self.focus_direction
    }
}

impl From<(String, String, MovementDirection)> for FocusMovement {
    fn from(
        (container_text, element_text, movement_direction): (String, String, MovementDirection),
    ) -> Self {
        let container_selector = Selector::from(container_text);
        let element_selector = Selector::from(element_text);
        let focus_scope = FocusScope::from((container_selector, element_selector));
        let focus_direction = FocusDirection::from(movement_direction);
        Self {
            focus_scope,
            focus_direction,
        }
    }
}
