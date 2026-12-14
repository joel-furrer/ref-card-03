CREATE TABLE section (
    id INTEGER PRIMARY KEY CHECK (id > 0),
    name TEXT NOT NULL CHECK (length(trim(name)) BETWEEN 1 AND 255)
) STRICT;

CREATE TABLE joke (
    id INTEGER PRIMARY KEY AUTOINCREMENT CHECK (id > 0),
    section_id INTEGER NOT NULL REFERENCES section(id) ON DELETE RESTRICT,
    text TEXT NOT NULL CHECK (
        length(trim(text, char(9, 10, 11, 12, 13, 32))) > 0
        AND length(CAST(text AS BLOB)) <= 65535 AND instr(text, char(0)) = 0
    ),
    rating INTEGER NOT NULL CHECK (rating BETWEEN 0 AND 10),
    creation_date TEXT NOT NULL CHECK (
        creation_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'
        AND creation_date >= '0001-01-01' AND date(creation_date, '+0 days') IS creation_date
    )
) STRICT;

CREATE INDEX joke_section ON joke(section_id);
