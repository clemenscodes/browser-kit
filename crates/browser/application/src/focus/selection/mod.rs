use crate::focus::selector::Selector;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FocusSelection {
    selectors: Vec<Selector>,
}

impl Layer for FocusSelection {
    type Layer = ApplicationLayer;
}

impl FocusSelection {
    pub(crate) fn selectors(&self) -> &[Selector] {
        &self.selectors
    }
}

impl FromIterator<String> for FocusSelection {
    fn from_iter<Texts: IntoIterator<Item = String>>(texts: Texts) -> Self {
        let selectors = texts.into_iter().map(Selector::from).collect();
        Self { selectors }
    }
}
