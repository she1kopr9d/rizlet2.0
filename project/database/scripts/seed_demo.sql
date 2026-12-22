-- Repeatable demo data. The caller must set @seed_user_one and @seed_user_two
-- to IDs of two existing test accounts before sourcing this file.
DELIMITER //
DROP PROCEDURE IF EXISTS seed_demo_deck//
CREATE PROCEDURE seed_demo_deck(IN p_user BIGINT UNSIGNED, IN p_title VARCHAR(255), IN p_count INT UNSIGNED)
BEGIN
    DECLARE v_deck BIGINT UNSIGNED DEFAULT NULL;
    DECLARE v_existing INT UNSIGNED DEFAULT 0;
    DECLARE v_cards INT UNSIGNED DEFAULT 0;
    DECLARE v_position INT UNSIGNED DEFAULT 1;
    DECLARE v_card BIGINT UNSIGNED;
    DECLARE v_term_asset BIGINT UNSIGNED;
    DECLARE v_translation_asset BIGINT UNSIGNED;

    START TRANSACTION;
    SELECT COUNT(*), MAX(deck_id) INTO v_existing, v_deck
        FROM decks WHERE owner_id=p_user AND title=p_title;
    IF v_existing > 1 THEN
        SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT='Duplicate demo deck title exists for the selected user';
    END IF;
    IF v_existing = 1 THEN
        SELECT COUNT(*) INTO v_cards FROM cards WHERE deck_id=v_deck;
        IF v_cards <> p_count THEN
            SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT='Existing demo deck has an unexpected card count';
        END IF;
    ELSE
        INSERT INTO decks(creator_id,owner_id,source_code,target_code,title,is_public)
            VALUES(p_user,p_user,'en','ru',p_title,0);
        SET v_deck=LAST_INSERT_ID();
        WHILE v_position <= p_count DO
            INSERT INTO cards(deck_id,position) VALUES(v_deck,v_position);
            SET v_card=LAST_INSERT_ID();
            INSERT INTO assets(uploader_id,kind,body) VALUES(p_user,'TEXT',CONCAT('demo word ',v_position));
            SET v_term_asset=LAST_INSERT_ID();
            INSERT INTO assets(uploader_id,kind,body) VALUES(p_user,'TEXT',CONCAT('демо перевод ',v_position));
            SET v_translation_asset=LAST_INSERT_ID();
            INSERT INTO blocks(card_id,asset_id,position,mode,base_weight)
                VALUES(v_card,v_term_asset,1,'TEXT',1),(v_card,v_translation_asset,2,'TEXT',1);
            SET v_position=v_position+1;
        END WHILE;
    END IF;
    COMMIT;
END//
DELIMITER ;

DELIMITER //
DROP PROCEDURE IF EXISTS seed_demo_data//
CREATE PROCEDURE seed_demo_data()
BEGIN
    IF @seed_user_one IS NULL OR @seed_user_two IS NULL OR @seed_user_one=@seed_user_two THEN
        SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT='Set two different existing user IDs';
    END IF;
    IF (SELECT COUNT(*) FROM users WHERE user_id IN (@seed_user_one,@seed_user_two)) <> 2 THEN
        SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT='Both seed user IDs must exist';
    END IF;
    CALL seed_demo_deck(@seed_user_one,'DEMO: five cards',5);
    CALL seed_demo_deck(@seed_user_two,'DEMO: fifteen cards',15);
END//
DELIMITER ;
CALL seed_demo_data();
DROP PROCEDURE seed_demo_data;
DROP PROCEDURE seed_demo_deck;

SELECT d.owner_id,d.title,COUNT(c.card_id) AS card_count
FROM decks d JOIN cards c USING(deck_id)
WHERE (d.owner_id=@seed_user_one AND d.title='DEMO: five cards')
        OR (d.owner_id=@seed_user_two AND d.title='DEMO: fifteen cards')
GROUP BY d.owner_id,d.title
ORDER BY d.owner_id;
