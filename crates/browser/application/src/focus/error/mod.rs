use browser_core_focus_ring::FocusRingError;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum FocusError<FocusAreaError> {
    ElementAbsence,
    RingElementAbsence,
    FocusArea { error: FocusAreaError },
}

impl<FocusAreaError> From<FocusRingError> for FocusError<FocusAreaError> {
    fn from(error: FocusRingError) -> Self {
        match error {
            FocusRingError::ElementAbsence => Self::RingElementAbsence,
        }
    }
}

impl<FocusAreaError> Layer for FocusError<FocusAreaError> {
    type Layer = ApplicationLayer;
}

impl<FocusAreaError: fmt::Display> fmt::Display for FocusError<FocusAreaError> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ElementAbsence => write!(formatter, "no element matches a selector"),
            Self::RingElementAbsence => {
                write!(formatter, "the ring has no element the tab key reaches")
            }
            Self::FocusArea { error } => write!(formatter, "the focus failed: {error}"),
        }
    }
}

impl<FocusAreaError: fmt::Debug + fmt::Display> core::error::Error for FocusError<FocusAreaError> {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_absence_of_the_element_names_the_selectors() {
        let error: FocusError<String> = FocusError::ElementAbsence;

        let text = error.to_string();

        assert_eq!(text, "no element matches a selector");
    }

    #[test]
    fn an_error_of_the_ring_reads_as_that_error() {
        let focus_ring_error = FocusRingError::ElementAbsence;
        let error: FocusError<String> = FocusError::from(focus_ring_error);

        let text = error.to_string();

        assert_eq!(text, focus_ring_error.to_string());
    }

    #[test]
    fn an_error_of_the_area_reads_as_that_error() {
        let error = FocusError::FocusArea {
            error: "the selector is no selector",
        };

        let text = error.to_string();

        assert_eq!(text, "the focus failed: the selector is no selector");
    }
}
