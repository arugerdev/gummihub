-- Who can send mods with code, and the second factor. Its secret is needed to check each code.
-- `second_new` waits for its first one, and `second_step` is the time of the last one used.
ALTER TABLE account
    ADD COLUMN trusted BOOLEAN NOT NULL DEFAULT false,
    ADD COLUMN second TEXT,
    ADD COLUMN second_new TEXT,
    ADD COLUMN second_step BIGINT NOT NULL DEFAULT 0;
-- It began with a second factor.
ALTER TABLE session ADD COLUMN strong BOOLEAN NOT NULL DEFAULT false;
-- What a version of a mod says of itself. While it arrives its file is in the store as
-- incoming/<file>, where whoever sends it can write, and once it is checked as mods/<file>,
-- where only the server can. Without a report it has not been checked.
CREATE TABLE sheet (
    version BIGINT PRIMARY KEY REFERENCES version ON DELETE CASCADE,
    label TEXT NOT NULL,
    authors TEXT NOT NULL,
    permission TEXT NOT NULL,
    permission_note TEXT NOT NULL,
    page TEXT,
    needs TEXT NOT NULL,
    file BIGINT UNIQUE,
    file_name TEXT,
    size BIGINT NOT NULL DEFAULT 0,
    sha256 BYTEA,
    mod_id TEXT,
    report TEXT
);
CREATE INDEX sheet_sha256 ON sheet (sha256);
CREATE INDEX sheet_mod_id ON sheet (mod_id);
-- What GummiHub knows each of the mods of a file by.
CREATE TABLE content (
    version BIGINT NOT NULL REFERENCES version ON DELETE CASCADE,
    sha256 BYTEA NOT NULL,
    PRIMARY KEY (version, sha256)
);
CREATE INDEX content_sha256 ON content (sha256);
-- What was withdrawn for being harmful. It stays after the mod is gone.
CREATE TABLE recall (
    sha256 BYTEA PRIMARY KEY,
    code TEXT NOT NULL,
    title TEXT NOT NULL,
    reason TEXT NOT NULL,
    at BIGINT NOT NULL
);
CREATE FUNCTION leave_mod() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    INSERT INTO leftover SELECT 'mods/' || old.file, 0 WHERE old.file IS NOT NULL
        ON CONFLICT (key) DO UPDATE SET due = 0;
    RETURN old;
END $$;
CREATE TRIGGER mod_is_left AFTER DELETE ON sheet
    FOR EACH ROW EXECUTE FUNCTION leave_mod();
