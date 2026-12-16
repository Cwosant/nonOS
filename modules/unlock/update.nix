# rebuild.nix
# rebuild and try to apply the new config, using nixos-rebuild through system.autoUpgrade
# MAYBE : send a message to the user that the system was updated
{
  mkModule,
  mkOptions,
  meta,
  self,
  ...
}:
{
  lib,
  pkgs,
  config,
  ...
}:
with (mkModule config);
with self.lib.options;
let
  # use this flake package
  updatePackage = self.packages.unlock-update;
in
{
  options = mkOptions {
      package = mkPkgOption "package to use to update the unlock nixpkgs version" updatePackage;
      # TODO :
      # add configuration for services :
      #  - notification service
      #  - update service
      #  ??
    };
  };
  config = mkIfEnable (
    lib.mkMerge [
      # assertion to prevent edge cases
      {
        assertions = [
          {
            # TODO : make sure the version of nonOS nixpkgs is never more recent than the version pinned by the system
            #        (to be discussed)
            assertion = true;
            message = "nonOS nixpkgs version is more recent than your system's nixpkgs. update your pin first";
          }
        ];
      }

      # TODO :
      # our update service, update pins, trigger notifications etc...
      {

      }

      # replace/reuse the auto upgrade system from nixOS
      # no channel to upgrade : our rust implementation moves the pin
      {
        system.autoUpgrade = {
          enable = lib.mkDefault true;
          upgrade = false;
          # /etc/nixos/flake.nix would win over system.nix without this
          flags = [ "--no-flake" ];
          # dates, operation and allowReboot are left to the user
        };
      }

      # run the update service first
      (lib.mkIf config.system.autoUpgrade.enable {
        systemd.services.nixos-upgrade = {
          wants = [ "${mod.update.service.name}.service" ];
          after = [ "${mod.update.service.name}.service" ];
        };
      })
      {
        environment.systemPackages = [rebuild];
      }
    ]
  );
}
