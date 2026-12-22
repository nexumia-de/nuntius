# Directory Update Log

## 2026-12-22
* **Update**: [Fork workflow](fork-workflow.md) (#49, review of #51): "Sign In / Sign Out" also in the sign-in page heading ("Sign in to …"), the Sign Out page's descriptions, the "Could not set up sign-in" toast, the "Sign-In Request From Another Session" verification title, the crypto setup question and the metainfo description; the touched upstream files are listed.
* **Fix**: [Flatpak build and releases](flatpak.md#rust-tests) (#51): *Rust tests* was red on `phosh` since clippy 1.100's new `assert_is_empty`; the fork's test in `src/unifiedpush/distributor.rs` uses `assert_eq!`, the job allows the lint for upstream's `src/login/local_server.rs`.

## 2026-12-17
* **Update**: "Log In / Log Out" became "Sign In / Sign Out" in the `.blp` files of the login and account settings (#49), following the toolkit rule; only the msgids change, so upstream translations of these strings fall back to English until updated and the patch is re-applied on every rebase.
* **Fix**: [Flatpak build and releases](flatpak.md#manifest) (#43): the app module builds with `CARGO_PROFILE_RELEASE_DEBUG=line-tables-only`, so rustc needs less memory on the last crate; the stable CI builds were killed by signal 15 while compiling it.
* **Fix**: [Phone UI changes](phone-ui.md#room-header-fits-360-px-39) (#39): the room header bar centres the name loosely instead of strictly, so the room view and the media viewer fit a 360 px window also with Minimize and Maximize buttons; [fork workflow](fork-workflow.md) lists the touched upstream file.
* **Update**: [Flatpak build and releases](flatpak.md#rust-tests) (#55): the job *Rust tests* also runs `cargo clippy --all-targets -- -D warnings` in the SDK; fork files fixed (`src/unifiedpush/`, `src/components/media/zoom_bin.rs`), upstream's files were clean; new `clippy.toml` accepts `UnifiedPush` in docs; how to run clippy on the host without the SDK. [Development environment](dev-environment.md): `dl.flathub.org` refused on 2026-12-17.
* **Update**: [Flatpak build and releases](flatpak.md#rust-tests) (#46): the CI job *Rust tests* runs `cargo test` in the GNOME SDK with `build-aux/run-rust-tests.sh` (flatpak-builder, the app module replaced by `build-aux/rust-tests-in-sandbox.sh`, broadway display); `AGENTS.md` lists it with the checks reviewers wait for.
* **Fix**: [Flatpak build and releases](flatpak.md) (#44): the metainfo template no longer lists upstream's Fractal screenshots and captions; Nuntius screenshots need recorded data and stay open.

## 2026-12-16
* **Update**: [Push notifications](push-notifications.md#choosing-the-distributor) (#45): Account Settings → Notifications → Push chooses Automatic, a distributor on the bus or Off; the subtitle says what is used ("KUnifiedPush · unifiedpush.kde.org", "No push"); switching leaves the old distributor and deletes the old pusher; `unifiedpush-endpoints.json` also stores the distributor (old files still read). KUnifiedPush's server is set in its config file or its `org.kde.kunifiedpush.Management` D-Bus interface. The CI does not run the unit tests (#46). [Fork workflow](fork-workflow.md) lists the touched notifications page, [owner checks](owner-checks.md#push-notifications-on-the-phone) the check.
* **Creation**: [Push through a distributor](decisions/push-through-distributor.md): no own ntfy subscription in Nuntius.

## 2026-12-08
* **Update**: [Fork workflow](fork-workflow.md) (#25): visible strings say "Nuntius" instead of "Fractal" (window and setup titles, greeter "Welcome to …", "About …" buttons and menu item, Secret Portal error page, unsupported verification methods, the keyring item label); the touched upstream files are listed.
* **Fix**: [Fork workflow](fork-workflow.md) (#25, review): the two translator comments in `src/login/greeter.blp` say "Nuntius is the application name.", so translators keep the name instead of translating the Latin word.

## 2026-12-05
* **Creation**: [Phone UI changes](phone-ui.md) (#33): room details are an `AdwPreferencesDialog` instead of the deprecated `AdwPreferencesWindow`, which Phosh showed as a second window. [Fork workflow](fork-workflow.md) lists the touched upstream files.
* **Fix**: [Phone UI changes](phone-ui.md) (#33, review): a member's *Direct Chat* and *Verify* buttons in the room details closed the dialog without opening the new direct chat or the verification, because `UserPage` looked up the main window as its root's `transient-for`; it now takes the root as the main window and closes the surrounding dialog.
* **Creation**: [Phone UI changes](phone-ui.md) (#32): Enter in the composer inserts a new line, Ctrl+Enter sends; the shortcuts dialog lists Ctrl+Enter. [Fork workflow](fork-workflow.md) lists the two upstream files.
* **Update**: [Phone UI changes](phone-ui.md) (#35 review): Ctrl+Enter does nothing while the completion popover is open (it sent the half-typed text); the shortcuts dialog uses upstream's translated "Send Message"; the on-screen keyboard check is in [owner checks](owner-checks.md#on-screen-keyboard).
* **Update**: [Phone UI changes](phone-ui.md) (#34): images in the media viewer zoom with a pinch or Ctrl+scroll and pan with a drag (`src/components/media/zoom_bin.rs`); swipe-to-close is off while zoomed. [Fork workflow](fork-workflow.md) lists the touched upstream files.
* **Fix**: [Phone UI changes](phone-ui.md) (#37 review): a pinch failed once a finger had started panning (drag and pinch were separate gesture groups, so the claimed finger was denied to the pinch); the pan offset is clamped again when the size changes; a long press on a zoomed image opens the context menu again (drag threshold); Ctrl+scroll without a known pointer position zooms around the centre.
* **Fix**: [Phone UI changes](phone-ui.md) (#37 review, pass 2): images did not zoom at all: `AdwBin`'s layout manager allocated the child, so `ZoomBin::size_allocate()` never ran; the drag is now grouped with the pinch after it is added to the bin (the group call failed with a Gtk-CRITICAL before).

## 2026-12-03
* **Fix**: [Flatpak build and releases](flatpak.md) (#24): the nightly build (`de.nexumia.Nuntius.Devel`) failed *Check licence files* since 2026-11-22 because the manifest installed the licence texts of grass, protobuf-c and libshumate under the literal id `de.nexumia.Nuntius`; they now use `${FLATPAK_DEST}/share/licenses/${FLATPAK_ID}/`; [dependencies](dependencies.md) says so too. The manifest keeps its own libshumate module (it needs `-Dvector_renderer=true`), not phosh-toolkit's `flatpak/libshumate.yml`.
* **Fix**: [Flatpak build and releases](flatpak.md#manifest) (#31): Meson 1.12.1 in the GNOME 51 SDK passes `RUSTFLAGS` to its Rust sanity check without the quotes of `--cfg=ruma_identifiers_storage="ThinArc"`, so the app module failed; the manifest sets `RUMA_IDENTIFIERS_STORAGE=ThinArc` instead (same identifiers, checked with ruma-common 0.21.0: `OwnedUserId` is 8 bytes either way).
* **Creation**: [Fork workflow](fork-workflow.md#merging) (#24): `.github/rulesets/main.json` for `phosh` (required `flatpak / Flatpak OK` and `release / Changelog`, no bypass actors, not strict because the sync pull request's head `main` can never be up to date with `phosh`); [owner checks](owner-checks.md#branch-protection) lists the import. The sync pull request's runs wait for approval; the fork workflow says how. The ruleset allows merge commits and squash, not rebase; a replacement merge branch needs the label `no-changelog`.
* **Update**: `AGENTS.md` (#24): agents merge reviewed pull requests once the checks are green, as in phosh-toolkit's `core.md`; release pull requests stay with the owner; upstream merges use a merge commit and `main` is never deleted.

## 2026-12-01
* **Update**: [Owner checks](owner-checks.md#app-icon): an agent looked on the phone: the installed Nuntius (14.3 from a local bundle of 2026-11-04) does not carry the own icon yet, the shared repository offers 0.3.0; the look on the app grid stays the owner's check. The push and release checks need the owner's account and repository settings and were not touched.

## 2026-11-30
* **Fix**: [Flatpak build and releases](flatpak.md): upstream merge of #26 on a branch: upstream's `Cargo.lock` moved `curve25519-dalek` to 5.1.0 and `tempfile` to `getrandom` 0.3.4, so `build-aux/nuntius-cargo-sources.json` was regenerated; the fork's code passes upstream's rustfmt nightly unchanged.

## 2026-11-29
* **Fix**: [Fork workflow](fork-workflow.md), [bundled dependencies](dependencies.md): upstream merge of #22 (matrix-sdk 0.20, ruma 0.18 from crates.io, new rustfmt) on a branch: `build-aux/nuntius-cargo-sources.json` regenerated (568 crates, no git sources), `src/unifiedpush/pusher.rs` takes the `reqwest::Client` through `HttpClient::raw()` (matrix-sdk 0.20 wraps it), fork comments rewrapped for upstream's rustfmt; the sync pull request gets no CI runs, so the fork workflow describes how to review it.
* **Update**: [Push notifications](push-notifications.md): the notes on matrix-rust-sdk's notification client name the version Fractal now uses (0.20.0 from crates.io) and were checked against it.

## 2026-11-22
* **Fix**: [Flatpak build and releases](flatpak.md): `build-aux/nuntius-cargo-sources.json` regenerated; the upstream merge #13 changed `Cargo.lock` (e.g. `mime` 0.3.18) without it, so the offline Flatpak build failed.
* **Creation**: [Report a problem](feedback.md): **Report a Problem…** in the main menu (`src/feedback/`, along phosh-toolkit's feedback guideline), the About dialog's issue link opens the filled-in bug form, issue forms `bug.yml` and `feature.yml`; [fork workflow](fork-workflow.md) lists the touched upstream files.
* **Update**: [Flatpak build and releases](flatpak.md): the release workflow uses the existing secret `PUBLISH_TOKEN` as its release token, as the owner decided; no separate `RELEASE_TOKEN`.
* **Creation**: [App icon](decisions/app-icon.md) (#5): own icon `data/icons/de.nexumia.Nuntius*.svg` (app, nightly, symbolic), installed through `icon_base_id` in `data/icons/meson.build`.
* **Creation**: [Version scheme](decisions/version-scheme.md) (#16): own version line from 0.1.0 in `data/de.nexumia.Nuntius.releases.xml`, merged into the metainfo by `build-aux/nuntius-releases.py`; `release.toml`, `changelog.d/` and `.github/workflows/release.yml` (phosh-toolkit's release workflow); the upstream sync pull request gets the label `no-changelog`. [Flatpak build and releases](flatpak.md), [fork workflow](fork-workflow.md) and [owner checks](owner-checks.md) updated.
* **Creation**: [Owner checks](owner-checks.md) (#2): the checks of push notifications that need the phone, and whether KDE's push server may be used.
* **Update**: [Push notifications](push-notifications.md): unit tests for the gateway URL, the gateway answer, the language tag and the choice of the distributor; endpoints that are not `http(s)` are refused.

## 2026-11-17
* **Fix**: [Flatpak build and releases](flatpak.md): libshumate's licence path is `../COPYING` (meson `post-install` runs in the build directory).

## 2026-11-16
* **Creation**: [Flatpak build and releases](flatpak.md) and [bundled dependencies](dependencies.md) (#3): crates vendored with flatpak-cargo-generator (`build-aux/*-cargo-sources.json`, `build-aux/update-cargo-sources.sh`, CI check *Cargo sources*); manifest without build network, licence texts for grass, protobuf-c and libshumate, `x-checker-data` on every source; CI on phosh-toolkit's reusable workflow with stable tags, nightly `de.nexumia.Nuntius.Devel` and `build-timeout-minutes: 120` (nexumia-de/phosh-toolkit#51); `rolling` kept until the first stable tag; `meson.options` gets `build_label`.
* **Update**: [Development environment](dev-environment.md): offline build; `github.com` and `pypi.org` reachable; GNOME 51 needs the Rust extension branch 26.08.

## 2026-11-08
* **Update**: `AGENTS.md` imports `agents/core.md` and `agents/gtk-app.md` from phosh-toolkit instead of its whole `AGENTS.md`; repeated shared rules removed (toolkit decision "lean agent rules", to use fewer tokens per session).

## 2026-11-04
* **Update**: [Push notifications](push-notifications.md): fix for no notification after a UnifiedPush wake-up: the notification handler is registered before the first sync of a restored session, and `show_push` waits for the account notification setting instead of dropping the event while it loads.
* **Update**: [Push notifications](push-notifications.md): fix for Nuntius unregistering right after registering (race between "session ready" with the not yet loaded account setting and the setting's load); registrations are now serialized per session and a ready session is never unregistered. Diagnosed on the phone with `dbus-monitor` and KUnifiedPush's `/Management` interface: ntfy and D-Bus activation worked, the distributor held no client.
* **Update**: [Development environment](dev-environment.md), "Distribution": pushes to `phosh` publish the bundles as the rolling release `rolling` and notify phosh-apps, which lists `nexumia-de/nuntius rolling`; stable and nightly releases stay with #3.
* **Update**: [Push notifications](push-notifications.md): UnifiedPush D-Bus interface read from the KUnifiedPush package; first implementation in `src/unifiedpush/` (one file per job: `connector`, `distributor`, `pusher`, `endpoints`, and `mod.rs` keeping registrations in sync with the sessions) (registration per session, pusher with the KDE server's Matrix gateway, connector exported in `dbus_register`, 60 s hold on a push message so the catch-up sync shows notifications); Flatpak talks to `org.unifiedpush.Distributor.*`.
* **Update**: [Push notifications](push-notifications.md): KUnifiedPush is in Alpine edge `community` (26.08.2); its autostart file and default configuration (KDE's ntfy server) read from the package, dependency size estimated from the APKINDEX.
* **Update**: [Push notifications](push-notifications.md): `matrix-sdk-ui` 0.19.1's `NotificationClient` read (process setups, `get_notification`, cross-process lock needed in both processes); design proposal: single process, Nuntius started by D-Bus activation through upstream's existing service file.
* **Update**: [Push notifications](push-notifications.md): the owner chose KDE's ntfy server `unifiedpush.kde.org`; its health endpoint, Matrix gateway and anonymous-only configuration checked. [Development environment](dev-environment.md): the host is reachable.
* **Creation**: Fork of Fractal at upstream `9fbc7283` as Nuntius ([fork and name](decisions/fork-and-name.md)): `main` mirrors GNOME's GitLab, `phosh` carries the fork ([fork workflow](fork-workflow.md)); app id `de.nexumia.Nuntius` with upstream's file names kept; own Flatpak manifest on GNOME 51 and a build workflow for x86_64 and aarch64 ([development environment](dev-environment.md)); the push notification goal ([push notifications](push-notifications.md)).
