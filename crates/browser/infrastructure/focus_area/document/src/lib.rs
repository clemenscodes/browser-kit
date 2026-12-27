#![cfg(target_arch = "wasm32")]

mod error;

pub use error::FocusAreaError;

use browser_application::focus::area;
use browser_application::focus::area::ElementPresence;
use browser_application::focus::scope::FocusScope;
use browser_application::focus::selector::Selector;
use browser_core_focus_ring::FocusRing;
use browser_core_focus_ring::element::RingElement;
use browser_core_focus_ring::element::focus_presence::FocusPresence;
use browser_core_focus_ring::element::tab_index::TabIndex;
use domain_driven_design_core::adapter::Adapter;
use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use domain_driven_design_core::port::{DrivenPort, Port};
use wasm_bindgen::JsCast;
use web_sys::{Document, HtmlElement, Window};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FocusArea {
    document: Document,
}

impl Layer for FocusArea {
    type Layer = InfrastructureLayer;
}

impl Adapter for FocusArea {}

impl Port for FocusArea {}

impl DrivenPort for FocusArea {}

impl TryFrom<()> for FocusArea {
    type Error = FocusAreaError;

    fn try_from(_: ()) -> Result<Self, Self::Error> {
        let maybe_window = web_sys::window();
        Self::try_from(maybe_window)
    }
}

impl TryFrom<Option<Window>> for FocusArea {
    type Error = FocusAreaError;

    fn try_from(maybe_window: Option<Window>) -> Result<Self, Self::Error> {
        maybe_window
            .and_then(|window| window.document())
            .map(|document| Self { document })
            .ok_or(FocusAreaError::DocumentAbsence)
    }
}

impl FocusArea {
    fn try_select_elements(
        &self,
        focus_scope: &FocusScope,
    ) -> Result<Vec<HtmlElement>, FocusAreaError> {
        let container_selector = focus_scope.container_selector().text();
        let element_selector = focus_scope.element_selector().text();
        self.document
            .query_selector(container_selector)
            .and_then(|maybe_container| {
                maybe_container
                    .map(|container| container.query_selector_all(element_selector))
                    .transpose()
            })
            .map(|maybe_nodes| {
                maybe_nodes
                    .into_iter()
                    .flat_map(|nodes| {
                        (0..nodes.length()).filter_map(move |index| nodes.item(index))
                    })
                    .flat_map(|node| node.dyn_into::<HtmlElement>())
                    .collect()
            })
            .map_err(FocusAreaError::from)
    }

    fn try_focus_html_element(
        maybe_element: Option<HtmlElement>,
    ) -> Result<ElementPresence, FocusAreaError> {
        maybe_element
            .map(|html_element| html_element.focus())
            .transpose()
            .map(|maybe_focus| {
                maybe_focus.map_or(ElementPresence::Absence, |()| ElementPresence::Presence)
            })
            .map_err(FocusAreaError::from)
    }

    fn resolve_focus_presence(&self, html_element: &HtmlElement) -> FocusPresence {
        let maybe_active_element = self.document.active_element();
        match maybe_active_element.as_ref() == Some(html_element.as_ref()) {
            true => FocusPresence::Presence,
            false => FocusPresence::Absence,
        }
    }
}

impl area::FocusArea for FocusArea {
    type FocusAreaError = FocusAreaError;

    fn try_read_focus_ring(
        &self,
        focus_scope: &FocusScope,
    ) -> Result<FocusRing, Self::FocusAreaError> {
        let ring_element = |(element_index, html_element): (usize, &HtmlElement)| {
            let tab_index = TabIndex::from(html_element.tab_index());
            let focus_presence = self.resolve_focus_presence(html_element);
            RingElement::from((element_index, tab_index, focus_presence))
        };
        self.try_select_elements(focus_scope)
            .map(|html_elements| html_elements.iter().enumerate().map(ring_element).collect())
    }

    fn try_focus_ring_element(
        &self,
        focus_scope: &FocusScope,
        ring_element: RingElement,
    ) -> Result<ElementPresence, Self::FocusAreaError> {
        let element_index = ring_element.element_index();
        self.try_select_elements(focus_scope)
            .map(|html_elements| html_elements.into_iter().nth(element_index))
            .and_then(Self::try_focus_html_element)
    }

    fn try_focus_element(
        &self,
        selector: &Selector,
    ) -> Result<ElementPresence, Self::FocusAreaError> {
        self.document
            .query_selector(selector.text())
            .map(|maybe_element| {
                maybe_element
                    .into_iter()
                    .flat_map(|element| element.dyn_into::<HtmlElement>())
                    .next()
            })
            .map_err(FocusAreaError::from)
            .and_then(Self::try_focus_html_element)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use browser_application::focus::movement::{FocusMovement, MovementDirection};
    use browser_application::focus::{FocusError, FocusSelection, FocusService};
    use domain_driven_design_core::command::SynchronousCommandHandler;
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

    wasm_bindgen_test_configure!(run_in_browser);

    mod fixture {
        use super::*;

        pub(super) fn focus_service_factory() -> FocusService<FocusArea> {
            let text = r#"{
                document.getElementById("container")?.remove();
                const container = document.createElement("div");
                container.id = "container";
                container.innerHTML = `
                    <button id="first"></button>
                    <button id="hidden" tabindex="-1"></button>
                    <button id="last"></button>`;
                document.body.append(container);
            }"#;
            js_sys::eval(text).unwrap();
            let focus_area = FocusArea::try_from(()).unwrap();
            FocusService::from(focus_area)
        }

        pub(super) fn focus_movement_factory(
            container_text: &str,
            movement_direction: MovementDirection,
        ) -> FocusMovement {
            let container_text = String::from(container_text);
            let element_text = String::from("button");
            FocusMovement::from((container_text, element_text, movement_direction))
        }
    }

    mod helper {
        pub(super) fn active_element_identifier() -> String {
            let document = web_sys::window().unwrap().document().unwrap();
            document.active_element().unwrap().id()
        }
    }

    #[wasm_bindgen_test]
    fn movements_cycle_through_the_elements_the_tab_key_reaches() {
        let focus_service = fixture::focus_service_factory();
        let directions = [
            MovementDirection::Backward,
            MovementDirection::Forward,
            MovementDirection::Forward,
            MovementDirection::Backward,
        ];

        let identifiers = directions.map(|movement_direction| {
            let focus_movement = fixture::focus_movement_factory("#container", movement_direction);
            focus_service.dispatch_command(focus_movement).unwrap();
            helper::active_element_identifier()
        });

        assert_eq!(identifiers, ["first", "last", "first", "last"]);
    }

    #[wasm_bindgen_test]
    fn a_selection_focuses_the_first_element_that_is_there() {
        let focus_service = fixture::focus_service_factory();
        let texts = ["#absence", "#hidden"].map(String::from);
        let focus_selection = FocusSelection::from_iter(texts);

        focus_service.dispatch_command(focus_selection).unwrap();

        assert_eq!(helper::active_element_identifier(), "hidden");
    }

    #[wasm_bindgen_test]
    fn a_movement_in_a_container_that_is_absent_is_an_error() {
        let focus_service = fixture::focus_service_factory();
        let focus_movement = fixture::focus_movement_factory(
            "#absence",
            MovementDirection::Forward,
        );

        let outcome = focus_service.dispatch_command(focus_movement);

        assert!(matches!(outcome, Err(FocusError::FocusRing { .. })));
    }

    #[wasm_bindgen_test]
    fn a_text_that_is_no_selector_is_an_error() {
        let focus_service = fixture::focus_service_factory();
        let focus_movement = fixture::focus_movement_factory("[", MovementDirection::Forward);

        let outcome = focus_service.dispatch_command(focus_movement);

        assert!(matches!(outcome, Err(FocusError::FocusArea { .. })));
    }

    #[wasm_bindgen_test]
    fn a_page_without_a_window_is_an_error() {
        let maybe_window = None;

        let focus_area = FocusArea::try_from(maybe_window);

        assert_eq!(focus_area, Err(FocusAreaError::DocumentAbsence));
    }
}
