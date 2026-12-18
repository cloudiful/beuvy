import json
import os
import subprocess
import sys
from pathlib import Path

from PIL import Image, ImageChops


root = Path("target/visual-smoke/gallery")
scenarios = ("initial", "date-open", "date-select", "time-open", "disabled")
syntaxes = ("vue", "tsx")


def screenshot(path):
    with Image.open(path, formats=["PNG"]) as source:
        image = source.convert("RGB")
    if sys.platform == "linux" and image.size != (1280, 860):
        raise ValueError(f"{path}: unexpected viewport {image.size}")
    if sum(count > 0 for count in image.convert("L").histogram()) < 16:
        raise ValueError(f"{path}: blank screenshot")
    return image


def capture_example(binary, syntax):
    relative = Path(syntax) / f"{binary.name}.png"
    path = root / relative
    path.parent.mkdir(parents=True, exist_ok=True)
    path.unlink(missing_ok=True)
    args = [binary, "--tsx"] if syntax == "tsx" else [binary]
    subprocess.run(args, env={**os.environ, "BEUVY_CAPTURE": str(path.resolve())},
                   timeout=120, check=True)
    image = screenshot(path)
    if image.size != (1280, 860):
        raise ValueError(f"{path}: unexpected viewport {image.size}")
    print(relative, image.size, flush=True)
    return {"path": str(relative), "width": image.width, "height": image.height}


def capture(binary, syntax, scenario):
    directory = root / syntax / scenario
    (directory / "manifest.json").unlink(missing_ok=True)
    (directory / f"{scenario}.png").unlink(missing_ok=True)
    subprocess.run(
        [binary, "--syntax", syntax, "--scenario", scenario,
         "--artifact-dir", directory, "--keep-artifacts"],
        timeout=120, check=True,
    )
    manifest = json.loads((directory / "manifest.json").read_text())
    if manifest["status"] != "pass" or manifest["scenario"] != scenario:
        raise ValueError(f"{directory}: {manifest['message']}")
    viewport = manifest["viewport"]
    image = screenshot(directory / f"{scenario}.png")
    if image.size != (viewport["physical"]["width"], viewport["physical"]["height"]):
        raise ValueError(f"{directory}: screenshot size mismatch")
    controls = ["date_trigger", "time_trigger"]
    if scenario.startswith("date-"):
        controls.extend(["date_panel", "date_grid"])
    if scenario == "time-open":
        controls.append("time_panel")
    bounds = {}
    for key in controls:
        record = manifest["entities"][key]
        rect = record["bounds_logical"]
        if not record["found"] or not rect or min(rect["width"], rect["height"]) <= 0:
            raise ValueError(f"{directory}: missing {key}")
        bounds[key] = rect
    scale = image.width / viewport["width"]
    crop = image.crop(tuple(round(x * scale) for x in (128, 0, 1152, 540)))
    crop.save(root / syntax / f"{scenario}.png")
    return bounds, crop


def difference(a, b):
    if a.size != b.size:
        raise ValueError("different screenshot sizes")
    delta = ImageChops.difference(a, b).convert("L")
    return round(100 * sum(delta.histogram()[12:]) / (a.width * a.height), 3)


def main():
    (root / "manifest.json").unlink(missing_ok=True)
    report = {"commit": subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip(),
              "scenarios": {}}
    for scenario in scenarios:
        (vue, left), (tsx, right) = [capture(sys.argv[1], syntax, scenario) for syntax in syntaxes]
        for key in vue:
            if any(abs(v - tsx[key][k]) > 2 for k, v in vue[key].items()):
                raise ValueError(f"{scenario}: {key} layout mismatch: {vue[key]} vs {tsx[key]}")
        diff = {"vue_tsx_percent": difference(left, right)}
        for syntax, image in zip(syntaxes, (left, right)):
            previous = Path("target/visual-smoke/previous") / syntax / f"{scenario}.png"
            if previous.is_file():
                with Image.open(previous) as old:
                    diff[f"{syntax}_changed_percent"] = (
                        difference(old, image) if old.size == image.size else "resized"
                    )
        report["scenarios"][scenario] = diff
        print(scenario, diff, flush=True)
    examples = Path(sys.argv[1]).parent
    report["examples"] = [
        capture_example(examples / name, syntax)
        for name in ("focus_overlay", "component_gallery") for syntax in syntaxes
    ]
    report["examples"].append(capture_example(examples / "native_hud", ""))
    (root / "manifest.json").write_text(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
    main()
