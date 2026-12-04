
#!/usr/bin/env bash

# set -euo pipefail

# Installation configuration
VERSION="2.32.10"
PREFIX="$HOME/.local"
BUILD_DIR="$HOME/.cache/sdl2-build"
ARCHIVE="SDL2-${VERSION}.tar.gz"
URL="https://github.com/libsdl-org/SDL/releases/download/release-${VERSION}/${ARCHIVE}"

echo "==> Checking build dependencies..."

for cmd in curl tar cmake make cc; do
    if ! command -v "$cmd" >/dev/null 2>&1; then
        echo "Error: $cmd is required but not installed."
        exit 1
    fi
done

mkdir -p "$BUILD_DIR"
cd "$BUILD_DIR"

echo "==> Downloading SDL2 ${VERSION}..."

curl -fL "$URL" -o "$ARCHIVE"

echo "==> Extracting source..."

tar -xzf "$ARCHIVE"

cd "SDL2-${VERSION}"

echo "==> Configuring SDL2..."

cmake -S . -B build \
    -DCMAKE_BUILD_TYPE=Release \
    -DCMAKE_INSTALL_PREFIX="$PREFIX" \
    -DCMAKE_INSTALL_LIBDIR=lib \
    -DSDL_SHARED=ON \
    -DSDL_STATIC=OFF \
    -DSDL_TEST=OFF

echo "==> Building SDL2..."

cmake --build build --parallel "$(nproc)"

echo "==> Installing SDL2 into $PREFIX..."

cmake --install build

echo "==> Configuring environment..."

PROFILE="$HOME/.bashrc"

if ! grep -q '# SDL2 rootless installation' "$PROFILE" 2>/dev/null; then
    cat >> "$PROFILE" <<'EOF'

# SDL2 rootless installation
export PATH="$HOME/.local/bin:$PATH"
export PKG_CONFIG_PATH="$HOME/.local/lib/pkgconfig:$PKG_CONFIG_PATH"
export LD_LIBRARY_PATH="$HOME/.local/lib:$LD_LIBRARY_PATH"
EOF
fi

echo
echo "==> SDL2 installation completed!"
echo
echo "Installed in: $PREFIX"
echo "Version: $VERSION"
echo
echo "Run this to load the environment:"
echo "source ~/.bashrc"
echo
echo "Verify installation:"
echo "pkg-config --modversion sdl2"