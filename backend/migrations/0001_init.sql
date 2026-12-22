CREATE TABLE games (
    id         INTEGER PRIMARY KEY,
    name       TEXT NOT NULL,
    status     TEXT NOT NULL DEFAULT 'setup' CHECK (status IN ('setup', 'started')),
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE players (
    id           INTEGER PRIMARY KEY,
    game_id      INTEGER NOT NULL REFERENCES games (id) ON DELETE CASCADE,
    name         TEXT NOT NULL,
    is_moderator INTEGER NOT NULL DEFAULT 0,
    is_organiser INTEGER NOT NULL DEFAULT 0,
    -- Secret for the moderator link. Only moderators have one.
    token        TEXT UNIQUE,
    CHECK (is_moderator = (token IS NOT NULL)),
    CHECK (is_organiser <= is_moderator)
);
CREATE INDEX players_game ON players (game_id);

CREATE TABLE missions (
    id         INTEGER PRIMARY KEY,
    game_id    INTEGER NOT NULL REFERENCES games (id) ON DELETE CASCADE,
    text       TEXT NOT NULL,
    -- The player who must be made to do this. NULL means the general pool.
    target_id  INTEGER REFERENCES players (id) ON DELETE CASCADE,
    created_by INTEGER REFERENCES players (id) ON DELETE SET NULL,
    -- Codes exist only once the game has started.
    code       TEXT,
    state      TEXT NOT NULL DEFAULT 'spare' CHECK (state IN ('spare', 'active', 'retired')),
    UNIQUE (game_id, code)
);

CREATE TABLE assignments (
    id                 INTEGER PRIMARY KEY,
    game_id            INTEGER NOT NULL REFERENCES games (id) ON DELETE CASCADE,
    holder_id          INTEGER NOT NULL REFERENCES players (id),
    target_id          INTEGER NOT NULL REFERENCES players (id),
    initial_mission_id INTEGER NOT NULL REFERENCES missions (id),
    mission_id         INTEGER NOT NULL REFERENCES missions (id),
    UNIQUE (game_id, holder_id),
    UNIQUE (game_id, target_id)
);

CREATE TABLE swaps (
    id             INTEGER PRIMARY KEY,
    assignment_id  INTEGER NOT NULL REFERENCES assignments (id) ON DELETE CASCADE,
    old_mission_id INTEGER NOT NULL REFERENCES missions (id),
    new_mission_id INTEGER NOT NULL REFERENCES missions (id),
    swapped_by     INTEGER REFERENCES players (id),
    swapped_at     TEXT NOT NULL DEFAULT (datetime('now'))
);
