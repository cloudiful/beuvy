set -euo pipefail

export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
export CARGO_BUILD_JOBS=4 CARGO_NET_GIT_FETCH_WITH_CLI=true

for cmd in cargo rustc cc git pkg-config bun python3 xvfb-run Xvfb xauth vulkaninfo; do
  command -v "$cmd" || { echo "Missing $cmd"; exit 1; }
done
pkg-config --print-errors --exists alsa libudev wayland-client xkbcommon
python3 -c 'import sys; from PIL import Image, ImageChops, features; sys.exit(not features.check("webp"))' || {
  echo 'Install Pillow with WebP support on the shell runner.'
  exit 1
}
rustc -V
cargo -V
test -s assets/fonts/NotoSansCJKsc-Regular.otf
icds=(/usr/share/vulkan/icd.d/lvp_icd*.json)
test -f "${icds[0]}" || { echo 'Missing Mesa Lavapipe'; exit 1; }
export VK_ICD_FILENAMES="${icds[0]}"

(cd beuvy-codegen/examples/codegen_minimal && bun install --no-save)
cargo test --workspace --all-features
cargo test --locked -p beuvy --example visual_picker --features react
cargo build --locked -p beuvy --features react,game-ui \
  --example visual_picker --example focus_overlay --example native_hud --example component_gallery

export WGPU_BACKEND=vulkan WINIT_X11_SCALE_FACTOR=1 TZ=UTC
unset WAYLAND_DISPLAY WAYLAND_SOCKET
XDG_RUNTIME_DIR=$(mktemp -d)
export XDG_RUNTIME_DIR
trap 'rmdir "$XDG_RUNTIME_DIR" || true' EXIT
xvfb-run -a -s '-screen 0 1440x1000x24 -dpi 96 -nolisten tcp' vulkaninfo --summary
target=$(cargo metadata --locked --format-version 1 --no-deps | python3 -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')
xvfb-run -a -s '-screen 0 1440x1000x24 -dpi 96 -nolisten tcp' python3 .forgejo/visual.py "$target/debug/examples/visual_picker"
