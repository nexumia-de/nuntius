---
type: Decision Record
title: Push only through a UnifiedPush distributor
description: Nuntius lets the user choose a UnifiedPush distributor or turn push off, but does not subscribe to an ntfy server itself; the push server is chosen in the distributor.
tags: [decision, push, unifiedpush, ntfy]
generated: { by: claude-code, at: 2026-12-16T00:00:00Z }
sources:
  - id: issue-45
    resource: https://github.com/nexumia-de/nuntius/issues/45
    title: Nuntius issue 45, push setting
  - id: reperio-5
    resource: https://github.com/nexumia-de/reperio/issues/5
    title: Reperio issue 5, wake-up through an own ntfy topic
---

# Status

Accepted (2026-12-16), decided by the owner[^issue-45].

# Context

Users should see and choose what Nuntius uses for push, with the same
labels as Reperio's push setting. A first plan also offered
"Own ntfy Server": Nuntius would subscribe to a random topic on an ntfy
server itself, for phones where the distributor cannot be configured
(KUnifiedPush has no settings page on Phosh). Reperio's issue 5 planned
to share such subscription code with Nuntius[^reperio-5].

An own subscription receives only while Nuntius runs, and Nuntius quits
when its window closes; while it runs, its sync shows the messages
anyway. It would also open a second connection next to the
distributor's.

# Decision

Push stays centralised in the distributor. The Push row offers
Automatic, each distributor on the bus, and Off
([push notifications](../push-notifications.md#choosing-the-distributor)).
When no distributor is found, the preferences say to install and set
up one; the ntfy server is chosen there.

# Consequences

- No ntfy client code in Nuntius, so there is nothing for Reperio to
  share from Nuntius.
- Changing the ntfy server of KUnifiedPush on Phosh means editing
  `~/.config/KDE/kunifiedpush-distributor.conf` until a settings UI
  exists.
