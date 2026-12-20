# iso/flake-part :
# build the live-iso configuration
{
  self,
  lib,
  inputs,
  ...
}:
{
  pastry.packages = {
    paths = [ ./unlock-update ];
  };
}
