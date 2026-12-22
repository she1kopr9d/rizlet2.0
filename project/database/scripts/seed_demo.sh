#!/bin/sh
set -eu

if [ "$#" -ne 2 ] || ! printf '%s' "$1" | grep -Eq '^[1-9][0-9]*$' || ! printf '%s' "$2" | grep -Eq '^[1-9][0-9]*$'; then
    echo "Usage: $0 USER_ID_ONE USER_ID_TWO" >&2
    exit 2
fi
if [ "$1" = "$2" ]; then
    echo 'Use two different user IDs.' >&2
    exit 2
fi

script_dir=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
{
    printf 'SET @seed_user_one=%s; SET @seed_user_two=%s;\n' "$1" "$2"
    cat "$script_dir/seed_demo.sql"
} | docker exec -i mysql sh -c 'mysql --default-character-set=utf8mb4 -u"$MYSQL_USER" -p"$MYSQL_PASSWORD" "$MYSQL_DATABASE"'
