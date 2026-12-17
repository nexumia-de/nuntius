#!/usr/bin/env bash
# Runs the app crate's unit tests (cargo test) in the GNOME SDK, which has
# the GTK and libadwaita the app needs (docs/flatpak.md#rust-tests):
#
#   build-aux/run-rust-tests.sh [flatpak-builder options]
#
# Builds the modules of build-aux/de.nexumia.Nuntius.json and, instead of
# the app, runs build-aux/rust-tests-in-sandbox.sh in the app module's
# sandbox, with the vendored crates and without network.
set -euo pipefail

cd "$(dirname "$0")/.."

manifest=build-aux/de.nexumia.Nuntius.json
tests_manifest=build-aux/.rust-tests.json

jq '(.modules[] | select(.name == "nuntius")) |= (
      .buildsystem = "simple"
      | ."build-commands" = ["build-aux/rust-tests-in-sandbox.sh"]
    )' "$manifest" > "$tests_manifest"

flatpak-builder --user --install-deps-from=flathub --force-clean \
  --build-only "$@" _rust-tests "$tests_manifest"
