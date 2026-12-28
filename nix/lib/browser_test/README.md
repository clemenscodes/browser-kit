# browser_test

What a test in headless Chromium needs, as the attribute `check` of the `nix/default.nix` of a crate:
`environment` for its tests, `coverageEnvironment` and `tools` for its coverage on top. The environment names a font, since
Chromium ends a page that renders a text where the machine has no font. The dev shell exports
the same paths, so moon and the checks of the flake run the tests alike.

The runner of wasm-bindgen reads the page at short intervals and ends Chromium once it finds the result of
the tests. The page prints that result before it sends the profile of the coverage, so a runner without
a patch cuts off a large profile now and then, and `llvm-profdata` refuses it with `file header is corrupt`.
`synchronous_profile.patch` makes the page send its profile in a synchronous request, so the page answers
the runner only after the profile has arrived. No test replaces `window.fetch` for this. A new version of
wasm-bindgen needs a patch that still applies to `src/wasm_bindgen_test_runner/server.rs`.
