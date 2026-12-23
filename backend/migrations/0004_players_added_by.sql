-- Moderators manage the players they added. NULL means only the organiser does.
ALTER TABLE players ADD COLUMN added_by INTEGER REFERENCES players (id) ON DELETE SET NULL;
CREATE INDEX players_added_by ON players (added_by);
