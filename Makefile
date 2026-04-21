# World Factory Makefile

.PHONY: help build test run clean fmt clippy demo

# Default target
help:
	@echo "World Factory - Procedural World Generation"
	@echo ""
	@echo "Targets:"
	@echo "  make build      Build the project (release mode)"
	@echo "  make test       Run all tests"
	@echo "  make run        Build and run the server"
	@echo "  make demo       Build, run, and create a demo world"
	@echo "  make clean      Clean build artifacts"
	@echo "  make fmt        Format code"
	@echo "  make clippy     Run clippy linter"
	@echo ""
	@echo "Server runs on http://localhost:3000"

build:
	cargo build --release

test:
	cargo test

run:
	cargo run

demo: build
	./scripts/run.sh --demo

clean:
	cargo clean
	find . -name "*.wfw" -delete 2>/dev/null || true

fmt:
	cargo fmt

clippy:
	cargo clippy --all-targets -- -D warnings

# Quick server start (assumes already built)
server:
	./target/release/world-factory

# Generate a test world via curl
test-world:
	@curl -s -X POST http://localhost:3000/api/v1/worlds \
		-H "Content-Type: application/json" \
		-d '{"name": "Test World", "config": {"dimensions": {"width": 16, "height": 16}}}' | jq

# List all worlds
list-worlds:
	@curl -s http://localhost:3000/api/v1/worlds | jq

.DEFAULT_GOAL := help
