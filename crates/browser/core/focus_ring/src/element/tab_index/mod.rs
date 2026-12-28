use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct TabIndex {
    index: i32,
}

impl Layer for TabIndex {
    type Layer = DomainLayer;
}

impl ValueObject for TabIndex {}

impl From<i32> for TabIndex {
    fn from(index: i32) -> Self {
        Self { index }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_tab_index_is_zero_and_a_negative_one_is_below_it() {
        let tab_index = TabIndex::default();

        assert_eq!(tab_index, TabIndex::from(0));
        assert!(TabIndex::from(-1) < tab_index);
    }
}
