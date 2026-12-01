-- Invite links to this server. Only a hash of a link's token is kept. An invite
-- works while it is unused, not cancelled and not expired; the others stay, so
-- that their links can say why they no longer work.
CREATE TABLE invites (
    id           BIGSERIAL   PRIMARY KEY,
    token_hash   TEXT        NOT NULL UNIQUE,
    created_at   TIMESTAMPTZ NOT NULL,
    expires_at   TIMESTAMPTZ NOT NULL,
    used_at      TIMESTAMPTZ,
    cancelled_at TIMESTAMPTZ
);
