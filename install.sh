#!/bin/sh
# suikou を取得して導入する。
#
# 取得したアーカイブは、同じリリースの SHA256SUMS と照合してから展開する。
# 照合に失敗した場合は何も導入しない。出どころの証明は gh attestation verify
# で確かめられる。手順は README にある。
#
#   curl -fsSL https://raw.githubusercontent.com/KazuyoshiAkiyama/suikou/main/install.sh | sh
#   curl -fsSL .../install.sh | sh -s -- --version v0.3.0 --dir ~/bin
set -eu

REPO="KazuyoshiAkiyama/suikou"
VERSION="latest"
DIR="${HOME}/.local/bin"
TARGET=""

while [ $# -gt 0 ]; do
  case "$1" in
    --version) VERSION="$2"; shift 2 ;;
    --dir) DIR="$2"; shift 2 ;;
    --target) TARGET="$2"; shift 2 ;;
    -h|--help)
      echo "使い方: install.sh [--version <タグ>] [--dir <導入先>] [--target <三つ組>]"
      exit 0 ;;
    *) echo "不明な引数: $1" >&2; exit 2 ;;
  esac
done

die() { echo "suikou: $*" >&2; exit 1; }
need() { command -v "$1" >/dev/null 2>&1 || die "$1 が要る"; }

need tar
if command -v curl >/dev/null 2>&1; then
  fetch() { curl -fsSL "$1" -o "$2"; }
elif command -v wget >/dev/null 2>&1; then
  fetch() { wget -qO "$2" "$1"; }
else
  die "curl か wget が要る"
fi

# 走らせる環境に合う配布物を選ぶ。--target を与えた場合はそれに従う。
os=$(uname -s)
arch=$(uname -m)
if [ -n "$TARGET" ]; then
  target="$TARGET"
else
case "$os" in
  Linux)
    case "$arch" in
      x86_64|amd64) libc="gnu"
        # glibc が無い環境では musl 版を選ぶ。Alpine などが該当する。
        if ! ldd --version >/dev/null 2>&1; then libc="musl"; fi
        if [ -e /lib/ld-musl-x86_64.so.1 ]; then libc="musl"; fi
        target="x86_64-unknown-linux-$libc" ;;
      *) die "この CPU 向けの配布物が無い: $arch。ソースから入れる手順が README にある" ;;
    esac ;;
  Darwin)
    case "$arch" in
      arm64) target="aarch64-apple-darwin" ;;
      *) die "この CPU 向けの配布物が無い: $arch" ;;
    esac ;;
  *) die "この OS 向けの配布物が無い: $os。Windows は zip を手で展開する" ;;
esac
fi

if [ "$VERSION" = "latest" ]; then
  VERSION=$(fetch "https://api.github.com/repos/$REPO/releases/latest" /dev/stdout \
    | sed -n 's/.*"tag_name": *"\([^"]*\)".*/\1/p' | head -1)
  [ -n "$VERSION" ] || die "最新のタグを取れない"
fi

name="suikou-$VERSION-$target"
base="https://github.com/$REPO/releases/download/$VERSION"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

echo "suikou: $VERSION ($target) を取得する"
fetch "$base/$name.tar.xz" "$tmp/$name.tar.xz" || die "取得できない: $base/$name.tar.xz"
fetch "$base/SHA256SUMS" "$tmp/SHA256SUMS" || die "SHA256SUMS を取得できない"

# 照合する。合わなければ何も導入しない。
if command -v sha256sum >/dev/null 2>&1; then
  sum=$(sha256sum "$tmp/$name.tar.xz" | cut -d' ' -f1)
elif command -v shasum >/dev/null 2>&1; then
  sum=$(shasum -a 256 "$tmp/$name.tar.xz" | cut -d' ' -f1)
else
  die "sha256sum か shasum が要る"
fi
want=$(grep " $name.tar.xz\$" "$tmp/SHA256SUMS" | cut -d' ' -f1)
[ -n "$want" ] || die "SHA256SUMS に $name.tar.xz が無い"
[ "$sum" = "$want" ] || die "チェックサムが合わない。導入しない"
echo "suikou: チェックサムを確かめた"

tar -xf "$tmp/$name.tar.xz" -C "$tmp"
mkdir -p "$DIR"
install -m 755 "$tmp/$name/suikou" "$DIR/suikou"

echo "suikou: $DIR/suikou へ導入した"
"$DIR/suikou" selftest >/dev/null || die "selftest が通らない"
echo "suikou: selftest を確かめた"
case ":$PATH:" in
  *":$DIR:"*) ;;
  *) echo "suikou: $DIR が PATH に無い。PATH へ足す" ;;
esac
