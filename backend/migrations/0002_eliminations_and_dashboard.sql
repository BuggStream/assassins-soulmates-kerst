CREATE TABLE eliminations (
    id          INTEGER PRIMARY KEY,
    game_id     INTEGER NOT NULL REFERENCES games (id) ON DELETE CASCADE,
    victim_id   INTEGER NOT NULL REFERENCES players (id),
    -- NULL means the player stopped without being killed.
    killer_id   INTEGER REFERENCES players (id),
    reported_by INTEGER REFERENCES players (id),
    created_at  TEXT NOT NULL DEFAULT (datetime('now')),
    UNIQUE (game_id, victim_id)
);

-- Secret for the public dashboard link. It gives no access to anything else.
ALTER TABLE games ADD COLUMN dashboard_token TEXT;
UPDATE games SET dashboard_token = lower(hex(randomblob(16)));
CREATE UNIQUE INDEX games_dashboard_token ON games (dashboard_token);
