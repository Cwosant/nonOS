# flake part module for exposing lib
args@{
  inputs,
  self,
  lib,
  ...
}:
with builtins;
let
  pastrylib = inputs.pastry.lib;
  # get all the paths to import (everything but the default)
  files = pastrylib.listImportChildren ./.;
in
{
  # import all
  flake.lib =
    pastrylib
    // (lib.genAttrs' files (x: lib.nameValuePair (pastrylib.modName x) (import x args)));
}
