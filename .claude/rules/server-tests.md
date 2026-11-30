---
paths:
  - "apps/server/**"
  - "crates/protocol/**"
---

# End-to-end tests

- A change that adds or changes an endpoint, a WebSocket message, a status code or
  delivery behaviour needs a case in `apps/server/tests/e2e.rs`, which runs the
  real server and real cores over loopback. Write it in the same change.
- A wire format change also needs a case in `crates/protocol/tests/wire.rs`.
- Not needed for docs, formatting or refactors with no observable change.
