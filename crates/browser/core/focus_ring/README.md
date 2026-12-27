# browser_core_focus_ring

The ring of elements the focus moves through, which decides the next element without a browser:
`FocusRing`. It declares no port.

It belongs to the layer of the domain and has the tags `browser` and `domain`. Its tests are pure
unit tests, run by `cargo nextest run --profile debug -p browser_core_focus_ring`.

## The book

- [The focus ring](docs/focus_ring/README.md)
- [The direction](docs/direction/README.md)
- [The element](docs/element/README.md)
- [The presence of the focus](docs/element/focus_presence/README.md)
- [The tab index](docs/element/tab_index/README.md)
- [The error](docs/error/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
