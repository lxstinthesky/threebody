{
  description = "A very basic flake";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs?ref=nixos-unstable";
  };

  outputs = { self, nixpkgs }: 
  let 
    pkgs = nixpkgs.legacyPackages."x86_64-linux";
  in
  {
    devShells."x86_64-linux".default =
      import ./shell.nix { inherit pkgs; }; # this way pkgs is fixed by flake input

    packages."x86_64-linux".default = pkgs.callPackage (import ./default.nix) {};
  };
}
