//! The Frame system: a framework-agnostic structure for components that wrap
//! caller-supplied content in fixed chrome — dialogs, cards, pages.
//!
//! A [`Frame`] arranges three [`Render`] regions (header, body, footer); only the
//! body is required. Both traits are framework-agnostic — the host framework's node
//! type is the associated [`Render::Output`] — so the frame *components* built on
//! them live in a framework crate (e.g. `dioxus-kit`) while this contract stays
//! usable from any Rust web frontend.

mod render;

pub use render::Render;

/// A fixed three-region structure — header, body, footer — over [`Render`] regions.
///
/// Only [`body`](Frame::body) is required; [`header`](Frame::header) and
/// [`footer`](Frame::footer) default to absent. All three regions render into the
/// same [`Output`](Frame::Output), so a frame cannot mix node types across regions.
pub trait Frame: Clone + PartialEq + Default + 'static {
    /// The host framework's node type, shared by every region.
    type Output;
    /// The optional header region's content contract.
    type Header: Render<Output = Self::Output>;
    /// The required body region's content contract.
    type Body: Render<Output = Self::Output>;
    /// The optional footer region's content contract.
    type Footer: Render<Output = Self::Output>;

    /// The body region. Required.
    fn body(&self) -> Self::Body;

    /// The header region, or `None` when the frame has none.
    fn header(&self) -> Option<Self::Header> {
        None
    }

    /// The footer region, or `None` when the frame has none.
    fn footer(&self) -> Option<Self::Footer> {
        None
    }
}
