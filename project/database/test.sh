#!/bin/sh
# Disposable MySQL instance. Never points at the application's volume.
set -eu
cd "$(dirname "$0")"
password=$(openssl rand -hex 16)
db=$(docker run -d -p 127.0.0.1::3306 -e MYSQL_ROOT_PASSWORD="$password" -e MYSQL_DATABASE=rizlet_db mysql:8.4)
trap 'docker rm -fv "$db" >/dev/null' EXIT
port=$(docker port "$db" 3306/tcp | cut -d: -f2)
for i in $(seq 1 60); do
    if docker exec "$db" mysqladmin ping -h127.0.0.1 --silent 2>/dev/null; then break; fi
    sleep 1
done
docker cp scripts "$db:/schema"
for attempt in 1 2; do
    docker exec -e MYSQL_HOST=localhost "$db" sh /schema/migrate.sh
done
sed 's/rizlet_db/rizlet_test/g' scripts/rizlet.sql | docker exec -i -e MYSQL_PWD="$password" "$db" mysql -uroot
sed 's/rizlet_db/rizlet_seed_test/g' scripts/rizlet.sql | docker exec -i -e MYSQL_PWD="$password" "$db" mysql -uroot
docker exec -i -e MYSQL_PWD="$password" "$db" mysql -uroot rizlet_seed_test <<'SQL'
INSERT INTO languages(code,name,native_name) VALUES ('en','English','English'),('ru','Russian','русский');
INSERT INTO users(username,email,password_hash,display_name) VALUES
    ('seed-one','seed-one@example.test','test-hash','Seed One'),
    ('seed-two','seed-two@example.test','test-hash','Seed Two');
SET @seed_user_one=1;
SET @seed_user_two=2;
SOURCE /schema/seed_demo.sql;
SOURCE /schema/seed_demo.sql;
SQL
seed_counts=$(docker exec -e MYSQL_PWD="$password" "$db" mysql -uroot -N -B rizlet_seed_test -e "SELECT GROUP_CONCAT(card_count ORDER BY card_count SEPARATOR ',') FROM (SELECT d.title,COUNT(c.card_id) card_count FROM decks d JOIN cards c USING(deck_id) WHERE d.title IN ('DEMO: five cards','DEMO: fifteen cards') GROUP BY d.title) demo")
[ "$seed_counts" = '5,15' ] || { echo "Unexpected idempotent demo seed counts: $seed_counts" >&2; exit 1; }
cd ../backend
RIZLET_TEST_DATABASE_URL="mysql://root:$password@127.0.0.1:$port/rizlet_test" cargo test --locked -- --include-ignored
