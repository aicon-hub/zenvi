#!/usr/bin/env bash
# Zenvi installer for Linux.
#
# It detects the machine, downloads the build that matches it, verifies the
# published SHA-256, and only then installs. A machine it cannot support gets a
# clear refusal instead of a build that will not start.
#
# Fetch it, check its signature, then run it:
#   curl -fLO https://example.invalid/zenvi/install.sh
#   curl -fLO https://example.invalid/zenvi/install.sh.minisig
#   minisign -Vm install.sh -P <public key from the download page>
#   sh install.sh
#
#   sh install.sh --dry-run       # show what it detects, download nothing
set -euo pipefail

BASE_URL="${ZENVI_BASE_URL:-https://github.com/aicon-hub/zenvi/releases/download}"
PREFIX="${ZENVI_PREFIX:-$HOME/.local/opt/zenvi}"
BIN_DIR="${ZENVI_BIN_DIR:-$HOME/.local/bin}"
DRY_RUN=0
ARTIFACT_URL=""
SUMS_URL=""
ASSUME_YES=0
SYSTEM_WIDE=0

die() {
    printf 'zenvi: %s\n' "$1" >&2
    exit 1
}

note() {
    printf 'zenvi: %s\n' "$1"
}

# Only https is fetched. The check runs before curl is called.
require_https() {
    case "$1" in
        https://*) return 0 ;;
        *) die "refusing to download over anything but https: $1" ;;
    esac
}

detect_os() {
    local os
    os="$(uname -s)"
    [ "$os" = "Linux" ] || die "unsupported operating system: $os. This installer is for Linux; use the Windows script or the macOS app."
    printf 'linux'
}

detect_arch() {
    local arch
    arch="$(uname -m)"
    case "$arch" in
        x86_64|amd64) printf 'x86_64' ;;
        aarch64|arm64) printf 'aarch64' ;;
        *) die "unsupported architecture: $arch. Zenvi ships x86_64 and aarch64 builds." ;;
    esac
}

# Prints "major minor", or fails when the system is not glibc.
detect_glibc() {
    local line version
    line="$(getconf GNU_LIBC_VERSION 2>/dev/null || true)"
    [ -n "$line" ] || die "no glibc found (musl or an unknown libc). Zenvi's Linux builds need glibc 2.31 or newer."
    version="${line#glibc }"
    case "$version" in
        [0-9]*.[0-9]*) printf '%s' "$version" ;;
        *) die "could not read the glibc version from: $line" ;;
    esac
}

# glibc_at_least 2.35 2.31 -> true
glibc_at_least() {
    local have_major have_minor need_major need_minor
    have_major="${1%%.*}"
    have_minor="${1#*.}"
    have_minor="${have_minor%%.*}"
    need_major="${2%%.*}"
    need_minor="${2#*.}"
    need_minor="${need_minor%%.*}"
    if [ "$have_major" -gt "$need_major" ]; then return 0; fi
    if [ "$have_major" -lt "$need_major" ]; then return 1; fi
    [ "$have_minor" -ge "$need_minor" ]
}

detect_session() {
    if [ -n "${WAYLAND_DISPLAY:-}" ]; then
        printf 'wayland'
    elif [ -n "${DISPLAY:-}" ]; then
        printf 'x11'
    else
        printf 'headless'
    fi
}

MIN_GLIBC="2.31"

# The build name is derived from the detection, so the user never picks a file.
artifact_name() {
    local version arch
    version="$1"
    arch="$(detect_arch)"
    printf 'zenvi-%s-linux-%s.tar.gz' "$version" "$arch"
}

fetch() {
    local url dest
    url="$1"
    dest="$2"
    require_https "$url"
    curl -fsSL --proto '=https' --tlsv1.2 --retry 3 --retry-delay 2 -o "$dest" "$url" \
        || die "download failed: $url"
}

# Verifies the file against the published list before anything is unpacked.
verify_sha256() {
    local file sums expected actual name
    file="$1"
    sums="$2"
    name="$(basename "$file")"
    expected="$(grep -E "  ?\*?${name}\$" "$sums" | awk '{print $1}' | head -n1)"
    if [ -z "$expected" ]; then
        rm -f "$file"
        die "no checksum published for $name. Refusing to install an unverified file."
    fi
    actual="$(sha256sum "$file" | awk '{print $1}')"
    if [ "$expected" != "$actual" ]; then
        rm -f "$file"
        die "checksum mismatch for $name: expected $expected, got $actual. The download was deleted."
    fi
    note "checksum ok: $name"
}

install_artifact() {
    local file version dest
    file="$1"
    version="$2"
    dest="$PREFIX/$version"
    mkdir -p "$dest" "$BIN_DIR"
    tar -xzf "$file" -C "$dest" --strip-components=1
    ln -sf "$dest/zenvi" "$BIN_DIR/zenvi"
    note "installed to $dest"
    note "run: $BIN_DIR/zenvi"
    case ":$PATH:" in
        *":$BIN_DIR:"*) ;;
        *) note "add $BIN_DIR to your PATH to run zenvi by name" ;;
    esac
}

usage() {
    cat <<'EOF'
Zenvi installer for Linux.

  --version VERSION   install a specific version (default: latest release)
  --artifact URL      download this file instead of the release build
  --sums URL          checksum list to verify against
  --prefix DIR        install under DIR (default: ~/.local/opt/zenvi)
  --bin-dir DIR       where to link the zenvi command (default: ~/.local/bin)
  --system-wide       install under /opt and /usr/local/bin (needs sudo)
  --dry-run           print what was detected, download nothing
  --help              this text
EOF
}

main() {
    local version os arch glibc session tmp name url sums
    while [ $# -gt 0 ]; do
        case "$1" in
            --version) version="${2:-}"; shift 2 ;;
            --artifact) ARTIFACT_URL="${2:-}"; shift 2 ;;
            --sums) SUMS_URL="${2:-}"; shift 2 ;;
            --prefix) PREFIX="${2:-}"; shift 2 ;;
            --bin-dir) BIN_DIR="${2:-}"; shift 2 ;;
            --system-wide) SYSTEM_WIDE=1; PREFIX="/opt/zenvi"; BIN_DIR="/usr/local/bin"; shift ;;
            --dry-run) DRY_RUN=1; shift ;;
            --yes) ASSUME_YES=1; shift ;;
            --help|-h) usage; exit 0 ;;
            *) die "unknown option: $1. Run with --help." ;;
        esac
    done

    os="$(detect_os)"
    arch="$(detect_arch)"
    glibc="$(detect_glibc)"
    session="$(detect_session)"

    glibc_at_least "$glibc" "$MIN_GLIBC" \
        || die "glibc $glibc is older than the $MIN_GLIBC this build needs. Upgrade the distribution or build from source."

    note "system: $os $arch, glibc $glibc, $session session"

    if [ "$DRY_RUN" = "1" ]; then
        note "dry run: would install $arch build for glibc $MIN_GLIBC or newer into $PREFIX"
        exit 0
    fi

    version="${version:-${ZENVI_VERSION:-}}"
    [ -n "$version" ] || die "no version given. Pass --version, or use the install line from the download page."

    if [ -z "$ARTIFACT_URL" ]; then
        name="$(artifact_name "$version")"
        ARTIFACT_URL="$BASE_URL/v$version/$name"
    fi
    if [ -z "$SUMS_URL" ]; then
        SUMS_URL="$BASE_URL/v$version/SHA256SUMS"
    fi

    tmp="$(mktemp -d)"
    trap 'rm -rf "$tmp"' EXIT

    sums="$tmp/SHA256SUMS"
    fetch "$SUMS_URL" "$sums"

    url="$ARTIFACT_URL"
    fetch "$url" "$tmp/$(basename "$url")"

    verify_sha256 "$tmp/$(basename "$url")" "$sums"

    if [ "$SYSTEM_WIDE" = "1" ] && [ "$(id -u)" != "0" ]; then
        die "system-wide install needs root. Re-run with sudo, or drop --system-wide."
    fi

    install_artifact "$tmp/$(basename "$url")" "$version"
}

# Sourced by the test script, which calls the functions directly.
if [ "${ZENVI_SOURCE_ONLY:-0}" != "1" ]; then
    main "$@"
fi
