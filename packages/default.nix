# flake part module for package tooling
# the packages themselves are listed in flake.nix (pastry.packages.paths)
{ ... }:
{
  perSystem =
    { pkgs, lib, ... }:
    {
      # add an update script
      apps.update =
        let
          script = pkgs.writeShellScriptBin "update-pins" ''
            root=$(${lib.getExe pkgs.git} rev-parse --show-toplevel)
            ${lib.getExe pkgs.npins} -d "$root/packages/_npins" update
          '';
        in
        {
          type = "app";
          program = lib.getExe script;
        };
    };
}
