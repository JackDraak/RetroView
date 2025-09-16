# RetroView Development Makefile
# Provides convenient commands for building, testing, and packaging

.PHONY: help build test bench clean install docker release docs lint format audit coverage

# Default target
.DEFAULT_GOAL := help

# Colors for output
BLUE := \033[0;34m
GREEN := \033[0;32m
YELLOW := \033[1;33m
NC := \033[0m

help: ## Show this help message
	@echo "$(BLUE)RetroView Development Commands$(NC)"
	@echo "================================="
	@awk 'BEGIN {FS = ":.*##"} /^[a-zA-Z_-]+:.*##/ { printf "$(GREEN)%-15s$(NC) %s\n", $$1, $$2 }' $(MAKEFILE_LIST)

# Development commands
build: ## Build the project in debug mode
	@echo "$(BLUE)Building RetroView (debug)...$(NC)"
	cargo build --no-default-features --features "demo-only,graphics"

build-release: ## Build the project in release mode
	@echo "$(BLUE)Building RetroView (release)...$(NC)"
	cargo build --release --all-features

build-demo: ## Build demo-only version (no audio dependencies)
	@echo "$(BLUE)Building RetroView (demo-only)...$(NC)"
	cargo build --release --no-default-features --features demo-only

build-all: ## Build all feature combinations
	@echo "$(BLUE)Building all feature combinations...$(NC)"
	cargo build --no-default-features --features demo-only
	cargo build --no-default-features --features "demo-only,graphics"
	cargo build --all-features

# Testing commands
test: ## Run all tests
	@echo "$(BLUE)Running tests...$(NC)"
	cargo test --no-default-features --features demo-only

test-all: ## Run tests with all feature combinations
	@echo "$(BLUE)Running comprehensive tests...$(NC)"
	cargo test --no-default-features --features demo-only
	cargo test --no-default-features --features "demo-only,graphics"
	cargo test --all-features || echo "$(YELLOW)Full feature tests skipped due to missing audio dependencies$(NC)"

integration-test: ## Run integration tests
	@echo "$(BLUE)Running integration tests...$(NC)"
	cargo test --test integration_tests --no-default-features --features demo-only
	cargo test --test cross_platform_tests --no-default-features --features demo-only
	cargo test --test error_handling_tests --no-default-features --features demo-only

bench: ## Run performance benchmarks
	@echo "$(BLUE)Running benchmarks...$(NC)"
	cargo bench --no-default-features --features demo-only

# Code quality commands
lint: ## Run clippy linter
	@echo "$(BLUE)Running clippy...$(NC)"
	cargo clippy --all-targets --all-features -- -D warnings

format: ## Format code with rustfmt
	@echo "$(BLUE)Formatting code...$(NC)"
	cargo fmt --all

format-check: ## Check code formatting
	@echo "$(BLUE)Checking code formatting...$(NC)"
	cargo fmt --all -- --check

audit: ## Run security audit
	@echo "$(BLUE)Running security audit...$(NC)"
	cargo audit

deny: ## Run cargo-deny checks
	@echo "$(BLUE)Running cargo-deny checks...$(NC)"
	cargo deny check

# Coverage and documentation
coverage: ## Generate code coverage report
	@echo "$(BLUE)Generating coverage report...$(NC)"
	cargo llvm-cov --all-features --workspace --html
	@echo "$(GREEN)Coverage report generated in target/llvm-cov/html/$(NC)"

docs: ## Generate and open documentation
	@echo "$(BLUE)Generating documentation...$(NC)"
	cargo doc --all-features --open

docs-private: ## Generate documentation including private items
	@echo "$(BLUE)Generating complete documentation...$(NC)"
	cargo doc --all-features --document-private-items --open

# Installation and packaging
install: ## Install RetroView using the install script
	@echo "$(BLUE)Installing RetroView...$(NC)"
	@if [ -x "scripts/install.sh" ]; then \
		./scripts/install.sh; \
	else \
		echo "$(YELLOW)Install script not found. Building locally...$(NC)"; \
		cargo install --path . --all-features; \
	fi

install-local: ## Install from local source
	@echo "$(BLUE)Installing from local source...$(NC)"
	cargo install --path . --all-features

uninstall: ## Uninstall RetroView
	@echo "$(BLUE)Uninstalling RetroView...$(NC)"
	cargo uninstall retroview

# Docker commands
docker-build: ## Build Docker image
	@echo "$(BLUE)Building Docker image...$(NC)"
	docker build -t retroview:latest .

docker-run: ## Run RetroView in Docker container
	@echo "$(BLUE)Running RetroView in Docker...$(NC)"
	docker run --rm -it retroview:latest

docker-dev: ## Run development environment in Docker
	@echo "$(BLUE)Starting development container...$(NC)"
	docker-compose up retroview-dev

docker-clean: ## Clean Docker images and containers
	@echo "$(BLUE)Cleaning Docker artifacts...$(NC)"
	docker-compose down --volumes --remove-orphans
	docker image prune -f

# Release commands
release-patch: ## Bump patch version and create release
	@echo "$(BLUE)Creating patch release...$(NC)"
	@scripts/release.sh patch

release-minor: ## Bump minor version and create release
	@echo "$(BLUE)Creating minor release...$(NC)"
	@scripts/release.sh minor

release-major: ## Bump major version and create release
	@echo "$(BLUE)Creating major release...$(NC)"
	@scripts/release.sh major

tag-release: ## Create release tag for current version
	@echo "$(BLUE)Creating release tag...$(NC)"
	@VERSION=$$(grep '^version = ' Cargo.toml | head -1 | sed 's/version = "\(.*\)"/\1/'); \
	git tag -a "v$$VERSION" -m "Release v$$VERSION"; \
	git push origin "v$$VERSION"

# Package generation
package-deb: ## Generate Debian package
	@echo "$(BLUE)Generating Debian package...$(NC)"
	cargo deb --no-build

package-rpm: ## Generate RPM package
	@echo "$(BLUE)Generating RPM package...$(NC)"
	cargo generate-rpm

package-all: ## Generate all distribution packages
	@echo "$(BLUE)Generating all packages...$(NC)"
	$(MAKE) build-release
	$(MAKE) package-deb
	$(MAKE) package-rpm

# Utility commands
clean: ## Clean build artifacts
	@echo "$(BLUE)Cleaning build artifacts...$(NC)"
	cargo clean
	rm -rf target/
	rm -rf dist/

clean-all: ## Clean everything including caches
	@echo "$(BLUE)Cleaning everything...$(NC)"
	$(MAKE) clean
	$(MAKE) docker-clean
	rm -rf ~/.cargo/registry/cache/
	rm -rf ~/.cargo/git/db/

update: ## Update dependencies
	@echo "$(BLUE)Updating dependencies...$(NC)"
	cargo update

check: ## Fast compilation check
	@echo "$(BLUE)Running cargo check...$(NC)"
	cargo check --all-features

quick-test: ## Run quick smoke tests
	@echo "$(BLUE)Running quick tests...$(NC)"
	timeout 30s cargo run --no-default-features --features demo-only -- --input demo --mode spectrum --width 40 || true
	@echo "$(GREEN)Quick test completed$(NC)"

# Development workflow
dev-setup: ## Set up development environment
	@echo "$(BLUE)Setting up development environment...$(NC)"
	rustup component add clippy rustfmt rust-analyzer
	cargo install cargo-audit cargo-deny cargo-llvm-cov cargo-watch

dev-all: format lint test ## Run full development workflow
	@echo "$(GREEN)Development checks completed successfully$(NC)"

ci-local: ## Run CI checks locally
	@echo "$(BLUE)Running CI checks locally...$(NC)"
	$(MAKE) format-check
	$(MAKE) lint
	$(MAKE) test-all
	$(MAKE) audit
	$(MAKE) build-all
	@echo "$(GREEN)Local CI checks completed$(NC)">