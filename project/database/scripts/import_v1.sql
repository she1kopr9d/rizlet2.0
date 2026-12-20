SET time_zone = '+00:00';
SET SESSION sql_mode = 'STRICT_ALL_TABLES,NO_ENGINE_SUBSTITUTION';
START TRANSACTION;
INSERT INTO users(user_id, username, email, password_hash, display_name, created_at)
SELECT id, username, email, password_hash, username, created_at FROM rizlet_legacy.users;
INSERT INTO roles(role_id, name) SELECT id, verbose_name FROM rizlet_legacy.roles;
INSERT INTO permissions(permission_id, code, name)
SELECT id, code, verbose_name FROM rizlet_legacy.permissions;
INSERT INTO user_roles(role_id, user_id) SELECT role_id, user_id FROM rizlet_legacy.user_roles;
INSERT INTO role_permissions(role_id, permission_id)
SELECT role_id, permission_id FROM rizlet_legacy.role_permissions;
INSERT INTO refresh_tokens(token_id, user_id, token_hash, created_at, expires_at, revoked_at)
SELECT id, user_id, IF(CHAR_LENGTH(token_hash)=64, UNHEX(token_hash), NULL),
       created_at, expires_at, revoked_at FROM rizlet_legacy.refresh_tokens;
INSERT INTO rizlet_legacy.migration VALUES (TRUE);
COMMIT;
