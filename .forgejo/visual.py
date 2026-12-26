import json
import os
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

from PIL import Image, ImageChops


root = Path(os.environ["SNAPSHOT_DIR"])
previous_root = Path(os.environ["SNAPSHOT_BASELINE"])
for directory in (root, previous_root):
    if directory != directory.resolve(strict=True) or not directory.is_dir():
        raise ValueError(f"Invalid snapshot directory: {directory}")
if (any(root.iterdir()) or root.is_relative_to(previous_root)
        or previous_root.is_relative_to(root)):
    raise ValueError("Expected separate snapshot directories and an empty output")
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
    path = scratch / relative
    path.parent.mkdir(parents=True, exist_ok=True)
    args = [binary, "--tsx"] if syntax == "tsx" else [binary]
    subprocess.run(args, env={**os.environ, "BEUVY_CAPTURE": str(path.resolve())},
                   timeout=120, check=True)
    image = screenshot(path)
    if image.size != (1280, 860):
        raise ValueError(f"{path}: unexpected viewport {image.size}")
    if binary.name == "component_gallery":
        crop = (128, 150, 1152, 716)
    else:
        background = Image.new("RGB", image.size, image.getpixel((0, 0)))
        x0, y0, x1, y1 = ImageChops.difference(image, background).getbbox()
        crop = (max(0, x0 - 32), max(0, y0 - 32),
                min(image.width, x1 + 32), min(image.height, y1 + 32))
    return export(image, relative.with_suffix(".webp"), crop)


def capture(binary, syntax, scenario):
    directory = scratch / syntax / scenario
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
    crop = tuple(round(x * scale) for x in (128, 0, 1152, 540))
    return bounds, image, crop


def difference(a, b):
    if a.size != b.size:
        raise ValueError("different screenshot sizes")
    delta = ImageChops.difference(a, b).convert("L")
    return round(100 * sum(delta.histogram()[12:]) / (a.width * a.height), 3)


def export(image, relative, crop):
    baseline = root / "baseline" / relative
    baseline.parent.mkdir(parents=True, exist_ok=True)
    image.save(baseline, lossless=True)
    preview = image.crop(crop)
    path = root / relative
    path.parent.mkdir(parents=True, exist_ok=True)
    previous = previous_root / "baseline" / relative
    record = {"path": str(relative), "baseline": str(baseline.relative_to(root)), "crop": crop}
    reference, metric = image, "changed_percent"
    if not previous.is_file():
        previous = previous_root / relative.with_suffix(".png")
        reference, metric = preview, "legacy_crop_changed_percent"
    if previous.is_file():
        with Image.open(previous) as old:
            record[metric] = (difference(old.convert("RGB"), reference)
                              if old.size == reference.size else "resized")
    preview.thumbnail((1024, preview.height), Image.Resampling.LANCZOS)
    preview.save(path, lossless=True)
    if relative.stem == "date-open":
        preview.save(path.with_suffix(".png"), optimize=True)
    record.update(width=preview.width, height=preview.height, bytes=path.stat().st_size)
    print(record, flush=True)
    return record


def main():
    report = {"commit": subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip(),
              "scenarios": {}}
    for scenario in scenarios:
        captures = [capture(sys.argv[1], syntax, scenario) for syntax in syntaxes]
        (vue, left, _), (tsx, right, _) = captures
        for key in vue:
            if any(abs(v - tsx[key][k]) > 2 for k, v in vue[key].items()):
                raise ValueError(f"{scenario}: {key} layout mismatch: {vue[key]} vs {tsx[key]}")
        diff = {"vue_tsx_percent": difference(left, right)}
        for syntax, (_, image, crop) in zip(syntaxes, captures):
            record = export(image, Path(syntax) / f"{scenario}.webp", crop)
            diff[syntax] = record
            if "changed_percent" in record:
                diff[f"{syntax}_changed_percent"] = record["changed_percent"]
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
    work = Path("target/visual-smoke")
    work.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(dir=work) as temp:
        scratch = work / Path(temp).name
        main()
