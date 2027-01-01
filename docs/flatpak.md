---
type: Playbook
title: Flatpak build and releases
description: How Nuntius builds offline with vendored crates on phosh-toolkit's Flatpak workflow, keeps the crates in step with upstream, and publishes stable and nightly releases for phosh-apps.
tags: [flatpak, build, ci, release, cargo]
generated: { by: claude-code/2.1.317, at: 2026-11-16T23:00:00Z }
sources:
  - id: flathub-fractal
    resource: https://github.com/flathub/org.gnome.Fractal/blob/master/org.gnome.Fractal.json
    title: Fractal's Flathub manifest (cargo sources, shell source appending cargo/config)
  - id: ruma-storage
    resource: https://docs.rs/ruma/0.18.0/ruma/
    title: Ruma crate docs, compile-time settings (RUMA_IDENTIFIERS_STORAGE)
  - id: toolkit-flatpak
    resource: ../../phosh-toolkit/docs/flatpak-workflow.md
    title: phosh-toolkit, Flatpak build and install workflow
  - id: toolkit-releases
    resource: ../../phosh-toolkit/docs/releases.md
    title: phosh-toolkit, releases, changelog and screenshots
---

# Manifest

`build-aux/de.nexumia.Nuntius.json` builds without network, the way
Fractal's Flathub manifest does[^flathub-fractal]:

- `nuntius-cargo-sources.json` and `grass-cargo-sources.json` (generated,
  never edited by hand) download every crate into `cargo/vendor` of the
  module and write `cargo/config` with the source replacement.
- grass reads it through `CARGO_HOME=/run/build/grass/cargo` and builds
  with `--offline --locked`.
- The app module appends `cargo/config` to upstream's
  `.cargo/config.toml` (a `type: shell` source), because meson sets its
  own `CARGO_HOME`; cargo finds the file from meson's build directory.
- `RUSTFLAGS` holds only the mold linker flag; Fractal's
  `ruma_identifiers_storage="ThinArc"` comes from the variable
  `RUMA_IDENTIFIERS_STORAGE`, which the build scripts of ruma-common and
  ruma-events turn into the same cfg[^ruma-storage]. Meson 1.12.1 (GNOME
  51 SDK, from 2026-12-02) passes `RUSTFLAGS` to its Rust sanity check
  and strips the quotes, so `--cfg=ruma_identifiers_storage="ThinArc"`
  there made the app module fail with "rustc cannot compile programs"
  (#31). The `rustflags` in upstream's `.cargo/config.toml` do not apply:
  `RUSTFLAGS` overrides them.
- Each third-party module installs its licence text into
  `${FLATPAK_DEST}/share/licenses/${FLATPAK_ID}/<module>/`, never a
  literal app id: the nightly build is `de.nexumia.Nuntius.Devel`, and
  the CI check looks under that id (it failed from 2026-11-22 until
  #24). grass' `cleanup` removes only its binary. List:
  [dependencies](dependencies.md).
  `post-install` of a meson module runs in meson's build directory, so
  libshumate's licence is `../COPYING` (a plain `COPYING` failed the
  build, locally and in CI run 44031343579, 2026-11-17); autotools
  (protobuf-c) builds in the source tree.
- The app module sets `CARGO_PROFILE_RELEASE_DEBUG=line-tables-only`.
  Upstream's release profile (thin LTO, `codegen-units = 1`,
  `debug = true`) let rustc grow to 13.6 GB on the last crate (see
  Status), close to the 16 GB of GitHub's runners: the stable builds were
  regularly killed with "Child process killed by signal 15" while
  `Compiling fractal` (runs 47702864301 and 48028319516, PRs #35 and
  #37; never the nightly build, which uses the debug profile), #43.
  Line tables keep file and line numbers in backtraces and in the Debug
  extension but drop variable and type information, which is most of
  the debug info rustc keeps in memory. `Cargo.toml` stays upstream's.
- Every git source has `x-checker-data` (phosh-toolkit's update check).
  After the checker bumps grass, regenerate the cargo sources.

# Keeping the crates in step

Run after every change of `Cargo.lock` or of the grass module:

```sh
build-aux/update-cargo-sources.sh
```

It fetches flatpak-cargo-generator at a pinned commit, installs its
Python packages from `build-aux/cargo-sources-requirements.txt` into a
temporary venv, and needs `github.com` and `pypi.org`. The CI job
*Cargo sources* runs it with `--check` and fails with a hint when a file
is out of date.

Upstream merges: the daily pull request `main` -> `phosh` cannot carry
the regenerated files (its head is the mirror). When upstream changed
`Cargo.lock` (its checks wait for approval, see the fork workflow), merge
`main` into a branch from `phosh`, run the script, commit, and open
that branch as the merge pull request instead
([fork workflow](fork-workflow.md)).

# CI and channels

`.github/workflows/flatpak.yml` calls phosh-toolkit's reusable workflow
(`release: true`, `nightly: true`, `publish-repo:
nexumia-de/phosh-apps`)[^toolkit-flatpak] with
`build-timeout-minutes: 120`: the builds took 25–32 minutes per
architecture with a warm cache under the old workflow (2026-11-08), more
than the toolkit's default 30. That input came with
nexumia-de/phosh-toolkit#51 (merged 2026-11-17).

| Channel | App | Fed by |
|---|---|---|
| Stable | `de.nexumia.Nuntius` | tag `v<version>`; the first `<release>` of the installed metainfo must have that version |
| Nightly | `de.nexumia.Nuntius.Devel` (meson `-Dprofile=development`, debug cargo build) | every push to `phosh` |

The toolkit's nightly build passes `-Dbuild_label=…`; meson rejects
unknown options, so `meson.options` defines `build_label` (unused,
Fractal's development profile already shows the commit).

The reusable workflows are pinned to the commit of a phosh-toolkit tag
(`@<sha> # v0.28.0`); Dependabot (`.github/dependabot.yml`) proposes the
next one. The test jobs run `scripts/check.sh`, which runs them locally
too: `scripts/check.sh build-scripts`, `cargo-sources` or `rust-tests`;
without an argument all three (the Rust tests only with
`flatpak-builder` installed, and it says so when it skips them).

## Rust tests

The Flatpak build compiles only the release binary, so the crate's unit
tests (`src/unifiedpush/`, upstream's tests) ran only in local builds
(#46). The job *Rust tests* in `.github/workflows/flatpak.yml` runs
`scripts/check.sh rust-tests`, which calls
`build-aux/run-rust-tests.sh`:

- It writes `build-aux/.rust-tests.json` (ignored by git), the manifest
  with the app module's build replaced by
  `build-aux/rust-tests-in-sandbox.sh`, and runs `flatpak-builder
  --build-only` on it into `_rust-tests/`. The other modules (grass for
  the stylesheet) come from the cache in `.flatpak-builder`.
- In the sandbox the script runs `meson setup`, compiles only the two
  GResource bundles the tests load (`src/utils/tests.rs`) and then
  `cargo test --offline --locked` with meson's `CARGO_HOME` and
  `CARGO_TARGET_DIR`, the vendored crates and the debug profile.
- `#[gtk::test]` needs a display: the script starts `gtk4-broadwayd`
  from the SDK (`GDK_BACKEND=broadway`) and runs the tests in
  `dbus-run-session`, like upstream's GitLab job runs them in a headless
  mutter. Upstream's meson target `cargo-test` needs `cargo-nextest`,
  which the SDK does not have; plain `cargo test` runs the same tests.
- After the tests the script runs `cargo clippy --offline --locked
  --all-targets -- -D warnings` (#55) with the SDK's clippy from the
  `rust-stable` extension: the lints of `[lints.clippy]` in `Cargo.toml`
  (upstream's, pedantic) fail the job. Upstream's meson target
  `cargo-clippy` runs plain `cargo clippy` without `-D warnings`.
- The whole crate is linted, upstream's files too: on 2026-12-17 they
  had no warning (clippy 0.1.97), only fork files did, and those were
  fixed. The fork's `clippy.toml` (new file) adds `UnifiedPush` to the
  words `doc_markdown` accepts without backticks. If an upstream merge
  brings warnings, fix them in fork files only; for upstream files
  narrow the lint in `clippy.toml` or the job instead of editing them.
- Clippy 1.100 (the SDK's rust-stable in the CI run of 2026-12-17) added
  `assert_is_empty`; it flags upstream's test in
  `src/login/local_server.rs`, so the job allows that lint with
  `-A clippy::assert_is_empty` (#51) for the whole crate; the fork's
  tests use `assert_eq!` anyway. Clippy older than 1.100 rejects the
  flag as an unknown lint.

To check clippy without the SDK (when `dl.flathub.org` is blocked), run
it on the host with a recent stable Rust: write `src/config.rs` from
`src/config.rs.in` (ignored by git) and point `PKG_CONFIG` at a script
that answers `--modversion` with a high version and everything else with
exit 0; `cargo clippy` only type-checks, so the missing GTK 4.20 and
libadwaita 1.8 libraries do not matter. Pass the job's flags:
`cargo clippy --all-targets -- -D warnings -A clippy::assert_is_empty`.

The ruleset requires this job, *Cargo sources* and *Build scripts*.

# Releases

Nuntius has its own version line
([decision](decisions/version-scheme.md)) and releases with
phosh-toolkit's workflow[^toolkit-releases]:

- `data/de.nexumia.Nuntius.releases.xml` holds the fork's `<release>`
  elements (`release.toml`: `metainfo`). Nobody edits them by hand.
- `build-aux/nuntius-releases.py version` gives meson the version
  (`meson.build`, after upstream's version lines), `merge` replaces the
  content of `<releases>` in the configured metainfo
  (`data/meson.build`). Tests: `python3 -m unittest discover -s
  build-aux/tests`, CI job *Build scripts*.
- A pull request users notice adds
  `changelog.d/<slug>.<feature|improvement|fix>.md`; others get the
  label `no-changelog` (check *Changelog* of
  `.github/workflows/release.yml`). The upstream sync pull request gets
  the label by itself.
- Mondays 13:47 UTC, or *Actions → Release → Run workflow*: the pull
  request "Release v<version>" collects the fragments. Merging it tags
  `v<version>`; the tag run publishes the stable app. Both run with the
  secret `PUBLISH_TOKEN`, which also serves as the release token.
- No screenshots are declared: a shot needs recorded data, which a
  Matrix client does not have without a login. The metainfo template
  has no `<screenshots>` either, so software centres never show
  upstream's Fractal screenshots (#44); `[[screenshots.shot]]` entries in
  `release.toml` add Nuntius ones once a recorded-data mode exists.

# First stable release

v0.2.0 was the first. Until then every push to `phosh` also replaced the
bundles of a release `rolling` (jobs `rolling` and `notify` of
`flatpak.yml`). phosh-apps lists `nexumia-de/nuntius` since, so the jobs
are gone (#60); the release and tag `rolling` are deleted by hand
([owner checks](owner-checks.md#releases)).

# Status (2026-11-16)

Done: vendored sources (cover all 565 packages of `Cargo.lock` with
matching checksums; grass' file is identical to Flathub's), manifest,
CI, REUSE (`reuse lint` 6.2.0 passes), docs. Local offline build
(2026-11-17, GNOME 51 SDK, rust-stable 26.08, 4 cores, 15 GB): grass,
protobuf-c, libshumate and every crate of the app (both git
repositories included) built without network; the final `fractal` crate
was killed by the container's memory limit (rustc at 13.6 GB with thin
LTO, `codegen-units = 1` and full debug info). GitHub's runners build it
(16 GB).
