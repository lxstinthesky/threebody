{
  description = "Threebody N-Body live wallpaper for GNOME Wayland (SHM + Shell extension @ 60fps)";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs?ref=nixos-unstable";
  };

  outputs = { self, nixpkgs }:
  let
    system = "x86_64-linux";
    pkgs = nixpkgs.legacyPackages.${system};
    threebody = pkgs.callPackage ./default.nix { };
    threebody-extension = pkgs.callPackage ./nix/extension.nix { };
    threebody-all = pkgs.symlinkJoin {
      name = "threebody-all-0.1.0";
      paths = [ threebody threebody-extension ];
      meta = {
        description = "Threebody live wallpaper (binary + GNOME Shell extension) - all-in-one";
        homepage = "https://github.com/henrik/threebody";
        license = pkgs.lib.licenses.gpl3Only;
        platforms = pkgs.lib.platforms.linux;
      };
    };
  in
  {
    devShells.${system}.default =
      import ./shell.nix { inherit pkgs; };

    packages.${system} = {
      default = threebody-all;
      threebody = threebody;
      threebody-extension = threebody-extension;
      threebody-all = threebody-all;
    };

    overlays.default = final: prev: {
      gnomeExtensions.threebody = threebody-extension;
      threebody = threebody;
    };

    nixosModules.default = { config, lib, pkgs, ... }:
    let
      cfg = config.services.threebody-wallpaper;
    in
    {
      options.services.threebody-wallpaper = {
        enable = lib.mkEnableOption "threebody live wallpaper (GNOME Wayland, SHM + Shell extension @ 60fps)";
        package = lib.mkOption {
          type = lib.types.package;
          default = threebody;
          description = "The threebody binary package to use.";
        };
        extensionPackage = lib.mkOption {
          type = lib.types.package;
          default = threebody-extension;
          description = "The GNOME Shell extension package to use.";
        };
        targetFps = lib.mkOption {
          type = lib.types.ints.unsigned;
          default = 60;
          description = "Target FPS (informational, binary runs at 60fps fixed).";
        };
      };
      config = lib.mkIf cfg.enable {
        environment.systemPackages = [ cfg.package cfg.extensionPackage ];

        # Make extension available to GNOME Shell (like other gnomeExtensions)
        environment.pathsToLink = [ "/share/gnome-shell/extensions" ];

        systemd.user.services.threebody-wallpaper = {
          description = "Threebody N-Body live wallpaper (writes /dev/shm/threebody-shm.rgba @ 60fps)";
          wantedBy = [ "graphical-session.target" ];
          partOf = [ "graphical-session.target" ];
          after = [ "graphical-session.target" ];
          serviceConfig = {
            ExecStart = "${cfg.package}/bin/threebody --wallpaper";
            Restart = "on-failure";
            RestartSec = 2;
          };
        };
      };
    };

    # Backwards compat: also expose as nixosModule
    nixosModule = self.nixosModules.default;
  };
}
