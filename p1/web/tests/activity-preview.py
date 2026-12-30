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
html = """<div id="root"></div><script type="module" src="/tests/preview-harness.js">
</script>"""

with sync_playwright() as pw:
    browser = pw.chromium.launch(channel='msedge')
    for lang, theme, width, height in [('en','dark',853,480),('zh','',1440,900)]:
        page = browser.new_page(viewport=dict(width=width,height=height))
        page.set_default_timeout(6000)
        page.on('pageerror', lambda error: print(str(error)[:180]))
        page.route('**/fixture?*', lambda route: route.fulfill(content_type='text/html',body=html))
        page.goto(f'http://127.0.0.1:5173/fixture?{lang}#{theme}')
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
        chart.locator('select').select_option('pace')
        expect(chart).to_contain_text('6:40 min/km')
        chart.locator('input').press('ArrowRight')
        expect(chart.locator('output')).to_contain_text('—')
        chart.locator('select').select_option('power')
        expect(chart.locator('svg')).to_have_count(0)
        tcx = Path('tests/fixtures/week.tcx').read_text(encoding='utf8')
        pick(tcx.replace('</Trackpoint>','<HeartRateBpm><Value>111</Value></HeartRateBpm></Trackpoint>'),'run.tcx')
        expect(page.locator('[data-test=tcx-row] [data-test=curve]').first).to_contain_text('111 bpm')
        expect(page.locator('[data-test=tcx-confirm]')).to_be_disabled()
        print(lang,theme,width,'OK')
        page.close()
    browser.close()
