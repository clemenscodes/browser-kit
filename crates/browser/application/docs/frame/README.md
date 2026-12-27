# The frame

`Frame` is the contract of a component that wraps the content of its caller, such as a dialog, a card or a
page. A frame has a body, and `maybe_header` and `maybe_footer` default to `None`. Every region renders to
the same `Output`, so a frame never mixes the nodes of two frameworks. A crate of a framework, such as
dioxus-kit, builds its components on it.
