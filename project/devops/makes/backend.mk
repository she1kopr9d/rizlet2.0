COMPOSE_FILE := project/devops/docker-compose.yml

.PHONY: backend-up backend-down backend-logs backend-rebuild

backend-up:
	docker compose --env-file .env -f $(COMPOSE_FILE) up -d

backend-down:
	docker compose --env-file .env -f $(COMPOSE_FILE) down

backend-logs:
	docker compose --env-file .env -f $(COMPOSE_FILE) logs -f

backend-rebuild:
	docker compose --env-file .env -f $(COMPOSE_FILE) up -d --build