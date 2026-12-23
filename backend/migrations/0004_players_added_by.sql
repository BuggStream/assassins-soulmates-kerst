-- Moderators may give the moderator role to players they added. NULL means only
-- the organiser may.
ALTER TABLE players ADD COLUMN added_by INTEGER REFERENCES players (id) ON DELETE SET NULL;
CREATE INDEX players_added_by ON players (added_by);
