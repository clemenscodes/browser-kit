use crate::focus::selector::Selector;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FocusScope {
    container_selector: Selector,
    element_selector: Selector,
}

impl Layer for FocusScope {
    type Layer = ApplicationLayer;
}

impl FocusScope {
    pub fn container_selector(&self) -> &Selector {
        &self.container_selector
    }

    pub fn element_selector(&self) -> &Selector {
        &self.element_selector
    }
}

impl From<(Selector, Selector)> for FocusScope {
    fn from((container_selector, element_selector): (Selector, Selector)) -> Self {
        Self {
            container_selector,
            element_selector,
        }
    }
}

#[cfg(any(test, feature = "fixture"))]
pub mod tests {
    #[cfg(test)]
    use super::*;

    pub mod fixture {
        use crate::focus::scope::FocusScope;
        use crate::focus::selector::Selector;

        pub fn focus_scope_factory() -> FocusScope {
            let container_selector = Selector::from(String::from("#container"));
            let element_selector = Selector::from(String::from("button"));
            FocusScope::from((container_selector, element_selector))
        }
    }

    #[test]
    fn a_scope_contains_the_selectors_of_its_container_and_its_elements() {
        let container_selector = Selector::from(String::from("#container"));
        let element_selector = Selector::from(String::from("button"));

        let focus_scope = fixture::focus_scope_factory();

        assert_eq!(focus_scope.container_selector(), &container_selector);
        assert_eq!(focus_scope.element_selector(), &element_selector);
    }
}
