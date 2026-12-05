---
type: Concept
title: Phone UI changes
description: Changes to upstream's UI that the fork makes for touch phones on Phosh - what changed, where in the code, and why upstream does not have it.
tags: [ui, phosh, touch, composer]
generated: { by: claude-code/2.1.332, at: 2026-12-05T08:00:00Z }
sources:
  - id: fractal-1709
    resource: https://gitlab.gnome.org/World/fractal/-/issues/1709
    title: Fractal issue 1709, Ctrl-Enter to send (closed without a change)
---

# Phone UI changes

Upstream's UI stays as it is unless a change is needed on the phone
(`AGENTS.md`). Each change below names the issue that asked for it.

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
