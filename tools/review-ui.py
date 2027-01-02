"""Build and inspect the actual host output. Use --capture under Xvfb for GTK."""
import os
import re
import subprocess
import sys
import time
from pathlib import Path

cli = str(Path(sys.argv[1]).resolve())
out = Path(sys.argv[2]).resolve()
out.mkdir(parents=True, exist_ok=False)
capture = '--capture' in sys.argv


def run(*args):
    return subprocess.check_output(args, text=True, timeout=60)


def build(key, source):
    app = out / ('app-' + key + ('.exe' if os.name == 'nt' else ''))
    run(cli, 'build', source, '-o', app, '--engine', 'infinite', '--ui', 'native')
    app.chmod(0o755)
    check(app, '--describe')
    if capture:
        run(app, '--smoke')
        with subprocess.Popen([app]) as child:
            try:
                for _ in range(100):
                    listing = run('xwininfo', '-root', '-tree')
                    window = re.search(r'(?m)^\s*(0x[\da-f]+) .*? [3-9]\d\dx\d+[-+]', listing)
                    if window:
                        break
                    time.sleep(.05)
                if not window:
                    raise RuntimeError('No mapped window for '+key+' '+listing)
                time.sleep(.35)
                run('import','-window',window[1],out/(key+'.png'))
            finally:
                child.terminate()
                child.wait(timeout=10)
    return app


def check(app, *args):
    desc = run(app, *args)
    width, height = map(int, re.search(r'Native form (\d+)x(\d+)', desc).groups())
    rects = []
    for match in re.finditer(r'^\S+ (-?\d+) (-?\d+) (\d+) (\d+) ', desc, re.M):
        x, y, w, h = map(int, match.groups())
        assert x >= 0 and y >= 0 and w*h > 0 and x+w <= width and y+h <= height, desc
        for a, b, c, d in rects:
            assert x+w <= a or a+c <= x or y+h <= b or b+d <= y, desc
        rects.append((x,y,w,h))
    assert rects, desc
    return desc


run('node', 'tools/test-convert.mjs', out)
run('node', 'tools/ui-gallery.mjs', cli, out/'gallery')
assert '<article>' in run(cli, 'run', out/'web/main.infy')
for key in ['native','static','form','gallery']:
    app = build(key, out/key/'main.infinite')
    if key == 'form':
        result = check(app, '--events','field0','true','field2','Doniyor','field4','75','action5','true')
        for pattern in (r'Checkbox.* true$',r'Switch.* true$',r'Input.* Doniyor$',r'Slider.* 75$',r'Caption.* Save$'):
            assert re.search(pattern, result, re.M), result
        if capture:
            assert ' Apply' not in result
    if key == 'native':
        assert ' Save\nStyle' in check(app, '--event','action0','true')
pages = (out/'gallery/review.tsv').read_text().splitlines()
(out/'gallery/version.txt').write_text('UI Kit review 0.4.0\n'+os.environ.get('GITHUB_SHA', 'local')+'\n')
for i, row in enumerate(pages):
    key, support, _ = row.split('\t')
    desc = check(app, *(['--events']+['next','true']*i if i else ['--describe']))
    assert f'{i+1} / {len(pages)}   {key}' in desc
    if support != 'web':
        sample = build(key, Path('uilibs/native-samples')/key/'main.infy')
        if key in ('legacyGraphics', 'legacyEmbeds', 'media', 'checks', 'sliders'):
            layout = check(sample, '--describe')
            if key == 'legacyGraphics':
                assert 'draw:' in layout and 'Divider' in layout and '2a' in layout, layout
            elif key == 'legacyEmbeds':
                assert layout.count('draw:') == 2, layout
            elif key == 'media':
                assert ' media\n' in layout, layout
            elif key == 'checks':
                assert layout.count('Checkbox(') == layout.count('Switch(') == 2, layout
                assert ' Apply' not in layout
            else:
                assert layout.count('Slider(') == 4 and ' Apply' not in layout, layout
        if key == 'searchBox':
            results = check(sample,'--event','query','css')
            assert ' CSS' in results and ' HTML' not in results
            assert 'No results' in check(sample,'--event','query','absent')
        if key == 'workflow':
            stages = re.findall(r'^Trigger.*? \d+ (\d+) \d+ \d+ (?:1 Plan|2 Build|3 Test|4 Review)$',check(sample,'--describe'),re.M)
            assert len(stages) == 4 and len(set(stages)) == 1, stages
            assert '4 / 4' in check(sample,'--event','review','true')
            assert '1 / 4' in check(sample,'--events','next','true','reset','true')
        if key == 'tree':
            assert 'src/math.infy' in check(sample,'--event','math_file','true')
        if key == 'carousel':
            assert '5 / 5' in check(sample,'--event','prev','true')
            assert '1 / 5' in check(sample,'--events','prev','true','next','true')
        if key == 'checks':
            result = check(sample,'--events','check','true','toggle','true','check','false')
            assert re.search(r'Checkbox.* false$',result,re.M) and re.search(r'Switch.* true$',result,re.M)
print('Reviewed',len(pages),'pages. Visual approval remains manual.')
assert len(pages) == 52 and all('\tweb\t' not in row for row in pages)
for sample_key, expected in [('clock', 'utc'), ('media','video'), ('legacyMedia','video')]:
    result = check(out/('app-'+sample_key+('.exe' if os.name=='nt' else '')), '--event', 'second','true')
    assert re.search(r'^Widget .* '+expected+'$', result, re.M), result
for key in ('animations','legacyRuby','fileStatus'):
    desc = check(out/('app-'+key+('.exe' if os.name=='nt' else '')), '--describe')
    if key == 'animations':
        assert len(re.findall(r'^Widget ', desc, re.M)) == 8, desc
    if key == 'legacyRuby':
        readings = re.findall(r'^Caption\s+\d+ (\d+) \d+ \d+ (?:むげん|かん|じ)$',desc,re.M)
        assert len(readings) == 3 and len(set(readings)) == 1, desc
    if key == 'fileStatus':
        assert ' file\n' in desc, desc
