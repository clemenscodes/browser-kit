use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum FocusRingError {
    ElementAbsence,
}

impl Layer for FocusRingError {
    type Layer = DomainLayer;
}

impl fmt::Display for FocusRingError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ElementAbsence => {
                write!(formatter, "the ring has no element the tab key reaches")
            }
        }
    }
}

impl core::error::Error for FocusRingError {}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    #[test]
    fn an_absence_of_elements_names_the_ring() {
        let error = FocusRingError::ElementAbsence;

        let element_absence = error.to_string();

        assert_eq!(
            element_absence,
            "the ring has no element the tab key reaches"
        );
    }
}
