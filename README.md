# browser-kit

Framework-agnostic browser-platform primitives for Rust web apps: localStorage
+ codecs (`storage`) and DOM helpers (`dom`), with native no-op fallbacks so the
crate builds and tests on the host target.

## Usage

```toml
browser-kit = { git = "https://github.com/clemenscodes/browser-kit", tag = "v0.3.1" }
```

## The building blocks of domain driven design

`crates/stack/domain_driven_design` holds a copy of the crates
`stack_domain_driven_design_core` and
`stack_domain_driven_design_adapter_repository_memory`, the same content as
every other repository that inlines them. The regions of `frame` ask for the
`Model` of that crate.

The rule: there is exactly one copy of these crates in an application. The kit
keeps its own copy for its own build and tests, and every application that
uses the kit replaces the kit's copy with its own inlined copy:

```toml
[patch."https://github.com/clemenscodes/browser-kit"]
stack_domain_driven_design_core = { path = "crates/stack/domain_driven_design/core" }
stack_domain_driven_design_adapter_repository_memory = { path = "crates/stack/domain_driven_design/adapter/repository/memory" }
```

Without the patch the application has two crates of the same name, and a
model of the application is not the `Model` a region of the kit asks for.

The order of a release: commit and tag browser-kit first, then move
dioxus-kit to that tag and tag dioxus-kit, then move every application to
both tags and add the patches of both kits.
