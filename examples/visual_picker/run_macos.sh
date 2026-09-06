#!/usr/bin/env bash
# Bundled macOS launcher for the visual smoke runner.
#
# A raw executable launch always activates on macOS: it steals desktop
# focus and captures blank frames (the binary refuses such launches).
# This script rebuilds the example, (re)creates an ignored .app bundle
# with LSUIElement under target/visual-smoke/_bundle, and starts it with
# `open -g` so the previous app keeps focus. Runner arguments follow
# `--args` and are forwarded verbatim to the app:
#
#   examples/visual_picker/run_macos.sh --args --scenario date-open \
#       --artifact-dir target/visual-smoke/val-date-open
#
# The app self-anchors its working directory and asset root to the
# repository checkout at startup, so `open` (which launches with an
# unrelated cwd) still resolves assets and artifact paths correctly.

set -u

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"
cd "$REPO_ROOT" || exit 1

BUNDLE_ROOT="$REPO_ROOT/target/visual-smoke/_bundle"
APP_DIR="$BUNDLE_ROOT/BeuvyVisualPicker.app"
LOG="$BUNDLE_ROOT/launch.log"
APP_ARGS=()

usage() {
    echo "usage: run_macos.sh [--log PATH] [--scenario NAME] [--artifact-dir target/visual-smoke/<name>] [--settle-frames N]"
    echo "       use --args before runner arguments when an explicit separator is preferred"
}

while [ $# -gt 0 ]; do
    case "$1" in
        --log)
            LOG="$2"
            shift 2
            ;;
        --log=*)
            LOG="${1#--log=}"
            shift
            ;;
        --args)
            shift
            while [ $# -gt 0 ]; do
                APP_ARGS+=("$1")
                shift
            done
            ;;
        -h | --help)
            usage
            exit 0
            ;;
        *)
            # Runner options are forwarded directly for the common invocation.
            APP_ARGS+=("$1")
            shift
            ;;
    esac
done

cargo build --example visual_picker || exit 1

# Replacement must stay inside the visual-smoke namespace; refuse anything
# else rather than deleting an unexpected path.
case "$APP_DIR" in
    "$REPO_ROOT/target/visual-smoke/"*) ;;
    *)
        echo "run_macos.sh: refusing to replace bundle outside target/visual-smoke: $APP_DIR" >&2
        exit 1
        ;;
esac
rm -rf "$APP_DIR"
mkdir -p "$APP_DIR/Contents/MacOS"
cp "$REPO_ROOT/target/debug/examples/visual_picker" "$APP_DIR/Contents/MacOS/visual_picker"
cp "$SCRIPT_DIR/macos/Info.plist" "$APP_DIR/Contents/Info.plist"

: > "$LOG"
if [ "${#APP_ARGS[@]}" -gt 0 ]; then
    nohup open -g -n -W "$APP_DIR" --args "${APP_ARGS[@]}" >>"$LOG" 2>&1 &
else
    nohup open -g -n -W "$APP_DIR" >>"$LOG" 2>&1 &
fi
PID=$!
echo "PID=$PID LOG=$LOG"
echo "launched $APP_DIR pid=$PID args: ${APP_ARGS[*]:-}" >>"$LOG"
