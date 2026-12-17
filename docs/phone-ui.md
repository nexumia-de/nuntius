---
type: Concept
title: Phone UI changes
description: Changes to upstream's UI that the fork makes for touch phones on Phosh - what changed, where in the code, and why upstream does not have it.
tags: [ui, phosh, touch, room-details, composer, media-viewer, header-bar]
generated: { by: claude-code/2.1.332, at: 2026-12-05T00:00:00Z }
sources:
  - id: fractal-2199
    resource: https://gitlab.gnome.org/World/fractal/-/merge_requests/2199
    title: Fractal draft merge request 2199, room details as AdwPreferencesDialog
  - id: fractal-1709
    resource: https://gitlab.gnome.org/World/fractal/-/issues/1709
    title: Fractal issue 1709, Ctrl-Enter to send (closed without a change)
  - id: fractal-387
    resource: https://gitlab.gnome.org/World/fractal/-/issues/387
    title: Fractal issue 387, allow zoom past 100 % in the image viewer (open)
  - id: fractal-389
    resource: https://gitlab.gnome.org/World/fractal/-/issues/389
    title: Fractal issue 389, zoom with the mouse wheel in the image viewer (open)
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

## Enter starts a new line (#32)

On the phone the on-screen keyboard's Enter key arrives as a normal
`Return` key press, and upstream sends the message on it. Upstream
inserts a new line only on Shift+Enter, which the on-screen keyboard
cannot type, so a message with several lines cannot be written on the
phone. In Nuntius Enter inserts a new line, on the desktop too (the
owner asked for it in #32); Ctrl+Enter or the send button sends. While
the mention or emoji completion popover is open, Enter or Tab picks
its row as before and Ctrl+Enter does nothing, so a half-typed mention
is never sent.

The key handler is `key_pressed` in
`src/session_view/room_history/message_toolbar/mod.rs`; the shortcuts
dialog (`src/shortcuts-dialog.blp`) lists "Send Message" with
Ctrl+Enter, using upstream's translated string of the send button's
tooltip. Upstream has no option for it and closed its issue without a
change[^fractal-1709]. Check on the phone: [owner checks](owner-checks.md#on-screen-keyboard).

## Zooming images (#34)

Upstream's media viewer shows an image only fitted to the window, so
small text in a screenshot stays unreadable on the phone; its issues for
zooming are open since 2022[^fractal-387][^fractal-389]. In Nuntius the
media content viewer's bin is a `ZoomBin`
(`src/components/media/zoom_bin.rs`, new): a pinch on the touch screen
or touchpad and Ctrl+scroll zoom up to 8x around the fingers or the
pointer, a drag pans the zoomed image, and the offset is clamped so the
image stays on screen, again whenever the bin's size changes (phone
turned, fullscreen). The drag and the pinch are one gesture group, so a
pinch still works after one finger started panning, and the drag pans
only past GTK's drag threshold, so a long press still opens the context
menu. Only a `GtkPicture` child is zoomed (not video or the location
map); the attachment preview before sending uses the same viewer and
zooms too. `MediaContentViewer::clear()` resets the zoom, so the
next image starts fitted. `ZoomBin` drops `AdwBin`'s layout manager
(GTK never calls a widget's `size_allocate()` while it has one, so the
zoom transform was never applied) and clips the zoomed image to the bin,
off the header bar. While an image is zoomed the media viewer
disables its swipe-to-close tracker (`src/session_view/media_viewer.rs`),
so a vertical drag pans instead of closing. Upstream's double click
(fullscreen) and single tap (header bar in fullscreen) stay as they are.

## Room header fits 360 px (#39)

Upstream's room header bar (`src/session_view/room_history/mod.blp`)
uses `centering-policy: strict`: it keeps the room name exactly in the
middle, so its minimum width is twice the wider side plus the title.
With a decoration layout that adds Minimize and Maximize next to Close
(GTK's default without a desktop's settings, and the default of some
desktops) the end side holds the room menu and three window buttons,
and the room view needs about 385 px: at a 360 px window the send
button, the last header bar button and the media viewer above the room
were cut off on the right. Nuntius uses `loose`, which still centres the
name when there is room and moves it aside when there is not; the same
header measured about 270 px. Measured with a stand-in header bar on
GTK 4.14 and libadwaita 1.5 (Xvfb); with Phosh's usual layout (Close
only) both policies fit.
