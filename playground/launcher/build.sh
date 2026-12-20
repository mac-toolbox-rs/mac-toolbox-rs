#!/bin/sh
# Builds "Run Launcher" (out/launcher.bin, MacBinary) with clang-retro's clang and the Mac SDK:
#   CLANG=.../clang MAC_SDK=.../clang-retro-mac-sdk sh build.sh
set -e
here=$(cd "$(dirname "$0")" && pwd)
projects=$(cd "$here/../../.." && pwd)
MAC_SDK=${MAC_SDK:-$projects/clang-retro-mac-sdk}
CLANG=${CLANG:-$projects/clang-retro-llvm/build/bin/clang}
export CLANG
mkdir -p "$here/out"
PATH=$(dirname "$CLANG"):$PATH python3 "$MAC_SDK/tools/macapp.py" --cpu 68k --no-libc --size 64 \
  --creator RLnc --name "Run Launcher" -o "$here/out/launcher.bin" -- -Os -fno-builtin -Wall -Werror "$here/launcher.c"
ls -l "$here/out/launcher.bin"
