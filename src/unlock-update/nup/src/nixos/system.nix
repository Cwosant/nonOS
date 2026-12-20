# system.nix
# generated. do not edit by hand
{ ... } :
let
  nixpkgs = import {{nixpkgs}};
  nonOS = import {{nonos}};
in
import "${nixpkgs}/nixos" {
  configuration = {{config}};
  specialArgs = {
      inherit nonOS;
    } // {{specialArgs}};
}
