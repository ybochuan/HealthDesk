"""M6 synthetic split transition using the accepted M1 focus checks."""
from pathlib import Path
import argparse
import re
from verify_m6_06e import PKG,PIN,ui
import verify_m5_split_auth as split
from verify_android_auth import wait_for

class M6Split(split.SplitLab):
    def find(self,label,click=False):
        # Compose may report a partially clipped text child but an unclipped
        # clickable parent. Its raw midpoint can be on the fixed lock bar.
        # Use actual visible text and require the intended click midpoint to
        # lie inside every enclosing scroll viewport.
        root=self.v.root()
        if root is None:return None
        parents={child:parent for parent in root.iter() for child in parent}
        def bounds(n):
            b=tuple(map(int,re.findall(r"\d+",n.get("bounds",""))))
            return b if len(b)==4 else None
        for n in root.iter("node"):
            if n.get("package")!=PKG or n.get("text")!=label:continue
            b=bounds(n)
            if b is None or b[3]-b[1]<24 or b[2]<=b[0]:continue
            if not click:return n
            target=n
            while target is not None and not (target.get("clickable")=="true" and target.get("enabled")=="true"):
                target=parents.get(target)
            if target is None:continue
            t=bounds(target)
            if t is None or t[2]<=t[0] or t[3]<=t[1]:continue
            cx,cy=(t[0]+t[2])//2,(t[1]+t[3])//2
            ancestor=target
            clipped=False
            while ancestor is not None:
                if ancestor.get("scrollable")=="true":
                    a=bounds(ancestor)
                    if a is None or not (a[0]<=cx<a[2] and a[1]<=cy<a[3]):
                        clipped=True
                        break
                ancestor=parents.get(ancestor)
            if not clipped:return target
        return None

    def seek(self,label,click=False,first=1):
        print("checking",label,flush=True)
        # A half-height pane may need more than seven 22%-height swipes to
        # reach its first revision row. Observe progression and only reverse
        # at a stable edge, with a bounded traversal in either direction.
        for direction in (first,-first):
            previous=None
            unchanged=0
            for _ in range(20):
                root=self.v.root()
                if root is not None and split.slot_button(root,PKG,"A"):
                    raise RuntimeError("selector returned before "+label)
                n=self.find(label,click)
                if n is not None:
                    if click:self.v.tap(n)
                    return
                if root is not None:
                    visible=tuple((n.get("text"),n.get("bounds")) for n in root.iter("node")
                                  if n.get("package")==PKG and n.get("text"))
                    unchanged=unchanged+1 if visible==previous else 0
                    previous=visible
                    if unchanged>=2:break
                self.scroll(direction)
        raise RuntimeError("not visible "+label)

    def scroll(self,direction):
        x,y,r,b=wait_for(self.frame,"visible app")
        lo,hi=y+(b-y)*40//100,y+(b-y)*62//100
        a,z=(hi,lo) if direction>0 else (lo,hi)
        self.shell("input","swipe",str((x+r)//2),str(a),str((x+r)//2),str(z),"490")

    def frame(self,pkg=PKG+"/"):
        return super().frame(pkg)

def main():
    ap=argparse.ArgumentParser()
    ap.add_argument("--adb",required=True,type=Path)
    ap.add_argument("--serial",required=True)
    ap.add_argument("--side",choices=("0","1"),default="0")
    ap.add_argument("--expected",help="Known synthetic pulse reading to re-open")
    args=ap.parse_args()
    ui.PKG=split.PKG=PKG
    ui.MAIN=PKG+"/org.healthdesk.preview.MainActivity"
    v=ui.AVD(args.adb,args.serial,PIN.read_text().strip())
    lab=M6Split(v)
    lab.shell("am","start","-W","-a","android.settings.DISPLAY_SETTINGS")
    v.lock()
    v.member("A")
    v.click("Records")
    v.click("Pulse")
    lab.seek("Revision history")
    tasks=lab.tasks()
    assert len(tasks)==1 and "mode=fullscreen" in next(iter(tasks.values()))
    try:
        lab.shell("dumpsys","activity","service","SystemUIService","WMShell","splitscreen",
                  "moveToSideStage",str(next(iter(tasks))),args.side)
        wait_for(lab.split,"actual split")
        wait_for(lambda:(b:=lab.frame()) and b[3]-b[1]<1600,"actual split bounds")
        lab.focus_app()
        if not lab.locked():
            lab.focus_neighbor()
            lab.focus_app()
        wait_for(lab.locked,"old space locked")
        v.assert_absent("Revision history")
        lab.open("B")
        lab.seek("Records",True)
        lab.seek("Pulse",True,first=-1)
        lab.seek("Source: caregiver entry in space B")
        lab.seek("No measurements")
        lab.lose_focus()
        lab.open("A")
        lab.seek("Records",True)
        lab.seek("Pulse",True,first=-1)
        lab.seek("Source: self entry in space A")
        if args.expected:lab.seek(args.expected)
        lab.seek("Revision history",True)
        lab.seek("Edit reading")
        if args.expected:lab.seek(args.expected)
        assert lab.split(), "history unexpectedly exited split"
        print("PASS M6 active split A-B-A and local history isolation")
    finally:
        lab.clean()

if __name__=="__main__":main()
