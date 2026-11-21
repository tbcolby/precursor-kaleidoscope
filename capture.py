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

    shot("01_menu.png")
    ctl.timed_key("Down", after=0.5)
    ctl.timed_key("Down", after=0.5)
    ctl.timed_key("Down", after=0.5)    # [ Generate ]
    ctl.inject_line("")
    ctl.sleep(2.0)
    shot("02_snowflake.png")
    ctl.timed_key("Up", after=1.5)      # 7 folds
    shot("03_seven_fold.png")
    ctl.inject_key("r")                 # random seed from the TRNG
    ctl.sleep(1.5)
    shot("04_random.png")
    ctl.timed_key("BackSpace", after=1.0)
    ctl.timed_key("Down", after=0.5)
    ctl.timed_key("Down", after=0.5)    # [ Gallery ]
    ctl.inject_line("")
    ctl.sleep(1.0)
    shot("05_gallery.png")
    return failures
