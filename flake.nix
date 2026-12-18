# nixpkgs flake for nonOS. not the best thing, see docs/flake.md to understand my disappointment
{
  description = "NonOS is an opinionated OS based on NixOS";

  inputs = {
    # nixpkgs
    nixpkgs.url = "https://channels.nixos.org/nixos-26.11/nixexprs.tar.xz";

    # flake tooling (flake-parts, import-tree, treefmt-nix, packages helpers)
    pastry = {
      url = "github:Cwosant/pastry";
      inputs.nixpkgs.follows = "nixpkgs";
    };

    # rust build tool support
    crane.url = "github:ipetkov/crane";

    # pinning tool
    nurl-channel = {
      url = "github:Cwosant/nurl-channel";
      inputs.nixpkgs.follows = "nixpkgs";
      inputs.pastry.follows = "pastry";
      inputs.crane.follows = "crane";
    };

    # nixos installation
    disko = {
      url = "github:nix-community/disko/latest";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    # hardware
    nixos-hardware = {
      url = "github:NixOS/nixos-hardware/master";
      inputs.nixpkgs.follows = "nixpkgs";
    };

    # secureboot support :
    # lanzaboote = {
    #  url = "github:nix-community/lanzaboote/v1.1.0";
    #  inputs.nixpkgs.follows = "nixpkgs";
    #};

    # better flatpak support
    nix-flatpak.url = "github:gmodena/nix-flatpak/?ref=latest";

    # just command runner
    just = {
      url = "github:casey/just";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    inputs@{ pastry, ... }:
    pastry.lib.mkFlake inputs (
      { self, ... }:
      {
        imports = [
          ./dev
          ./hosts
          ./iso
          ./image
          ./lib
          ./modules
          #./packages
        ]
        # use all pastry modules
        ++ builtins.attrValues pastry.flakeModules;

        pastry = {
          # extra formatters (nix ones come from pastry)
          fmt.extraConfig.programs = {
            isort.enable = true;
            shellcheck.enable = true;
          };
          # packages from ./packages and ./src
          packages = {
            paths = inputs.nixpkgs.lib.flatten (map (x: pastry.lib.listNixPkgs) [
              ./packages
              # ./src
            ]);
            specialArgs = { pkgs, ... }: {
              inherit self inputs;
              craneLib = inputs.crane.mkLib pkgs;
            };
          };
        };
      }
    )
    // {
      inherit (inputs) nixpkgs;
    };
}
