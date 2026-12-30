"""Playwright + synthetic in-memory files, same Vite setup as activity-preview.py."""
from pathlib import Path
from playwright.sync_api import sync_playwright, expect

html = '<div id="root"></div><div id="overview"></div><script type="module" src="/tests/preview-harness.js"></script>'
tcx = Path('tests/fixtures/week.tcx').read_text(encoding='utf8')
def point(stamp):
    return f'<trkpt lat="0" lon="1"><time>2026-01-01T00:00:00.{stamp}Z</time></trkpt>'
def gpx(points):
    return f'<gpx xmlns="http://www.topografix.com/GPX/1/1" version="1.1" creator="Fixture"><trk><trkseg>{points}</trkseg></trk></gpx>'
def select(name, content):
    picker.set_input_files(dict(name=name,mimeType="application/xml",buffer=content.encode()))
    expect(page.locator('.tcx button.primary').first).to_be_enabled()

with sync_playwright() as pw:
    browser=pw.chromium.launch(channel='msedge')
    page=browser.new_page()
    page.route('**/fixture?*', lambda route: route.fulfill(content_type='text/html',body=html))
    page.goto('http://127.0.0.1:5173/fixture?en')
    opener=page.locator('[data-test=tcx-open]')
    opener.click()
    picker=page.locator('[data-test=tcx-file]')
    rows=page.locator('[data-test=tcx-row]')
    offline=page.locator('[data-test=offline-row]')
    failures=[]
    def check(ok, name):
        if not ok:
            failures.append(name)
    def reset():
        page.keyboard.press('Escape')
        expect(picker).to_have_count(0)
        opener.click()
    select('week.tcx',tcx)
    expect(rows).to_have_count(4)
    smoke=Path('../smoke.cjs').read_text(encoding='utf8').split('async function tcxReview(){')[1].split('async function activityFlow()')[0]
    check("locator('select')" not in smoke or rows.first.locator('select').count()==1,'ambiguous TCX smoke decision')
    check('/— m/' not in smoke or '— m' in rows.nth(1).inner_text(),'outdated smoke distance assertion')
    check('900 s · — ·' in rows.nth(1).inner_text(),'missing distance')
    reset()
    multi=gpx(point('1')+'</trkseg></trk><trk><trkseg>'+point('2'))
    select('accepted.gpx',multi.replace('Fixture','A'*200))
    expect(offline).to_have_count(2)
    expect(offline.last).to_contain_text('A'*200)
    select('too-long.gpx',multi.replace('Fixture','B'*201))
    check(offline.count()==2 and page.locator('.tcx > [role=alert]').count()==1,'reject oversized multi-track creator without changing preview')
    reset()
    select('fine.gpx',gpx(point('0001')+point('0009')))
    check('0.0008 s' in offline.inner_text(),'GPX elapsed precision')
    for i,xml in enumerate([gpx(point('0009')+point('0001')),gpx(point('9')+'</trkseg><trkseg>'+point('1')),gpx(point('1')).replace('lon="1"','lon="180"')]):
        reset()
        select(f'bad{i}.gpx',xml)
        check(offline.count()==0 and 'GPX' in page.locator('.tcx').inner_text(),f'invalid GPX {i}')
    reset()
    speed='<extensions><TrackPointExtension xmlns="http://www.garmin.com/xmlschemas/TrackPointExtension/v2"><speed>0.0000001</speed></TrackPointExtension></extensions>'
    select('slow.gpx',gpx(point('1').replace('</trkpt>',speed+'</trkpt>')))
    check('0.0000001 m/s' in offline.locator('output').inner_text(),'nonzero speed rounded away')
    reset()
    large=tcx.replace('</Track>', '<Trackpoint/>'*49999+'</Track>')
    select('tiny.gpx',gpx(point('1')))
    select('full.tcx',large)
    check(rows.count()==4 and 'omitted' in rows.first.inner_text(),'GPX before TCX sample limit')
    reset()
    select('full.tcx',large)
    select('tiny.gpx',gpx(point('1')))
    check(offline.count()==0 and '50,000' in page.locator('.tcx > [role=alert]').all_inner_texts()[0],'TCX before GPX sample limit')
    reset()
    expect(page.locator('[data-test=tcx-undo]')).to_have_count(1)
    select('tiny.gpx',gpx(point('1')))
    check(page.locator('[data-test=tcx-undo]').count()==0,'TCX undo available during GPX preview')
    fit=bytes(page.evaluate("async()=>Array.from((await import('/tests/fixtures/activity-fit.mjs')).fixture())"))
    picker.set_input_files(dict(name='ride.fit',mimeType='application/octet-stream',buffer=fit))
    expect(offline).to_have_count(2)
    select('week.tcx',tcx)
    decisions=rows.locator('[data-test=tcx-decision]')
    expect(decisions).to_have_count(3)
    for i in range(3):
        decisions.nth(i).select_option('keep')
    confirm=page.locator('[data-test=tcx-confirm]')
    expect(confirm).to_be_disabled()
    decisions.nth(1).select_option(index=2)
    expect(confirm).to_be_enabled()
    select('renamed.tcx',tcx)
    expect(rows).to_have_count(4)
    expect(decisions.first).to_have_value('keep')
    expect(page.locator('.tcx > [role=alert]')).to_contain_text('week.tcx')
    # Capture only the browser's outgoing synthetic request, never run native commands.
    page.evaluate('''() => {
      window.requests=[]
      window.__TAURI_INTERNALS__={invoke:async(command,args)=>{
        requests.push(JSON.parse(JSON.stringify({command,args})))
        return []
      }}
    }''')
    confirm.click()
    expect(rows).to_have_count(0)
    expect(offline).to_have_count(0)
    [request]=page.evaluate('requests')
    assert request['command']=='change_tcx'
    choices=request['args']['request']['choices']
    assert [c['attach'] for c in choices]==[False,True,False]
    assert choices[1]['target']==choices[0]['target']
    for i,choice in enumerate(choices):
        source=choice['source']
        assert set(source)=={'id','device','sport','laps','index','file','hash'}
        assert source['file']=='week.tcx' and source['index']==i+1
        assert all(set(l)=={'start','seconds','steps','metres'} for l in source['laps'])
    # A slow read finishing after close must not populate a reopened preview.
    page.evaluate('''() => {
      const original=File.prototype.arrayBuffer
      File.prototype.arrayBuffer=function(){
        File.prototype.arrayBuffer=original
        return new Promise(resolve=>{window.finishRead=()=>resolve(original.call(this))})
      }
    }''')
    picker.set_input_files(dict(name='late.gpx',mimeType='application/xml',buffer=gpx(point('1')).encode()))
    expect(page.locator('.tcx button.primary').first).to_be_disabled()
    reset()
    page.evaluate('async()=>{finishRead();await new Promise(resolve=>requestAnimationFrame(resolve))}')
    expect(offline).to_have_count(0)
    select('fresh.gpx',gpx(point('1')))
    expect(offline).to_have_count(1)
    expect(offline).to_contain_text('fresh.gpx')
    reset()
    select('bad-sample.tcx',tcx.replace('</Trackpoint>','<Cadence>NaN</Cadence></Trackpoint>'))
    expect(rows.first).to_contain_text('omitted')
    expect(rows.first.locator('[data-test=tcx-total]')).to_contain_text('2200.03 m')
    expect(rows.first.locator('[data-test=tcx-decision]')).to_be_enabled()
    browser.close()
    assert not failures, failures
    print('Review checks passed')
