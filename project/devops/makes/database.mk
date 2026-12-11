COMPOSE_FILE := project/devops/docker-compose.db.yml

.PHONY: d-up d-down d-logs d-rebuild

d-up:
	docker compose -f $(COMPOSE_FILE) up -d

d-down:
	docker compose -f $(COMPOSE_FILE) down

d-logs:
	docker compose -f $(COMPOSE_FILE) logs -f

d-rebuild:
	docker compose -f $(COMPOSE_FILE) up -d --build