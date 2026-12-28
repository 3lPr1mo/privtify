-- Add up migration script here
CREATE TABLE songs (
    id            UUID PRIMARY KEY,
    title         TEXT    NOT NULL CHECK (length(trim(title)) > 0),
    artist        TEXT    NOT NULL CHECK (length(trim(artist)) > 0),
    duration_secs INTEGER NOT NULL CHECK (duration_secs > 0),
    s3_key        TEXT    NOT NULL UNIQUE,
    uploaded      BOOLEAN NOT NULL DEFAULT FALSE,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now()
);
