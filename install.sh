#!/bin/sh
# suikou を取得して導入する。
#
# 取得したアーカイブは、同じリリースの SHA256SUMS と照合してから展開する。
# 照合に失敗した場合は何も導入しない。出どころの証明は gh attestation verify
# で確かめられる。手順は README にある。
#
#   curl -fsSL https://raw.githubusercontent.com/KazuyoshiAkiyama/suikou/main/install.sh | sh
#   curl -fsSL .../install.sh | sh -s -- --version v0.3.0 --dir ~/bin
#
# --only-newer-than <バージョン> を与えると、リリースがそのバージョンより新しい場合だけ導入する。
# `suikou update` がこの引数を使う。
set -eu

# メッセージの言語を選ぶ。SUIKOU_LANG、LC_ALL、LC_MESSAGES、LANG の順に見て、ja で始まれば日本語にする。
case "${SUIKOU_LANG:-${LC_ALL:-${LC_MESSAGES:-${LANG:-}}}}" in
  ja|ja[_.@-]*) t() { printf '%s' "$1"; } ;;
  *) t() { printf '%s' "$2"; } ;;
esac

REPO="KazuyoshiAkiyama/suikou"
VERSION="latest"
DIR="${HOME}/.local/bin"
TARGET=""
ONLY_NEWER_THAN=""

while [ $# -gt 0 ]; do
  case "$1" in
    --version) VERSION="$2"; shift 2 ;;
    --dir) DIR="$2"; shift 2 ;;
    --target) TARGET="$2"; shift 2 ;;
    --only-newer-than) ONLY_NEWER_THAN="$2"; shift 2 ;;
    -h|--help)
      echo "$(t "使い方: install.sh [--version <タグ>] [--dir <導入先>] [--target <三つ組>] [--only-newer-than <バージョン>]" "usage: install.sh [--version <tag>] [--dir <destination>] [--target <triple>] [--only-newer-than <version>]")"
      exit 0 ;;
    *) echo "$(t "不明な引数: $1" "unknown argument: $1")" >&2; exit 2 ;;
  esac
done

die() { echo "suikou: $*" >&2; exit 1; }
need() { command -v "$1" >/dev/null 2>&1 || die "$(t "$1 が要る" "$1 is required")"; }

need tar
if command -v curl >/dev/null 2>&1; then
  fetch() { curl -fsSL "$1" -o "$2"; }
elif command -v wget >/dev/null 2>&1; then
  fetch() { wget -qO "$2" "$1"; }
else
  die "$(t "curl か wget が要る" "curl or wget is required")"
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
      *) die "$(t "この CPU 向けの配布物が無い: $arch。ソースから入れる手順が README にある" "no release for this CPU: $arch. The README describes how to build from source")" ;;
    esac ;;
  Darwin)
    case "$arch" in
      arm64) target="aarch64-apple-darwin" ;;
      *) die "$(t "この CPU 向けの配布物が無い: $arch" "no release for this CPU: $arch")" ;;
    esac ;;
  *) die "$(t "この OS 向けの配布物が無い: $os。Windows は zip を手で展開する" "no release for this OS: $os. On Windows, extract the zip by hand")" ;;
esac
fi

if [ "$VERSION" = "latest" ]; then
  VERSION=$(fetch "https://api.github.com/repos/$REPO/releases/latest" /dev/stdout \
    | sed -n 's/.*"tag_name": *"\([^"]*\)".*/\1/p' | head -1)
  [ -n "$VERSION" ] || die "$(t "最新のタグを取れない" "cannot get the latest tag")"
fi

# $1 が $2 より新しいバージョンであれば真を返す。数字の組を左から数値として比べる。
is_newer() {
  old_ifs=$IFS; IFS=.
  set -- $1 0 0 0 : $2 0 0 0
  IFS=$old_ifs
  a1=$1 a2=$2 a3=$3
  while [ "$1" != ":" ]; do shift; done
  b1=$2 b2=$3 b3=$4
  [ "$a1" -ne "$b1" ] && { [ "$a1" -gt "$b1" ]; return; }
  [ "$a2" -ne "$b2" ] && { [ "$a2" -gt "$b2" ]; return; }
  [ "$a3" -gt "$b3" ]
}

if [ -n "$ONLY_NEWER_THAN" ] && ! is_newer "${VERSION#v}" "${ONLY_NEWER_THAN#v}"; then
  echo "suikou: $(t "最新である（導入済み $ONLY_NEWER_THAN、リリース $VERSION）" "already up to date (installed $ONLY_NEWER_THAN, release $VERSION)")"
  exit 0
fi

name="suikou-$VERSION-$target"
base="https://github.com/$REPO/releases/download/$VERSION"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

echo "suikou: $(t "$VERSION ($target) を取得する" "downloading $VERSION ($target)")"
fetch "$base/$name.tar.xz" "$tmp/$name.tar.xz" || die "$(t "取得できない: $base/$name.tar.xz" "cannot download $base/$name.tar.xz")"
fetch "$base/SHA256SUMS" "$tmp/SHA256SUMS" || die "$(t "SHA256SUMS を取得できない" "cannot download SHA256SUMS")"

# 照合する。合わなければ何も導入しない。
if command -v sha256sum >/dev/null 2>&1; then
  sum=$(sha256sum "$tmp/$name.tar.xz" | cut -d' ' -f1)
elif command -v shasum >/dev/null 2>&1; then
  sum=$(shasum -a 256 "$tmp/$name.tar.xz" | cut -d' ' -f1)
else
  die "$(t "sha256sum か shasum が要る" "sha256sum or shasum is required")"
fi
want=$(grep " $name.tar.xz\$" "$tmp/SHA256SUMS" | cut -d' ' -f1)
[ -n "$want" ] || die "$(t "SHA256SUMS に $name.tar.xz が無い" "SHA256SUMS has no entry for $name.tar.xz")"
[ "$sum" = "$want" ] || die "$(t "チェックサムが合わない。導入しない" "checksum mismatch. Nothing was installed")"
echo "suikou: $(t "チェックサムを確かめた" "checksum verified")"

tar -xf "$tmp/$name.tar.xz" -C "$tmp"
mkdir -p "$DIR"
install -m 755 "$tmp/$name/suikou" "$DIR/suikou"

echo "suikou: $(t "$DIR/suikou へ導入した" "installed to $DIR/suikou")"
"$DIR/suikou" selftest >/dev/null || die "$(t "selftest が通らない" "selftest failed")"
echo "suikou: $(t "selftest を確かめた" "selftest passed")"
case ":$PATH:" in
  *":$DIR:"*) ;;
  *) echo "suikou: $(t "$DIR が PATH に無い。PATH へ足す" "$DIR is not in PATH. Add it to PATH")" ;;
esac
