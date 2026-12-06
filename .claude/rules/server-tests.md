---
paths:
  - "apps/server/**"
  - "apps/server/src/protocol/**"
---

# End-to-end tests

- A change that adds or changes an endpoint, a status code or what a client
  sees after polling needs a case in `apps/server/tests/e2e.rs`, which runs the
  real application and real cores over loopback. Write it in the same change.
- A wire format change also needs a case in `apps/server/tests/wire.rs`.
- Not needed for docs, formatting or refactors with no observable change.
