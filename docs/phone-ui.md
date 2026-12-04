---
type: Concept
title: Phone UI changes
description: Changes to upstream's UI that the fork makes for touch phones on Phosh - what changed, where in the code, and why upstream does not have it.
tags: [ui, phosh, touch, media-viewer]
generated: { by: claude-code/2.1.332, at: 2026-12-05T00:00:00Z }
sources:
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

## Zooming images (#34)

Upstream's media viewer shows an image only fitted to the window, so
small text in a screenshot stays unreadable on the phone; its issues for
zooming are open since 2022[^fractal-387][^fractal-389]. In Nuntius the
media content viewer's bin is a `ZoomBin`
(`src/components/media/zoom_bin.rs`, new): a pinch on the touch screen
or touchpad and Ctrl+scroll zoom up to 8x around the fingers or the
pointer, a drag pans the zoomed image, and the offset is clamped so the
image stays on screen. Only a `GtkPicture` child is zoomed (not video or
the location map). `MediaContentViewer::clear()` resets the zoom, so the
next image starts fitted. While an image is zoomed the media viewer
disables its swipe-to-close tracker (`src/session_view/media_viewer.rs`),
so a vertical drag pans instead of closing. Upstream's double click
(fullscreen) and single tap (header bar in fullscreen) stay as they are.
