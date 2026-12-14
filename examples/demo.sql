-- Synthetic schema fragment for places and series only.
PRAGMA application_id=1095189297;
PRAGMA user_version=12;
CREATE TABLE place(edition TEXT, id TEXT, name TEXT, region TEXT);
CREATE TABLE cell(edition TEXT, id TEXT, heading INTEGER, reference INTEGER,
    code TEXT, measure TEXT, raw TEXT, messages INTEGER, status TEXT, period TEXT, page INTEGER);
INSERT INTO place VALUES ('un-syb11-t149','demo','Signal Point','Example'),
                         ('un-syb12-t145','demo','Signal Bay','Example');
INSERT INTO cell VALUES ('un-syb12-t145','demo',1959,1959,'A','demo','42',42000,'reported','as_labelled',1);
