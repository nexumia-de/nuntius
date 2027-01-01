---
type: Playbook
title: Owner checks
description: What only the owner can do or confirm for Nuntius - checks on the phone, secrets and repository settings; nothing here was run by an agent.
tags: [checklist, owner, device, release]
generated: { by: claude-code/2.1.330, at: 2026-11-22T00:00:00Z }
---

# Owner checks

Open points that need the phone, the owner's accounts or repository
settings. Agents add points here instead of opening issues that wait
for the owner, and remove a point only when the owner reported its
result (write the result into the concept it belongs to).

## Push notifications on the phone

From #2; background in [push notifications](push-notifications.md).
The code is on `phosh` and its parts that need no device have unit
tests; none of the following ran after the last fix (pull request #12).

- [ ] With Nuntius closed and KUnifiedPush running, a message from
      another account shows a notification within about a minute.
- [ ] Tapping the notification opens Nuntius in that room.
- [ ] The same on mobile data: the 60 s that Nuntius stays alive after a
      push message are enough for the catch-up sync.
- [ ] After a reboot of the phone, without opening Nuntius, a message
      still shows a notification (autostart of the distributor, D-Bus
      activation of Nuntius).
- [ ] Turning notifications off in Nuntius' settings stops them, turning
      them on again brings them back.
- [ ] Account Settings → Notifications → Push (#45): the subtitle says
      "KUnifiedPush · unifiedpush.kde.org"; choosing "Off" turns push
      off ("No push") and "Automatic" brings it back; a message with
      Nuntius closed shows a notification again afterwards.
- [ ] `unifiedpush.kde.org` may be used by a non-KDE app: KDE publishes
      no terms on the server itself (`config.js` shows anonymous use
      only, 2026-11-04). If KDE says no, set another ntfy server in
      `~/.config/KDE/kunifiedpush-distributor.conf`; Nuntius needs no
      change, it uses whatever endpoint the distributor hands out.

If a check fails, the log helps:

```sh
flatpak run --env=RUST_LOG=fractal=debug,warn de.nexumia.Nuntius
```

## Releases

From #16; how releases work: [Flatpak build and releases](flatpak.md#releases).

The firm merges the release pull requests
([fork workflow](fork-workflow.md#merging)); the first stable release,
v0.2.0, is out.

- [ ] Delete the old release `rolling` (*Releases → Nuntius (rolling) →
      delete*) and its tag (*Tags → rolling → Delete tag*).
- [ ] Branch protection: see [below](#branch-protection).

## On-screen keyboard

From #32; [phone UI changes](phone-ui.md).

- [ ] In a room, Enter on the on-screen keyboard inserts a new line and
      the send button sends the message with all its lines.

## App icon

From #5; [decision](decisions/app-icon.md).

- [ ] The icon looks right on the phone's app grid, in the app switcher
      and in a notification. To change it, replace the three files
      `data/icons/de.nexumia.Nuntius*.svg`.
      (phone 2026-12-01, an agent: not testable without the real Phosh
      screen. Read-only facts: the installed Nuntius is version 14.3,
      built 2026-11-04, from a local bundle (remote `nuntius-origin`);
      its exported icons differ from the three files in `data/icons/`,
      so it predates the own icon. The shared repository `nexumia`
      offers 0.3.0; check the icon after switching to that build.)

## Branch protection

From #24; [fork workflow](fork-workflow.md#merging).

- [ ] After merging the pull request that added
      `.github/rulesets/main.json`: *Settings → Rules → Rulesets → New
      ruleset → Import a ruleset*, choose the file (download it first),
      and delete any older hand-made ruleset for `phosh`.
- [ ] After the pull request that added the checks *Cargo sources*,
      *Build scripts* and *Rust tests* to `main.json` is merged: import
      the file again the same way and delete the old `protect phosh`
      ruleset.
