#!/usr/bin/env bash
# Fetches the build tools and language packs once, then builds both Windows programs into dist/. For 64-bit Linux or WSL.
set -euo pipefail
cd "$(dirname "$0")/.."
. ./env.sh
RUST=1.101.0
MINGW=llvm-mingw-20261215-ucrt-ubuntu-22.04-x86_64
MODELS=https://huggingface.co/TelegramMessenger/TinyASR/resolve/7a22af6ecb5b28aab96afb92be6b528b079a4d7d/models

get() { # URL FILE SHA256
  [ -f "$2" ] && return
  echo "getting $(basename "$2")"
  curl -fsSL --retry 3 -o "$2.part" "$1"
  echo "$3  $2.part" | sha256sum -c --quiet
  mv "$2.part" "$2"
}

mkdir -p "$B/models" dist
if [ ! -x "$B/mingw/bin/x86_64-w64-mingw32-clang" ]; then
  get "https://github.com/mstorsjo/llvm-mingw/releases/download/20261215/$MINGW.tar.xz" "$B/mingw.tar.xz" 7f4e94c4c3a22644d55d161c15c3c0cb4aae2373a83af87e460bb8c0af7058be
  tar -xJf "$B/mingw.tar.xz" -C "$B"
  mv "$B/$MINGW" "$B/mingw"
  rm "$B/mingw.tar.xz"
fi
if [ ! -x "$B/cargo/bin/cargo" ]; then
  U=https://static.rust-lang.org/rustup/dist/x86_64-unknown-linux-gnu/rustup-init
  get $U "$B/rustup-init" "$(curl -fsSL $U.sha256 | cut -d' ' -f1)"
  chmod +x "$B/rustup-init"
  "$B/rustup-init" -y -q --no-modify-path --profile minimal --default-toolchain $RUST --target x86_64-pc-windows-gnullvm
  rm "$B/rustup-init"
fi
get "$MODELS/en-ru-uk.tzf.gz" "$B/models/en-ru-uk.tzf.gz" 5215d4e6c90b9c119f1267862d83833ba5b6ea9c28c5df4ebefe4265e26f2f53
get "$MODELS/fa.tzf.gz" "$B/models/fa.tzf.gz" 88dce8f9af55e337f325834222808017fe5764a35e5a8ac52375b4779808e71f

cargo build --release --locked --target x86_64-pc-windows-gnullvm
cargo build --release --locked # the same program for this computer, to put the packs in
cp "$B/target/x86_64-pc-windows-gnullvm/release/TinyASR.exe" dist/TinyASR.exe
TASR_DATA=$B/none "$B/target/release/TinyASR" bundle --program dist/TinyASR.exe --out dist/TinyASR-Full-EN-FA.exe "$B/models/en-ru-uk.tzf.gz" "$B/models/fa.tzf.gz"
(cd dist && sha256sum TinyASR.exe TinyASR-Full-EN-FA.exe > SHA256SUMS.txt)
ls -l dist
