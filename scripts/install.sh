#!/usr/bin/env sh
# Taoh CLI Installer for macOS and Linux
# Installs the `taoh` binary directly into ~/.cargo/taoh/bin without manual configuration.
#
# Usage:
#   curl -fsSL https://raw.githubusercontent.com/barengs/taoh/main/scripts/install.sh | sh
#
# Optional environment variables:
#   TAOH_REPO         GitHub repository in "owner/repo" format (default: barengs/taoh)
#   TAOH_VERSION      Release tag to install, e.g. "v0.1.0" (default: latest)
#   TAOH_INSTALL_DIR  Installation root (default: $HOME/.cargo/taoh)

set -eu

REPO="${TAOH_REPO:-barengs/taoh}"
VERSION="${TAOH_VERSION:-latest}"
INSTALL_ROOT="${TAOH_INSTALL_DIR:-$HOME/.cargo/taoh}"
BIN_DIR="$INSTALL_ROOT/bin"
BIN_PATH="$BIN_DIR/taoh"

info() {
    printf '[taoh] %s\n' "$1"
}

fail() {
    printf '[taoh] error: %s\n' "$1" >&2
    exit 1
}

detect_target() {
    os="$(uname -s)"
    arch="$(uname -m)"

    case "$os" in
        Darwin) os_part="apple-darwin" ;;
        Linux)  os_part="unknown-linux-gnu" ;;
        *)      fail "Unsupported operating system: $os" ;;
    esac

    case "$arch" in
        x86_64|amd64)   arch_part="x86_64" ;;
        arm64|aarch64)  arch_part="aarch64" ;;
        *)              fail "Unsupported CPU architecture: $arch" ;;
    esac

    printf '%s-%s' "$arch_part" "$os_part"
}

ensure_path_configured() {
    export_line="export PATH=\"$BIN_DIR:\$PATH\""

    case ":${PATH:-}:" in
        *":$BIN_DIR:"*)
            return 0
            ;;
    esac

    updated=""
    for profile in "$HOME/.zshrc" "$HOME/.bashrc" "$HOME/.profile"; do
        if [ -f "$profile" ]; then
            if ! grep -F "$BIN_DIR" "$profile" >/dev/null 2>&1; then
                printf '\n# Taoh CLI\n%s\n' "$export_line" >> "$profile"
                updated="$profile"
            fi
        fi
    done

    if [ -z "$updated" ]; then
        shell_name="$(basename "${SHELL:-sh}")"
        if [ "$shell_name" = "zsh" ]; then
            target_profile="$HOME/.zshrc"
        else
            target_profile="$HOME/.profile"
        fi
        printf '\n# Taoh CLI\n%s\n' "$export_line" >> "$target_profile"
        updated="$target_profile"
    fi

    info "Added $BIN_DIR to PATH in $updated"
    info "Run 'export PATH=\"$BIN_DIR:\$PATH\"' or restart your terminal to use 'taoh'."
}

verify_checksum() {
    archive_path="$1"
    archive_name="$2"
    sums_url="$3"
    sums_path="$4"

    if ! curl -fsSL "$sums_url" -o "$sums_path" 2>/dev/null; then
        info "Warning: SHA256SUMS.txt not found for this release; skipping checksum verification."
        return 0
    fi

    expected="$(awk -v file="$archive_name" '$2 == file || $2 == ("*" file) { print $1; exit }' "$sums_path")"
    if [ -z "$expected" ]; then
        fail "Checksum entry for ${archive_name} missing from SHA256SUMS.txt."
    fi

    if command -v sha256sum >/dev/null 2>&1; then
        actual="$(sha256sum "$archive_path" | awk '{ print $1 }')"
    elif command -v shasum >/dev/null 2>&1; then
        actual="$(shasum -a 256 "$archive_path" | awk '{ print $1 }')"
    else
        info "Warning: neither sha256sum nor shasum found; skipping checksum verification."
        return 0
    fi

    if [ "$actual" != "$expected" ]; then
        fail "SHA-256 checksum mismatch for ${archive_name} (expected ${expected}, got ${actual})."
    fi

    info "Verified SHA-256 checksum for ${archive_name}."
}

install_from_release() {
    target="$1"
    archive="taoh-${target}.tar.gz"

    if [ "$VERSION" = "latest" ]; then
        base_url="https://github.com/${REPO}/releases/latest/download"
    else
        base_url="https://github.com/${REPO}/releases/download/${VERSION}"
    fi
    url="${base_url}/${archive}"
    sums_url="${base_url}/SHA256SUMS.txt"

    tmp_dir="$(mktemp -d)"
    trap 'rm -rf "$tmp_dir"' EXIT INT TERM

    info "Downloading Taoh CLI (${target}) from ${url}..."
    if ! curl -fsSL "$url" -o "$tmp_dir/$archive"; then
        return 1
    fi

    verify_checksum "$tmp_dir/$archive" "$archive" "$sums_url" "$tmp_dir/SHA256SUMS.txt"

    mkdir -p "$BIN_DIR"
    tar -xzf "$tmp_dir/$archive" -C "$tmp_dir"

    if [ -f "$tmp_dir/taoh" ]; then
        mv "$tmp_dir/taoh" "$BIN_PATH"
    else
        found="$(find "$tmp_dir" -maxdepth 3 -type f -name taoh | head -n 1 || true)"
        [ -n "$found" ] || fail "Archive did not contain a 'taoh' binary."
        mv "$found" "$BIN_PATH"
    fi

    chmod +x "$BIN_PATH"
    return 0
}

install_from_cargo_fallback() {
    if ! command -v cargo >/dev/null 2>&1; then
        fail "Prebuilt release download failed and 'cargo' is not installed. Install Rust from https://rustup.rs and retry."
    fi

    mkdir -p "$INSTALL_ROOT"
    if [ -f "./crates/taoh-cli/Cargo.toml" ]; then
        info "Installing Taoh CLI from local workspace into $INSTALL_ROOT..."
        cargo install --root "$INSTALL_ROOT" --path ./crates/taoh-cli --force
    else
        info "Installing Taoh CLI via Cargo into $INSTALL_ROOT..."
        cargo install --root "$INSTALL_ROOT" --git "https://github.com/${REPO}.git" taoh-cli --force
    fi
}

main() {
    target="$(detect_target)"
    info "Detected platform target: $target"

    if ! install_from_release "$target"; then
        info "Prebuilt archive unavailable for $target; falling back to Cargo build..."
        install_from_cargo_fallback
    fi

    ensure_path_configured
    info "Installed successfully at $BIN_PATH"
    "$BIN_PATH" version || true
}

main "$@"
