CREATE TABLE account (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    handle TEXT NOT NULL UNIQUE,
    name TEXT NOT NULL,
    bio TEXT NOT NULL DEFAULT '',
    is_public BOOLEAN NOT NULL DEFAULT false,
    role TEXT NOT NULL DEFAULT 'member',
    suspended TEXT,
    password TEXT NOT NULL,
    recovery BYTEA NOT NULL,
    created_at BIGINT NOT NULL
);
CREATE TABLE session (
    token BYTEA PRIMARY KEY,
    account BIGINT NOT NULL REFERENCES account ON DELETE CASCADE,
    expires_at BIGINT NOT NULL
);
CREATE INDEX session_account ON session (account);
CREATE TABLE follow (
    follower BIGINT NOT NULL REFERENCES account ON DELETE CASCADE,
    followed BIGINT NOT NULL REFERENCES account ON DELETE CASCADE,
    PRIMARY KEY (follower, followed)
);
CREATE INDEX followers ON follow (followed);
CREATE TABLE friendship (
    asker BIGINT NOT NULL REFERENCES account ON DELETE CASCADE,
    asked BIGINT NOT NULL REFERENCES account ON DELETE CASCADE,
    accepted BOOLEAN NOT NULL DEFAULT false,
    PRIMARY KEY (asker, asked)
);
CREATE INDEX friendship_asked ON friendship (asked);
CREATE TABLE block (
    blocker BIGINT NOT NULL REFERENCES account ON DELETE CASCADE,
    blocked BIGINT NOT NULL REFERENCES account ON DELETE CASCADE,
    PRIMARY KEY (blocker, blocked)
);
CREATE INDEX block_blocked ON block (blocked);
CREATE TABLE challenge (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    title TEXT NOT NULL,
    body TEXT NOT NULL,
    ends_at BIGINT NOT NULL,
    created_at BIGINT NOT NULL
);
CREATE TABLE publication (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    code TEXT NOT NULL UNIQUE,
    kind TEXT NOT NULL,
    author BIGINT NOT NULL REFERENCES account ON DELETE CASCADE,
    pack_id TEXT UNIQUE,
    challenge BIGINT REFERENCES challenge,
    listed BOOLEAN NOT NULL
);
CREATE INDEX publication_author ON publication (author);
CREATE TABLE version (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    publication BIGINT NOT NULL REFERENCES publication ON DELETE CASCADE,
    number BIGINT NOT NULL,
    title TEXT NOT NULL,
    summary TEXT NOT NULL,
    notes TEXT NOT NULL,
    pack TEXT,
    mods BIGINT NOT NULL,
    build TEXT,
    search TEXT NOT NULL,
    state TEXT NOT NULL DEFAULT 'pending',
    reason TEXT,
    sent_at BIGINT NOT NULL,
    decided_at BIGINT,
    closed_at BIGINT,
    UNIQUE (publication, number)
);
CREATE INDEX version_state ON version (state);
-- With an identifier at random: whoever does not have the code cannot guess it. The picture is
-- in the store, as images/<id>.
CREATE TABLE image (
    id BIGINT PRIMARY KEY,
    version BIGINT NOT NULL REFERENCES version ON DELETE CASCADE,
    position BIGINT NOT NULL,
    size BIGINT NOT NULL,
    sha256 BYTEA NOT NULL
);
CREATE INDEX image_version ON image (version, position);
CREATE TABLE favourite (
    publication BIGINT NOT NULL REFERENCES publication ON DELETE CASCADE,
    account BIGINT NOT NULL REFERENCES account ON DELETE CASCADE,
    PRIMARY KEY (publication, account)
);
CREATE INDEX favourite_account ON favourite (account);
CREATE TABLE usage (
    publication BIGINT NOT NULL REFERENCES publication ON DELETE CASCADE,
    account BIGINT NOT NULL REFERENCES account ON DELETE CASCADE,
    PRIMARY KEY (publication, account)
);
CREATE INDEX usage_account ON usage (account);
CREATE TABLE rating (
    publication BIGINT NOT NULL REFERENCES publication ON DELETE CASCADE,
    account BIGINT NOT NULL REFERENCES account ON DELETE CASCADE,
    stars BIGINT NOT NULL CHECK (stars BETWEEN 1 AND 5),
    PRIMARY KEY (publication, account)
);
CREATE INDEX rating_account ON rating (account);
CREATE TABLE comment (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    publication BIGINT NOT NULL REFERENCES publication ON DELETE CASCADE,
    author BIGINT NOT NULL REFERENCES account ON DELETE CASCADE,
    body TEXT NOT NULL,
    at BIGINT NOT NULL,
    removed TEXT,
    removed_at BIGINT
);
CREATE INDEX comment_publication ON comment (publication);
CREATE INDEX comment_author ON comment (author);
-- Keeps what was reported as it was: its author can change it afterwards.
CREATE TABLE report (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    subject TEXT NOT NULL,
    about TEXT NOT NULL,
    author BIGINT NOT NULL REFERENCES account ON DELETE CASCADE,
    code TEXT,
    reporter BIGINT NOT NULL REFERENCES account ON DELETE CASCADE,
    reason TEXT NOT NULL,
    body TEXT NOT NULL,
    at BIGINT NOT NULL,
    upheld BOOLEAN
);
CREATE UNIQUE INDEX report_once ON report (reporter, subject) WHERE upheld IS NULL;
CREATE INDEX report_author ON report (author);
CREATE TABLE notification (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    account BIGINT NOT NULL REFERENCES account ON DELETE CASCADE,
    news TEXT NOT NULL,
    actor BIGINT REFERENCES account ON DELETE CASCADE,
    publication BIGINT REFERENCES publication ON DELETE CASCADE,
    text TEXT NOT NULL,
    at BIGINT NOT NULL,
    seen BOOLEAN NOT NULL DEFAULT false
);
CREATE INDEX notification_account ON notification (account);
CREATE INDEX notification_actor ON notification (actor);
CREATE INDEX notification_publication ON notification (publication);
-- Only added to. With names and not references, so it says the same after anything changes.
CREATE TABLE record (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    actor TEXT NOT NULL,
    action TEXT NOT NULL,
    subject TEXT NOT NULL,
    note TEXT NOT NULL,
    at BIGINT NOT NULL
);
CREATE FUNCTION keep_record() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF TG_OP = 'DELETE' AND old.at <= extract(epoch FROM now()) - 365 * 86400 THEN
        RETURN old;
    END IF;
    RAISE EXCEPTION 'the record is only added to, and kept for a year';
END $$;
CREATE TRIGGER record_is_kept BEFORE DELETE OR UPDATE ON record
    FOR EACH ROW EXECUTE FUNCTION keep_record();
CREATE TABLE cloud (
    account BIGINT NOT NULL REFERENCES account ON DELETE CASCADE,
    id TEXT NOT NULL,
    name TEXT NOT NULL,
    mods BIGINT NOT NULL,
    text TEXT NOT NULL,
    revision BIGINT NOT NULL,
    changed_at BIGINT NOT NULL,
    PRIMARY KEY (account, id)
);
-- Whose accounts were deleted, without saying it, so a copy does not bring them back.
CREATE TABLE erased (
    who BYTEA NOT NULL,
    created_at BIGINT NOT NULL,
    at BIGINT NOT NULL
);
-- Files of the store that nobody uses, and from when they can be deleted.
CREATE TABLE leftover (
    key TEXT PRIMARY KEY,
    due BIGINT NOT NULL
);
CREATE FUNCTION leave_picture() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    INSERT INTO leftover VALUES ('images/' || old.id, 0) ON CONFLICT DO NOTHING;
    RETURN old;
END $$;
CREATE TRIGGER picture_is_left AFTER DELETE ON image
    FOR EACH ROW EXECUTE FUNCTION leave_picture();
-- How much each one has done of what has a limit. Whoever it was cannot be read.
CREATE TABLE spent (
    who BYTEA PRIMARY KEY,
    since BIGINT NOT NULL,
    count BIGINT NOT NULL
);
