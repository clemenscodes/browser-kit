# browser_test

What a test in headless Chromium needs, as the attribute `check` of the `nix/default.nix` of a crate:
`environment` for its tests, `coverageEnvironment` and `tools` for its coverage on top. The environment names a font, since
Chromium ends a page that renders a text where the machine has no font. The dev shell exports
the same paths, so moon and the checks of the flake run the tests alike.
