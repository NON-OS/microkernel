CREATE TABLE t(id INTEGER PRIMARY KEY, name TEXT NOT NULL, n REAL);
INSERT INTO t(name, n) VALUES ('alpha', 1.5), ('beta', 2.25), ('gamma', -3);
SELECT id, name, n FROM t ORDER BY id;
SELECT count(*), sum(n), group_concat(name, ',') FROM t;
UPDATE t SET n = n * 2 WHERE name = 'beta';
DELETE FROM t WHERE n < 0;
SELECT name, n FROM t ORDER BY n DESC;
