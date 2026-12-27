# browser_core_exception

What the browser threw, as the value `Exception`. The adapters of the browser wrap it in their
errors. It declares no port.

It belongs to the layer of the domain and has the tags `browser` and `domain`. Its tests are pure
unit tests, run by `cargo nextest run --profile debug -p browser_core_exception`.

## The book

- [The exception](docs/exception/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
