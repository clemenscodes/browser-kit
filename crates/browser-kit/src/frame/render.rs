//! The atomic content region of a [`Frame`](super::Frame).

use stack_domain_driven_design_core::model::Model;

/// A renderable content region: any real ddd component, rendered into the host
/// framework's node type.
///
/// `Render` is framework-agnostic — [`Output`](Render::Output) names the node type
/// (a Dioxus `Element`, a Leptos `View`, …), so this trait carries no framework
/// dependency. Binding [`Model`](Render::Model) to [`stack_domain_driven_design_core::model::Model`] keeps every region
/// a real ddd component with a published `View → Model` contract, never loose markup.
pub trait Render: Clone + PartialEq + Default + 'static {
    /// The region's internal model — a published ddd component contract.
    type Model: Model;
    /// The host framework's node type.
    type Output;
    /// Render the region into the host framework's node type.
    fn render(&self) -> Self::Output;
}
