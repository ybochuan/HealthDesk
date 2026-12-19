"""Synthetic fixtures only. All inference runs locally, with socket connects blocked."""
from pathlib import Path
import json, hashlib, time, socket
import pymupdf as pdf
import pypdfium2 as pdfium
from PIL import Image
import numpy as np
from ppocronnx.predict_system import TextSystem

root = Path(__file__).parent
assets = root/'fixtures'
assets.mkdir(exist_ok=True)
def deny(*args):
    raise RuntimeError("Network disabled for report probe")
socket.socket.connect = deny
socket.socket.connect_ex = deny
engine = TextSystem()
width, height = 600, 380
# Keep expected answers separate from extraction. Same template, 3 source modes.
def build():
    doc = pdf.open()
    for index, number in enumerate(['5.2', '5.3', '5.4']):
        source = pdf.open()
        page = source.new_page(width=width, height=height)
        for x,y,text in [(30,55,'合成体检样本'),(30,105,'采样日期'),(180,105,f'2026-12-0{index+1}'),
                         (30,178,'项目'),(180,178,'本次'),(320,178,'上次'),(450,178,'单位'),
                         (30,245,'血糖'),(180,245,number),(320,245,'4.9'),(450,245,'mmol/L')]:
            page.insert_text((x,y),text,fontsize=21,fontname='china-s' if not text.isascii() else 'helv')
        page.draw_line((25,195),(565,195),width=.7)
        if index == 0:
            doc.insert_pdf(source)
        else:
            dest=doc.new_page(width=width,height=height)
            dest.insert_image(dest.rect,stream=page.get_pixmap(matrix=pdf.Matrix(3,3)).tobytes('png'))
            if index==2:
                dest.insert_text((30,340),'混合页文字层',fontname='china-s')
    return doc.tobytes(garbage=4,deflate=True,no_new_id=True)

def inspect(data):
    rows=[]
    doc=pdfium.PdfDocument(data)
    for page_num,page in enumerate(doc,1):
        start=time.perf_counter()
        text=page.get_textpage()
        raw=text.get_text_bounded()
        bitmap=page.render(scale=3)
        image=bitmap.to_pil().convert('RGB')

        if '本次' in raw and '血糖' in raw:
            words=[]
            for line in raw.split():
                pos=text.search(line).get_next()
                boxes=[text.get_charbox(k) for k in range(pos[0],sum(pos))]
                words.append((line,1.,[min(b[0] for b in boxes),height-max(b[3] for b in boxes),
                                        max(b[2] for b in boxes),height-min(b[1] for b in boxes)]))
            source='text'
        else:
            words=[]
            for item in engine.detect_and_ocr(np.asarray(image)[:,:,::-1].copy()):
                xy=np.asarray(item.box)/3
                words.append((item.ocr_text,float(item.score),[*xy.min(axis=0),*xy.max(axis=0)]))
            source='ocr' if not raw.strip() else 'mixed'
        def cell(x,y):
            matches=[w for w in words if abs(w[2][0]-x)<18 and abs((w[2][1]+w[2][3])/2-y)<24]
            if len(matches)!=1:
                raise ValueError((x,y,words))
            return matches[0]
        fields=[cell(*p) for p in [(30,245),(180,105),(180,178),(180,245),(320,178),(320,245),(450,245)]]
        label,date,current,value,previous,old,unit=[f[0] for f in fields]
        box=[round(float(v)/(height if i%2 else width),5) for i,v in enumerate(fields[3][2])]
        assert box[0]<.33<box[2] and box[1]<.62<box[3] and box[2]<.50
        rows.append(dict(page=page_num,source=source,fields=[f[0] for f in fields],bbox=box,
                         min_confidence=round(min(f[1] for f in fields),5),
                         status='pending',elapsed_ms=round((time.perf_counter()-start)*1000)))
    return rows

import sys
recheck = '--recheck' in sys.argv
data=(assets/'sample.pdf').read_bytes() if recheck else build()
rows=inspect(data)
for i,r in enumerate(rows):
    print(r)
    assert r['source']==['text','ocr','mixed'][i]
    assert r['fields']==['血糖',f'2026-12-0{i+1}','本次',['5.2','5.3','5.4'][i],'上次','4.9','mmol/L']
if not recheck:
    (assets/'sample.pdf').write_bytes(data)
out=dict(sha256=hashlib.sha256(data).hexdigest(),rows=rows)
(root/'evidence'/('report-recheck.json' if recheck else 'report.json')).write_text(json.dumps(out,ensure_ascii=False,indent=2),encoding='utf8')
if recheck:
    before=json.loads((assets/'anchors.json').read_text(encoding='utf8'))
    assert before['sha256']==out['sha256']
    for current,stored in zip(rows,before['rows'],strict=True):
        assert all(current[k]==stored[k] for k in ('fields','page','source','status'))
        assert max(abs(a-b) for a,b in zip(current['bbox'],stored['bbox'],strict=True))<.005
    print('PASS: source digest, 21 fields and 3 anchors rechecked')
    sys.exit(0)
for r in rows:r.pop('elapsed_ms')
(assets/'anchors.json').write_text(json.dumps(out,ensure_ascii=False),encoding='utf8')
print('PASS: 3 pages, 21 fields, previous column excluded, anchors checked')

icons=root/'core/icons'
icons.mkdir(parents=True,exist_ok=True)
Image.new('RGBA',(64,64),(0,95,99,255)).save(icons/'icon.ico')
