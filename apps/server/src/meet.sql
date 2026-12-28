-- The Steam account that someone plays with, only for their friends, and when they said it.
ALTER TABLE account
    ADD COLUMN steam BIGINT,
    ADD COLUMN steam_at BIGINT;
