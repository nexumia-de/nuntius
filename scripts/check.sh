#!/usr/bin/env bash
# The test jobs of .github/workflows/flatpak.yml in one command: run it
# before every push. The jobs call it too, so both run the same
# (phosh-toolkit docs/check-command.md).
#
# Usage: scripts/check.sh [cargo-sources|build-scripts|rust-tests [OPTION...]]
#
# Without an argument all three run. The options of rust-tests go to
# flatpak-builder (build-aux/run-rust-tests.sh).
#
# cargo-sources needs github.com and pypi.org. rust-tests (cargo test and
# clippy in the GNOME SDK, a long build) needs flatpak-builder, jq and
# dl.flathub.org.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

cargo_sources() {
  build-aux/update-cargo-sources.sh --check
}

build_scripts() {
  python3 -m unittest discover -s build-aux/tests -v
}

rust_tests() {
  build-aux/run-rust-tests.sh "$@"
}

case ${1:-} in
  cargo-sources) cargo_sources ;;
  build-scripts) build_scripts ;;
  rust-tests)
    shift
    rust_tests "$@"
    ;;
  "")
    build_scripts
    cargo_sources
    if command -v flatpak-builder >/dev/null; then
      rust_tests
    else
      echo "check: passed, but the Rust tests did NOT run (no flatpak-builder)."
      exit 0
    fi
    ;;
  *)
    echo "usage: scripts/check.sh [cargo-sources|build-scripts|rust-tests [OPTION...]]" >&2
    exit 2
    ;;
esac
echo "check: passed."
