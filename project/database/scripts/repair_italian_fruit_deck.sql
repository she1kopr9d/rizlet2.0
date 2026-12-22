-- This deck was created for user 3, but the admin was recorded as its creator.
-- Match the original by exact title and owner, even if its ID differs by environment.
UPDATE decks AS deck
JOIN (
    SELECT MIN(deck_id) AS deck_id
    FROM decks
    WHERE owner_id = 3
        AND parent_deck_id IS NULL
        AND CAST(title AS BINARY) = CAST('Фрукты на итальянском' AS BINARY)
    HAVING COUNT(*) = 1
) AS fruit_deck ON fruit_deck.deck_id = deck.deck_id
SET deck.creator_id = 3,
    deck.source_code = 'it',
    deck.target_code = 'ru'
WHERE deck.owner_id = 3
    AND deck.creator_id <> 3;
