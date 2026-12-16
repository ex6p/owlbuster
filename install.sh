#!/bin/bash
# install.sh — auto-install owlbuster
# curl -fsSL https://raw.githubusercontent.com/ex6p/owlbuster/master/install.sh | bash

set -euo pipefail

REPO="ex6p/owlbuster"
BINARY_NAME="owlbuster"
INSTALL_DIR="${HOME}/.cargo/bin"

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m'

log() { echo -e "${GREEN}[+]${NC} $*"; }
warn() { echo -e "${YELLOW}[!]${NC} $*"; }
err() { echo -e "${RED}[-]${NC} $*"; exit 1; }

detect_arch() {
    local arch=$(uname -m)
    case $arch in
        x86_64) echo "x86_64" ;;
        aarch64|arm64) echo "aarch64" ;;
        armv7l) echo "armv7" ;;
        i686|i386) echo "i686" ;;
        *) err "Unsupported arch: $arch" ;;
    esac
}

detect_os() {
    local os=$(uname -s | tr '[:upper:]' '[:lower:]')
    case $os in
        linux) echo "linux" ;;
        darwin) echo "macos" ;;
        mingw*|msys*|cygwin*) echo "windows" ;;
        *) err "Unsupported OS: $os" ;;
    esac
}

has_cmd() { command -v "$1" >/dev/null 2>&1; }

install_rust() {
    if has_cmd rustc && has_cmd cargo; then
        log "Rust already installed: $(rustc --version)"
        return
    fi

    log "Installing Rust..."

    if has_cmd apt-get; then
        sudo apt-get update && sudo apt-get install -y curl build-essential
        curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    elif has_cmd dnf; then
        sudo dnf install -y curl gcc gcc-c++ make
        curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    elif has_cmd pacman; then
        sudo pacman -S --needed --noconfirm curl base-devel
        curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    elif has_cmd zypper; then
        sudo zypper install -y curl gcc gcc-c++ make
        curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    elif has_cmd apk; then
        sudo apk add curl build-base
        curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    elif has_cmd brew; then
        brew install rust
    elif has_cmd choco; then
        choco install rust -y
    elif has_cmd winget; then
        winget install --id Rustlang.Rust -e
    else
        err "No package manager found. Install Rust manually: https://rustup.rs"
    fi

    # shellcheck source=/dev/null
    source "${HOME}/.cargo/env"
    log "Rust installed: $(rustc --version)"
}

build_binary() {
    log "Building ${BINARY_NAME}..."

    local tmpdir=$(mktemp -d)
    trap "rm -rf ${tmpdir}" EXIT

    cd "${tmpdir}"

    if has_cmd git; then
        git clone --depth 1 "https://github.com/${REPO}.git" 2>/dev/null || {
            warn "Git clone failed, trying release download..."
            download_release
            return
        }
        cd owlbuster
    else
        warn "Git not found, downloading release..."
        download_release
        return
    fi

    cargo build --release
    cp "target/release/${BINARY_NAME}" "${INSTALL_DIR}/${BINARY_NAME}"
}

download_release() {
    local os=$(detect_os)
    local arch=$(detect_arch)
    local tag=$(curl -s "https://api.github.com/repos/${REPO}/releases/latest" | grep '"tag_name"' | cut -d'"' -f4)

    if [[ -z "$tag" ]]; then
        warn "Could not fetch latest release (rate limit?), building from source..."
        build_binary
        return
    fi

    local asset=""
    case "${os}-${arch}" in
        linux-x86_64) asset="owlbuster-x86_64-unknown-linux-gnu" ;;
        linux-aarch64) asset="owlbuster-aarch64-unknown-linux-gnu" ;;
        macos-x86_64) asset="owlbuster-x86_64-apple-darwin" ;;
        macos-aarch64) asset="owlbuster-aarch64-apple-darwin" ;;
        windows-x86_64) asset="owlbuster-x86_64-pc-windows-msvc.exe" ;;
        *) warn "No prebuilt for ${os}-${arch}, falling back to source build"; build_binary; return ;;
    esac

    log "Downloading ${asset} from ${tag}..."
    local url="https://github.com/${REPO}/releases/download/${tag}/${asset}"
    curl -fL "${url}" -o "${INSTALL_DIR}/${BINARY_NAME}$( [[ "$os" == "windows" ]] && echo .exe )" || {
        warn "Download failed, building from source..."
        build_binary
    }
}

ensure_path() {
    case ":${PATH}:" in
        *":${INSTALL_DIR}:"*) return ;;
    esac

    local shell_rc=""
    case "${SHELL##*/}" in
        bash) shell_rc="${HOME}/.bashrc" ;;
        zsh) shell_rc="${HOME}/.zshrc" ;;
        fish) shell_rc="${HOME}/.config/fish/config.fish" ;;
        *) shell_rc="${HOME}/.profile" ;;
    esac

    if [[ -f "${shell_rc}" ]]; then
        grep -q '${HOME}/.cargo/bin' "${shell_rc}" || echo 'export PATH="$HOME/.cargo/bin:$PATH"' >> "${shell_rc}"
        log "Added PATH to ${shell_rc}"
    fi

    export PATH="${INSTALL_DIR}:${PATH}"
}

main() {
    log "Installing ${BINARY_NAME}..."

    mkdir -p "${INSTALL_DIR}"
    install_rust
    ensure_path

    # Try prebuilt first, fallback to source
    if ! download_release 2>/dev/null; then
        build_binary
    fi

    chmod +x "${INSTALL_DIR}/${BINARY_NAME}"

    log "Done! Run: ${BINARY_NAME} --help"
    log "If command not found — restart terminal or: source ~/.cargo/env"
}

main "$@"