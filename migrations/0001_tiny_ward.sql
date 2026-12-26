-- Phase 1, the tiny ward. The owner of the database runs this; the program works as `sanatorium_app`, with only the
-- rights at the end. What was once written about a patient, and who looked, the program can add to but never change.

CREATE TABLE wards (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    name text NOT NULL UNIQUE
);

CREATE TABLE beds (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    ward bigint NOT NULL REFERENCES wards,
    name text NOT NULL,
    UNIQUE (ward, name)
);

-- Who works where: kernoid's account ids. A row without an end counts now.
CREATE TABLE ward_staff (
    ward bigint NOT NULL REFERENCES wards,
    subject text NOT NULL,
    since timestamptz NOT NULL DEFAULT now(),
    until timestamptz
);
CREATE UNIQUE INDEX ward_staff_now ON ward_staff (subject, ward) WHERE until IS NULL;

CREATE TABLE patients (
    id bigint GENERATED ALWAYS AS IDENTITY (START WITH 1001) PRIMARY KEY,
    added_at timestamptz NOT NULL DEFAULT now()
);

-- A correction is a new version; the versions before stay (§ 630f BGB). The highest one counts.
CREATE TABLE patient_versions (
    patient bigint NOT NULL REFERENCES patients,
    version integer NOT NULL CHECK (version > 0),
    given_name text NOT NULL CHECK (given_name <> ''),
    family_name text NOT NULL CHECK (family_name <> ''),
    born date NOT NULL,
    contact text NOT NULL,
    at timestamptz NOT NULL DEFAULT now(),
    subject text NOT NULL,
    name text NOT NULL,
    PRIMARY KEY (patient, version)
);
CREATE INDEX patient_versions_same_person ON patient_versions (born, lower(family_name), lower(given_name));

-- From admission to discharge; one at a time for each patient.
CREATE TABLE stays (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    patient bigint NOT NULL REFERENCES patients,
    since timestamptz NOT NULL DEFAULT now(),
    subject text NOT NULL,
    name text NOT NULL,
    until timestamptz,
    until_subject text,
    until_name text,
    CHECK ((until IS NULL) = (until_subject IS NULL) AND (until IS NULL) = (until_name IS NULL))
);
CREATE UNIQUE INDEX stays_one_open ON stays (patient) WHERE until IS NULL;

-- The beds of a stay, one after the other; one patient at a time in each bed.
CREATE TABLE places (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    stay bigint NOT NULL REFERENCES stays,
    bed bigint NOT NULL REFERENCES beds,
    since timestamptz NOT NULL DEFAULT now(),
    subject text NOT NULL,
    name text NOT NULL,
    until timestamptz
);
CREATE UNIQUE INDEX places_one_bed ON places (stay) WHERE until IS NULL;
CREATE UNIQUE INDEX places_one_patient ON places (bed) WHERE until IS NULL;

CREATE FUNCTION what_ended_stays() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    RAISE EXCEPTION 'what has ended cannot be changed';
END $$;
CREATE TRIGGER what_ended_stays BEFORE UPDATE ON stays FOR EACH ROW
    WHEN (OLD.until IS NOT NULL) EXECUTE FUNCTION what_ended_stays();
CREATE TRIGGER what_ended_stays BEFORE UPDATE ON places FOR EACH ROW
    WHEN (OLD.until IS NOT NULL) EXECUTE FUNCTION what_ended_stays();

-- Emergency access: one person, one patient, a reason, and an end from the start.
CREATE TABLE emergencies (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    patient bigint NOT NULL REFERENCES patients,
    subject text NOT NULL,
    name text NOT NULL,
    reason text NOT NULL CHECK (reason <> ''),
    since timestamptz NOT NULL DEFAULT now(),
    until timestamptz NOT NULL,
    CHECK (until > since)
);
CREATE INDEX emergencies_of ON emergencies (subject, patient, until);

-- Who saw whom, when, how, and what gave them the right. One row for each page that showed patients.
CREATE TABLE looks (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    at timestamptz NOT NULL DEFAULT now(),
    subject text NOT NULL,
    name text NOT NULL,
    roles text NOT NULL,
    what text NOT NULL,
    why text NOT NULL,
    patients bigint[] NOT NULL,
    detail text
);
CREATE INDEX looks_at_patient ON looks USING gin (patients);

-- Every patient as they are now: the newest version, and the bed if there is one.
CREATE VIEW patient_now AS
SELECT v.patient AS id, v.version, v.given_name, v.family_name, v.born, v.contact,
       s.id AS stay, s.since AS admitted, p.id AS place, b.id AS bed, b.name AS bed_name, w.id AS ward, w.name AS ward_name
FROM patient_versions v
LEFT JOIN stays s ON s.patient = v.patient AND s.until IS NULL
LEFT JOIN places p ON p.stay = s.id AND p.until IS NULL
LEFT JOIN beds b ON b.id = p.bed
LEFT JOIN wards w ON w.id = b.ward
WHERE NOT EXISTS (SELECT FROM patient_versions n WHERE n.patient = v.patient AND n.version > v.version);

GRANT SELECT ON wards, beds, ward_staff, patients, patient_versions, stays, places, emergencies, looks, patient_now
    TO sanatorium_app;
GRANT INSERT ON patients, patient_versions, stays, places, emergencies, looks TO sanatorium_app;
GRANT UPDATE (until, until_subject, until_name) ON stays TO sanatorium_app;
GRANT UPDATE (until) ON places TO sanatorium_app;
