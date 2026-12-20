{
  description = "Development environment";
  inputs = {
    nixpkgs = {
      url = "nixpkgs/nixos-unstable";
    };
    flake-compat = {
      url = "github:edolstra/flake-compat";
      flake = false;
    };
    flake-utils = {
      url = "github:numtide/flake-utils";
    };
  };
  outputs =
    { self
    , nixpkgs
    , flake-compat
    , flake-utils
    ,
    } @ inputs:
    flake-utils.lib.eachSystem
      [
        flake-utils.lib.system.x86_64-linux
        flake-utils.lib.system.x86_64-darwin
        flake-utils.lib.system.aarch64-linux
        flake-utils.lib.system.aarch64-darwin
      ]
      (
        system:
        let
          inherit (nixpkgs) lib;

          pkgs = import nixpkgs {
            system = system;
            config.allowBroken = true;
            config.allowUnfree = true;
            config.allowUnfreePredicate = pkg: true;
          };

          # nixpkgs (since 2025) ships the macOS SDK inside the darwin stdenv: the framework packages
          # were removed (nixpkgs manual → Darwin legacy frameworks); only libiconv is still a package.
          missingSysPkgs =
            if pkgs.stdenv.isDarwin then
              [ pkgs.libiconv ]
            else
              [ ];

          # mold is a Linux ELF linker (only wired as the linker on Linux targets); its darwin build
          # currently fails nixpkgs' versionCheckPhase, and it has no use in the darwin devShell.
          linuxOnlyPkgs = lib.optionals (!pkgs.stdenv.isDarwin) [ pkgs.mold ];

          runtimeLibraryPath = lib.makeLibraryPath ([ pkgs.zlib ]);

          dev-env = pkgs.mkShell {
            shellHook = ''
              # No JAVA_HOME or GRAAL_HOME (T-1568): nothing here builds Java, and rules_java finds an
              # installed JDK itself. On a Mac without one, `which java` is Apple's stub, and a JAVA_HOME
              # of /usr makes Bazel's local JDK probe run that stub and wait ten minutes for it.
              export NODE_OPTIONS=--max-old-space-size=4096

              export LD_LIBRARY_PATH="${runtimeLibraryPath}"

              # sccache serves rustc output from a cache that survives a wiped target directory, a
              # branch switch and a Cargo.lock change (T-0917). Exported by the shell hook rather
              # than in .cargo/config.toml, so cargo outside this shell is untouched. mold as the
              # Linux linker is the other half: T-0929, on a glibc host.
              if command -v sccache > /dev/null 2>&1; then
                export RUSTC_WRAPPER=sccache
              fi

              # source ./devenv.sh
            '';

            packages = [
              pkgs.postgresql_17
              pkgs.gnumake
              pkgs.cmake
              pkgs.coreutils
              pkgs.git
              pkgs.git-lfs
              pkgs.unzip

              pkgs.nodejs_24

              pkgs.rustc
              pkgs.cargo
              pkgs.clippy
              pkgs.rustfmt
              pkgs.cargo-nextest
              pkgs.sccache
              pkgs.diesel-cli
              pkgs.sqlx-cli

              pkgs.pkg-config
              pkgs.openssl
              # `redis-server`, for the rate limiter's store tests: provisioned once outside the
              # tests (AWSMDB_TEST_REDIS_URL, or the default loopback port) and started by hand or
              # by the three drills that own theirs, the way `openssl` above serves
              # `infra/identity_http`'s transport tests.
              pkgs.redis

              pkgs.confluent-cli
              # The wire tools and the build tool. Bazel comes from here, not from bazelisk (owner,
              # 2026-09-29: Bazel is part of the nix setup); .bazelversion names the same version for
              # hosts without nix, and tools/toolchain-parity.sh fails when the two (or protoc and buf
              # against MODULE.bazel) differ.
              # pinned, not the floating `protobuf` alias: `awsmdb/server/build.rs` takes protoc from PATH to
              # generate the descriptor the Pulsar schemas embed, so a moving protoc moves that artifact
              pkgs.protobuf_36
              pkgs.buf
              pkgs.bazel_8

              pkgs.pulumi-bin

              # lychee checks the documentation's external links for /track-health-docs, with a seven-day
              # cache outside the repository (SPEC-docs → Links, T-1282); it never runs in a hook.
              pkgs.lychee

              # Vale runs the public pages' writing rules in the docs-lint step, with the project's own style and
              # no downloaded packages (SPEC-docs → Writing rules, T-1409); the push gate finds it here.
              pkgs.vale
            ] ++ missingSysPkgs ++ linuxOnlyPkgs;
          };
        in
        rec {
          packages = { };
          packages.default = dev-env;
          devShells.default = dev-env;
          devShell = devShells.default;
        }
      );
}
