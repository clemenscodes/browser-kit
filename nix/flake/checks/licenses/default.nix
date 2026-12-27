{
  craneLibrary,
  source,
}:
craneLibrary.cargoDeny {
  pname = "browser_kit";
  version = "0.0.0";
  src = source;
  cargoDenyChecks = "licenses";
}
