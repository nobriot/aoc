# List available recipes
default:
    @just --list

# Clean all build artifacts
clean:
    cargo clean

# Run benchmarks for solutions
bench:
    cargo bench

# Set up the development environment
dev:
    #!/usr/bin/env bash
    set -euo pipefail
    ok="\033[0;32m✓\033[0m"
    err="\033[0;31m✗\033[0m"
    info="\033[0;34m→\033[0m"
    missing=()

    # --- rustup & cargo ---
    if ! command -v rustup &>/dev/null; then
        echo -e "$err rustup not found — installing Rust"
        curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
    else
        echo -e "$ok rustup $(rustup --version 2>/dev/null | head -1 | awk '{print $2}')"
    fi

    if ! command -v cargo &>/dev/null; then
        echo -e "$err cargo not found"
        exit 1
    fi
    echo -e "$ok cargo $(cargo --version | awk '{print $2}')"

    # --- stable toolchain ---
    if ! rustup toolchain list | grep -q '^stable'; then
        echo -e "$info Installing stable toolchain..."
        rustup toolchain install stable
    fi
    echo -e "$ok stable toolchain"

    # --- nightly toolchain (needed for cargo +nightly fmt) ---
    if ! rustup toolchain list | grep -q '^nightly'; then
        echo -e "$info Installing nightly toolchain..."
        rustup toolchain install nightly
    fi
    echo -e "$ok nightly toolchain"

    # --- components: clippy, rustfmt, rust-analyzer, rust-src ---
    for comp in clippy rustfmt rust-analyzer rust-src; do
        if ! rustup component list --installed | grep -q "^${comp}"; then
            echo -e "$info Installing component $comp..."
            rustup component add "$comp"
        fi
        echo -e "$ok $comp"
    done

    # --- nightly rustfmt (for cargo +nightly fmt) ---
    if ! rustup component list --installed --toolchain nightly | grep -q "^rustfmt"; then
        echo -e "$info Installing nightly rustfmt..."
        rustup component add rustfmt --toolchain nightly
    fi
    echo -e "$ok nightly rustfmt"

    # --- verify build ---
    echo ""
    echo -e "$info Building workspace..."
    cargo build --workspace
    echo -e "$ok workspace builds"

    if [ ${#missing[@]} -gt 0 ]; then
        echo ""
        echo -e "$err Optional tools missing: ${missing[*]} (needed for deploy)"
    fi
    echo ""
    echo "Dev environment ready. Run 'just' to see available recipes."

# Run all workspace tests (unit + snapshot)
test:
    RUST_MIN_STACK=16777216 cargo test --workspace

# Lint: clippy + format
lint:
    cargo clippy --all-targets --all-features -- -D warnings
    cargo +nightly fmt --all
