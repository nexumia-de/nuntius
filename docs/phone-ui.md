---
type: Concept
title: Phone UI changes
description: Changes to upstream's UI that the fork makes for touch phones on Phosh - what changed, where in the code, and why upstream does not have it.
tags: [ui, phosh, touch, room-details]
generated: { by: claude-code/2.1.332, at: 2026-12-05T00:00:00Z }
sources:
  - id: fractal-2199
    resource: https://gitlab.gnome.org/World/fractal/-/merge_requests/2199
    title: Fractal draft merge request 2199, room details as AdwPreferencesDialog
---

# Phone UI changes

Upstream's UI stays as it is unless a change is needed on the phone
(`AGENTS.md`). Each change below names the issue that asked for it.

## Room details as a dialog (#33)

Upstream shows the room details (description, members, settings) in an
`AdwPreferencesWindow`, deprecated since libadwaita 1.6, and keeps it on
purpose so the media history can open the media viewer. Phosh treats it
as a second top-level window: it appears on its own in the overview and
leaves the chat. In Nuntius `RoomDetails`
(`src/session_view/room_details/mod.rs`, `mod.blp`) is an
`AdwPreferencesDialog` presented on the room history: a bottom sheet on
the phone, a dialog over the main window on the desktop. The media viewer
of the media history opens inside the dialog, so on the desktop it is no
bigger than the dialog; its fullscreen button uses the main window's
`win.toggle-fullscreen`. The callers changed with it:
`open_room_details` in `src/session_view/room_history/mod.rs`, the
Matrix link handler in `general_page.rs` (main window through `root()`),
closing the invite subpage (`invite_subpage/mod.rs`), and a member's
*Direct Chat* and *Verify* buttons (`close_dialog` in
`src/components/user_page.rs`): upstream looked up the main window as
the page's root window's `transient-for` and closed that root window.
The root is now the main window itself, so the new direct chat or the
verification did not open and only the dialog closed. Upstream's
draft for the same port has not moved since 2026-08[^fractal-2199].
