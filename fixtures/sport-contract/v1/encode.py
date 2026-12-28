"""Independent synthetic FIT generator. Standard library only. No input files."""
from datetime import datetime, timezone
from hashlib import sha256
from pathlib import Path
from struct import calcsize, pack
import sys

# Reflected CRC-16/ARC by four-bit remainder, independent of the JVM loops.
def crc(data):
    rem = 0
    for byte in data:
        rem ^= byte
        for _ in range(2):
            nibble = rem & 15
            rem >>= 4
            for i, basis in enumerate((0xcc01, 0xd801, 0xf001, 0xa001)):
                if nibble & (1 << i):
                    rem ^= basis
    return rem

assert crc(b'123456789') == 0xbb3d
epoch = datetime(1989, 12, 31, tzinfo=timezone.utc)
t = int((datetime(2026, 12, 1, tzinfo=timezone.utc) - epoch).total_seconds())
types = {0:'B', 2:'B', 132:'H', 134:'I', 140:'I'}

def activity(order='<', header=14, protocol=32, profile=2100, metadata=False,
             count=3, end_sample=False, marker=0, timer_error=0, unknown=False):
    buf = bytearray()
    def define(slot, global_id, fields):
        buf.extend(pack(order+'BBBH B', 64+slot, 0, int(order=='>'), global_id, len(fields)))
        for num, kind in fields:
            buf.extend((num, calcsize(types[kind]), kind))
        fmt = order+'B'+''.join(types[k] for _, k in fields)
        return lambda *values: buf.extend(pack(fmt,slot,*values))

    begin = t - max(count-3,0)
    end = t+59
    define(0,0,[(0,0),(1,132),(2,132),(3,140),(4,134)])(4,255,2,1,begin)
    if metadata:
        define(6,49,[(0,132),(1,2)])(110,1)
    record = define(3,20,[(253,134),(99 if unknown else 3,2)])
    if marker:
        buf.append(marker)
    for i in range(count-1):
        record(begin+i,255 if i==0 else 120)
    lap = define(5,19,[(2,134),(253,134),(8,134),(7,134)])
    first = (t+30-begin)*1000
    lap(begin,t+30,first-2500,first)
    define(3,20,[(253,134),(7,132)])(end if end_sample else t+51,0)
    lap(t+30,end,29000,29000)
    elapsed = first+29000
    timer = elapsed-2500
    define(7,18,[(253,134),(2,134),(5,0),(26,132),(7,134),(8,134),(9,134)])(
        end,begin,2,2,elapsed,timer+timer_error,123456)
    define(2,34,[(253,134),(1,132),(0,134)])(end,1,timer)
    prefix = pack('<BBHI4s',header or 14,protocol,profile,len(buf),b'.FIT')
    if header != 12:
        prefix += pack('<H',crc(prefix) if header else 0)
    full = prefix+buf
    return full+pack('<H',crc(full))

def emit(name, data):
    (Path(sys.argv[1])/name).write_bytes(data)
    print(sha256(data).hexdigest(),name,sep='  ')

base = activity()
for name, data in {
    'base':base, 'legacy':activity('>',12,16), 'modern':activity('>',profile=2160,metadata=True),
    'optional':activity(header=0), 'terminal':activity(end_sample=True),
    'limit':activity(count=4096), 'over':activity(count=4097),
    'profile':activity(profile=0xffff), 'timer':activity(timer_error=1),
    'compressed':activity(marker=128), 'developer':activity(marker=96), 'unknown':activity(unknown=True),
    'crc':base[:-1]+bytes([base[-1]^1]), 'length':base+b'!',
    'maxbytes':base.ljust(4194304,b'0'), 'overbytes':base.ljust(4194305,b'0')
}.items():
    emit(name+'.fit',data)

from xml.etree.ElementTree import Element, SubElement, tostring

def stamp(n):
    return f'2026-12-01T08:00:{n:02d}+08:00'

def tcx():
    root = Element('TrainingCenterDatabase', xmlns='http://www.garmin.com/xmlschemas/TrainingCenterDatabase/v2')
    run = SubElement(SubElement(root,'Activities'),'Activity',Sport='Running')
    SubElement(run,'Id').text = stamp(0)
    for tracks, metres in [([(0,8),(12,20)],'50.05'), ([(23,59)],'100.10')]:
        lap = SubElement(run,'Lap',StartTime=stamp(tracks[0][0]))
        for name, value in [('TotalTimeSeconds',str(sum(b-a for a,b in tracks))),
                            ('DistanceMeters',metres),('Calories','0'),('Intensity','Active'),('TriggerMethod','Manual')]:
            SubElement(lap,name).text = value
        for pair in tracks:
            track = SubElement(lap,'Track')
            for n in pair:
                pt = SubElement(track,'Trackpoint')
                SubElement(pt,'Time').text = stamp(n)
                SubElement(SubElement(pt,'HeartRateBpm'),'Value').text = '110'
    return tostring(root)

def gpx():
    root = Element('gpx', xmlns='http://www.topografix.com/GPX/1/1',creator='test',version='1.1')
    track = SubElement(root,'trk')
    SubElement(track,'type').text = 'walking'
    for pair in [(0,11),(23,59)]:
        segment = SubElement(track,'trkseg')
        for n in pair:
            pt = SubElement(segment,'trkpt',lat='0',lon='0')
            if n != 11:
                SubElement(pt,'ele').text = '2.5'
            SubElement(pt,'time').text = stamp(n)
    return tostring(root)

emit('run.tcx', tcx())
emit('walk.gpx', gpx())
