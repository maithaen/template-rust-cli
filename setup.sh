#!/bin/bash
# setup.sh - Clone and customize the Rust CLI template
# Usage: ./setup.sh <project-name> [options]
#
# Examples:
#   ./setup.sh my-awesome-cli
#   ./setup.sh my-awesome-cli --author "John Doe" --github johndoe
#   curl -sSL https://raw.githubusercontent.com/maithaen/template-rust-cli/main/setup.sh | bash -s -- my-awesome-cli

set -e

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
CYAN='\033[0;36m'
NC='\033[0m' # No Color

# Functions
success() { echo -e "${GREEN}✅ $1${NC}"; }
info() { echo -e "${CYAN}ℹ️  $1${NC}"; }
step() { echo -e "${YELLOW}▶️  $1${NC}"; }
error() { echo -e "${RED}❌ $1${NC}"; exit 1; }

# Header
echo ""
echo -e "${CYAN}╔═══════════════════════════════════════════════════════════╗${NC}"
echo -e "${CYAN}║       🦀 Rust CLI Template - Project Setup Script         ║${NC}"
echo -e "${CYAN}╚═══════════════════════════════════════════════════════════╝${NC}"
echo ""

# Parse arguments
NAME=""
AUTHOR=""
GITHUB=""
PATH_DIR="."
NO_GIT=false

while [[ $# -gt 0 ]]; do
    case $1 in
        --author)
            AUTHOR="$2"
            shift 2
            ;;
        --github)
            GITHUB="$2"
            shift 2
            ;;
        --path)
            PATH_DIR="$2"
            shift 2
            ;;
        --no-git)
            NO_GIT=true
            shift
            ;;
        --help|-h)
            echo "Usage: $0 <project-name> [options]"
            echo ""
            echo "Options:"
            echo "  --author <name>   Your name for the author field"
            echo "  --github <user>   Your GitHub username"
            echo "  --path <dir>      Directory to create project in (default: .)"
            echo "  --no-git          Skip git initialization"
            echo "  --help, -h        Show this help message"
            echo ""
            echo "Examples:"
            echo "  $0 my-awesome-cli"
            echo "  $0 my-cli --author \"John Doe\" --github johndoe"
            echo ""
            exit 0
            ;;
        -*)
            error "Unknown option: $1"
            ;;
        *)
            if [[ -z "$NAME" ]]; then
                NAME="$1"
            else
                error "Unexpected argument: $1"
            fi
            shift
            ;;
    esac
done

# Validate name
if [[ -z "$NAME" ]]; then
    error "Project name is required. Usage: $0 <project-name>"
fi

if [[ ! "$NAME" =~ ^[a-z][a-z0-9_-]*$ ]]; then
    error "Invalid project name: '$NAME'
  Project name must:
  - Start with a lowercase letter
  - Contain only lowercase letters, numbers, hyphens, or underscores"
fi

# Create name variants
SNAKE_NAME="${NAME//-/_}"
PASCAL_NAME=$(echo "$NAME" | sed -r 's/(^|[-_])([a-z])/\U\2/g')

info "Project name: $NAME"
info "Snake case: $SNAKE_NAME"
info "Pascal case: $PASCAL_NAME"
echo ""

# Resolve path
FULL_PATH="$(cd "$PATH_DIR" && pwd)/$NAME"

if [[ -d "$FULL_PATH" ]]; then
    error "Directory already exists: $FULL_PATH"
fi

# Check for required tools
command -v git >/dev/null 2>&1 || error "git is required but not installed"
command -v cargo >/dev/null 2>&1 || error "cargo is required but not installed"

# Clone repository
step "Cloning template repository..."
git clone --depth 1 https://github.com/maithaen/template-rust-cli.git "$FULL_PATH" >/dev/null 2>&1
success "Repository cloned to $FULL_PATH"

# Change to project directory
cd "$FULL_PATH"

# Remove .git directory
step "Removing template git history..."
rm -rf .git
success "Git history removed"

# Update Cargo.toml
step "Updating Cargo.toml..."
sed -i.bak "s/name = \"my-cli\"/name = \"$NAME\"/g" Cargo.toml
sed -i.bak "s/name = \"my_cli\"/name = \"$SNAKE_NAME\"/g" Cargo.toml
sed -i.bak "s/description = \".*\"/description = \"$PASCAL_NAME - A Rust CLI application\"/g" Cargo.toml
sed -i.bak 's/version = ".*"/version = "0.1.0"/g' Cargo.toml

if [[ -n "$GITHUB" ]]; then
    sed -i.bak "s|repository = \".*\"|repository = \"https://github.com/$GITHUB/$NAME\"|g" Cargo.toml
    if [[ -n "$AUTHOR" ]]; then
        sed -i.bak "s/authors = \[\".*\"\]/authors = [\"$AUTHOR <$GITHUB@users.noreply.github.com>\"]/g" Cargo.toml
    fi
elif [[ -n "$AUTHOR" ]]; then
    sed -i.bak "s/authors = \[\".*\"\]/authors = [\"$AUTHOR\"]/g" Cargo.toml
fi

rm -f Cargo.toml.bak
success "Cargo.toml updated"

# Update src/main.rs
step "Updating src/main.rs..."
sed -i.bak "s/use my_cli::/use ${SNAKE_NAME}::/g" src/main.rs
rm -f src/main.rs.bak
success "src/main.rs updated"

# Update src/cli.rs
step "Updating src/cli.rs..."
sed -i.bak "s/name = \"my-cli\"/name = \"$NAME\"/g" src/cli.rs
sed -i.bak "s/A modern Rust CLI application template/$PASCAL_NAME CLI/g" src/cli.rs
sed -i.bak "s/A production-ready Rust CLI template.*modular architecture\./$PASCAL_NAME - A modern Rust CLI application./g" src/cli.rs
rm -f src/cli.rs.bak
success "src/cli.rs updated"

# Update tests/integration_test.rs
step "Updating tests/integration_test.rs..."
sed -i.bak "s/cargo_bin(\"my-cli\")/cargo_bin(\"$NAME\")/g" tests/integration_test.rs
sed -i.bak "s/production-ready Rust CLI template/$PASCAL_NAME/g" tests/integration_test.rs
rm -f tests/integration_test.rs.bak
success "tests/integration_test.rs updated"

# Update Makefile
step "Updating Makefile..."
sed -i.bak "s/BINARY_NAME := my-cli/BINARY_NAME := $NAME/g" Makefile
rm -f Makefile.bak
success "Makefile updated"

# Update README.md
step "Updating README.md..."
sed -i.bak "s/# 🦀 My CLI - Rust CLI Template/# 🦀 $PASCAL_NAME/g" README.md
sed -i.bak "s/my-cli/$NAME/g" README.md
sed -i.bak "s/my_cli/$SNAKE_NAME/g" README.md
if [[ -n "$GITHUB" ]]; then
    sed -i.bak "s|maithaen/template-rust-cli|$GITHUB/$NAME|g" README.md
fi
rm -f README.md.bak
success "README.md updated"

# Update LICENSE
step "Updating LICENSE..."
YEAR=$(date +%Y)
if [[ -n "$AUTHOR" ]]; then
    sed -i.bak "s/Copyright (c) [0-9]* [a-zA-Z]*/Copyright (c) $YEAR $AUTHOR/g" LICENSE
else
    sed -i.bak "s/Copyright (c) [0-9]* [a-zA-Z]*/Copyright (c) $YEAR/g" LICENSE
fi
rm -f LICENSE.bak
success "LICENSE updated"

# Remove setup scripts
step "Cleaning up setup scripts..."
rm -f setup.ps1 setup.sh
success "Setup scripts removed"

# Initialize git
if [[ "$NO_GIT" = false ]]; then
    step "Initializing git repository..."
    git init >/dev/null 2>&1
    git add . >/dev/null 2>&1
    git commit -m "Initial commit: $PASCAL_NAME from template" >/dev/null 2>&1
    success "Git repository initialized"
fi

# Build project to verify
step "Building project to verify setup..."
if cargo build >/dev/null 2>&1; then
    success "Project builds successfully!"
else
    error "Build failed. Please check the error messages."
fi

# Done!
echo ""
echo -e "${GREEN}╔═══════════════════════════════════════════════════════════╗${NC}"
echo -e "${GREEN}║                    🎉 Setup Complete!                     ║${NC}"
echo -e "${GREEN}╚═══════════════════════════════════════════════════════════╝${NC}"
echo ""
echo -e "  📁 Project created at: ${CYAN}$FULL_PATH${NC}"
echo ""
echo -e "  ${YELLOW}🚀 Next steps:${NC}"
echo "     cd $NAME"
echo "     cargo run -- --help"
echo "     cargo run -- demo"
echo ""
echo -e "  ${YELLOW}📚 Available commands:${NC}"
echo "     make help          # Show all make commands"
echo "     make dev           # Full development cycle"
echo "     make test          # Run tests"
echo ""
