#!/usr/bin/env pwsh
# setup.ps1 - Clone and customize the Rust CLI template
# Usage: .\setup.ps1 -Name "my-awesome-cli" [-Path "C:\projects"]

param(
    [Parameter(Mandatory=$true, HelpMessage="Name of your new CLI project (e.g., 'my-awesome-cli')")]
    [string]$Name,
    
    [Parameter(Mandatory=$false, HelpMessage="Directory to create the project in (default: current directory)")]
    [string]$Path = ".",
    
    [Parameter(Mandatory=$false, HelpMessage="Your name for the author field")]
    [string]$Author = "",
    
    [Parameter(Mandatory=$false, HelpMessage="Your GitHub username")]
    [string]$GitHub = "",
    
    [Parameter(Mandatory=$false, HelpMessage="Skip git initialization")]
    [switch]$NoGit
)

# Colors
function Write-ColorOutput($ForegroundColor) {
    $fc = $host.UI.RawUI.ForegroundColor
    $host.UI.RawUI.ForegroundColor = $ForegroundColor
    if ($args) {
        Write-Output $args
    }
    $host.UI.RawUI.ForegroundColor = $fc
}

function Write-Success { Write-Host "✅ $args" -ForegroundColor Green }
function Write-Info { Write-Host "ℹ️  $args" -ForegroundColor Cyan }
function Write-Step { Write-Host "▶️  $args" -ForegroundColor Yellow }
function Write-Error { Write-Host "❌ $args" -ForegroundColor Red }

# Header
Write-Host ""
Write-Host "╔═══════════════════════════════════════════════════════════╗" -ForegroundColor Cyan
Write-Host "║       🦀 Rust CLI Template - Project Setup Script         ║" -ForegroundColor Cyan
Write-Host "╚═══════════════════════════════════════════════════════════╝" -ForegroundColor Cyan
Write-Host ""

# Validate name
if ($Name -notmatch '^[a-z][a-z0-9_-]*$') {
    Write-Error "Invalid project name: '$Name'"
    Write-Host "  Project name must:"
    Write-Host "  - Start with a lowercase letter"
    Write-Host "  - Contain only lowercase letters, numbers, hyphens, or underscores"
    exit 1
}

# Create snake_case and PascalCase versions
$SnakeName = $Name -replace '-', '_'
$PascalName = ($Name -split '[-_]' | ForEach-Object { $_.Substring(0,1).ToUpper() + $_.Substring(1) }) -join ''

Write-Info "Project name: $Name"
Write-Info "Snake case: $SnakeName"
Write-Info "Pascal case: $PascalName"
Write-Host ""

# Resolve path
$FullPath = Join-Path (Resolve-Path $Path) $Name

if (Test-Path $FullPath) {
    Write-Error "Directory already exists: $FullPath"
    exit 1
}

# Clone repository
Write-Step "Cloning template repository..."
try {
    git clone --depth 1 https://github.com/maithaen/template-rust-cli.git $FullPath 2>&1 | Out-Null
    if ($LASTEXITCODE -ne 0) {
        throw "Git clone failed"
    }
    Write-Success "Repository cloned to $FullPath"
} catch {
    Write-Error "Failed to clone repository: $_"
    exit 1
}

# Change to project directory
Set-Location $FullPath

# Remove .git directory
Write-Step "Removing template git history..."
Remove-Item -Recurse -Force .git
Write-Success "Git history removed"

# Update Cargo.toml
Write-Step "Updating Cargo.toml..."
$cargoToml = Get-Content "Cargo.toml" -Raw

# Replace package name
$cargoToml = $cargoToml -replace 'name = "my-cli"', "name = `"$Name`""
$cargoToml = $cargoToml -replace 'name = "my_cli"', "name = `"$SnakeName`""

# Replace binary name
$cargoToml = $cargoToml -replace 'name = "my-cli"', "name = `"$Name`""

# Replace description
$cargoToml = $cargoToml -replace 'description = ".*"', "description = `"$PascalName - A Rust CLI application`""

# Replace repository URL
if ($GitHub) {
    $cargoToml = $cargoToml -replace 'repository = ".*"', "repository = `"https://github.com/$GitHub/$Name`""
    $cargoToml = $cargoToml -replace 'authors = \[".*"\]', "authors = [`"$Author <$GitHub@users.noreply.github.com>`"]"
} elseif ($Author) {
    $cargoToml = $cargoToml -replace 'authors = \[".*"\]', "authors = [`"$Author`"]"
}

# Reset version
$cargoToml = $cargoToml -replace 'version = ".*"', 'version = "0.1.0"'

$cargoToml | Set-Content "Cargo.toml" -NoNewline
Write-Success "Cargo.toml updated"

# Update binary name in Cargo.toml [[bin]] section
$cargoToml = Get-Content "Cargo.toml" -Raw
$cargoToml = $cargoToml -replace '\[\[bin\]\]\s*name = "my-cli"', "[[bin]]`nname = `"$Name`""
$cargoToml | Set-Content "Cargo.toml" -NoNewline

# Update src/main.rs
Write-Step "Updating src/main.rs..."
$mainRs = Get-Content "src/main.rs" -Raw
$mainRs = $mainRs -replace 'use my_cli::', "use ${SnakeName}::"
$mainRs | Set-Content "src/main.rs" -NoNewline
Write-Success "src/main.rs updated"

# Update src/cli.rs
Write-Step "Updating src/cli.rs..."
$cliRs = Get-Content "src/cli.rs" -Raw
$cliRs = $cliRs -replace 'name = "my-cli"', "name = `"$Name`""
$cliRs = $cliRs -replace 'A modern Rust CLI application template', "$PascalName CLI"
$cliRs = $cliRs -replace 'A production-ready Rust CLI template.*argument parsing, rich terminal UI, and modular architecture\.', "$PascalName - A modern Rust CLI application."
$cliRs | Set-Content "src/cli.rs" -NoNewline
Write-Success "src/cli.rs updated"

# Update tests/integration_test.rs
Write-Step "Updating tests/integration_test.rs..."
$testRs = Get-Content "tests/integration_test.rs" -Raw
$testRs = $testRs -replace 'cargo_bin\("my-cli"\)', "cargo_bin(`"$Name`")"
$testRs = $testRs -replace 'production-ready Rust CLI template', "$PascalName"
$testRs | Set-Content "tests/integration_test.rs" -NoNewline
Write-Success "tests/integration_test.rs updated"

# Update Makefile
Write-Step "Updating Makefile..."
$makefile = Get-Content "Makefile" -Raw
$makefile = $makefile -replace 'BINARY_NAME := my-cli', "BINARY_NAME := $Name"
$makefile | Set-Content "Makefile" -NoNewline
Write-Success "Makefile updated"

# Update README.md
Write-Step "Updating README.md..."
$readme = Get-Content "README.md" -Raw
$readme = $readme -replace '# 🦀 My CLI - Rust CLI Template', "# 🦀 $PascalName"
$readme = $readme -replace 'my-cli', $Name
$readme = $readme -replace 'my_cli', $SnakeName
if ($GitHub) {
    $readme = $readme -replace 'maithaen/template-rust-cli', "$GitHub/$Name"
}
$readme | Set-Content "README.md" -NoNewline
Write-Success "README.md updated"

# Update LICENSE
Write-Step "Updating LICENSE..."
$license = Get-Content "LICENSE" -Raw
$currentYear = Get-Date -Format "yyyy"
if ($Author) {
    $license = $license -replace 'Copyright \(c\) \d+ \w+', "Copyright (c) $currentYear $Author"
} else {
    $license = $license -replace 'Copyright \(c\) \d+ \w+', "Copyright (c) $currentYear"
}
$license | Set-Content "LICENSE" -NoNewline
Write-Success "LICENSE updated"

# Remove setup scripts from the new project
Write-Step "Cleaning up setup scripts..."
if (Test-Path "setup.ps1") { Remove-Item "setup.ps1" }
if (Test-Path "setup.sh") { Remove-Item "setup.sh" }
Write-Success "Setup scripts removed"

# Initialize git
if (-not $NoGit) {
    Write-Step "Initializing git repository..."
    git init | Out-Null
    git add . | Out-Null
    git commit -m "Initial commit: $PascalName from template" | Out-Null
    Write-Success "Git repository initialized"
}

# Build project to verify
Write-Step "Building project to verify setup..."
cargo build 2>&1 | Out-Null
if ($LASTEXITCODE -eq 0) {
    Write-Success "Project builds successfully!"
} else {
    Write-Error "Build failed. Please check the error messages above."
}

# Done!
Write-Host ""
Write-Host "╔═══════════════════════════════════════════════════════════╗" -ForegroundColor Green
Write-Host "║                    🎉 Setup Complete!                     ║" -ForegroundColor Green
Write-Host "╚═══════════════════════════════════════════════════════════╝" -ForegroundColor Green
Write-Host ""
Write-Host "  📁 Project created at: " -NoNewline; Write-Host "$FullPath" -ForegroundColor Cyan
Write-Host ""
Write-Host "  🚀 Next steps:" -ForegroundColor Yellow
Write-Host "     cd $Name"
Write-Host "     cargo run -- --help"
Write-Host "     cargo run -- demo"
Write-Host ""
Write-Host "  📚 Available commands:" -ForegroundColor Yellow
Write-Host "     make help          # Show all make commands"
Write-Host "     make dev           # Full development cycle"
Write-Host "     make test          # Run tests"
Write-Host ""
