#!/bin/bash
# The compile-fail suite (compile-fail/src/bin): every program on both CPUs.
# Each names what it expects in its first line:
#   // expect: ok            it must compile (a control)
#   // expect: <text>        it must not compile, and the output must contain
#                            <text> (an error code such as E0499, or a message)
# and may say "// mode: build" for an error that only a build finds (a
# constant evaluated after monomorphization); the others are only checked.
#   tools/compile-fail.sh [name ...]     (default: all; logs in compile-fail/target/logs)
# Uses the toolchain of .cargo/config.toml, or RUSTC and the linker variables
# from the environment. Exit status 1 when any program did not do as expected.
set -u
cd "$(dirname "$0")/../compile-fail"
export RUSTC_BOOTSTRAP=1
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$PWD/target}
logs=$CARGO_TARGET_DIR/logs
mkdir -p "$logs"
names=("$@")
[ ${#names[@]} = 0 ] && names=($(ls src/bin | sed 's/\.rs$//'))
pass=0; fail=0
for target in powerpc-apple-macos9 m68k-apple-macos; do
  for n in "${names[@]}"; do
    f=src/bin/$n.rs
    want=$(sed -n 's#^// expect: ##p' "$f" | head -1)
    mode=$(sed -n 's#^// mode: ##p' "$f" | head -1)
    [ "$mode" = build ] || mode=check
    out=$(cargo $mode --offline --release --target $target --bin "$n" \
          -Zbuild-std=std,panic_abort -Zbuild-std-features=compiler-builtins-mem 2>&1); rc=$?
    echo "$out" > "$logs/$target-$n.log"
    if [ "$want" = ok ]; then
      [ $rc = 0 ] && ok=yes || ok=no
    else
      [ $rc != 0 ] && grep -qF -- "$want" <<<"$out" && ok=yes || ok=no
    fi
    if [ $ok = yes ]; then pass=$((pass+1)); echo "PASS $target $n ($want)"
    else fail=$((fail+1)); echo "FAIL $target $n: wanted '$want', rc $rc ($logs/$target-$n.log)"; fi
  done
done
echo "compile-fail: $pass as expected, $fail not"
[ $fail = 0 ]
