{
  lib,
  pkgs,
  stdenv,
  rustPlatform,
  cargo-tauri,
  nodejs,
  importNpmLock,
  pkg-config,
  wrapGAppsHook3,
  runCommand,
  fuwa-core,
  coreLib,
}:

let
  hubRoot = ../.;
  appDir = "${hubRoot}/app";
  version = (lib.importJSON "${appDir}/package.json").version;

  hubFiltered = lib.fileset.toSource {
    root = hubRoot;
    fileset = lib.fileset.difference hubRoot (
      lib.fileset.unions (
        map lib.fileset.maybeMissing [
          (hubRoot + "/app/node_modules")
          (hubRoot + "/app/build")
          (hubRoot + "/app/.svelte-kit")
          (hubRoot + "/app/src-tauri/target")
          (hubRoot + "/result")
          (hubRoot + "/.git")
        ]
      )
    );
  };

  combinedSrc = runCommand "fuwa-hub-src" { } ''
    mkdir -p $out/fuwa-hub $out/fuwa-core
    cp -r ${hubFiltered}/* $out/fuwa-hub/
    cp -r ${coreLib.flakeSource}/* $out/fuwa-core/
  '';

  linuxDeps = coreLib.tauriLinuxDeps pkgs;
in

rustPlatform.buildRustPackage (finalAttrs: {
  pname = "fuwa-hub";
  inherit version;
  src = combinedSrc;

  cargoLock.lockFile = "${hubRoot}/app/src-tauri/Cargo.lock";
  npmRoot = "fuwa-hub/app";
  npmDeps = importNpmLock { npmRoot = hubRoot + "/app"; };

  cargoRoot = "fuwa-hub/app/src-tauri";
  buildAndTestSubdir = finalAttrs.cargoRoot;

  nativeBuildInputs = [ cargo-tauri.hook nodejs importNpmLock.npmConfigHook pkg-config wrapGAppsHook3 ];
  buildInputs = lib.filter (drv: drv != wrapGAppsHook3) linuxDeps;

  tauriBundleType = "deb";

  preBuild = ''
    chmod u+w fuwa-core
    ln -sfn "$(pwd)/fuwa-hub/app/node_modules" "$(pwd)/fuwa-core/node_modules"
  '';

  doCheck = false;

  meta = {
    description = "Fuwa suite dashboard";
    homepage = "https://github.com/Novuchuu/fuwa-hub";
    license = lib.licenses.mit;
    mainProgram = "fuwa-hub";
  };
})