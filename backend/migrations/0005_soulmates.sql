-- Moderators who help with Soulmates know all its secrets, so they don't play it.
ALTER TABLE players ADD COLUMN helps_soulmates INTEGER NOT NULL DEFAULT 0
    CHECK (helps_soulmates <= is_moderator);
ALTER TABLE players ADD COLUMN soulmates_absent INTEGER NOT NULL DEFAULT 0;

CREATE TABLE codewords (
    id      INTEGER PRIMARY KEY,
    game_id INTEGER NOT NULL REFERENCES games (id) ON DELETE CASCADE,
    word    TEXT NOT NULL
);
CREATE INDEX codewords_game ON codewords (game_id);

-- Two for every codeword. They exist only once the soulmates have been drawn.
CREATE TABLE soulmate_cards (
    id          INTEGER PRIMARY KEY,
    game_id     INTEGER NOT NULL REFERENCES games (id) ON DELETE CASCADE,
    codeword_id INTEGER NOT NULL REFERENCES codewords (id) ON DELETE CASCADE,
    code        TEXT NOT NULL,
    -- NULL for a spare.
    holder_id   INTEGER REFERENCES players (id),
    -- The holder got a spare card instead, because their soulmate is absent.
    replaced    INTEGER NOT NULL DEFAULT 0 CHECK (replaced = 0 OR holder_id IS NOT NULL),
    -- The helper who plays with this card instead of the holder, or with half of
    -- a spare pair.
    stand_in_id INTEGER REFERENCES players (id),
    UNIQUE (game_id, code)
);
CREATE INDEX soulmate_cards_codeword ON soulmate_cards (codeword_id);
CREATE INDEX soulmate_cards_holder ON soulmate_cards (holder_id);
CREATE INDEX soulmate_cards_stand_in ON soulmate_cards (stand_in_id);
CREATE UNIQUE INDEX soulmate_cards_current ON soulmate_cards (holder_id) WHERE replaced = 0;
