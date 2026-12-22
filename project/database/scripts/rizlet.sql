-- Rizlet / MySQL 8.4 / Initial deployment
-- Run once with the mysql client. No existing database is replaced.
CREATE DATABASE rizlet_db
    CHARACTER SET utf8mb4 COLLATE utf8mb4_0900_as_ci;
USE rizlet_db;
SET NAMES utf8mb4;
SET time_zone = '+00:00';

-- 01. Identity and access

CREATE TABLE users (
    user_id BIGINT UNSIGNED NOT NULL AUTO_INCREMENT,
    username VARCHAR(64) NOT NULL,
    email VARCHAR(254) NOT NULL,
    password_hash VARCHAR(255) NOT NULL,
    display_name VARCHAR(100) NOT NULL,
    avatar_asset_id BIGINT UNSIGNED NULL,
    created_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
    PRIMARY KEY (user_id),
    UNIQUE (username),
    UNIQUE (email),
    UNIQUE (avatar_asset_id)
) ENGINE=InnoDB;

CREATE TABLE personal_data_consents (
    consent_id BIGINT UNSIGNED NOT NULL AUTO_INCREMENT,
    user_id BIGINT UNSIGNED NOT NULL,
    policy_version VARCHAR(32) NOT NULL,
    accepted_at DATETIME(3) NOT NULL,
    PRIMARY KEY (consent_id),
    INDEX ix_personal_data_consents_user (user_id, accepted_at),
    CONSTRAINT fk_personal_data_consents_user
        FOREIGN KEY (user_id) REFERENCES users (user_id)
        ON DELETE CASCADE
) ENGINE=InnoDB;

CREATE TABLE roles (
    role_id BIGINT UNSIGNED NOT NULL AUTO_INCREMENT,
    name VARCHAR(80) NOT NULL,
    PRIMARY KEY (role_id),
    UNIQUE (name)
) ENGINE=InnoDB;

CREATE TABLE permissions (
    permission_id BIGINT UNSIGNED NOT NULL AUTO_INCREMENT,
    code VARCHAR(80) NOT NULL,
    name VARCHAR(120) NOT NULL,
    PRIMARY KEY (permission_id),
    UNIQUE (code)
) ENGINE=InnoDB;

CREATE TABLE user_roles (
    role_id BIGINT UNSIGNED NOT NULL,
    user_id BIGINT UNSIGNED NOT NULL,
    assigned_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
    PRIMARY KEY (role_id, user_id),
    CONSTRAINT fk_user_roles_role_id
        FOREIGN KEY (role_id) REFERENCES roles (role_id)
        ON DELETE RESTRICT,
    CONSTRAINT fk_user_roles_user_id
        FOREIGN KEY (user_id) REFERENCES users (user_id)
        ON DELETE RESTRICT
) ENGINE=InnoDB;

CREATE TABLE role_permissions (
    permission_id BIGINT UNSIGNED NOT NULL,
    role_id BIGINT UNSIGNED NOT NULL,
    PRIMARY KEY (permission_id, role_id),
    CONSTRAINT fk_role_permissions_permission_id
        FOREIGN KEY (permission_id) REFERENCES permissions (permission_id)
        ON DELETE RESTRICT,
    CONSTRAINT fk_role_permissions_role_id
        FOREIGN KEY (role_id) REFERENCES roles (role_id)
        ON DELETE RESTRICT
) ENGINE=InnoDB;

CREATE TABLE refresh_tokens (
    token_id BIGINT UNSIGNED NOT NULL AUTO_INCREMENT,
    user_id BIGINT UNSIGNED NOT NULL,
    token_hash BINARY(32) NOT NULL,
    created_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
    expires_at DATETIME(3) NOT NULL,
    revoked_at DATETIME(3) NULL,
    PRIMARY KEY (token_id),
    CHECK (expires_at > created_at),
    CHECK (revoked_at IS NULL OR revoked_at >= created_at),
    INDEX ix_user_tokens (user_id, revoked_at, expires_at),
    CONSTRAINT fk_refresh_tokens_user_id
        FOREIGN KEY (user_id) REFERENCES users (user_id)
        ON DELETE RESTRICT
) ENGINE=InnoDB;

-- 02. Decks and subscriptions

CREATE TABLE languages (
    code CHAR(2) NOT NULL,
    name VARCHAR(100) NOT NULL,
    native_name VARCHAR(100) NOT NULL,
    PRIMARY KEY (code)
) ENGINE=InnoDB;

CREATE TABLE tags (
    slug VARCHAR(80) NOT NULL,
    name VARCHAR(100) NOT NULL,
    PRIMARY KEY (slug)
) ENGINE=InnoDB;

CREATE TABLE decks (
    deck_id BIGINT UNSIGNED NOT NULL AUTO_INCREMENT,
    creator_id BIGINT UNSIGNED NOT NULL,
    owner_id BIGINT UNSIGNED NOT NULL,
    source_code CHAR(2) NOT NULL,
    target_code CHAR(2) NOT NULL,
    parent_deck_id BIGINT UNSIGNED NULL,
    title VARCHAR(255) NOT NULL,
    is_public BOOLEAN NOT NULL DEFAULT 0,
    created_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
    undo_command JSON NULL,
    PRIMARY KEY (deck_id),
    CHECK (is_public IN (0,1)),
    INDEX ix_public_decks (is_public, created_at),
    CONSTRAINT fk_decks_creator_id
        FOREIGN KEY (creator_id) REFERENCES users (user_id)
        ON DELETE RESTRICT,
    CONSTRAINT fk_decks_owner_id
        FOREIGN KEY (owner_id) REFERENCES users (user_id)
        ON DELETE RESTRICT,
    CONSTRAINT fk_decks_source_code
        FOREIGN KEY (source_code) REFERENCES languages (code)
        ON DELETE RESTRICT,
    CONSTRAINT fk_decks_target_code
        FOREIGN KEY (target_code) REFERENCES languages (code)
        ON DELETE RESTRICT,
    CONSTRAINT fk_decks_parent_deck_id
        FOREIGN KEY (parent_deck_id) REFERENCES decks (deck_id)
        ON DELETE RESTRICT
) ENGINE=InnoDB;

CREATE TABLE deck_tags (
    slug VARCHAR(80) NOT NULL,
    deck_id BIGINT UNSIGNED NOT NULL,
    PRIMARY KEY (slug, deck_id),
    CONSTRAINT fk_deck_tags_slug
        FOREIGN KEY (slug) REFERENCES tags (slug)
        ON DELETE RESTRICT,
    CONSTRAINT fk_deck_tags_deck_id
        FOREIGN KEY (deck_id) REFERENCES decks (deck_id)
        ON DELETE RESTRICT
) ENGINE=InnoDB;

CREATE TABLE deck_subscriptions (
    user_id BIGINT UNSIGNED NOT NULL,
    deck_id BIGINT UNSIGNED NOT NULL,
    subscribed_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
    PRIMARY KEY (user_id, deck_id),
    CONSTRAINT fk_deck_subscriptions_user_id
        FOREIGN KEY (user_id) REFERENCES users (user_id)
        ON DELETE RESTRICT,
    CONSTRAINT fk_deck_subscriptions_deck_id
        FOREIGN KEY (deck_id) REFERENCES decks (deck_id)
        ON DELETE RESTRICT
) ENGINE=InnoDB;

-- 03. Cards and assets

CREATE TABLE assets (
    asset_id BIGINT UNSIGNED NOT NULL AUTO_INCREMENT,
    uploader_id BIGINT UNSIGNED NOT NULL,
    kind VARCHAR(10) COLLATE utf8mb4_bin NOT NULL,
    body TEXT NULL,
    file_uri VARCHAR(1024) NULL,
    mime_type VARCHAR(100) NULL,
    created_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
    file_data MEDIUMBLOB NULL,
    PRIMARY KEY (asset_id),
    CHECK ((kind = 'TEXT'
            AND body IS NOT NULL
            AND file_uri IS NULL
            AND file_data IS NULL
            AND mime_type IS NULL)
            OR (kind IN ('PHOTO','AUDIO')
            AND body IS NULL
            AND mime_type IS NOT NULL
            AND ((file_uri IS NOT NULL
            AND file_data IS NULL)
            OR (file_uri IS NULL
            AND file_data IS NOT NULL)))),
    CHECK ((kind <> 'PHOTO'
            OR mime_type LIKE 'image/%')
            AND (kind <> 'AUDIO'
            OR mime_type LIKE 'audio/%')),
    CHECK (file_data IS NULL OR OCTET_LENGTH(file_data) > 0),
    CHECK (file_uri IS NULL OR CHAR_LENGTH(TRIM(file_uri)) > 0),
    CONSTRAINT fk_assets_uploader_id
        FOREIGN KEY (uploader_id) REFERENCES users (user_id)
        ON DELETE RESTRICT
) ENGINE=InnoDB;

-- Resolve the cycle between users and assets.
ALTER TABLE users
    ADD CONSTRAINT fk_users_avatar_asset_id
        FOREIGN KEY (avatar_asset_id) REFERENCES assets (asset_id)
        ON DELETE SET NULL;

CREATE TABLE cards (
    card_id BIGINT UNSIGNED NOT NULL AUTO_INCREMENT,
    deck_id BIGINT UNSIGNED NOT NULL,
    position INT UNSIGNED NOT NULL,
    PRIMARY KEY (card_id),
    UNIQUE (deck_id, position),
    CHECK (position > 0),
    CONSTRAINT fk_cards_deck_id
        FOREIGN KEY (deck_id) REFERENCES decks (deck_id)
        ON DELETE RESTRICT
) ENGINE=InnoDB;

CREATE TABLE blocks (
    block_id BIGINT UNSIGNED NOT NULL AUTO_INCREMENT,
    card_id BIGINT UNSIGNED NOT NULL,
    asset_id BIGINT UNSIGNED NOT NULL,
    position INT UNSIGNED NOT NULL,
    mode VARCHAR(32) NOT NULL,
    base_weight DECIMAL(5,3) NOT NULL,
    PRIMARY KEY (block_id),
    UNIQUE (card_id, position),
    CHECK (base_weight BETWEEN 0.6 AND 1.8),
    CHECK (position > 0),
    CONSTRAINT fk_blocks_card_id
        FOREIGN KEY (card_id) REFERENCES cards (card_id)
        ON DELETE RESTRICT,
    CONSTRAINT fk_blocks_asset_id
        FOREIGN KEY (asset_id) REFERENCES assets (asset_id)
        ON DELETE RESTRICT
) ENGINE=InnoDB;

-- 04. Curriculum

CREATE TABLE modules (
    module_id BIGINT UNSIGNED NOT NULL AUTO_INCREMENT,
    user_id BIGINT UNSIGNED NOT NULL,
    position INT UNSIGNED NOT NULL,
    title VARCHAR(255) NOT NULL,
    avg_time_sec DECIMAL(10,3) NOT NULL,
    time_factor DECIMAL(10,3) NOT NULL,
    iterations INT UNSIGNED NOT NULL,
    PRIMARY KEY (module_id),
    UNIQUE (user_id, position),
    CHECK (iterations BETWEEN 3 AND 12),
    CHECK (avg_time_sec > 0),
    CHECK (time_factor > 0),
    CHECK (position > 0),
    CONSTRAINT fk_modules_user_id
        FOREIGN KEY (user_id) REFERENCES users (user_id)
        ON DELETE RESTRICT
) ENGINE=InnoDB;

CREATE TABLE module_decks (
    module_id BIGINT UNSIGNED NOT NULL,
    deck_id BIGINT UNSIGNED NOT NULL,
    PRIMARY KEY (module_id, deck_id),
    CONSTRAINT fk_module_decks_module_id
        FOREIGN KEY (module_id) REFERENCES modules (module_id)
        ON DELETE RESTRICT,
    CONSTRAINT fk_module_decks_deck_id
        FOREIGN KEY (deck_id) REFERENCES decks (deck_id)
        ON DELETE RESTRICT
) ENGINE=InnoDB;

CREATE TABLE lessons (
    lesson_id BIGINT UNSIGNED NOT NULL AUTO_INCREMENT,
    module_id BIGINT UNSIGNED NOT NULL,
    position INT UNSIGNED NOT NULL,
    PRIMARY KEY (lesson_id),
    UNIQUE (module_id, position),
    CHECK (position > 0),
    CONSTRAINT fk_lessons_module_id
        FOREIGN KEY (module_id) REFERENCES modules (module_id)
        ON DELETE RESTRICT
) ENGINE=InnoDB;

CREATE TABLE exams (
    module_id BIGINT UNSIGNED NOT NULL,
    pass_threshold DECIMAL(5,4) NOT NULL DEFAULT 0.8,
    PRIMARY KEY (module_id),
    CHECK (pass_threshold BETWEEN 0 AND 1),
    CONSTRAINT fk_exams_module_id
        FOREIGN KEY (module_id) REFERENCES modules (module_id)
        ON DELETE RESTRICT
) ENGINE=InnoDB;

CREATE TABLE lesson_tasks (
    lesson_id BIGINT UNSIGNED NOT NULL,
    position INT UNSIGNED NOT NULL,
    block_id BIGINT UNSIGNED NOT NULL,
    PRIMARY KEY (lesson_id, position),
    CHECK (position > 0),
    CONSTRAINT fk_lesson_tasks_lesson_id
        FOREIGN KEY (lesson_id) REFERENCES lessons (lesson_id)
        ON DELETE RESTRICT,
    CONSTRAINT fk_lesson_tasks_block_id
        FOREIGN KEY (block_id) REFERENCES blocks (block_id)
        ON DELETE RESTRICT
) ENGINE=InnoDB;

CREATE TABLE lesson_completions (
    user_id BIGINT UNSIGNED NOT NULL,
    lesson_id BIGINT UNSIGNED NOT NULL,
    completed_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
    PRIMARY KEY (user_id, lesson_id),
    CONSTRAINT fk_lesson_completions_user_id
        FOREIGN KEY (user_id) REFERENCES users (user_id)
        ON DELETE RESTRICT,
    CONSTRAINT fk_lesson_completions_lesson_id
        FOREIGN KEY (lesson_id) REFERENCES lessons (lesson_id)
        ON DELETE RESTRICT
) ENGINE=InnoDB;

-- 05. Sessions and answers

CREATE TABLE study_sessions (
    session_id BIGINT UNSIGNED NOT NULL AUTO_INCREMENT,
    user_id BIGINT UNSIGNED NOT NULL,
    lesson_id BIGINT UNSIGNED NULL,
    exam_module_id BIGINT UNSIGNED NULL,
    started_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
    finished_at DATETIME(3) NULL,
    passed BOOLEAN NULL,
    legacy_exercises BOOLEAN NOT NULL DEFAULT TRUE,
    PRIMARY KEY (session_id),
    CHECK (lesson_id IS NULL OR exam_module_id IS NULL),
    CHECK (finished_at IS NULL OR finished_at >= started_at),
    CONSTRAINT chk_study_sessions_exam_state CHECK (
            (exam_module_id IS NOT NULL AND lesson_id IS NULL
                    AND ((finished_at IS NULL AND passed IS NULL)
                            OR (finished_at IS NOT NULL AND passed IN (0,1) AND passed IS NOT NULL)))
            OR (exam_module_id IS NULL AND passed IS NULL)
    ),
    INDEX ix_user_history (user_id, started_at),
    CONSTRAINT fk_study_sessions_user_id
        FOREIGN KEY (user_id) REFERENCES users (user_id)
        ON DELETE RESTRICT,
    CONSTRAINT fk_study_sessions_lesson_id
        FOREIGN KEY (lesson_id) REFERENCES lessons (lesson_id)
        ON DELETE RESTRICT,
    CONSTRAINT fk_study_sessions_exam_module_id
        FOREIGN KEY (exam_module_id) REFERENCES exams (module_id)
        ON DELETE RESTRICT
) ENGINE=InnoDB;

CREATE TABLE answers (
    session_id BIGINT UNSIGNED NOT NULL,
    sequence_no INT UNSIGNED NOT NULL,
    block_id BIGINT UNSIGNED NOT NULL,
    response_text TEXT NULL,
    elapsed_sec DECIMAL(10,3) NOT NULL,
    is_correct BOOLEAN NOT NULL,
    quality DECIMAL(10,3) NOT NULL,
    weight_used DECIMAL(5,3) NOT NULL,
    answered_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
    PRIMARY KEY (session_id, sequence_no),
    CHECK (elapsed_sec >= 0
            AND quality BETWEEN 0
            AND 5
            AND weight_used BETWEEN 0.6
            AND 1.8),
    CHECK (is_correct IN (0,1) AND (is_correct OR quality = 0)),
    CHECK (sequence_no > 0),
    INDEX ix_block_history (block_id, answered_at),
    CONSTRAINT fk_answers_session_id
        FOREIGN KEY (session_id) REFERENCES study_sessions (session_id)
        ON DELETE RESTRICT,
    CONSTRAINT fk_answers_block_id
        FOREIGN KEY (block_id) REFERENCES blocks (block_id)
        ON DELETE RESTRICT
) ENGINE=InnoDB;

-- 06. Progress and learning settings

CREATE TABLE user_stats (
    user_id BIGINT UNSIGNED NOT NULL,
    exam_streak INT UNSIGNED NOT NULL DEFAULT 0,
    max_exam_streak INT UNSIGNED NOT NULL DEFAULT 0,
    day_streak INT UNSIGNED NOT NULL DEFAULT 0,
    max_day_streak INT UNSIGNED NOT NULL DEFAULT 0,
    skips_left INT UNSIGNED NOT NULL DEFAULT 3,
    last_activity_date DATE NULL,
    PRIMARY KEY (user_id),
    CHECK (max_exam_streak >= exam_streak AND max_day_streak >= day_streak),
    CHECK (skips_left <= 3),
    CONSTRAINT fk_user_stats_user_id
        FOREIGN KEY (user_id) REFERENCES users (user_id)
        ON DELETE RESTRICT
) ENGINE=InnoDB;

CREATE TABLE learning_settings (
    user_id BIGINT UNSIGNED NOT NULL,
    avg_time_sec DECIMAL(10,3) NOT NULL DEFAULT 20,
    time_factor DECIMAL(10,3) NOT NULL DEFAULT 9,
    iterations INT UNSIGNED NOT NULL DEFAULT 6,
    pass_threshold DECIMAL(5,4) NOT NULL DEFAULT 0.8,
    PRIMARY KEY (user_id),
    CHECK (avg_time_sec > 0 AND time_factor > 0),
    CHECK (iterations BETWEEN 3 AND 12),
    CHECK (pass_threshold BETWEEN 0 AND 1),
    CONSTRAINT fk_learning_settings_user_id
        FOREIGN KEY (user_id) REFERENCES users (user_id)
        ON DELETE RESTRICT
) ENGINE=InnoDB;

CREATE TABLE block_progress (
    user_id BIGINT UNSIGNED NOT NULL,
    block_id BIGINT UNSIGNED NOT NULL,
    state VARCHAR(12) COLLATE utf8mb4_bin NOT NULL DEFAULT 'NEW',
    current_weight DECIMAL(5,3) NOT NULL,
    ease_factor DECIMAL(10,3) NULL,
    cycle_count INT UNSIGNED NULL,
    interval_days INT UNSIGNED NULL,
    due_date DATE NULL,
    PRIMARY KEY (user_id, block_id),
    CHECK (current_weight BETWEEN 0.6 AND 1.8),
    CHECK ((state IN ('NEW','LEARNING','READY')
            AND ease_factor IS NULL
            AND cycle_count IS NULL
            AND interval_days IS NULL
            AND due_date IS NULL)
            OR (state IN ('FREE','MATURE')
            AND ease_factor IS NOT NULL
            AND ease_factor >= 1.3
            AND cycle_count IS NOT NULL
            AND interval_days IS NOT NULL
            AND interval_days > 0
            AND due_date IS NOT NULL)),
    INDEX ix_review_queue (user_id, due_date, block_id),
    CONSTRAINT fk_block_progress_user_id
        FOREIGN KEY (user_id) REFERENCES users (user_id)
        ON DELETE RESTRICT,
    CONSTRAINT fk_block_progress_block_id
        FOREIGN KEY (block_id) REFERENCES blocks (block_id)
        ON DELETE RESTRICT
) ENGINE=InnoDB;

-- 07. Initialize mandatory child rows.
DELIMITER //
CREATE TRIGGER init_user AFTER INSERT ON users
FOR EACH ROW
BEGIN
    INSERT INTO user_stats (user_id) VALUES (NEW.user_id);
    INSERT INTO learning_settings (user_id) VALUES (NEW.user_id);
END//

CREATE TRIGGER init_exam AFTER INSERT ON modules
FOR EACH ROW
BEGIN
    INSERT INTO exams (module_id, pass_threshold)
    SELECT NEW.module_id, pass_threshold
    FROM learning_settings WHERE user_id = NEW.user_id;
    IF ROW_COUNT() <> 1 THEN
        SIGNAL SQLSTATE '45000'
            SET MESSAGE_TEXT = 'Missing learning settings';
    END IF;
END//
DELIMITER ;

-- Avatars must point to a photo uploaded by the same user.
DELIMITER //
CREATE TRIGGER validate_avatar_insert BEFORE INSERT ON users
FOR EACH ROW
BEGIN
    IF NEW.avatar_asset_id IS NOT NULL THEN
        SIGNAL SQLSTATE '45000'
            SET MESSAGE_TEXT = 'Create the user before assigning an avatar';
    END IF;
END//

CREATE TRIGGER validate_avatar_update BEFORE UPDATE ON users
FOR EACH ROW
BEGIN
    IF NEW.avatar_asset_id IS NOT NULL
            AND NOT (NEW.avatar_asset_id <=> OLD.avatar_asset_id) THEN
        IF NOT EXISTS (
            SELECT 1 FROM assets
            WHERE asset_id = NEW.avatar_asset_id
                AND uploader_id = NEW.user_id
                AND kind = 'PHOTO'
            FOR SHARE
        ) THEN
            SIGNAL SQLSTATE '45000'
            SET MESSAGE_TEXT = 'Avatar must be a photo uploaded by this user';
        END IF;
    END IF;
END//

CREATE TRIGGER protect_avatar_asset BEFORE UPDATE ON assets
FOR EACH ROW
BEGIN
    IF NEW.kind <> OLD.kind OR NEW.uploader_id <> OLD.uploader_id THEN
        IF EXISTS (
            SELECT 1 FROM users WHERE avatar_asset_id = OLD.asset_id
            FOR SHARE
        ) THEN
            SIGNAL SQLSTATE '45000'
            SET MESSAGE_TEXT = 'Detach the avatar first';
        END IF;
    END IF;
END//
DELIMITER ;
