#!/usr/bin/env python3
"""Capture the screenshots shown in the README and the documentation site.

Runs inside the GPUI toolchain container (headless sway + grim, as the visual
regression harness) against a release or debug build of the desktop app. Each
screen is captured in English, light and dark, from the committed demo fixture
(fictional machine, no personal data) and saved as OUT/<name>-<theme>.png.

Usage: scripts/gpui-docker.sh python3 scripts/screenshots/capture.py \
          --binary desktop/target/release/computy --output docs/public/screenshots
"""
import argparse
import importlib.util
import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
HARNESS = ROOT / "scripts/visual/capture-gpui.py"
spec = importlib.util.spec_from_file_location("capture_gpui", HARNESS)
harness = importlib.util.module_from_spec(spec)
spec.loader.exec_module(harness)

WIDTH, HEIGHT = 1440, 960

# (file name, page, actions, setup, popover)
SCREENS = [
    ("overview", "overview", [], {}, None),
    ("diagnostics", "diagnostics", [], {}, None),
    ("result", "diagnostics", [], {"job": "done"}, None),
    ("report", "overview", ["open-latest-report"], {}, None),
    ("memory", "memory", [], {}, None),
    ("storage", "storage", [], {}, None),
    ("cpu", "cpu", [], {}, None),
    ("fans", "fans", [], {}, None),
    ("processes", "processes", [], {}, None),
    ("history", "history", [], {}, None),
    ("compare", "history", ["select-two", "open-compare"], {}, None),
    ("clean", "clean", ["clean-preview"], {}, None),
    ("applications", "applications", [], {}, None),
    ("settings", "settings", [], {}, None),
    ("tray-styles", "settings", ["tray-settings"], {}, None),
    ("boot-guide-internal", "diagnostics", ["boot-mode"], {}, None),
    ("boot-guide-usb", "diagnostics", ["boot-usb"], {}, None),
    ("tray-panel", "overview", [], {}, "memory"),
]


def capture(binary, env, output, name, page, actions, setup, popover, theme):
    width, height = (420, 720) if popover else (WIDTH, HEIGHT)
    subprocess.run(
        ["swaymsg", "output", "HEADLESS-1", "resolution", f"{width}x{height}"],
        env=env,
        stdout=subprocess.DEVNULL,
        check=True,
    )
    scenario = {
        "id": name,
        "page": page,
        "actions": actions,
        "setup": setup,
        "theme": theme,
        "locale": "en",
        "width": width,
        "height": height,
    }
    if popover:
        scenario["popover"] = popover
    process = subprocess.Popen(
        [str(binary), "--capture", json.dumps(scenario)],
        env=env,
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        bufsize=1,
    )
    ok = harness.read_ready(process) is not None
    if ok:
        target = output / f"{name}-{theme}.png"
        subprocess.run(["grim", "-g", f"0,0 {width}x{height}", str(target)], env=env, check=True)
    try:
        process.stdin.write("quit\n")
        process.stdin.flush()
        process.wait(5)
    except Exception:
        process.kill()
    if not ok:
        print(process.stderr.read()[-2000:], file=sys.stderr)
    return ok


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", default="desktop/target/release/computy")
    parser.add_argument("--fixture", default="scripts/screenshots/demo-fixture.json")
    parser.add_argument("--output", default="docs/public/screenshots")
    args = parser.parse_args()
    binary = (ROOT / args.binary).resolve()
    output = (ROOT / args.output).resolve()
    output.mkdir(parents=True, exist_ok=True)
    runtime = Path(harness.tempfile.mkdtemp(prefix="computy-sway-"))
    runtime.chmod(0o700)
    sway, env = harness.start_sway(runtime)
    env |= {"TZ": "Europe/Paris", "COMPUTY_FIXTURE": str((ROOT / args.fixture).resolve())}
    failures = []
    try:
        for name, page, actions, setup, popover in SCREENS:
            for theme in ("light", "dark"):
                ok = capture(binary, env, output, name, page, actions, setup, popover, theme)
                print(f"{'ok ' if ok else 'ERR'} {name}-{theme}", flush=True)
                if not ok:
                    failures.append(f"{name}-{theme}")
    finally:
        sway.terminate()
    if failures:
        sys.exit(f"Failed captures: {', '.join(failures)}")


if __name__ == "__main__":
    main()
