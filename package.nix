{
  lib,
  stdenv,
  rustPlatform,
  fetchFromGitHub,
  libcosmicAppHook,
  just,
  nix-update-script,
}:
rustPlatform.buildRustPackage (finalAttrs: {
  pname = "cosmic-ext-blink-applet";
  version = "0.1.2";

  src = fetchFromGitHub {
    owner = "sajiiiid";
    repo = "cosmic-ext-blink-applet";
    tag = finalAttrs.version;
    hash = "sha256-Ep0osOVon8DvhvQSHjAzYGrFBtEaqrVATOAnG4ujnYc=";
  };

  cargoHash = "sha256-ocELklj50LkRhXMF4igT6jIxOWPdY3Cr74CceB+0v24=";

  nativeBuildInputs = [
    libcosmicAppHook
    just
  ];

  dontUseJustBuild = true;
  dontUseJustCheck = true;

  justFlags = [
    "--set"
    "prefix"
    (placeholder "out")
    "--set"
    "bin-src"
    "target/${stdenv.hostPlatform.rust.cargoShortTarget}/release/cosmic-ext-blink-applet"
  ];

  passthru.updateScript = nix-update-script { };

  meta = {
    description = "A blink reminder applet for the COSMIC desktop";
    homepage = "https://github.com/sajiiiid/cosmic-ext-blink-applet";
    changelog = "https://github.com/sajiiiid/cosmic-ext-blink-applet/releases/tag/${finalAttrs.version}";
    license = lib.licenses.mpl20;
    mainProgram = "cosmic-ext-blink-applet";
    maintainers = with lib.maintainers; [ ];
    platforms = lib.platforms.linux;
  };
})
