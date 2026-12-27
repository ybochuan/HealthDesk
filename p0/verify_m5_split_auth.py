"""API36 isolated AVD: true split, real OS credential UI, synthetic M5 projection only.

No physical device, real credentials, external networking, real Health Connect,
credential retries, or changes to display density/size. Stops only M5 lab.
"""
import argparse
import re
from pathlib import Path
import verify_m4_foreground as ui
from verify_android_auth import (credential_ready, current_focus, hierarchy,
                                 opened_slot, requesting_activity_ready, slot_button, wait_for)

PKG = "org.healthdesk.preview.m5"
ROOT = Path(__file__).resolve().parents[1]
PIN = ROOT.parent / "p5-m4" / ".p0" / "m4-ui-pin"
SETTINGS = "com.android.settings/"

class SplitLab:
    def __init__(self, v):
        self.v = v

    def shell(self, *args):
        return self.v.adb("shell", *args)

    def tasks(self):
        result = {}
        for line in self.shell("dumpsys", "activity", "activities").splitlines():
            if (f":{PKG} U=0" in line and "Task{" in line):
                m = re.search(r"#(\d+)\s", line)
                if m:
                    result[int(m.group(1))] = line.strip()
        return result

    def split(self):
        return any("mode=multi-window" in line and "visible=true" in line
                   for line in self.tasks().values())

    def frame(self, pkg=PKG+"/"):
        windows = self.shell("dumpsys", "window", "windows").splitlines()
        for i, line in enumerate(windows):
            if "Window #" not in line or pkg not in line:
                continue
            for l in windows[i+1:i+100]:
                if "Window #" in l:
                    break
                m = re.search(r"(?:mFrame=|\bframe=)\[(\d+),(\d+)\]\[(\d+),(\d+)\]", l)
                if m:
                    b = tuple(map(int, m.groups()))
                    if b[3]-b[1] > 100 and b[2]-b[0] > 100:
                        if pkg == SETTINGS and self.split() and b[3]-b[1] >= 1600:
                            continue
                        return b
        return None

    def focus_app(self):
        # Touch only a neutral point in the actual app pane; never guess split coordinates.
        if not requesting_activity_ready(self.v.adb, PKG):
            x, y, r, b = wait_for(lambda: self.frame(), "actual split app frame")
            self.shell("input", "tap", str((x+r)//2), str(y+160))
        wait_for(lambda: requesting_activity_ready(self.v.adb, PKG), "native focused app, window, and resumed task")

    def find(self, label, click=False):
        return self.v.find(label, click)

    def scroll(self, direction):
        x,y,r,b = wait_for(self.frame, "actual split pane for scroll")
        lo = y + (b-y)*25//100
        hi = y + (b-y)*75//100
        a,z = (hi,lo) if direction > 0 else (lo,hi)
        self.shell("input", "swipe", str((x+r)//2), str(a), str((x+r)//2), str(z), "400")

    def seek(self, label, click=False):
        for direction in [1]*5+[-1]*8:
            n = self.find(label, click)
            if n is not None:
                if click:
                    self.v.tap(n)
                return
            self.scroll(direction)
        n = wait_for(lambda: self.find(label,click), "visible "+label)
        if click:
            self.v.tap(n)

    def locked(self):
        if not requesting_activity_ready(self.v.adb, PKG):
            return False
        root = self.v.root()
        return root is not None and slot_button(root, PKG, "A") is not None and not any(
            opened_slot(root, PKG, slot) for slot in "AB")

    def credential(self):
        self.focus_app()
        wait_for(self.locked, "locked enabled member selector")
        # No automated credentials until the real SystemUI control is focused.
        root = self.v.root()
        b = slot_button(root,PKG,"A")
        assert b is not None and requesting_activity_ready(self.v.adb,PKG)
        x,y,r,b = b
        self.shell("input","tap",str((x+r)//2),str((y+b)//2))
        def input_ready():
            if "BiometricPrompt}" not in current_focus(self.v.adb):
                return False
            root = self.v.root()
            return root is not None and credential_ready(root,current_focus(self.v.adb))
        wait_for(input_ready, "real focused SystemUI input")

    def cancel(self):
        self.credential()
        self.shell("input","keyevent","BACK")
        wait_for(self.locked,"locked after system cancellation")
        print("PASS true SystemUI cancellation, no open space",flush=True)

    def wrong_once(self):
        self.credential()
        # One deliberately invalid disposable AVD credential, not displayed or retried.
        wrong = ("0" if self.v.pin[0]!="0" else "1") + self.v.pin[1:]
        self.shell("input","text",wrong)
        self.shell("input","keyevent","ENTER")
        # A failed credential remains a real system rejection and must not open a space.
        def rejected():
            root = self.v.root()
            if root is None:
                return False
            nodes = [n.get("text","").lower() for n in root.iter("node")
                     if n.get("package") == "com.android.systemui" and not n.get("password") == "true"]
            return "BiometricPrompt}" in current_focus(self.v.adb) and any(
                any(word in text for word in ("wrong", "incorrect", "try again", "attempt")) for text in nodes)
        try:
            wait_for(rejected,"OS rejected synthetic incorrect credential")
        finally:
            self.shell("input","keyevent","BACK")
        wait_for(self.locked,"locked after wrong credential cancellation")
        print("PASS one actual incorrect credential rejected; locked after cancellation",flush=True)

    def enter(self,side):
        self.shell("am","start","-W","-a","android.settings.DISPLAY_SETTINGS")
        self.v.lock()
        self.v.member("A")
        self.v.me()
        for label in ("Open synthetic Health Connect","Review simulated Weight read",
                      "Simulate allow read","Preview synthetic Weight 45-day window"):
            self.seek(label,True)
        self.seek("History gap: 30-day lookback only. No records read.")
        task = self.tasks()
        assert len(task)==1 and "mode=fullscreen" in next(iter(task.values()))
        self.shell("dumpsys","activity","service","SystemUIService","WMShell","splitscreen","moveToSideStage",str(next(iter(task))),str(side))
        wait_for(self.split,"actual multi-window task")
        # Observe the actual new frame, not the old full-screen transition layer.
        def half_frame():
            frame = self.frame()
            return frame if frame and frame[3]-frame[1] < 1600 else None
        bounds = wait_for(half_frame,"actual half-height split app window")
        print("split frame",bounds,"initial focus",current_focus(self.v.adb).strip(),flush=True)
        # Wait on native top and focus, then the actual selector.
        self.focus_app()
        # Real OS can retain top/focus across Activity recreation without
        # a new callback in the app. Follow the visible hint first: touch
        # this pane. If it remains disabled, explicitly refocus via the
        # neighboring pane, not a credential button.
        if not self.locked():
            x,y,r,b = wait_for(self.frame,"actual app frame")
            self.shell("input","tap",str((x+r)//2),str(y+160))
        try:
            wait_for(self.locked,"space revoked on active split transition",8)
        except RuntimeError:
            assert self.find("Tap this window to focus it. If unlocking remains unavailable in split screen, focus the other pane and return, or exit split screen.") is not None
            print("Observed safe disabled selector; explicitly refocusing adjacent pane",flush=True)
            self.focus_neighbor()
            wait_for(lambda:SETTINGS in current_focus(self.v.adb),"actual adjacent focus")
            self.focus_app()
        try:
            wait_for(self.locked,"space revoked on active split transition")
        except RuntimeError:
            root = self.v.root()
            print("locked selector observation", "focus",current_focus(self.v.adb).strip(),
                  "focusedResumedTask",requesting_activity_ready(self.v.adb,PKG),"frame",self.frame(),
                  "enabled A",slot_button(root,PKG,"A") if root is not None else None,
                  "focus hint",self.find("Tap this window to focus it. If unlocking remains unavailable in split screen, focus the other pane and return, or exit split screen.") is not None,
                  "active marker",any(opened_slot(root,PKG,slot) for slot in "AB") if root is not None else None,flush=True)
            raise
        print(f"PASS side={side} active M5 projection locked on actual split",flush=True)

    def open(self,slot):
        self.focus_app()
        self.v.member(slot)
        assert self.split(), "authentication unexpectedly exited split"
        print(f"PASS real OS credential, split remains active, space {slot}",flush=True)

    def confirm_a_fresh(self):
        self.v.me()
        self.seek("Open synthetic Health Connect",True)
        self.seek("Weight: simulated read permission required")
        self.v.assert_absent("Pending review · 1")

    def focus_neighbor(self):
        # Touch header in the actual half-height Settings pane, never use
        # the stale full-screen window or tap a display setting control.
        x,y,r,b = wait_for(lambda:self.frame(SETTINGS),"actual adjacent Settings frame")
        print("actual neighboring frame",(x,y,r,b),flush=True)
        self.shell("input","tap",str((x+r)//2),str(y+160))
        wait_for(lambda:SETTINGS in current_focus(self.v.adb),"actual neighboring pane focus")

    def lose_focus(self):
        self.focus_neighbor()
        self.focus_app()
        wait_for(self.locked,"focus loss revoked space before returning")
        print("PASS focus changed to neighboring pane; no old space restored",flush=True)

    def clean(self):
        self.shell("dumpsys","activity","service","SystemUIService","WMShell","splitscreen","exitSplitScreen","0")
        self.shell("am","force-stop",PKG)
        wait_for(lambda:not self.split(),"split exited")

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--adb",required=True,type=Path)
    p.add_argument("--serial",required=True)
    p.add_argument("--side",choices=("0","1","both"),default="both")
    a=p.parse_args()
    ui.PKG=PKG
    ui.MAIN=PKG+"/org.healthdesk.preview.MainActivity"
    v=ui.AVD(a.adb,a.serial,PIN.read_text().strip())
    lab=SplitLab(v)
    sides=[0,1] if a.side=="both" else [int(a.side)]
    original=(lab.shell("wm","size"),lab.shell("wm","density"))
    try:
        for side in sides:
            lab.enter(side)
            lab.cancel()
            if side==1:
                lab.wrong_once()
            lab.open("A")
            lab.confirm_a_fresh()
            lab.lose_focus()
            lab.open("B")
            v.me()
            lab.seek("Open synthetic Health Connect",True)
            lab.seek("Weight: caregiver source forbidden")
            v.assert_absent("Review simulated Weight read")
            lab.seek("Space B · Lock and switch",True)
            lab.open("A")
            lab.confirm_a_fresh()
            print(f"PASS side={side} A-B-A without previous grant",flush=True)
            lab.clean()
    finally:
        lab.clean()
        assert original==(lab.shell("wm","size"),lab.shell("wm","density")),"display settings changed"
    print("PASS isolated split regression, original display preserved",flush=True)

if __name__ == "__main__":
    main()
