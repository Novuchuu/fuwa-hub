{
  description = "Fuwa Hub dashboard (Linux via Nix)";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    fuwa-core.url = "github:Novuchuu/fuwa-core";
  };

  outputs = { self, nixpkgs, fuwa-core }: let
    systems = [ "x86_64-linux" ];
    forAll = f: nixpkgs.lib.genAttrs systems (system: f {
      inherit system;
      pkgs = import nixpkgs { inherit system; };
      coreLib = fuwa-core.lib.${system};
    });
  in {
    packages = forAll ({ pkgs, coreLib, ... }: let
      fuwa-hub = pkgs.callPackage ./nix/package.nix { inherit fuwa-core coreLib; };
    in { inherit fuwa-hub; default = fuwa-hub; });

    apps = forAll ({ system, ... }: {
      default = { type = "app"; program = "${self.packages.${system}.default}/bin/fuwa-hub"; };
    });
  };
}