"""Exercise the shipped viewer without a server. Requires Playwright and Pillow."""
import sys
from pathlib import Path
from tempfile import TemporaryDirectory
from zipfile import ZipFile
from PIL import Image, ImageChops
from playwright.sync_api import sync_playwright


def settle(page):
    page.evaluate("() => new Promise(r => requestAnimationFrame(() => requestAnimationFrame(() => r(true))))")


def capture(page, folder):
    dest = folder / 'capture.png'
    with page.expect_download() as save:
        page.locator('#save').click()
    save.value.save_as(dest)
    with Image.open(dest) as im:
        assert im.getchannel('A').getextrema() == (0, 255)
        return im.convert('RGBA')


def run(page, folder):
    page.wait_for_function('document.querySelector("#tags").children.length===3')
    assert page.locator('#mode').input_value() == '両手でタイピング'
    for mode in range(13):
        page.select_option('#mode', index=mode)
        for view, count in [('layers', 3), ('one', 0), ('views', 3)]:
            page.locator(f'[data-layout="{view}"]').click()
            if mode != 2:
                page.locator('#seek').evaluate("""s => {
                    s.value = 960;
                    s.dispatchEvent(new Event('input'));
                }""")
            settle(page)
            assert page.locator('#tags span').count() == count
            if mode != 2:
                assert page.locator('time').text_content() == '0.400 s'
            assert page.locator('canvas').evaluate("c => c.getContext('webgl2').getError()") == 0
        print(mode, 'ok', flush=True)

    page.select_option('#mode', index=6)
    page.locator('#stops button').last.click()
    settle(page)
    before = capture(page, folder)
    w,h = before.size
    box = page.locator('canvas').bounding_box()
    x,y = box['x']+w*.82,box['y']+h*.23
    page.mouse.move(x,y)
    page.mouse.down()
    page.mouse.move(x-58,y+10)
    page.mouse.up()
    settle(page)
    after = capture(page, folder)
    area = ImageChops.difference(before.convert('RGB'), after.convert('RGB')).getbbox()
    assert area and area[0] >= int(.615*w) and area[3] <= h/2+1, area
    page.locator('[data-layout=layers]').click()
    settle(page)
    assert page.locator('#tags span').last.text_content().endswith('シルエット')
    capture(page, folder)
    page.locator('[data-layout=one]').click()
    page.select_option('#layers', index=7)
    settle(page)
    assert capture(page, folder).convert('RGB').getextrema() == ((0,0),)*3
    page.locator('#loop').uncheck()
    page.locator('#seek').evaluate("s=>{s.value=Number(s.max)-5;s.dispatchEvent(new Event('input'))}")
    page.locator('#play').click()
    page.wait_for_function("document.querySelector('time').textContent==='5.000 s'")
    page.locator('#play').click()
    page.wait_for_function("Number(document.querySelector('#seek').value)<6000")
    page.set_viewport_size({'width':390,'height':844})
    page.locator('[data-layout=views]').click()
    settle(page)
    assert page.evaluate('document.documentElement.scrollWidth<=innerWidth')
    assert page.locator('#tags span').count()==3


if __name__ == '__main__':
    errors = []
    with TemporaryDirectory() as temp, sync_playwright() as api:
        folder = Path(temp)
        with ZipFile('demo/hand-motion.zip') as archive:
            html = archive.read('hand-motion.html')
            for notice in [Path('LICENSE'), *Path('notices').glob('*')]:
                if notice.is_file():
                    assert archive.read(notice.as_posix()) == notice.read_bytes()
            for notice in ('LICENSE', 'notices/glam-MIT.txt'):
                assert archive.read(notice).strip() in html
            assert html == Path('dist/hand-motion.html').read_bytes()
            entry = folder / 'hand-motion.html'
            entry.write_bytes(html)
        browser = api.chromium.launch(executable_path=sys.argv[1], args=[
            '--enable-unsafe-swiftshader', '--use-angle=swiftshader'])
        page = browser.new_page(viewport={'width':1100,'height':700}, offline=True)
        page.on('pageerror', lambda exc: errors.append(str(exc)))
        page.goto(entry.as_uri())
        run(page, folder)
        browser.close()
    assert not errors, errors
    print('Viewer checks passed')
