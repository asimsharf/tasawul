.PHONY: help build test clean up down migrate

help:
	@echo "Available commands:"
	@echo "  make up          - Start Docker containers"
	@echo "  make down        - Stop Docker containers"
	@echo "  make build       - Build the project"
	@echo "  make test        - Run tests"
	@echo "  make clean       - Clean build artifacts"
	@echo "  make migrate     - Run database migrations"

up:
	docker-compose up -d

down:
	docker-compose down

build:
	cargo build --release

test:
	cargo test

clean:
	cargo clean

migrate:
	sqlx migrate run

