{
  cratePackage,
  name,
  source,
}:
cratePackage {
  inherit name source;
  mainProgram = "evglow";
}
