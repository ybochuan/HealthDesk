"""Run from p1/web with a local Vite dev server at 127.0.0.1:5173."""
from pathlib import Path
from playwright.sync_api import sync_playwright, expect

gpx = """<gpx xmlns="http://www.topografix.com/GPX/1/1" version="1.1" creator="Synthetic">
<trk><name>Ride</name><trkseg>
<trkpt lat="30" lon="100"><time>2026-01-01T23:59:30+08:00</time>
<extensions><x:TrackPointExtension xmlns:x="http://www.garmin.com/xmlschemas/TrackPointExtension/v2">
<x:hr>128</x:hr><x:speed>2.5</x:speed><x:cad>0</x:cad>
</x:TrackPointExtension></extensions></trkpt>
<trkpt lat="30" lon="100.001"><time>2026-01-02T00:00:30+08:00</time></trkpt>
</trkseg><trkseg><trkpt lat="30" lon="100"/></trkseg></trk></gpx>"""
html = """<div id="root"></div><div id="overview"></div><script type="module" src="/tests/preview-harness.js">
</script>"""

with sync_playwright() as pw:
    browser = pw.chromium.launch(channel='msedge')
    for lang, theme, width, height in [('en','dark',853,480),('zh','',1440,900),('zh','dark',853,480),('en','',1440,900)]:
        page = browser.new_page(viewport=dict(width=width,height=height))
        page.set_default_timeout(15000)
        errors = []
        page.on('pageerror', lambda error: errors.append(str(error)))
        page.route('**/fixture?*', lambda route: route.fulfill(content_type='text/html',body=html))
        page.goto(f'http://127.0.0.1:5173/fixture?{lang}#{theme}')
        sleep = page.locator('#overview section:has(.sleep-ring)')
        expect(sleep.locator('strong')).to_have_text('—')
        expect(sleep.locator('.strip')).to_have_text('2026-11-01—')
        activity = page.locator('[data-test=activity-item]')
        expect(activity).to_contain_text('01:30 UTC-04:00 → 2026-11-01 01:30 UTC-05:00')
        activity.click()
        source = page.locator('[data-test=activity-source]')
        source.locator('summary').click()
        expect(source).to_contain_text('1200 m')
        expect(page.locator('.part-activity .log')).to_contain_text('UTC-05:00')
        page.keyboard.press('Escape')
        expect(source).to_have_count(0)
        page.locator('[data-test=tcx-open]').click()
        def pick(text, name='a.gpx'):
            page.locator('[data-test=tcx-file]').set_input_files(dict(name=name,mimeType='application/xml',buffer=text.encode()))
        row = page.locator('[data-test=offline-row]')
        pick(gpx)
        expect(row).to_have_count(1)
        for value in ['60 s','+08:00','Synthetic','—']:
            expect(row).to_contain_text(value)
        pick(gpx,'copy.gpx')
        expect(page.locator('[role=alert]').first).to_contain_text('a.gpx')
        expect(row).to_have_count(1)
        for bad in ['<gpx>',gpx.replace('+08:00',''),gpx.replace('lat="30"','lat="95"'),gpx.replace('2.5','NaN')]:
            pick(bad)
            expect(page.locator('[role=alert]').first).to_contain_text('GPX')
            expect(row).to_have_count(1)
        expect(page.locator('[data-test=tcx-confirm]')).to_have_count(0)
        assert row.evaluate('(e)=>e.scrollWidth <= e.clientWidth+1')
        chart = row.locator('[data-test=curve]')
        expect(chart).to_contain_text('128 bpm')
        chart.locator('select').select_option('cadence')
        expect(chart.locator('output')).to_contain_text('0 counts/min' if lang=='en' else '0 次/分')
        chart.locator('select').select_option('pace')
        expect(chart).to_contain_text('6:40 min/km')
        chart.locator('input').press('ArrowRight')
        expect(chart.locator('output')).to_contain_text('—')
        chart.locator('select').select_option('power')
        expect(chart.locator('svg')).to_have_count(0)
        fit = bytes(page.evaluate("async()=>Array.from((await import('/tests/fixtures/activity-fit.mjs')).fixture())"))
        def fit_file(name, data):
            page.locator('[data-test=tcx-file]').set_input_files(dict(name=name,mimeType='application/octet-stream',buffer=data))
        fit_file('bad.fit',fit[:-1])
        expect(page.locator('[role=alert]').first).to_contain_text('FIT')
        fit_file('ride.fit',fit)
        expect(row).to_have_count(2)
        fit_row = row.last
        expect(fit_row).to_contain_text('150 m')
        fit_row.locator('select').select_option('power')
        expect(fit_row.locator('output')).to_contain_text('200 W')
        fit_row.locator('input').press('ArrowRight')
        expect(fit_row.locator('output')).to_contain_text('0 W')
        expect(fit_row.locator('output')).to_contain_text('150 m')
        fit_file('same.fit',fit)
        expect(page.locator('[role=alert]').first).to_contain_text('ride.fit')
        expect(row).to_have_count(2)
        expect(page.locator('[data-test=tcx-confirm]')).to_have_count(0)
        tcx = Path('tests/fixtures/week.tcx').read_text(encoding='utf8')
        pick(tcx.replace('</Trackpoint>','<HeartRateBpm><Value>111</Value></HeartRateBpm></Trackpoint>'),'run.tcx')
        expect(page.locator('[data-test=tcx-row] [data-test=curve]').first).to_contain_text('111 bpm')
        expect(page.locator('[data-test=tcx-confirm]')).to_be_disabled()
        page.keyboard.press('Escape')
        expect(row).to_have_count(0)
        assert not errors, errors
        print(lang,theme,width,'OK')
        page.close()
    browser.close()
