#!/bin/sh
set -eu
cd "$(dirname "$0")"
export MYSQL_PWD="$MYSQL_ROOT_PASSWORD"
sql() { mysql --default-character-set=utf8mb4 -h "${MYSQL_HOST:-mysql}" -uroot -N -B "$@"; }
[ "$MYSQL_DATABASE" = rizlet_db ] || { echo 'Expected MYSQL_DATABASE=rizlet_db' >&2; exit 1; }
count=$(sql -e "SELECT COUNT(*) FROM information_schema.tables WHERE table_schema='rizlet_db'")
if [ "$count" = 6 ] && [ "$(sql -e "SELECT COUNT(*) FROM information_schema.columns WHERE table_schema='rizlet_db' AND table_name='users' AND column_name='id'")" = 1 ]; then
    # Keep the original data outside the application account's grants.
    sql rizlet_db <<'SQL'
CREATE DATABASE rizlet_legacy;
CREATE TABLE rizlet_legacy.migration (done BOOLEAN PRIMARY KEY);
RENAME TABLE users TO rizlet_legacy.users,
             roles TO rizlet_legacy.roles,
             permissions TO rizlet_legacy.permissions,
             user_roles TO rizlet_legacy.user_roles,
             role_permissions TO rizlet_legacy.role_permissions,
             refresh_tokens TO rizlet_legacy.refresh_tokens;
SQL
    count=0
fi
if [ "$count" = 0 ]; then
    # The MySQL image already created the empty schema.
    sed 's/^CREATE DATABASE rizlet_db$/ALTER DATABASE rizlet_db/' rizlet.sql | sql
    count=26
fi
if [ "$count" = 24 ]; then
    sql rizlet_db <<'SQL'
CREATE TABLE lesson_completions (
    user_id BIGINT UNSIGNED NOT NULL,
    lesson_id BIGINT UNSIGNED NOT NULL,
    completed_at DATETIME(3) NOT NULL DEFAULT CURRENT_TIMESTAMP(3),
    PRIMARY KEY (user_id, lesson_id),
    CONSTRAINT fk_lesson_completions_user_id FOREIGN KEY (user_id) REFERENCES users (user_id) ON DELETE RESTRICT,
    CONSTRAINT fk_lesson_completions_lesson_id FOREIGN KEY (lesson_id) REFERENCES lessons (lesson_id) ON DELETE RESTRICT
) ENGINE=InnoDB;
SQL
fi
sql rizlet_db <<'SQL'
CREATE TABLE IF NOT EXISTS personal_data_consents (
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
SQL
[ "$(sql -e "SELECT COUNT(*) FROM information_schema.tables WHERE table_schema='rizlet_db'")" = 26 ] &&
[ "$(sql -e "SELECT COUNT(*) FROM information_schema.triggers WHERE trigger_schema='rizlet_db'")" = 5 ] ||
    { echo 'Incomplete or unknown Rizlet schema. Check the database before continuing.' >&2; exit 1; }
if [ "$(sql -e "SELECT COUNT(*) FROM information_schema.tables WHERE table_schema='rizlet_legacy' AND table_name='migration'")" = 1 ] &&
   [ "$(sql -e 'SELECT COUNT(*) FROM rizlet_legacy.migration')" = 0 ]; then
    sql rizlet_db < import_v1.sql
fi
sql rizlet_db <<'SQL'
SET @has_undo = (SELECT COUNT(*) FROM information_schema.columns
    WHERE table_schema='rizlet_db' AND table_name='decks' AND column_name='undo_command');
SET @undo_sql = IF(@has_undo=0, 'ALTER TABLE decks ADD COLUMN undo_command JSON NULL', 'SELECT 1');
PREPARE undo_stmt FROM @undo_sql;
EXECUTE undo_stmt;
DEALLOCATE PREPARE undo_stmt;
SET @has_avg_time_snapshot = (SELECT COUNT(*) FROM information_schema.columns WHERE table_schema='rizlet_db' AND table_name='modules' AND column_name='avg_time_sec');
SET @snapshot_sql = IF(@has_avg_time_snapshot=0, 'ALTER TABLE modules ADD COLUMN avg_time_sec DECIMAL(10,3) NOT NULL DEFAULT 20.000 AFTER title', 'SELECT 1');
PREPARE snapshot_stmt FROM @snapshot_sql;
EXECUTE snapshot_stmt;
DEALLOCATE PREPARE snapshot_stmt;
SET @has_time_factor_snapshot = (SELECT COUNT(*) FROM information_schema.columns WHERE table_schema='rizlet_db' AND table_name='modules' AND column_name='time_factor');
SET @time_factor_sql = IF(@has_time_factor_snapshot=0, 'ALTER TABLE modules ADD COLUMN time_factor DECIMAL(10,3) NOT NULL DEFAULT 9.000 AFTER avg_time_sec', 'SELECT 1');
PREPARE time_factor_stmt FROM @time_factor_sql;
EXECUTE time_factor_stmt;
DEALLOCATE PREPARE time_factor_stmt;
SQL
# Older backends omit the column. New lesson sessions set it explicitly.
if [ "$(sql -e "SELECT COUNT(*) FROM information_schema.columns WHERE table_schema='rizlet_db' AND table_name='study_sessions' AND column_name='legacy_exercises'")" = 0 ]; then
    sql rizlet_db -e 'ALTER TABLE study_sessions ADD COLUMN legacy_exercises BOOLEAN NOT NULL DEFAULT TRUE'
fi
sql rizlet_db <<'SQL'
SET @old_exam_check = (
    SELECT tc.constraint_name
    FROM information_schema.table_constraints tc
    JOIN information_schema.check_constraints cc
      ON cc.constraint_schema=tc.constraint_schema
     AND cc.constraint_name=tc.constraint_name
    WHERE tc.constraint_schema=DATABASE()
      AND tc.table_name='study_sessions'
      AND tc.constraint_type='CHECK'
      AND tc.constraint_name<>'chk_study_sessions_exam_state'
      AND cc.check_clause LIKE '%exam_module_id IS NOT NULL%'
    LIMIT 1
);
SET @drop_exam_check = IF(@old_exam_check IS NULL, 'SELECT 1',
    CONCAT('ALTER TABLE study_sessions DROP CHECK `', REPLACE(@old_exam_check, '`', '``'), '`'));
PREPARE drop_exam_check_stmt FROM @drop_exam_check;
EXECUTE drop_exam_check_stmt;
DEALLOCATE PREPARE drop_exam_check_stmt;
SET @new_exam_check = (
    SELECT COUNT(*) FROM information_schema.table_constraints
    WHERE constraint_schema=DATABASE()
      AND table_name='study_sessions'
      AND constraint_name='chk_study_sessions_exam_state'
      AND constraint_type='CHECK'
);
SET @add_exam_check = IF(@new_exam_check=1, 'SELECT 1',
    'ALTER TABLE study_sessions ADD CONSTRAINT chk_study_sessions_exam_state CHECK (
        (exam_module_id IS NOT NULL AND lesson_id IS NULL
            AND ((finished_at IS NULL AND passed IS NULL)
                OR (finished_at IS NOT NULL AND passed IN (0,1) AND passed IS NOT NULL)))
        OR (exam_module_id IS NULL AND passed IS NULL)
    )');
PREPARE add_exam_check_stmt FROM @add_exam_check;
EXECUTE add_exam_check_stmt;
DEALLOCATE PREPARE add_exam_check_stmt;
SQL
sql rizlet_db <<'SQL'
INSERT INTO languages(code,name,native_name) VALUES
    ('ar','Арабский','العربية'),
    ('bg','Болгарский','български'),
    ('bn','Бенгальский','বাংলা'),
    ('cs','Чешский','čeština'),
    ('da','Датский','dansk'),
    ('de','Немецкий','Deutsch'),
    ('el','Греческий','Ελληνικά'),
    ('en','Английский','English'),
    ('es','Испанский','español'),
    ('et','Эстонский','eesti'),
    ('fa','Персидский','فارسی'),
    ('fi','Финский','suomi'),
    ('fr','Французский','français'),
    ('he','Иврит','עברית'),
    ('hi','Хинди','हिन्दी'),
    ('hr','Хорватский','hrvatski'),
    ('hu','Венгерский','magyar'),
    ('id','Индонезийский','Indonesia'),
    ('it','Итальянский','italiano'),
    ('ja','Японский','日本語'),
    ('ko','Корейский','한국어'),
    ('la','Латинский','Latina'),
    ('lt','Литовский','lietuvių'),
    ('lv','Латышский','latviešu'),
    ('ms','Малайский','Bahasa Melayu'),
    ('nl','Нидерландский','Nederlands'),
    ('no','Норвежский','norsk'),
    ('pl','Польский','polski'),
    ('pt','Португальский','português'),
    ('ro','Румынский','română'),
    ('ru','Русский','русский'),
    ('sk','Словацкий','slovenčina'),
    ('sl','Словенский','slovenščina'),
    ('sr','Сербский','српски'),
    ('sv','Шведский','svenska'),
    ('th','Тайский','ไทย'),
    ('tr','Турецкий','Türkçe'),
    ('uk','Украинский','українська'),
    ('ur','Урду','اردو'),
    ('vi','Вьетнамский','Tiếng Việt'),
    ('zh','Китайский','中文'),
    ('af','Африкаанс','Afrikaans'),
    ('am','Амхарский','አማርኛ'),
    ('az','Азербайджанский','azərbaycan dili'),
    ('be','Белорусский','беларуская'),
    ('bs','Боснийский','bosanski'),
    ('ca','Каталанский','català'),
    ('cy','Валлийский','Cymraeg'),
    ('eu','Баскский','euskara'),
    ('gl','Галисийский','galego'),
    ('hy','Армянский','Հայերեն'),
    ('ka','Грузинский','ქართული'),
    ('kk','Казахский','қазақ тілі'),
    ('ky','Киргизский','кыргызча'),
    ('mk','Македонский','македонски'),
    ('mn','Монгольский','монгол'),
    ('sw','Суахили','Kiswahili'),
    ('uz','Узбекский','oʻzbekcha')
AS incoming
ON DUPLICATE KEY UPDATE name=incoming.name,native_name=incoming.native_name;
SQL
sql rizlet_db < repair_italian_fruit_deck.sql
sql rizlet_db <<'SQL'
INSERT INTO roles(name) SELECT 'Пользователь'
WHERE NOT EXISTS (SELECT 1 FROM roles WHERE name='Пользователь');
UPDATE user_roles ur
JOIN roles old_role ON old_role.role_id=ur.role_id AND old_role.name='user'
JOIN roles user_role ON user_role.name='Пользователь'
SET ur.role_id=user_role.role_id;
DELETE FROM roles WHERE name='user';
SQL
