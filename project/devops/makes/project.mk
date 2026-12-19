COMPOSE_FILE := project/devops/docker-compose.yml

.PHONY: up 	down logs rebuild

up:
	docker compose -f $(COMPOSE_FILE) up -d

down:
	docker compose -f $(COMPOSE_FILE) down

logs:
	docker compose -f $(COMPOSE_FILE) logs -f

rebuild:
	docker builder prune -af --keep-storage 5GB
	docker compose -f $(COMPOSE_FILE) up -d --build