#!/bin/sh
# Install prebuilt `adm` binary from GitHub Releases with SHA-256 verification.
#
# Usage:
#   curl -LsSf https://raw.githubusercontent.com/agentdomainmodel/adm/main/install.sh | sh
#
# Optional environment variables:
#   ADM_VERSION      Tag to install (e.g. v0.3.5). Defaults to the latest GitHub Release.
#   ADM_INSTALL_DIR  Destination directory. Defaults to "$HOME/.local/bin".
#   ADM_REPO         GitHub repository ("owner/repo"). Defaults to "agentdomainmodel/adm".
#   ADM_LIBC         Linux C library ("gnu" or "musl"). Auto-detected on Linux.

set -eu

REPO="${ADM_REPO:-agentdomainmodel/adm}"
INSTALL_DIR="${ADM_INSTALL_DIR:-$HOME/.local/bin}"

err() {
  printf 'error: %s\n' "$*" >&2
  exit 1
}

need_cmd() {
  command -v "$1" >/dev/null 2>&1 || err "required command not found: $1"
}

detect_linux_libc() {
  if [ -n "${ADM_LIBC:-}" ]; then
    case "$ADM_LIBC" in
      gnu|musl) printf '%s' "$ADM_LIBC"; return ;;
      *) err "unsupported ADM_LIBC value: $ADM_LIBC (expected 'gnu' or 'musl')" ;;
    esac
  fi

  if command -v ldd >/dev/null 2>&1; then
    ldd_out="$(ldd --version 2>&1 || true)"
    case "$ldd_out" in
      *musl*) printf 'musl'; return ;;
      *GLIBC*|*'GNU libc'*) printf 'gnu'; return ;;
    esac
  fi

  if [ -f /etc/alpine-release ]; then
    printf 'musl'
    return
  fi

  for musl_ld in /lib/ld-musl-*.so.1; do
    if [ -e "$musl_ld" ]; then
      printf 'musl'
      return
    fi
  done

  printf 'gnu'
}

detect_target() {
  os="$(uname -s)"
  arch="$(uname -m)"

  case "$os" in
    Darwin)
      case "$arch" in
        arm64|aarch64) printf 'aarch64-apple-darwin' ;;
        x86_64)        printf 'x86_64-apple-darwin' ;;
        *) err "unsupported macOS architecture: $arch" ;;
      esac
      ;;
    Linux)
      libc="$(detect_linux_libc)"
      case "$arch" in
        x86_64|amd64)  printf 'x86_64-unknown-linux-%s' "$libc" ;;
        aarch64|arm64) printf 'aarch64-unknown-linux-%s' "$libc" ;;
        *) err "unsupported Linux architecture: $arch" ;;
      esac
      ;;
    *)
      err "unsupported operating system: $os (for Windows, use install.ps1)"
      ;;
  esac
}

resolve_version() {
  if [ -n "${ADM_VERSION:-}" ]; then
    case "$ADM_VERSION" in
      v*) printf '%s' "$ADM_VERSION" ;;
      *)  printf 'v%s' "$ADM_VERSION" ;;
    esac
    return
  fi

  api_url="https://api.github.com/repos/${REPO}/releases/latest"
  tag="$(curl -fsSL "$api_url" \
    | sed -n 's/^[[:space:]]*"tag_name"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' \
    | head -n 1)"

  [ -n "$tag" ] || err "could not resolve latest release tag from ${api_url} (set ADM_VERSION=vX.Y.Z to specify a release)"
  printf '%s' "$tag"
}

sha256_file() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | awk '{print $1}'
  elif command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$1" | awk '{print $1}'
  else
    err "neither sha256sum nor shasum is installed; cannot verify checksum"
  fi
}

main() {
  need_cmd curl
  need_cmd tar
  need_cmd awk
  need_cmd mktemp

  target="$(detect_target)"
  tag="$(resolve_version)"
  archive="adm-${tag}-${target}.tar.gz"
  base_url="https://github.com/${REPO}/releases/download/${tag}"

  tmpdir="$(mktemp -d)"
  trap 'rm -rf "$tmpdir"' EXIT INT TERM

  printf 'Downloading %s (%s)...\n' "$archive" "$tag"
  curl -fsSL "${base_url}/${archive}" -o "${tmpdir}/${archive}"
  curl -fsSL "${base_url}/SHA256SUMS.txt" -o "${tmpdir}/SHA256SUMS.txt"

  expected="$(awk -v f="$archive" '$2 == f || $2 == ("*" f) { print $1; exit }' "${tmpdir}/SHA256SUMS.txt")"
  [ -n "$expected" ] || err "checksum entry for ${archive} not found in SHA256SUMS.txt"

  actual="$(sha256_file "${tmpdir}/${archive}")"
  if [ "$expected" != "$actual" ]; then
    err "SHA-256 mismatch for ${archive}: expected ${expected}, got ${actual}"
  fi
  printf 'Verified SHA-256 checksum.\n'

  tar -xzf "${tmpdir}/${archive}" -C "$tmpdir"
  bin_src="${tmpdir}/adm-${tag}-${target}/adm"
  [ -f "$bin_src" ] || err "extracted archive does not contain adm binary"

  mkdir -p "$INSTALL_DIR"
  install -m 755 "$bin_src" "${INSTALL_DIR}/adm"

  printf 'Installed adm %s to %s/adm\n' "$tag" "$INSTALL_DIR"
  case ":${PATH}:" in
    *":${INSTALL_DIR}:"*) ;;
    *)
      printf '\nNote: %s is not on your PATH. Add it to your shell profile:\n' "$INSTALL_DIR"
      printf '  export PATH="%s:$PATH"\n' "$INSTALL_DIR"
      ;;
  esac
}

main "$@"
