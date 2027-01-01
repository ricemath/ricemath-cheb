step "language gates: missing tools stop the gate"
# Links only bash, dirname and readlink, so each language gate finds its tool missing.
LGT_BIN="$PWD/target/language-gate-tools/bin"
mkdir -p "$LGT_BIN"
for lgt_prog in bash dirname readlink; do
  ln -sf "$(command -v "$lgt_prog")" "$LGT_BIN/$lgt_prog"
done
lgt_bad=0
for lgt_pair in kotlin:kotlinc php:php swift:swift vb:dotnet; do
  lgt_dir=${lgt_pair%%:*}
  lgt_tool=${lgt_pair#*:}
  lgt_out=$(PATH="$LGT_BIN" bash "$lgt_dir/gate.sh" 2>&1) && lgt_status=0 || lgt_status=$?
  if [ "$lgt_status" -ne 1 ]; then
    echo "language gate $lgt_dir: status $lgt_status, expected 1" >&2
    lgt_bad=1
  fi
  if ! printf '%s\n' "$lgt_out" | grep -qxF "MISSING TOOL: $lgt_tool"; then
    echo "language gate $lgt_dir: no line 'MISSING TOOL: $lgt_tool'" >&2
    lgt_bad=1
  fi
done
for lgt_file in kotlin/gate.sh php/gate.sh swift/gate.sh vb/gate.sh; do
  if grep -n 'S[K]IPPED' "$lgt_file" >/dev/null; then
    echo "language gate $lgt_file: has a skipped check" >&2
    lgt_bad=1
  fi
done
if [ "$lgt_bad" -ne 0 ]; then
  echo "language gate tools: RED" >&2
  exit 1
fi
echo "language gate tools: all four gates stop on a missing tool"
