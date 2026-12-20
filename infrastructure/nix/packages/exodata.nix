# Exodata web app: Leptos SSR server plus the split WASM site, built with crane.
# Built only in GitHub CI and pushed to the exodata Cachix cache.
{
  lib,
  pkgs,
  crane,
  buildDate,
  buildWasmBindgenCli,
  fetchCrate,
  rustPlatform,
  binaryen,
  tailwindcss_4,
  pkg-config,
  cmake,
  perl,
  openssl,
}:
let
  rustToolchain = pkgs.rust-bin.stable."1.100.1".default.override {
    targets = [ "wasm32-unknown-unknown" ];
  };
  craneLib = (crane.mkLib pkgs).overrideToolchain (_: rustToolchain);

  # nixpkgs' default rustPlatform (rustc 1.95) is too old for cargo-leptos
  # 0.3.13's locked dependencies (cargo-util-schemas needs 1.97).
  rustPlatformPinned = pkgs.makeRustPlatform {
    cargo = rustToolchain;
    rustc = rustToolchain;
  };

  # Must match the wasm-bindgen version in Cargo.lock; the pinned nixpkgs is older.
  wasm-bindgen-cli = buildWasmBindgenCli rec {
    src = fetchCrate {
      pname = "wasm-bindgen-cli";
      version = "0.2.130";
      hash = "sha256-9Og1O/6/VC3sc5hBjoIWBErmLW2UHGMsTQO+6+m/dng=";
    };
    cargoDeps = rustPlatform.fetchCargoVendor {
      inherit src;
      inherit (src) pname version;
      hash = "sha256-j81sUf1m5yXU4FJfGj7GV+hdqVCV8mRmNb0QIsMCjqw=";
    };
  };

  # 0.3.13 renames the split loader when its content changes (cargo-leptos
  # #658, #690), which hashed /pkg names rely on; nixpkgs stops at 0.3.11.
  # Settings follow nixpkgs' cargo-leptos package.
  cargo-leptos = rustPlatformPinned.buildRustPackage rec {
    pname = "cargo-leptos";
    version = "0.3.13";
    src = fetchCrate {
      inherit pname version;
      hash = "sha256-Gi50Rm10JO0CZYp+fbSNqdS93PKU9/T8PC9A6dBhZu8=";
    };
    cargoHash = "sha256-LDD7C1QrCDG63+HnyMYa7cpBszhdJkj+PoccgVkBZr8=";
    nativeBuildInputs = [ pkg-config ];
    buildInputs = [ openssl ];
    env.OPENSSL_NO_VENDOR = 1;
    # Use the tools from PATH instead of downloading them.
    buildFeatures = [ "no_downloads" ];
    doCheck = false; # tests query crates.io
  };

  root = ../../..;
  src = lib.fileset.toSource {
    inherit root;
    # News is uploaded separately, so an article must not change the app build.
    fileset = lib.fileset.difference (lib.fileset.unions (
      map (p: root + p) [
        "/Cargo.toml"
        "/Cargo.lock"
        "/.cargo"
        "/src"
        "/crates"
        "/docs"
        "/style"
        "/public"
        "/locales"
        "/content"
      ]
    )) (lib.fileset.maybeMissing (root + "/content/news"));
  };

  common = {
    inherit src;
    pname = "exodata";
    inherit (craneLib.crateNameFromCargoToml { cargoToml = root + "/Cargo.toml"; }) version;
    strictDeps = true;
    doCheck = false;
    nativeBuildInputs = [
      pkg-config
      cmake
      perl
    ];
  };

  # Mirror cargo-leptos's server and WASM cargo invocations (same flags, target
  # dirs, and RUSTFLAGS) so source-only changes reuse these dependency builds.
  cargoArtifacts = craneLib.buildDepsOnly (
    common
    // {
      buildPhaseCargoCommand = ''
        cargo build --locked --release --package=exodata-web --bin=exodata-web \
          --no-default-features --features=ssr
        RUSTFLAGS="-Clink-args=--emit-relocs" cargo build --locked --package=exodata-web --lib \
          --target-dir=target/front --target=wasm32-unknown-unknown \
          --no-default-features --features=hydrate --profile=wasm-release
      '';
    }
  );
in
craneLib.buildPackage (
  common
  // {
    inherit cargoArtifacts;
    # cargo-leptos uses these from PATH instead of downloading them.
    nativeBuildInputs = common.nativeBuildInputs ++ [
      cargo-leptos
      wasm-bindgen-cli
      binaryen
      tailwindcss_4
    ];

    # Commit time of the flake source (YYYYMMDDHHMMSS), shown in the footer.
    BUILD_DATE = "${lib.substring 0 4 buildDate}-${lib.substring 4 2 buildDate}-${lib.substring 6 2 buildDate}";
    BUILD_TIMESTAMP = "${lib.substring 0 4 buildDate}-${lib.substring 4 2 buildDate}-${lib.substring 6 2 buildDate} ${lib.substring 8 2 buildDate}:${lib.substring 10 2 buildDate} UTC";
    # Content-hashed names in pkg/; Leptos reads hash.txt next to the binary.
    LEPTOS_HASH_FILES = "true";

    buildPhaseCargoCommand = "cargo leptos build --release --split";
    # cargo-leptos builds, so crane has no cargo log to install from; we install below.
    doNotPostBuildInstallCargoBinaries = true;
    installPhaseCommand = ''
      install -Dm755 target/release/exodata-web $out/bin/exodata
      install -Dm644 target/release/hash.txt $out/bin/hash.txt
      mkdir -p $out/share/exodata
      cp -r target/site $out/share/exodata/site
    '';
  }
)
