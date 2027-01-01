#!/bin/sh
# Builds the Vicky Mod Native DLL for Windows, from macOS (or any Unix with zig).
#
# The mod is a Windows DLL, but the toolchain here is a Mac one:
#   cargo-zigbuild + zig act as the cross linker (lld-link), because a
#   macOS host has no MSVC link.exe. The windows-gnu target is used:
#   rustc injects /NOLOGO for the msvc target, which zig 0.14's lld-link
#   takes as an input file and fails on; the gnu target links cleanly and
#   produces the same PE32+ DLL (the winmm.def exports are read from the
#   positional def file, as rustc passes its own).
#
# Requirements: cargo install cargo-zigbuild, and zig on PATH (or ZigExePath).
set -e
cd "$(dirname "$0")/.."
SRC=source
ZIG=${CARGO_ZIGBUILD_ZIG:-zig}
rustup target add x86_64-pc-windows-gnu >/dev/null 2>&1 || true
(cd "$SRC" && PATH="$(dirname "$ZIG"):$PATH" cargo zigbuild --release --target x86_64-pc-windows-gnu)
DLL="$SRC/target/x86_64-pc-windows-gnu/release/vicki_mod.dll"
# Tequila build line: Tequila's Native PC renderer loads `mods\*.dll`, LarpSandwich Native /
# Anachronic load `bin\mods\*.dll`.
mkdir -p dist/for-Tequila
cp "$DLL" dist/for-Tequila/vicki-mod-tequila.dll
echo "built: dist/for-Tequila/vicki-mod-tequila.dll"
