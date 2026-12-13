include project/devops/makes/project.mk
#include project/devops/makes/database.mk

.PHONY: help

help:
	@echo "Available commands:"
	@echo "  make up"
	@echo "  make down"
	@echo "  make logs"
	@echo "  make rebuild"