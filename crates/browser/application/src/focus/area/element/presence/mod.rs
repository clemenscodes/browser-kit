use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum ElementPresence {
    Presence,
    Absence,
}

impl Layer for ElementPresence {
    type Layer = ApplicationLayer;
}
