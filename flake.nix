# nixpkgs flake for nonOS. not the best thing, see docs/flake.md to understand my disappointment
{
  description = "NonOS is an opinionated OS based on NixOS";

  inputs = {
    # nixpkgs
    nixpkgs.url = "https://channels.nixos.org/nixos-26.05/nixexprs.tar.xz";

    # flake tooling (flake-parts, import-tree, treefmt-nix, packages helpers)
    pastry = {
      url = "github:MadMcCrow/pastry";
      inputs.nixpkgs.follows = "nixpkgs";
      inputs.flake-compat.follows = "flake-compat";
    };

    # pinning tool
    nurl-channel = {
      url = "github:MadMcCrow/nurl-channel";
      inputs.nixpkgs.follows = "nixpkgs";
      inputs.pastry.follows = "pastry";
    };

    # allows working without flakes
    flake-compat = {
      url = "https://git.lix.systems/lix-project/flake-compat/archive/main.tar.gz";
      flake = false;
    };

    #  auto define git hooks
    git-hooks-nix = {
      url = "github:cachix/git-hooks.nix";
      inputs.nixpkgs.follows = "nixpkgs";
      inputs.flake-compat.follows = "flake-compat";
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
    # secureboot support
    lanzaboote = {
      url = "github:nix-community/lanzaboote/v1.1.0";
      inputs.nixpkgs.follows = "nixpkgs";
      inputs.pre-commit.inputs.flake-compat.follows = "flake-compat";
    };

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
          ./packages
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
            paths = pastry.lib.listNixPkgs ./packages ++ pastry.lib.listNixPkgs ./src;
            specialArgs = _: { inherit self inputs; };
          };
        };
      }
    )
    // {
      inherit (inputs) nixpkgs;
    };
}
