# browser_infrastructure_file_picker_input_element

The file picker of an input element: it fills `browser_application::file_picker::FilePicker`.

It belongs to the layer of the infrastructure and has the tags `browser` and `infrastructure`. The
crate builds for `wasm32-unknown-unknown` alone, so in a native build it is empty. Its tests are
end-to-end tests in headless Chromium, run by `moon run
browser_infrastructure_file_picker_input_element:cargo/crate`.

## The book

- [The file picker](docs/file_picker/README.md)
- [The error](docs/error/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
