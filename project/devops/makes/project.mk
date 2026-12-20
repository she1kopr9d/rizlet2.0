COMPOSE_FILE := project/devops/docker-compose.yml

.PHONY: up down logs rebuild seed-demo

up:
	docker compose -f $(COMPOSE_FILE) up -d

down:
	docker compose -f $(COMPOSE_FILE) down

logs:
	docker compose -f $(COMPOSE_FILE) logs -f

rebuild:
	# Rebuild images, recreate every service, and remove orphan containers.
	# MySQL data is bind-mounted and remains in place across recreation.
	docker compose -f $(COMPOSE_FILE) up -d --build --force-recreate --remove-orphans
	# Remove only unused dangling images, then cap the shared BuildKit cache.
	docker image prune -f
	docker buildx prune --all --force --max-used-space 5GB

seed-demo:
	@test -n "$(USER1)" -a -n "$(USER2)" || { echo 'Usage: make seed-demo USER1=<existing-user-id> USER2=<existing-user-id>'; exit 2; }
	sh project/database/scripts/seed_demo.sh "$(USER1)" "$(USER2)"
