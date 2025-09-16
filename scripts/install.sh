#!/bin/bash
# RetroView Installation Script
# Supports multiple installation methods across platforms

set -euo pipefail

# Configuration
GITHUB_REPO="RetroView/RetroView"
BINARY_NAME="retroview"
INSTALL_DIR="/usr/local/bin"
TMP_DIR="/tmp/retroview-install"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Utility functions
log_info() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

log_success() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

log_warning() {
    echo -e "${YELLOW}[WARNING]${NC} $1"
}

log_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

# Detect system information
detect_system() {
    local os arch

    # Detect OS
    case "$(uname -s)" in
        Linux*) os="linux" ;;
        Darwin*) os="macos" ;;
        CYGWIN*|MINGW*|MSYS*) os="windows" ;;
        *)
            log_error "Unsupported operating system: $(uname -s)"
            exit 1
            ;;
    esac

    # Detect architecture
    case "$(uname -m)" in
        x86_64|amd64) arch="x86_64" ;;
        arm64|aarch64) arch="aarch64" ;;
        i386|i686) arch="i686" ;;
        *)
            log_error "Unsupported architecture: $(uname -m)"
            exit 1
            ;;
    esac

    echo "${os}-${arch}"
}

# Check if running as root
check_root() {
    if [[ $EUID -eq 0 ]]; then
        log_warning "Running as root. Installation will be system-wide."
        INSTALL_DIR="/usr/local/bin"
        return 0
    else
        log_info "Running as non-root user. Checking for sudo access..."
        if command -v sudo >/dev/null 2>&1 && sudo -n true 2>/dev/null; then
            log_info "Sudo access available for system installation."
            return 0
        else
            log_warning "No sudo access. Installing to user directory."
            INSTALL_DIR="$HOME/.local/bin"
            mkdir -p "$INSTALL_DIR"
            return 1
        fi
    fi
}

# Install system dependencies
install_dependencies() {
    local os="$1"

    case "$os" in
        linux*)
            if command -v apt-get >/dev/null 2>&1; then
                log_info "Installing dependencies using apt-get..."
                if [[ $EUID -eq 0 ]] || sudo -n true 2>/dev/null; then
                    ${SUDO_CMD:-} apt-get update -qq
                    ${SUDO_CMD:-} apt-get install -y libasound2 libpulse0 > /dev/null 2>&1 || true
                fi
            elif command -v yum >/dev/null 2>&1; then
                log_info "Installing dependencies using yum..."
                if [[ $EUID -eq 0 ]] || sudo -n true 2>/dev/null; then
                    ${SUDO_CMD:-} yum install -y alsa-lib pulseaudio-libs > /dev/null 2>&1 || true
                fi
            elif command -v pacman >/dev/null 2>&1; then
                log_info "Installing dependencies using pacman..."
                if [[ $EUID -eq 0 ]] || sudo -n true 2>/dev/null; then
                    ${SUDO_CMD:-} pacman -Sy --noconfirm alsa-lib libpulse > /dev/null 2>&1 || true
                fi
            fi
            ;;
        macos*)
            log_info "macOS detected. Audio dependencies should be available by default."
            ;;
        windows*)
            log_info "Windows detected. Audio dependencies should be available by default."
            ;;
    esac
}

# Get latest release version
get_latest_version() {
    local api_url="https://api.github.com/repos/${GITHUB_REPO}/releases/latest"

    if command -v curl >/dev/null 2>&1; then
        curl -s "$api_url" | grep '"tag_name":' | sed -E 's/.*"tag_name": "([^"]+)".*/\1/' | sed 's/^v//'
    elif command -v wget >/dev/null 2>&1; then
        wget -qO- "$api_url" | grep '"tag_name":' | sed -E 's/.*"tag_name": "([^"]+)".*/\1/' | sed 's/^v//'
    else
        log_error "Neither curl nor wget is available. Please install one of them."
        exit 1
    fi
}

# Download and install binary
install_binary() {
    local version="$1"
    local target="$2"
    local archive_ext
    local download_url
    local archive_name

    case "$target" in
        *windows*) archive_ext="zip" ;;
        *) archive_ext="tar.gz" ;;
    esac

    archive_name="retroview-${version}-${target}.${archive_ext}"
    download_url="https://github.com/${GITHUB_REPO}/releases/download/v${version}/${archive_name}"

    log_info "Downloading RetroView v${version} for ${target}..."
    log_info "URL: ${download_url}"

    # Create temporary directory
    rm -rf "$TMP_DIR"
    mkdir -p "$TMP_DIR"
    cd "$TMP_DIR"

    # Download archive
    if command -v curl >/dev/null 2>&1; then
        if ! curl -fsSL "$download_url" -o "$archive_name"; then
            log_error "Failed to download RetroView binary"
            exit 1
        fi
    elif command -v wget >/dev/null 2>&1; then
        if ! wget -q "$download_url" -O "$archive_name"; then
            log_error "Failed to download RetroView binary"
            exit 1
        fi
    else
        log_error "Neither curl nor wget is available"
        exit 1
    fi

    # Extract archive
    log_info "Extracting archive..."
    case "$archive_ext" in
        "tar.gz")
            tar -xzf "$archive_name"
            ;;
        "zip")
            if command -v unzip >/dev/null 2>&1; then
                unzip -q "$archive_name"
            else
                log_error "unzip command not available for extracting Windows archive"
                exit 1
            fi
            ;;
    esac

    # Find binary
    local binary_path
    if [[ "$target" == *windows* ]]; then
        binary_path="retroview.exe"
    else
        binary_path="retroview"
    fi

    if [[ ! -f "$binary_path" ]]; then
        log_error "Binary not found in archive"
        exit 1
    fi

    # Install binary
    log_info "Installing binary to ${INSTALL_DIR}..."
    if [[ $EUID -eq 0 ]] || [[ "$INSTALL_DIR" == "$HOME"* ]]; then
        cp "$binary_path" "${INSTALL_DIR}/${BINARY_NAME}"
        chmod +x "${INSTALL_DIR}/${BINARY_NAME}"
    else
        if ! sudo cp "$binary_path" "${INSTALL_DIR}/${BINARY_NAME}"; then
            log_error "Failed to install binary. Please check permissions."
            exit 1
        fi
        sudo chmod +x "${INSTALL_DIR}/${BINARY_NAME}"
    fi

    # Cleanup
    cd /
    rm -rf "$TMP_DIR"

    log_success "RetroView v${version} installed successfully!"
}

# Update PATH if necessary
update_path() {
    local shell_rc

    case "$SHELL" in
        */bash) shell_rc="$HOME/.bashrc" ;;
        */zsh) shell_rc="$HOME/.zshrc" ;;
        */fish) shell_rc="$HOME/.config/fish/config.fish" ;;
        *) shell_rc="$HOME/.profile" ;;
    esac

    if [[ "$INSTALL_DIR" == "$HOME/.local/bin" ]]; then
        if [[ ":$PATH:" != *":$INSTALL_DIR:"* ]]; then
            log_warning "$INSTALL_DIR is not in your PATH"
            log_info "Adding $INSTALL_DIR to PATH in $shell_rc"

            if [[ "$SHELL" == */fish ]]; then
                echo "set -gx PATH $INSTALL_DIR \$PATH" >> "$shell_rc"
            else
                echo "export PATH=\"$INSTALL_DIR:\$PATH\"" >> "$shell_rc"
            fi

            log_info "Please restart your shell or run: source $shell_rc"
        fi
    fi
}

# Verify installation
verify_installation() {
    if command -v "$BINARY_NAME" >/dev/null 2>&1; then
        log_success "Installation verified successfully!"
        log_info "RetroView version: $($BINARY_NAME --version 2>/dev/null || echo 'Version check failed')"
        log_info "Run '$BINARY_NAME --help' to see usage information"
    else
        log_warning "Binary installed but not found in PATH"
        log_info "Try running: ${INSTALL_DIR}/${BINARY_NAME} --help"
    fi
}

# Package manager installations
install_via_cargo() {
    if command -v cargo >/dev/null 2>&1; then
        log_info "Installing RetroView via Cargo..."
        cargo install retroview --features "audio,graphics"
        log_success "RetroView installed via Cargo!"
        return 0
    else
        return 1
    fi
}

# Display usage information
show_usage() {
    cat << EOF
RetroView Installation Script

Usage: $0 [OPTIONS]

OPTIONS:
    -h, --help          Show this help message
    -v, --version VER   Install specific version
    -d, --dir DIR       Install to custom directory
    --cargo             Install via Cargo package manager
    --no-deps           Skip installing system dependencies

EXAMPLES:
    $0                          Install latest version
    $0 --version 1.0.0         Install version 1.0.0
    $0 --dir ~/bin             Install to ~/bin
    $0 --cargo                 Install via Cargo

For more information, visit: https://github.com/${GITHUB_REPO}
EOF
}

# Parse command line arguments
parse_args() {
    while [[ $# -gt 0 ]]; do
        case $1 in
            -h|--help)
                show_usage
                exit 0
                ;;
            -v|--version)
                VERSION="$2"
                shift 2
                ;;
            -d|--dir)
                INSTALL_DIR="$2"
                shift 2
                ;;
            --cargo)
                USE_CARGO=true
                shift
                ;;
            --no-deps)
                SKIP_DEPS=true
                shift
                ;;
            *)
                log_error "Unknown option: $1"
                show_usage
                exit 1
                ;;
        esac
    done
}

# Main installation function
main() {
    local version target

    log_info "RetroView Installation Script"
    log_info "=============================="

    # Parse command line arguments
    parse_args "$@"

    # Try Cargo installation if requested
    if [[ "${USE_CARGO:-}" == "true" ]]; then
        if install_via_cargo; then
            exit 0
        else
            log_error "Cargo not available. Falling back to binary installation."
        fi
    fi

    # Detect system
    target=$(detect_system)
    log_info "Detected system: $target"

    # Check root/sudo
    if check_root; then
        SUDO_CMD="sudo"
    else
        SUDO_CMD=""
    fi

    # Install dependencies unless skipped
    if [[ "${SKIP_DEPS:-}" != "true" ]]; then
        install_dependencies "$target"
    fi

    # Get version
    if [[ -z "${VERSION:-}" ]]; then
        log_info "Fetching latest release information..."
        VERSION=$(get_latest_version)
        if [[ -z "$VERSION" ]]; then
            log_error "Could not determine latest version"
            exit 1
        fi
    fi

    log_info "Installing RetroView v${VERSION}"

    # Install binary
    install_binary "$VERSION" "$target"

    # Update PATH if needed
    update_path

    # Verify installation
    verify_installation

    log_success "Installation complete!"
    log_info ""
    log_info "Quick start:"
    log_info "  retroview --input demo --mode kaleidoscope    # Demo mode with GUI"
    log_info "  retroview --input demo --mode spectrum        # Demo mode console"
    log_info "  retroview --help                              # Show all options"
}

# Run main function with all arguments
main "$@"