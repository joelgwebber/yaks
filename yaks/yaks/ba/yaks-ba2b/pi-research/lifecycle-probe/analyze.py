import sys
rows=[l.split() for l in open("/tmp/probe/hb.log") if l.strip()]
start=[int(r[1]) for r in rows if r[0].startswith("start-")]
end=[int(r[1]) for r in rows if r[0].startswith("end-")]
mode=[r[0] for r in rows if r[0].startswith("start-")]
if not start or not end: print("no handoff window found", rows[-3:]); sys.exit()
s,e=start[-1],end[-1]
hb=[int(r[1]) for r in rows if r[0]=="hb"]; msg=[int(r[1]) for r in rows if r[0]=="msg"]
inw=[t for t in hb if s<=t<=e]
gaps=[b-a for a,b in zip(hb,hb[1:]) if a>=s-200 and b<=e+500]
print(f"{mode[-1]}: window {(e-s)/1000:.1f}s | heartbeats (every 100ms) inside it: {len(inw)} | longest heartbeat gap: {max(gaps) if gaps else 'n/a'} ms")
mw=[t for t in msg if s<=t<=e]
print(f"   agent message_update events inside the window: {len(mw)}  (before: {len([t for t in msg if t<s])}, after: {len([t for t in msg if t>e])})")
if mw: print(f"   first/last in-window update at +{(mw[0]-s)/1000:.1f}s / +{(mw[-1]-s)/1000:.1f}s into the handoff")
