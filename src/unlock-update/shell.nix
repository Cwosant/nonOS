{ pkgs ? import <nixpkgs> {} }:

pkgs.mkShell {
  packages = with pkgs; [
       rustc
       cargo
       cargo-bloat
       libiconv
       openssl
       pkg-config
     ];

     buildInputs = with pkgs; [
       libiconv
       openssl
     ];
}
