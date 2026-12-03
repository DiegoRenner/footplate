#!/bin/sh
# A picture of the spike's window on this Mac, as scripts/shot-mac.sh takes
# footplate's: the window found by its process through CoreGraphics, brought
# to the front, waited for, and captured with screencapture. The spike talks
# to no yard, so it runs with a home of its own and nothing else.
#
#   spikes/gpui-kit/shot.sh <light|dark> <model|middle> <out.png>
#       model   the Edit… panel with its Model list open
#       middle  the virtual list scrolled to its middle row
set -eu
look=$1
what=$2
out=$3
here=$(cd "$(dirname "$0")" && pwd)
export PATH="$HOME/.cargo/bin:$PATH"
(cd "$here" && cargo build --locked -q)
bin="$here/target/debug/gpui-kit-spike"
T=$(mktemp -d /tmp/kitshot.XXXXXX)
pid=""
cleanup() {
    if [ -n "$pid" ]; then kill "$pid" 2>/dev/null || true; fi
    rm -rf "$T"
}
trap cleanup EXIT INT TERM
mkdir -p "$T/home"
open_=""
scroll=""
case "$what" in
    model) open_=model ;;
    middle) scroll=middle ;;
    *) echo "shot.sh: model or middle" >&2; exit 2 ;;
esac
env -i HOME="$T/home" PATH=/usr/bin:/bin SPIKE_LOOK="$look" SPIKE_OPEN="$open_" SPIKE_SCROLL="$scroll" \
    "$bin" > "$T/spike.log" 2>&1 &
pid=$!
cat > "$T/winid.swift" <<'EOF'
import Cocoa
guard CommandLine.arguments.count > 1, let pid = Int32(CommandLine.arguments[1]) else { exit(2) }
if CommandLine.arguments.count > 2 && CommandLine.arguments[2] == "front" {
    _ = NSApplication.shared
    guard let app = NSRunningApplication(processIdentifier: pid) else { exit(1) }
    _ = app.activate(options: [])
    for _ in 0..<20 {
        if app.isActive { exit(0) }
        RunLoop.current.run(until: Date(timeIntervalSinceNow: 0.1))
    }
    exit(1)
}
let list = CGWindowListCopyWindowInfo([.optionAll], kCGNullWindowID) as? [[String: Any]] ?? []
for w in list where (w[kCGWindowOwnerPID as String] as? Int32) == pid {
    print("\(w[kCGWindowNumber as String] ?? "?")\t\(w[kCGWindowLayer as String] ?? "?")\t\(w[kCGWindowIsOnscreen as String] ?? false)")
}
EOF
swiftc -O "$T/winid.swift" -o "$T/winid"
num=""
i=0
while [ "$i" -lt 120 ]; do
    kill -0 "$pid" 2>/dev/null || { cat "$T/spike.log" >&2; exit 1; }
    num=$("$T/winid" "$pid" | awk -F'\t' '$2 == 0 && ($3 == "1" || $3 == "true") { print $1; exit }')
    [ -n "$num" ] && break
    i=$((i + 1))
    sleep 0.5
done
[ -n "$num" ] || { echo "shot.sh: no window" >&2; exit 1; }
"$T/winid" "$pid" front || { echo "shot.sh: the window did not come to the front" >&2; exit 1; }
sleep 3
screencapture -l"$num" -o "$out"
echo "$out"
