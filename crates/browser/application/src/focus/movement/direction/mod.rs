use browser_core_focus_ring::direction::FocusDirection;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum MovementDirection {
    Forward,
    Backward,
}

impl Layer for MovementDirection {
    type Layer = ApplicationLayer;
}

impl From<MovementDirection> for FocusDirection {
    fn from(movement_direction: MovementDirection) -> Self {
        match movement_direction {
            MovementDirection::Forward => Self::Forward,
            MovementDirection::Backward => Self::Backward,
        }
    }
}
