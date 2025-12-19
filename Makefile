# Makefile for my-cli Rust project
# Cross-platform compatible (Linux, macOS, Windows with make)

# Project settings
BINARY_NAME := my-cli
VERSION := $(shell grep '^version' Cargo.toml | head -1 | sed 's/.*"\(.*\)".*/\1/')

# Directories
TARGET_DIR := target
RELEASE_DIR := $(TARGET_DIR)/release
DEBUG_DIR := $(TARGET_DIR)/debug

# Colors for output
CYAN := \033[36m
GREEN := \033[32m
YELLOW := \033[33m
RED := \033[31m
RESET := \033[0m

.PHONY: all build release debug run test clean install uninstall fmt lint check doc help

# Default target
all: build

## Build

build: ## Build in debug mode
	@echo "$(CYAN)🔨 Building in debug mode...$(RESET)"
	cargo build
	@echo "$(GREEN)✅ Build complete: $(DEBUG_DIR)/$(BINARY_NAME)$(RESET)"

release: ## Build in release mode (optimized)
	@echo "$(CYAN)🚀 Building in release mode...$(RESET)"
	cargo build --release
	@echo "$(GREEN)✅ Release build complete: $(RELEASE_DIR)/$(BINARY_NAME)$(RESET)"

debug: build ## Alias for build

## Run

run: ## Run in debug mode
	@echo "$(CYAN)▶️  Running...$(RESET)"
	cargo run

run-release: release ## Run in release mode
	@echo "$(CYAN)▶️  Running release build...$(RESET)"
	./$(RELEASE_DIR)/$(BINARY_NAME)

demo: build ## Run the demo
	@echo "$(CYAN)🎨 Running demo...$(RESET)"
	cargo run -- demo

tui: build ## Run the TUI demo
	@echo "$(CYAN)📺 Running TUI demo...$(RESET)"
	cargo run -- tui

style: build ## Run the style demo
	@echo "$(CYAN)🎨 Running style demo...$(RESET)"
	cargo run -- style

progress: build ## Run the progress demo
	@echo "$(CYAN)📊 Running progress demo...$(RESET)"
	cargo run -- progress

prompts: build ## Run the prompts demo
	@echo "$(CYAN)🎯 Running prompts demo...$(RESET)"
	cargo run -- prompts

## Testing

test: ## Run all tests
	@echo "$(CYAN)🧪 Running tests...$(RESET)"
	cargo test
	@echo "$(GREEN)✅ All tests passed!$(RESET)"

test-verbose: ## Run tests with verbose output
	@echo "$(CYAN)🧪 Running tests (verbose)...$(RESET)"
	cargo test -- --nocapture

test-lib: ## Run only library tests
	@echo "$(CYAN)🧪 Running library tests...$(RESET)"
	cargo test --lib

test-integration: ## Run only integration tests
	@echo "$(CYAN)🧪 Running integration tests...$(RESET)"
	cargo test --test integration_test

## Code Quality

fmt: ## Format code
	@echo "$(CYAN)📝 Formatting code...$(RESET)"
	cargo fmt
	@echo "$(GREEN)✅ Code formatted!$(RESET)"

fmt-check: ## Check code formatting
	@echo "$(CYAN)📝 Checking code format...$(RESET)"
	cargo fmt -- --check

lint: ## Run clippy linter
	@echo "$(CYAN)🔍 Running clippy...$(RESET)"
	cargo clippy -- -D warnings
	@echo "$(GREEN)✅ No lint warnings!$(RESET)"

lint-fix: ## Run clippy and apply fixes
	@echo "$(CYAN)🔧 Running clippy with fixes...$(RESET)"
	cargo clippy --fix --allow-dirty --allow-staged

check: ## Check for compile errors (faster than build)
	@echo "$(CYAN)🔍 Checking for errors...$(RESET)"
	cargo check
	@echo "$(GREEN)✅ No errors!$(RESET)"

audit: ## Audit dependencies for vulnerabilities
	@echo "$(CYAN)🔒 Auditing dependencies...$(RESET)"
	cargo audit

## Documentation

doc: ## Generate documentation
	@echo "$(CYAN)📚 Generating documentation...$(RESET)"
	cargo doc --no-deps
	@echo "$(GREEN)✅ Documentation generated: $(TARGET_DIR)/doc/$(BINARY_NAME)/index.html$(RESET)"

doc-open: ## Generate and open documentation
	@echo "$(CYAN)📚 Generating and opening documentation...$(RESET)"
	cargo doc --no-deps --open

## Installation

install: release ## Install to ~/.cargo/bin
	@echo "$(CYAN)📦 Installing $(BINARY_NAME)...$(RESET)"
	cargo install --path .
	@echo "$(GREEN)✅ Installed to ~/.cargo/bin/$(BINARY_NAME)$(RESET)"

uninstall: ## Uninstall from ~/.cargo/bin
	@echo "$(CYAN)🗑️  Uninstalling $(BINARY_NAME)...$(RESET)"
	cargo uninstall $(BINARY_NAME)
	@echo "$(GREEN)✅ Uninstalled $(BINARY_NAME)$(RESET)"

## Cleanup

clean: ## Clean build artifacts
	@echo "$(CYAN)🧹 Cleaning build artifacts...$(RESET)"
	cargo clean
	@echo "$(GREEN)✅ Clean complete!$(RESET)"

## Cross-compilation

build-linux: ## Build for Linux (x86_64)
	@echo "$(CYAN)🐧 Building for Linux...$(RESET)"
	cargo build --release --target x86_64-unknown-linux-gnu

build-windows: ## Build for Windows (x86_64)
	@echo "$(CYAN)🪟 Building for Windows...$(RESET)"
	cargo build --release --target x86_64-pc-windows-msvc

build-macos: ## Build for macOS (x86_64)
	@echo "$(CYAN)🍎 Building for macOS...$(RESET)"
	cargo build --release --target x86_64-apple-darwin

build-all: build-linux build-windows build-macos ## Build for all platforms
	@echo "$(GREEN)✅ All platform builds complete!$(RESET)"

## Development

dev: fmt lint test build ## Full development cycle (format, lint, test, build)
	@echo "$(GREEN)✅ Development cycle complete!$(RESET)"

ci: fmt-check lint test ## CI pipeline (check format, lint, test)
	@echo "$(GREEN)✅ CI checks passed!$(RESET)"

watch: ## Watch for changes and run tests
	@echo "$(CYAN)👀 Watching for changes...$(RESET)"
	cargo watch -x test

watch-run: ## Watch for changes and run
	@echo "$(CYAN)👀 Watching for changes...$(RESET)"
	cargo watch -x run

## Info

version: ## Show project version
	@echo "$(BINARY_NAME) v$(VERSION)"

info: ## Show project info
	@echo "$(CYAN)📋 Project Info$(RESET)"
	@echo "  Name:    $(BINARY_NAME)"
	@echo "  Version: $(VERSION)"
	@echo "  Target:  $(shell rustc --version --verbose | grep host | cut -d' ' -f2)"
	@echo "  Rust:    $(shell rustc --version)"
	@echo "  Cargo:   $(shell cargo --version)"

deps: ## Show dependency tree
	@echo "$(CYAN)📦 Dependency tree$(RESET)"
	cargo tree

outdated: ## Check for outdated dependencies
	@echo "$(CYAN)📦 Checking for outdated dependencies...$(RESET)"
	cargo outdated

update: ## Update dependencies
	@echo "$(CYAN)📦 Updating dependencies...$(RESET)"
	cargo update
	@echo "$(GREEN)✅ Dependencies updated!$(RESET)"

## Help

help: ## Show this help message
	@echo "$(CYAN)🦀 $(BINARY_NAME) - Available Commands$(RESET)"
	@echo ""
	@grep -E '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) | sort | awk 'BEGIN {FS = ":.*?## "}; {printf "  $(GREEN)%-15s$(RESET) %s\n", $$1, $$2}'
	@echo ""
	@echo "$(YELLOW)Examples:$(RESET)"
	@echo "  make build      # Build in debug mode"
	@echo "  make release    # Build optimized release"
	@echo "  make test       # Run all tests"
	@echo "  make demo       # Run the UI demo"
	@echo "  make dev        # Full dev cycle"
