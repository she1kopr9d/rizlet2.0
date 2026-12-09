include project/devops/makes/backend.mk

.PHONY: help

help:
	@echo "Available commands:"
	@echo "  make backend-up"
	@echo "  make backend-down"
	@echo "  make backend-logs"
	@echo "  make backend-rebuild"