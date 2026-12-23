-- Set when time ran out before one player was left.
ALTER TABLE games ADD COLUMN ended INTEGER NOT NULL DEFAULT 0;
