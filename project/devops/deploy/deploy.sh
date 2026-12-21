#!/usr/bin/env bash
set -Eeuo pipefail

state_dir="${XDG_STATE_HOME:-$HOME/.local/state}/rizlet"
config_dir="${XDG_CONFIG_HOME:-$HOME/.config}/rizlet"
repository="$state_dir/repository"
mkdir -p "$state_dir"
if [[ "${1:-}" != --locked ]]; then
    # Keep the lock in flock so detached Podman processes cannot inherit it.
    exec flock --nonblock --close "$state_dir/run.lock" /bin/bash "$0" --locked
fi

if [[ ! -d "$repository/.git" ]]; then
    git clone --single-branch --branch master \
        https://github.com/she1kopr9d/rizlet2.0.git "$repository"
fi
git -C "$repository" fetch --no-tags origin master
revision=$(git -C "$repository" rev-parse FETCH_HEAD)
previous=$(cat "$state_dir/deployed" 2>/dev/null || true)
listen="${RIZLET_LISTEN:-127.0.0.1:18085}"
health_url=http://127.0.0.1:${listen##*:}
mysql_image=docker.io/library/mysql:8.4

if [[ "$revision" == "$previous" ]]; then
    podman start rizlet-mysql rizlet-backend rizlet-frontend >/dev/null
    exit 0
fi

runs_url=https://api.github.com/repos/she1kopr9d/rizlet2.0/actions/workflows/ci.yml/runs
# Poll a fresh response so an earlier queued result cannot outlive the CI run.
runs=$(curl --fail --silent --show-error --max-time 20 --header 'Cache-Control: no-cache' \
    "$runs_url?branch=master&event=push&head_sha=$revision&per_page=1&_=$(date +%s)")
ci_status=$(python3 -c 'import json, sys
runs = json.load(sys.stdin)["workflow_runs"]
run = next((run for run in runs if run["head_sha"] == sys.argv[1]), None)
print((run["conclusion"] or run["status"]) if run else "no run found")' "$revision" <<< "$runs")
if [[ "$ci_status" != success ]]; then
    echo "Waiting for successful CI for $revision (GitHub reports: $ci_status)"
    exit 0
fi

git -C "$repository" checkout --detach "$revision"
project="$repository/project"
installed_script="$HOME/.local/lib/rizlet/deploy.sh"
revision_script="$project/devops/deploy/deploy.sh"
install -d "$HOME/.local/lib/rizlet" "$HOME/.config/systemd/user"
install -m 755 "$project/devops/deploy/deploy-trigger.py" "$HOME/.local/lib/rizlet/deploy-trigger.py"
install -m 644 "$project/devops/deploy/rizlet-deploy-trigger.service" "$HOME/.config/systemd/user/rizlet-deploy-trigger.service"
systemctl --user daemon-reload
systemctl --user enable --now rizlet-deploy-trigger.service
# Update the copy used by systemd only from a revision that passed CI.
if [[ "$0" -ef "$installed_script" ]] && ! cmp -s "$revision_script" "$installed_script"; then
    next_script=$(mktemp "${installed_script}.XXXXXX")
    trap 'rm -f -- "$next_script"' EXIT
    install -m 755 "$revision_script" "$next_script"
    mv -f -- "$next_script" "$installed_script"
    trap - EXIT
    exec /bin/bash "$installed_script" --locked
fi

for component in backend frontend; do
    image="localhost/rizlet-$component:$revision"
    if podman image exists "$image"; then
        continue
    fi
    if [[ "$component" == backend ]]; then
        podman build --tag "$image" --build-arg "RIZLET_BUILD_COMMIT=$revision" "$project/backend"
    elif [[ -f "$config_dir/frontend.env" ]]; then
        (
            umask 077
            context=$(mktemp -d)
            trap 'rm -rf "$context"' EXIT
            git -C "$repository" archive "$revision" project/frontend | tar -xf - -C "$context"
            cp "$config_dir/frontend.env" "$context/project/frontend/.env.production"
            podman build --tag "$image" "$context/project/frontend"
        )
    else
        podman build --tag "$image" "$project/$component"
    fi
done

podman network exists rizlet || podman network create rizlet
podman volume exists rizlet-mysql || podman volume create rizlet-mysql
if ! podman container exists rizlet-mysql; then
    podman run --detach --name rizlet-mysql --network rizlet --network-alias mysql \
        --restart unless-stopped --env-file "$config_dir/mysql.env" \
        --volume rizlet-mysql:/var/lib/mysql "$mysql_image" \
        --innodb-buffer-pool-size=256M
else
    podman start rizlet-mysql >/dev/null
fi

for ((attempt=1; attempt<=40; attempt++)); do
    if podman exec rizlet-mysql sh -c 'MYSQL_PWD="$MYSQL_PASSWORD" mysql -h127.0.0.1 -u"$MYSQL_USER" "$MYSQL_DATABASE" -e "SELECT 1"' >/dev/null 2>&1; then
        break
    fi
    if (( attempt == 40 )); then
        echo 'MySQL did not become ready' >&2
        exit 1
    fi
    sleep 3
done

podman run --rm --network rizlet --env-file "$config_dir/mysql.env" \
    --volume "$project/database/scripts:/schema:ro" --entrypoint sh \
    "$mysql_image" /schema/migrate.sh

start_application() {
    local version=$1
    local trigger_socket="${XDG_RUNTIME_DIR:-/run/user/$(id -u)}/rizlet-deploy-trigger.sock"
    podman run --detach --replace --name rizlet-backend --network rizlet \
        --network-alias backend --restart unless-stopped \
        --env-file "$config_dir/backend.env" --env RIZLET_ENVIRONMENT=production \
        --volume "$trigger_socket:/run/rizlet-deploy-trigger.sock:rw" \
        "localhost/rizlet-backend:$version" &&
    podman run --detach --replace --name rizlet-frontend --network rizlet \
        --restart unless-stopped --publish "$listen:80" "localhost/rizlet-frontend:$version"
}

check_application() {
    local status
    for ((attempt=1; attempt<=30; attempt++)); do
        if status=$(curl --silent --show-error --max-time 3 --output /dev/null \
            --write-out '%{http_code}' "$health_url/api/v1/auth/me" 2>/dev/null) &&
            [[ "$status" == 401 ]] && curl --fail --silent --max-time 3 "$health_url/" >/dev/null; then
            return 0
        fi
        sleep 2
    done
    return 1
}

if ! start_application "$revision" || ! check_application; then
    echo "Application failed to start at $revision" >&2
    podman logs --tail 30 rizlet-backend >&2 || true
    if [[ -n "$previous" ]]; then
        start_application "$previous" && check_application
    fi
    exit 1
fi

printf '%s\n' "$revision" > "$state_dir/deployed.new"
mv "$state_dir/deployed.new" "$state_dir/deployed"
echo "Deployed $revision"
