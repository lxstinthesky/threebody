{ pkgs ? import <nixpkgs> { } }:

let
  # build the simulator
  threebody-bin = pkgs.rustPlatform.buildRustPackage rec {
    pname = "threebody-bin";
    version = "0.1.0";
    cargoLock.lockFile = ./Cargo.lock;
    src = pkgs.lib.cleanSource ./.;
  };
in
# creating a wrapper script
pkgs.writeShellApplication {
  name = "threebody";

  # need mpv for rendering
  runtimeInputs = [ 
    pkgs.mpv 
    threebody-bin 
  ];

  # pipe simulation output into into mpv
  text = ''
    threebody-bin | mpv - \
      --demuxer=lavf \
      --demuxer-lavf-format=rawvideo \
      --demuxer-lavf-o=video_size=1920x1080,pixel_format=rgba,framerate=60 \
      --no-cache
  '';
}