# iso/flake-part :
# build the live-iso configuration
{
  self,
  lib,
  inputs,
  ...
}:
{
  # add the packages as
  pastry.packages.paths = inputs.pastry.lib.listNixPkgs
    ./.;

  # TODO : add npins update as app
  perSystem = {pkgs, ...} : {
  };
}
