{ lib, stdenv, glib }:

stdenv.mkDerivation rec {
  pname = "gnome-shell-extension-threebody";
  version = "0.1.0";

  src = ../extension;

  nativeBuildInputs = [ glib ];

  buildPhase = ''
    runHook preBuild
    if [ -d schemas ]; then
      glib-compile-schemas --strict schemas
    fi
    runHook postBuild
  '';

  installPhase = ''
    runHook preInstall
    mkdir -p $out/share/gnome-shell/extensions/threebody@henrik.local
    cp -r $src/* $out/share/gnome-shell/extensions/threebody@henrik.local/
    runHook postInstall
  '';

  passthru = {
    extensionUuid = "threebody@henrik.local";
    extensionPortalSlug = "threebody";
  };

  meta = with lib; {
    description = "Threebody N-Body live wallpaper for GNOME Wayland (SHM + Clutter.Canvas @ 60fps)";
    longDescription = ''
      Renders the threebody N-Body simulation as a live desktop background.
      The Rust binary writes RGBA frames to /dev/shm/threebody-shm.rgba at 60fps;
      this Shell extension polls the SHM file and paints it on Main.layoutManager._backgroundGroup
      via Clutter.Canvas/Cairo, vsynced by Mutter.
    '';
    homepage = "https://github.com/henrik/threebody";
    license = licenses.gpl3Only;
    platforms = platforms.linux;
    maintainers = [];
  };
}
