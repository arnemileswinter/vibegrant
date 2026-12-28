{
  description = "vibegrant: agents ask for Kubernetes access through a link; a person approves on the phone";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/1fbe61b5b2777efca71359c92e61e1a638760997";

  outputs =
    { self, nixpkgs }:
    let
      inherit (nixpkgs) lib;
      forAllSystems = f: lib.genAttrs [ "x86_64-linux" "aarch64-linux" ] (system: f nixpkgs.legacyPackages.${system});
      version = (lib.importTOML ./Cargo.toml).package.version;
      src = lib.fileset.toSource {
        root = ./.;
        fileset = lib.fileset.unions [
          ./Cargo.toml
          ./Cargo.lock
          ./src
          ./rustfmt.toml
          ./app
        ];
      };
      mkPackage =
        pkgs:
        pkgs.rustPlatform.buildRustPackage {
          pname = "vibegrant";
          inherit version src;
          cargoLock.lockFile = ./Cargo.lock;
          nativeBuildInputs = [ pkgs.pkg-config ];
          # The tests decrypt with the openssl command line, as agents do.
          nativeCheckInputs = [ pkgs.openssl ];
          buildInputs = [ pkgs.openssl ];
          meta = {
            description = "Human-approved, short-lived Kubernetes access for agents, minted by OpenBao";
            license = lib.licenses.asl20;
            mainProgram = "vibegrant";
            platforms = lib.platforms.linux;
          };
        };
      mkImage =
        pkgs: pkg:
        pkgs.dockerTools.buildLayeredImage {
          name = "vibegrant";
          tag = version;
          contents = [ pkg ];
          config = {
            Entrypoint = [ "${pkg}/bin/vibegrant" ];
            User = "65532:65532";
            ExposedPorts."8443/tcp" = { };
          };
        };
    in
    {
      packages = forAllSystems (pkgs: rec {
        vibegrant = mkPackage pkgs;
        image = mkImage pkgs vibegrant;
        default = vibegrant;
      });

      checks = forAllSystems (pkgs: {
        # buildRustPackage runs `cargo test` in its check phase.
        package = self.packages.${pkgs.system}.vibegrant;
        clippy = (mkPackage pkgs).overrideAttrs (old: {
          pname = "vibegrant-clippy";
          nativeBuildInputs = old.nativeBuildInputs ++ [ pkgs.clippy ];
          buildPhase = "cargo clippy --release --all-targets --offline -- -D warnings";
          installPhase = "touch $out";
          doCheck = false;
        });
        fmt = pkgs.runCommand "vibegrant-fmt" { nativeBuildInputs = [ pkgs.cargo pkgs.rustfmt ]; } ''
          cd ${src} && cargo fmt --check && touch $out
        '';
      });

      devShells = forAllSystems (pkgs: {
        default = pkgs.mkShell {
          inputsFrom = [ self.packages.${pkgs.system}.vibegrant ];
          packages = [ pkgs.clippy pkgs.rustfmt pkgs.rust-analyzer ];
        };
      });
    };
}
