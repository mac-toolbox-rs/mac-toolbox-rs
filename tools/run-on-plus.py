"""Run the 68k Toolbox Demo on a Macintosh Plus (System 3.0) in Snow.

    python3 tools/run-on-plus.py <snow-harness profile.json> <asset root> <app.bin> <output folder>

It boots the Plus, puts the application on a floppy, launches it, clicks in
its window three times, types a key, holds the mouse in the scroll bar and
quits with Command-Q, with a screenshot after each step. Needs the snow_harness Python module.
"""
import sys
from pathlib import Path

from snow_harness import FloppyDrive, Key, MacFile, MfsVolume, Modifier, Session, million_cycles

profile, assets, binary, out = (Path(a) for a in sys.argv[1:5])
out.mkdir(parents=True, exist_ok=True)
app = MacFile.from_macbinary(binary.read_bytes())
transfer = MfsVolume("Transfer", (app,)).build()

with Session(profile, assets) as mac:
    mac.boot()
    mac.insert_floppy(FloppyDrive.DRIVE1, transfer, seed=123)
    mac.run(million_cycles(150))
    mac.click(470, 110)
    mac.key(Key.O, modifiers=(Modifier.COMMAND,))
    mac.run(million_cycles(30))
    mac.screenshot(out / "contents.png")
    mac.click(110, 110)
    mac.key(Key.O, modifiers=(Modifier.COMMAND,))
    r = mac.run(million_cycles(250))
    print("after launch:", r.reason)
    mac.screenshot(out / "running.png")
    for x, y in ((300, 200), (350, 250), (200, 230)):
        mac.click(x, y)
        mac.run(million_cycles(20))
    mac.key(Key.K)
    r = mac.run(million_cycles(40))
    print("after clicks:", r.reason)
    mac.screenshot(out / "clicked.png")
    # Hold the mouse button in the scroll bar's right arrow, then in its page
    # area: the Control Manager calls the program's action procedure.
    for x, y in ((346, 262), (250, 262)):
        mac.click(x, y)
        mac.mouse_button(down=True, cycles=million_cycles(12))
        mac.mouse_button(down=False)
        mac.run(million_cycles(20))
    r = mac.run(million_cycles(20))
    print("after scroll bar:", r.reason)
    mac.screenshot(out / "scrolled.png")
    mac.key(Key.Q, modifiers=(Modifier.COMMAND,))
    r = mac.run(million_cycles(120))
    print("after quit:", r.reason)
    mac.screenshot(out / "after-quit.png")
