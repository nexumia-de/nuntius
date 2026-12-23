---
type: Concept
title: Fork workflow
description: How the Nuntius fork follows Fractal: branches, daily sync, small diff, no upstream contributions.
tags: [fork, git, upstream]
generated: { by: claude-code/2.1.317, at: 2026-11-04T18:00:00Z }
resource: https://gitlab.gnome.org/World/fractal
---

# Fork workflow

## Branches

| Branch | Content |
|---|---|
| `main` | Identical to `main` of `https://gitlab.gnome.org/World/fractal`. Never committed to. |
| `phosh` | Default branch: upstream plus `AGENTS.md`, `CLAUDE.md`, `docs/`, `.github/`, the Flatpak manifest and the fork's changes. |

The fork started at upstream commit `9fbc7283` (2026-11-04, version
14.3 in development).

## Upstream sync

`.github/workflows/sync-upstream.yml` runs daily at 02:23 UTC: it pushes
upstream's `main` to the fork's `main` (not forced) and opens a pull
request `main` -> `phosh`. Merge it with a merge commit. Conflicts are
resolved on a branch from `phosh`. When upstream changed `Cargo.lock`,
the vendored cargo sources must be regenerated on such a branch as well
([Flatpak build and releases](flatpak.md#keeping-the-crates-in-step)).
The workflow opens the sync pull request with its own token, so GitHub
holds its *Flatpak* and *Release* runs as `action_required` (seen on
#30, 2026-12-01); the required checks report only after someone
approves them (`gh run list --branch main`, then
`gh api -X POST repos/nexumia-de/nuntius/actions/runs/<id>/approve`).
Review it by merging `main` into a branch from `phosh`: run
`build-aux/update-cargo-sources.sh --check`, upstream's rustfmt on the
fork's code (`cargo +nightly-<RUST_NIGHTLY_VERSION from .gitlab-ci.yml>
fmt --all -- --check`; upstream reformats its code with new nightlies)
and check the fork's files (`src/unifiedpush/`, `src/feedback/`) against
API changes of upstream's crate upgrades. If anything needs a commit,
that branch becomes the merge pull request and gets the CI runs; the
sync pull request closes as merged with it.
The pull request carries the label `no-changelog`: upstream's commits
have no changelog fragment. A replacement merge branch needs the label
too, or the required check *Changelog* stays red. After a merge that brought in an upstream
release, the next fork pull request adds a fragment naming it
([version scheme](decisions/version-scheme.md)).

## Merging

The firm (GitHub account `identical7`) reviews pull requests and merges
them once the required checks are green, release pull requests
(`Release v…`) included (phosh-toolkit `agents/core.md`,
[decision](https://github.com/nexumia-de/phosh-toolkit/blob/main/docs/decisions/agents-merge.md));
the run that wrote a pull request never merges it.

| Pull request | Merge | Branch |
|---|---|---|
| Fork work | squash | delete |
| `Merge upstream main` (sync pull request or its replacement branch) | merge commit, never squash | `main` is never deleted |

Squashing an upstream merge would rewrite upstream's commits and make
the next merge conflict on the same changes.

`.github/rulesets/main.json` protects `phosh`: no deletion, no force
push, a pull request, and the checks `flatpak / Flatpak OK` and
`release / Changelog`, with no bypass actors, so even the owner's
account merges through a pull request. Unlike the other apps' rulesets
it does not require the branch to be up to date
(`strict_required_status_checks_policy: false`): the sync pull
request's head is the mirror `main`, which never contains `phosh`, so a
strict rule would block every upstream merge, and GitHub's *Update
branch* would merge `phosh` into `main`. The push build on `phosh`
catches what two pull requests break together. Agents cannot read or change
repository settings: the owner imports the file once
([owner checks](owner-checks.md#branch-protection)). Renaming the
calling job `flatpak` or `release` renames a required check; change the
file in the same pull request. *Cargo sources* and *Build scripts* are
not required, so check them on a pull request before merging. The
ruleset allows only merge commits and squash: *Rebase and merge* would
rewrite upstream's commits like a squash does.

## Small diff

Every line changed in an upstream file can conflict in a later merge.

- Upstream's file names stay (`data/org.gnome.Fractal.*`,
  `build-aux/org.gnome.Fractal.Devel.json`); meson keeps `base_id` for
  them and only `application_id` is `de.nexumia.Nuntius`.
- The project and gettext package stay `fractal`, so translations keep
  working; the binary is still `fractal`.
- Upstream's `AGENTS.md` is replaced by the fork's.
- New features go into new files where possible.
- Visible strings that name the app say "Nuntius" (#25): the word is
  changed in upstream's msgid itself, the smallest diff. Their
  translations fall back to English until the fork has its own.
  Attribution to Fractal stays ("© The Fractal Team", the About text and
  link); log lines and resource paths keep "Fractal".
- Visible strings say "Sign In / Sign Out" instead of "Log In / Log
  Out" (#49, toolkit rule): changed in upstream's msgids the same way,
  also in descriptions, toasts and the "Sign-In Request From Another
  Session" verification title; log lines, comments and code names keep
  "login"/"logout". Their translations fall back to English too (#58).

Changed upstream files so far: `meson.build` (app id; the fork's version
from its release list), `data/meson.build` (the fork's releases replace
upstream's in the metainfo), `data/icons/meson.build` (the fork's icons), the desktop file and the
metainfo template (no upstream `<screenshots>`, #44), `src/application.rs` (name, About dialog, UnifiedPush
hooks in `constructed` and `dbus_register`, action `report-problem`),
`src/main.rs` (also `mod unifiedpush` and `mod feedback`),
`src/session_view/sidebar/mod.blp` (menu items "Report a Problem…" and "About Nuntius"), `meson.options` (option
`build_label` at the end, for phosh-toolkit's nightly build), `src/login/local_server.rs`, `src/session_view/room_details/` (`mod.rs`, `mod.blp`, `general_page.rs`, `invite_subpage/mod.rs`), `src/session_view/room_history/mod.rs`, `src/session_view/room_history/mod.blp` (header centering, #39), `src/components/user_page.rs`, `src/components/media/` (`mod.rs`, `content_viewer.rs`, `content_viewer.blp`) and `src/session_view/media_viewer.rs` ([phone UI](phone-ui.md)), `src/window.blp`, `src/error_page.blp`, `src/login/greeter.blp`, `src/login/session_setup_view.blp`, `src/identity_verification_view/no_supported_methods_page.rs` and `src/secret/linux.rs` (the visible name, #25), `src/account_settings/notifications_page.blp` and `notifications_page.rs` (the Push row, #45, [push notifications](push-notifications.md#choosing-the-distributor)), `src/login/method_page.blp`, `method_page.rs`, `mod.blp` and `mod.rs`, `src/account_settings/general_page/` (`mod.blp`, `log_out_subpage.blp`, `log_out_subpage.rs`), `src/account_settings/user_session/user_session_subpage.blp`, `src/components/crypto/identity_setup_view.blp`, `src/identity_verification_view/accept_request_page.rs`, `src/session/notifications/mod.rs` and `src/session/verification/identity_verification.rs` ("Sign In / Sign Out", #49; `src/window.blp`, `src/login/greeter.blp`, `no_supported_methods_page.rs` and the metainfo template too), `README.md` (a Nuntius
section on top), `REUSE.toml` (upstream's entry for its `AGENTS.md`,
which it took from GoToSocial under AGPL-3.0-or-later, removed together
with `LICENSES/AGPL-3.0-or-later.txt`; the fork's files get their own
entry).

## No upstream contributions

Fractal's `CONTRIBUTING.md` forbids content generated by large language
models in code, documentation, issues and artwork. Nothing written by an
agent goes upstream: no merge requests, issues or comments. If the
owner wants to ask upstream something, they write it themselves.
