-- From 'matching' on, Soulmates is over. Helpers first mark who found each
-- other, then check the forms, and then reveal the scores.
ALTER TABLE games ADD COLUMN soulmates_stage TEXT NOT NULL DEFAULT 'playing'
    CHECK (soulmates_stage IN ('playing', 'matching', 'guessing', 'revealing'));
-- How many steps of the reveal the big screen shows.
ALTER TABLE games ADD COLUMN soulmates_revealed INTEGER NOT NULL DEFAULT 0;

-- The two players with this codeword found each other, and share one form.
ALTER TABLE codewords ADD COLUMN found INTEGER NOT NULL DEFAULT 0;

-- An answer form that was checked, also when nothing on it was right.
CREATE TABLE soulmate_forms (
    -- Whose form it is. For a pair, the card with the lowest id.
    card_id INTEGER PRIMARY KEY REFERENCES soulmate_cards (id) ON DELETE CASCADE
);

-- Everybody whose codeword is right on a form.
CREATE TABLE soulmate_guesses (
    form_id         INTEGER NOT NULL REFERENCES soulmate_forms (card_id) ON DELETE CASCADE,
    guessed_card_id INTEGER NOT NULL REFERENCES soulmate_cards (id) ON DELETE CASCADE,
    PRIMARY KEY (form_id, guessed_card_id)
) WITHOUT ROWID;
CREATE INDEX soulmate_guesses_guessed ON soulmate_guesses (guessed_card_id);
