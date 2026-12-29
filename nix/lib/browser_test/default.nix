{
  chromedriver,
  chromium,
  dejavu_fonts,
  lib,
  llvmPackages_22,
  makeFontsConf,
  wasm-bindgen-cli,
  writeText,
}:
let
  testRunner = wasm-bindgen-cli.overrideAttrs (previous: {
    patches = (previous.patches or [ ]) ++ [
      ./no_tests_outcome.patch
      ./synchronous_profile.patch
    ];
  });
  capabilities = {
    "goog:chromeOptions" = {
      binary = lib.getExe chromium;
    };
  };
in
{
  inputs = [ ];
  tools = [ llvmPackages_22.clang-unwrapped ];
  environment = {
    CARGO_BUILD_TARGET = "wasm32-unknown-unknown";
    CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUNNER = lib.getExe' testRunner "wasm-bindgen-test-runner";
    CHROMEDRIVER = lib.getExe chromedriver;
    FONTCONFIG_FILE = makeFontsConf { fontDirectories = [ dejavu_fonts ]; };
    WASM_BINDGEN_TEST_TIMEOUT = "300";
    WASM_BINDGEN_TEST_WEBDRIVER_JSON = writeText "webdriver.json" (builtins.toJSON capabilities);
    WASM_BINDGEN_USE_BROWSER = "1";
  };
  coverageEnvironment = {
    AR_wasm32_unknown_unknown = lib.getExe' llvmPackages_22.llvm "llvm-ar";
    CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS = "-Cinstrument-coverage -Zno-profiler-runtime -Clink-args=--no-gc-sections --cfg=wasm_bindgen_unstable_test_coverage";
    CFLAGS_wasm32_unknown_unknown = "-resource-dir=${llvmPackages_22.clang}/resource-root";
    RUSTC_BOOTSTRAP = "1";
  };
}
