# iso/flake-part :
# build the live-iso configuration
{
  self,
  lib,
  inputs,
  ...
}:
{
  pastry.packages.paths = inputs.pastry.lib.listNixPkgs
    ./.;

  # TODO : add npins update as app
  perSystem = {pkgs, ...} : {
  };
}
