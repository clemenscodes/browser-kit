pub mod area;
pub mod movement;
pub mod scope;
pub mod selector;

mod error;
mod selection;

pub use error::FocusError;
pub use selection::FocusSelection;

use area::{ElementPresence, FocusArea};
use domain_driven_design_core::application_service::ApplicationService;
use domain_driven_design_core::command::SynchronousCommandHandler;
use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use movement::FocusMovement;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FocusService<FocusAreaType> {
    focus_area: FocusAreaType,
}

impl<FocusAreaType> Layer for FocusService<FocusAreaType> {
    type Layer = ApplicationLayer;
}

impl<FocusAreaType> ApplicationService for FocusService<FocusAreaType> {}

impl<FocusAreaType: FocusArea> From<FocusAreaType> for FocusService<FocusAreaType> {
    fn from(focus_area: FocusAreaType) -> Self {
        Self { focus_area }
    }
}

impl<FocusAreaType: FocusArea> SynchronousCommandHandler<FocusMovement>
    for FocusService<FocusAreaType>
{
    type Outcome = Result<(), FocusError<FocusAreaType::FocusAreaError>>;

    fn dispatch_command(&self, focus_movement: FocusMovement) -> Self::Outcome {
        let focus_scope = focus_movement.focus_scope();
        let focus_direction = focus_movement.focus_direction();
        let focus_ring = self
            .focus_area
            .try_read_focus_ring(focus_scope)
            .map_err(|error| FocusError::FocusArea { error })?;
        let ring_element = focus_ring.try_resolve_next_element(focus_direction)?;
        let element_presence = self
            .focus_area
            .try_focus_ring_element(focus_scope, ring_element)
            .map_err(|error| FocusError::FocusArea { error })?;
        match element_presence {
            ElementPresence::Presence => Ok(()),
            ElementPresence::Absence => Err(FocusError::ElementAbsence),
        }
    }
}

impl<FocusAreaType: FocusArea> SynchronousCommandHandler<FocusSelection>
    for FocusService<FocusAreaType>
{
    type Outcome = Result<(), FocusError<FocusAreaType::FocusAreaError>>;

    fn dispatch_command(&self, focus_selection: FocusSelection) -> Self::Outcome {
        for selector in focus_selection.selectors() {
            let element_presence = self
                .focus_area
                .try_focus_element(selector)
                .map_err(|error| FocusError::FocusArea { error })?;
            match element_presence {
                ElementPresence::Presence => return Ok(()),
                ElementPresence::Absence => {}
            }
        }
        Err(FocusError::ElementAbsence)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use browser_core_focus_ring::FocusRingError;
    use movement::MovementDirection;

    mod fixture {
        use super::*;
        use crate::focus::scope::FocusScope;
        use crate::focus::selector::Selector;
        use browser_core_focus_ring::FocusRing;
        use browser_core_focus_ring::element::RingElement;
        use browser_core_focus_ring::element::focus_presence::FocusPresence;
        use browser_core_focus_ring::element::tab_index::TabIndex;
        use domain_driven_design_core::adapter::Adapter;
        use domain_driven_design_core::layer::InfrastructureLayer;
        use domain_driven_design_core::port::{DrivenPort, Port};

        #[derive(Debug)]
        pub(super) struct FocusArea {
            pub(super) element_count: usize,
            pub(super) element_presence: Result<ElementPresence, usize>,
        }

        impl Layer for FocusArea {
            type Layer = InfrastructureLayer;
        }

        impl Adapter for FocusArea {}

        impl Port for FocusArea {}

        impl DrivenPort for FocusArea {}

        impl super::FocusArea for FocusArea {
            type FocusAreaError = usize;

            fn try_read_focus_ring(
                &self,
                focus_scope: &FocusScope,
            ) -> Result<FocusRing, Self::FocusAreaError> {
                match focus_scope.container_selector().text() {
                    "#container" => Ok(FocusRing::from_iter((0..self.element_count).map(
                        |element_index| {
                            let tab_index = TabIndex::from(0);
                            RingElement::from((element_index, tab_index, FocusPresence::Absence))
                        },
                    ))),
                    _ => Err(self.element_count),
                }
            }

            fn try_focus_ring_element(
                &self,
                _: &FocusScope,
                _: RingElement,
            ) -> Result<ElementPresence, Self::FocusAreaError> {
                self.element_presence
            }

            fn try_focus_element(
                &self,
                selector: &Selector,
            ) -> Result<ElementPresence, Self::FocusAreaError> {
                match selector.text() {
                    "button" => self.element_presence,
                    _ => Ok(ElementPresence::Absence),
                }
            }
        }

        pub(super) fn focus_movement_factory(container_text: &str) -> FocusMovement {
            let container_text = String::from(container_text);
            let element_text = String::from("button");
            FocusMovement::from((container_text, element_text, MovementDirection::Forward))
        }

        pub(super) fn focus_service_factory(
            element_presence: Result<ElementPresence, usize>,
        ) -> FocusService<FocusArea> {
            let element_count = 1;
            FocusService::from(FocusArea {
                element_count,
                element_presence,
            })
        }
    }

    #[test]
    fn a_movement_focuses_an_element_of_the_ring() {
        let focus_service = fixture::focus_service_factory(Ok(ElementPresence::Presence));
        let focus_movement = fixture::focus_movement_factory("#container");

        let outcome = focus_service.dispatch_command(focus_movement);

        assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn a_movement_to_an_element_that_is_gone_is_an_error() {
        let focus_service = fixture::focus_service_factory(Ok(ElementPresence::Absence));
        let focus_movement = fixture::focus_movement_factory("#container");

        let outcome = focus_service.dispatch_command(focus_movement);

        assert_eq!(outcome, Err(FocusError::ElementAbsence));
    }

    #[test]
    fn a_movement_the_area_fails_to_focus_is_an_error() {
        let focus_service = fixture::focus_service_factory(Err(3));
        let focus_movement = fixture::focus_movement_factory("#container");

        let outcome = focus_service.dispatch_command(focus_movement);

        assert_eq!(outcome, Err(FocusError::FocusArea { error: 3 }));
    }

    #[test]
    fn a_movement_whose_ring_the_area_fails_to_read_is_an_error() {
        let focus_service = fixture::focus_service_factory(Ok(ElementPresence::Presence));
        let focus_movement = fixture::focus_movement_factory("#");

        let outcome = focus_service.dispatch_command(focus_movement);

        assert_eq!(outcome, Err(FocusError::FocusArea { error: 1 }));
    }

    #[test]
    fn a_movement_in_a_ring_without_elements_is_an_error() {
        let focus_service = FocusService::from(fixture::FocusArea {
            element_count: 0,
            element_presence: Ok(ElementPresence::Presence),
        });
        let focus_movement = FocusMovement::from((
            String::from("#container"),
            String::from("button"),
            MovementDirection::Backward,
        ));

        let outcome = focus_service.dispatch_command(focus_movement);

        let error = FocusRingError::ElementAbsence;
        assert_eq!(outcome, Err(FocusError::FocusRing { error }));
    }

    #[test]
    fn a_selection_focuses_the_first_element_that_is_there() {
        let focus_service = fixture::focus_service_factory(Ok(ElementPresence::Presence));
        let texts = ["input", "button"].map(String::from);
        let focus_selection = FocusSelection::from_iter(texts);

        let outcome = focus_service.dispatch_command(focus_selection);

        assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn a_selection_without_an_element_is_an_error() {
        let focus_service = fixture::focus_service_factory(Ok(ElementPresence::Presence));
        let focus_selection = FocusSelection::from_iter([String::from("input")]);

        let outcome = focus_service.dispatch_command(focus_selection);

        assert_eq!(outcome, Err(FocusError::ElementAbsence));
    }

    #[test]
    fn a_selection_the_area_fails_to_focus_is_an_error() {
        let focus_service = fixture::focus_service_factory(Err(3));
        let focus_selection = FocusSelection::from_iter([String::from("button")]);

        let outcome = focus_service.dispatch_command(focus_selection);

        assert_eq!(outcome, Err(FocusError::FocusArea { error: 3 }));
    }
}
