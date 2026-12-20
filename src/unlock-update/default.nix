# unlock-update
# nonOS updater for the unlock module
#
# TODO :
# - patch Cargo.toml to use nonOS' `meta.version`, `pname`, `exe` and `description`
# - use nurl-channel from nix pinned input (and nurl from the child pinned input)
# - make wrapped a function : it may needs to take environment variables at build time
#     - envvars set from the OS module
{
  inputs,
  self,
  lib,
  symlinkJoin,
  craneLib,
  pkg-config,
  makeWrapper,
  nix,
  nixos-rebuild-ng,
  openssl,
  libgit2,
  zlib,
  ...
}:
let

  # config :
  name = "unlock-update";
  description = "update nonOS sources";
  exe = "nup"; # shorter command name
  dir = ./nup;

  # paths :
  toml = lib.fromTOML (lib.strings.unsafeDiscardStringContext (builtins.readFile (dir + "/Cargo.toml")));
  src = lib.cleanSourceWith {
    src = dir;
    filter = path: type:
      (craneLib.filterCargoSources path type)
      || lib.hasSuffix ".j2" path;
  };

  # add our helpers for override
  # override git checkouts of vendored deps
  overrideGit =
    overrides: ps: drv:
    let
      match = lib.findFirst (url: lib.any (p: lib.hasPrefix "${url}?" p.source) ps) null (
        builtins.attrNames overrides
      );
    in
    if match != null then drv.overrideAttrs (_: { src = overrides.${match}; }) else drv;

  # build unwrapped first to avoid unecessary rebuilds when making non-rust changes
  unwrapped =
    let
      cargoVendorDir = craneLib.vendorCargoDeps {
        inherit src;
        overrideVendorGitCheckout = overrideGit {
          "git+https://github.com/Cwosant/nurl-channel" = inputs.nurl-channel;
          "git+https://github.com/Cwosant/nurl" = inputs.nurl-channel.inputs.nurl;
        };
      };

      commonArgs = {
        inherit src cargoVendorDir;
        inherit (toml.package) name version;
        strictDeps = true;
        nativeBuildInputs = [
          pkg-config
          makeWrapper
        ];
        buildInputs = [
          openssl
          libgit2
          zlib
        ];
        # try to build without location details (stack trace) for smaller binary
        # RUSTFLAGS = "-ZLocation-detail=none";
        # Only supported by nightly rust, and it would require extra packaging work
      };
    in
    craneLib.buildPackage (
      commonArgs
      // {
        pname = "${toml.package.name}-unwrapped";
        cargoArtifacts = craneLib.buildDepsOnly commonArgs;
        cargoExtraArgs = "--no-default-features --features template-minijinja"; # use template-tera
        meta = {
          inherit description;
          license = lib.licenses.mit;
          mainProgram = toml.package.name;
          platforms = lib.platforms.unix;
        };
      }
    );

in
symlinkJoin {
  inherit name;
  inherit (self.lib.meta) version;
  paths = [ unwrapped ];
  nativeBuildInputs = [ makeWrapper ];

  postBuild = ''
    # Remove the symlink to the old binary name from the output
    rm $out/bin/${toml.package.name}
    # make the wrapper from the correct path
    makeWrapper ${lib.getExe unwrapped} $out/bin/${exe} \
          --set PATH ${lib.makeBinPath [ nix nixos-rebuild-ng]}
  '';
  # inherit meta, override mainProgram
  meta = unwrapped.meta // {
    mainProgram = exe;
  };
}
