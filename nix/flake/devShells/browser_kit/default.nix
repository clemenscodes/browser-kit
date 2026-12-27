{
  browserTest,
  cargo-nextest,
  deadnix,
  formatter,
  gates,
  git,
  jq,
  llvmPackages_22,
  mdbook,
  mkShellNoCC,
  moon,
  nil,
  nixfmt,
  rust-formatter,
  rust-language-server,
  rustToolchain,
  shellcheck,
  statix,
  test-processes,
}:
mkShellNoCC {
  name = "browser_kit";

  packages = [
    rust-formatter
    rust-language-server
    cargo-nextest
    jq
    deadnix
    formatter
    gates
    git
    llvmPackages_22.clang-unwrapped
    llvmPackages_22.llvm
    mdbook
    moon
    nil
    nixfmt
    rustToolchain
    shellcheck
    statix
  ];

  RUSTFMT = "${rust-formatter}/bin/rustfmt";

  BROWSER_TEST_RUNNER = browserTest.environment.CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUNNER;
  BROWSER_DRIVER = browserTest.environment.CHROMEDRIVER;
  BROWSER_CAPABILITIES = browserTest.environment.WASM_BINDGEN_TEST_WEBDRIVER_JSON;
  BROWSER_FONT_CONFIGURATION = browserTest.environment.FONTCONFIG_FILE;
  BROWSER_COVERAGE_ARCHIVER = browserTest.coverageEnvironment.AR_wasm32_unknown_unknown;
  BROWSER_COVERAGE_COMPILER_FLAGS = browserTest.coverageEnvironment.CFLAGS_wasm32_unknown_unknown;

  NATIVE_TEST_RUNNER = "${test-processes}/bin/test-processes";

  shellHook = ''
    git config hook.commit_gate.event commit-msg
    git config hook.commit_gate.command "${gates}/bin/gates commit"
    moon sync > /dev/null
  '';
}
