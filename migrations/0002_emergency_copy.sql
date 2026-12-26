-- Phase C: the ward board can still be read while the server is down. Staff computers keep a sealed copy of their ward's
-- board, and nurses and doctors open it with their security key. Rights as in 0001: the program adds, and only ends things.

-- A computer or tablet that keeps copies. It shows a token, of which only the hash is kept here.
CREATE TABLE computers (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    name text NOT NULL,
    ward bigint NOT NULL REFERENCES wards,
    tablet boolean NOT NULL,
    token_hash bytea NOT NULL UNIQUE,
    since timestamptz NOT NULL DEFAULT now(),
    seen_at timestamptz,
    lost_at timestamptz,
    lost_subject text,
    lost_name text,
    CHECK ((lost_at IS NULL) = (lost_subject IS NULL) AND (lost_at IS NULL) = (lost_name IS NULL))
);
CREATE UNIQUE INDEX computers_name ON computers (name) WHERE lost_at IS NULL;
CREATE TRIGGER what_ended_stays BEFORE UPDATE ON computers FOR EACH ROW
    WHEN (OLD.lost_at IS NOT NULL) EXECUTE FUNCTION what_ended_stays();

-- What copies are sealed to: the public half of a key pair that only the person's security key can make. Nothing here
-- opens a copy. One for each person; a new one ends the one before.
CREATE TABLE security_keys (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    subject text NOT NULL,
    name text NOT NULL,
    roles text NOT NULL,
    credential text NOT NULL,
    receiving bytea NOT NULL,
    computer bigint NOT NULL REFERENCES computers,
    since timestamptz NOT NULL DEFAULT now(),
    until timestamptz
);
CREATE UNIQUE INDEX security_keys_now ON security_keys (subject) WHERE until IS NULL;
CREATE TRIGGER what_ended_stays BEFORE UPDATE ON security_keys FOR EACH ROW
    WHEN (OLD.until IS NOT NULL) EXECUTE FUNCTION what_ended_stays();

-- Which patients a computer had, and for whom: one row as long as neither changes. This turns the notes of a time without
-- the server into lines of the log, and says what was on a computer that got lost.
CREATE TABLE copies (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    computer bigint NOT NULL REFERENCES computers,
    patients bigint[] NOT NULL,
    subjects text[] NOT NULL,
    since timestamptz NOT NULL DEFAULT now(),
    -- When the newest copy of these ends.
    until timestamptz NOT NULL
);
CREATE INDEX copies_of ON copies (computer, id DESC);

-- The id of a look that a staff computer noted by itself, so that none joins the log twice.
ALTER TABLE looks ADD COLUMN note text UNIQUE;

GRANT SELECT ON computers, security_keys, copies TO sanatorium_app;
GRANT INSERT ON security_keys, copies TO sanatorium_app;
GRANT UPDATE (seen_at, lost_at, lost_subject, lost_name) ON computers TO sanatorium_app;
GRANT UPDATE (until) ON security_keys, copies TO sanatorium_app;
