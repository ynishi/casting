.PHONY: help preflight publish test check build clean install doc release-check release release-patch release-minor

help:
	@echo "Available targets:"
	@echo "  make check          - Run cargo check"
	@echo "  make test           - Run all tests"
	@echo "  make build          - Build in debug mode"
	@echo "  make release-build  - Build in release mode"
	@echo "  make install        - Install casting to ~/.cargo/bin/"
	@echo "  make doc            - Generate and open documentation"
	@echo "  make clean          - Clean build artifacts"
	@echo "  make preflight      - Run all checks before release"
	@echo "  make release-check  - Dry-run release with cargo-release"
	@echo "  make release        - Release patch version (0.x.y -> 0.x.y+1)"
	@echo "  make release-patch  - Release patch version (same as release)"
	@echo "  make release-minor  - Release minor version (0.x.y -> 0.x+1.0)"
	@echo "  make publish        - Publish to crates.io"

check:
	@echo "🔍 Checking casting..."
	cargo check --all-targets --all-features

test:
	@echo "🧪 Running tests..."
	cargo test --all-targets --all-features
	cargo test --doc --all-features

build:
	@echo "🔨 Building casting (debug)..."
	cargo build

release-build:
	@echo "🔨 Building casting (release)..."
	cargo build --release

install:
	@echo "📦 Installing casting to ~/.cargo/bin/..."
	cargo install --path crates/casting-cli

doc:
	@echo "📚 Generating documentation..."
	cargo doc --all-features --no-deps --open

clean:
	@echo "🧹 Cleaning build artifacts..."
	cargo clean

preflight:
	@echo "🚦 Running preflight checks..."
	@echo ""
	@echo "1️⃣  Formatting code..."
	cargo fmt --all
	@echo ""
	@echo "2️⃣  Running clippy (auto-fix)..."
	cargo clippy --all-targets --all-features --fix --allow-dirty -- -D warnings
	@echo ""
	@echo "3️⃣  Running tests..."
	cargo test --all-targets --all-features
	@echo ""
	@echo "4️⃣  Building release binary..."
	cargo build --release
	@echo ""
	@echo "✅ All preflight checks passed!"

release-check:
	@echo "🔍 Dry-run release with cargo-release..."
	@echo ""
	@echo "Note: Install cargo-release if not already installed:"
	@echo "  cargo install cargo-release"
	@echo ""
	@echo "Checking patch release (0.x.y -> 0.x.y+1)..."
	cargo release patch

release-patch: preflight
	@echo "🚀 Releasing PATCH version with cargo-release..."
	@echo ""
	@echo "This will:"
	@echo "  - Update version numbers (0.x.y -> 0.x.y+1)"
	@echo "  - Create git commit and tag"
	@echo "  - (Publish step is manual, see make publish)"
	@echo ""
	@read -p "Continue? [y/N] " confirm && [ "$$confirm" = "y" ] || exit 1
	cargo release patch --execute --no-confirm --no-publish

release-minor: preflight
	@echo "🚀 Releasing MINOR version with cargo-release..."
	@echo ""
	@echo "This will:"
	@echo "  - Update version numbers (0.x.y -> 0.x+1.0)"
	@echo "  - Create git commit and tag"
	@echo "  - (Publish step is manual, see make publish)"
	@echo ""
	@read -p "Continue? [y/N] " confirm && [ "$$confirm" = "y" ] || exit 1
	cargo release minor --execute --no-confirm --no-publish

release: release-patch

# Manual publish (single crate)
publish: preflight
	@echo ""
	@echo "🚀 Publishing casting-cli to crates.io..."
	@echo ""
	@echo "  Running dry-run..."
	cargo publish -p casting-cli --dry-run
	@echo ""
	@echo "  ✓ Dry-run successful"
	@echo "  Publishing to crates.io..."
	cargo publish -p casting-cli
	@echo ""
	@echo "🎉 casting-cli has been successfully published to crates.io!"
