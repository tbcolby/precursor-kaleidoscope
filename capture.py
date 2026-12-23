"""Renode capture sequence for Kaleidoscope (not yet run).

Run from xous-dev-toolkit:
    python3 scripts/renode_capture.py --app kaleidoscope --script ../precursor-kaleidoscope/capture.py

Contract: run(ctl, outdir) -> number of failed steps. The app is already launched.
"""
import os


def run(ctl, outdir) -> int:
    failures = 0

    def shot(name):
        nonlocal failures
        if not ctl.try_screenshot(os.path.join(outdir, name)):
            failures += 1

    shot("01_opening.png")
    ctl.timed_key("Up", after=1.5)      # one point more
    shot("02_more_points.png")
    ctl.inject_key("r")                 # shake, with a number from the TRNG
    ctl.sleep(3.0)
    shot("03_shaken.png")
    ctl.inject_key("m")                 # closed mirrors
    ctl.sleep(1.5)
    shot("04_tiles.png")
    ctl.timed_key("BackSpace", after=1.5)
    shot("05_shelf.png")
    return failures
