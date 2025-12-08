CREATE TABLE IF NOT EXISTS stock (
    ts INTEGER PRIMARY KEY,
    open REAL NOT NULL,
    high REAL NOT NULL,
    low REAL NOT NULL,
    close REAL NOT NULL,
    adjclose REAL NOT NULL,
    volume INTEGER NOT NULL
    );
