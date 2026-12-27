# The build tools live outside the project; source this first. tools/build.sh fetches them.
export B=${TINYASR_BUILD:-$HOME/.cache/tinyasr-build}
export RUSTUP_HOME=$B/rustup CARGO_HOME=$B/cargo PATH=$B/cargo/bin:$B/mingw/bin:$PATH
export CARGO_TARGET_DIR=$B/target CARGO_INCREMENTAL=0
export CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER=x86_64-w64-mingw32-clang
