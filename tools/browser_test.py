"""Exercise the standalone app or P1_TEST_URL in Chromium. Requires Python Playwright."""
import os
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory
from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parents[1]
url = os.environ.get('P1_TEST_URL', (ROOT/'Tamagotchi.html').as_uri())
allowed = {url.rsplit('/',1)[0]+'/'+name for name in (
    '', 'index.html', 'icon.svg', 'app.js', 'shell.js', 'p1.js', 'p1_bg.wasm',
    'style.css', 'round.woff2', 'sans.woff2', 'Tamagotchi.html')}
def watch(page):
    page.on('pageerror',lambda ex:errors.append(str(ex)))
    def request(r):
        if r.url.startswith('http') and (r.method != 'GET' or r.url not in allowed):
            errors.append(r.url)
    page.on('request',request)
    page.on('response',lambda r:errors.append((r.url,r.status)) if r.status>=400 else None)

chromium = os.environ.get('CHROMIUM') or next((Path.home()/'.cache/puppeteer/chrome').rglob('chrome.exe'),None)
with sync_playwright() as p, TemporaryDirectory() as tmp:
    browser=p.chromium.launch(headless=True,executable_path=str(chromium) if chromium else None)
    page=browser.new_page(viewport={'width':1280,'height':800},accept_downloads=True)
    errors=[]
    watch(page)
    page.add_init_script("""window.played=[];
        const play=AudioBufferSourceNode.prototype.start;
        AudioBufferSourceNode.prototype.start=function(...args){
          window.played.push(this.buffer.getChannelData(0).some(s=>s!==0));
          return play.apply(this,args);
        };""")
    page.goto(url)
    page.set_default_timeout(5000)
    page.locator('#romName').get_by_text('Diagnostic ROM').wait_for()
    def rows():
        return page.locator('#dump').inner_text().splitlines()[0].split()[1]
    def wait_row(prefix):
        page.wait_for_function('prefix=>document.querySelector("#dump").textContent.split(/ +/)[1].startsWith(prefix)',arg=prefix)
    def ticks():
        return int(page.locator('dd').first.inner_text().replace(',',''))
    page.locator('#inspect').click()
    page.select_option('#memory','0')
    wait_row('000')
    page.locator('#keyA').click()
    wait_row('100')
    page.keyboard.press('b')
    wait_row('110')
    page.wait_for_function('window.played.includes(true)')
    page.keyboard.press('c')
    wait_row('111')
    page.click('#audio')
    assert page.locator('#audio').get_attribute('aria-label')=='Unmute'
    page.select_option('#speed','4')
    assert page.locator('#rateLabel').inner_text()=='4×'
    page.locator('#toggle').click()
    before=ticks()
    page.wait_for_timeout(120)
    assert ticks()==before
    page.click('#cycleButton')
    assert ticks()==before+1
    page.click('#stepButton')
    assert ticks()>before+1
    page.click('#stateBtn')
    with page.expect_download() as download:
        page.click('#saveFile')
    statefile=Path(tmp)/'resume.sav'
    download.value.save_as(statefile)
    page.click('#restart')
    wait_row('000')
    page.set_input_files('#stateInput',statefile)
    wait_row('111')
    page.set_input_files('#romInput',{'name':'bad.bin','mimeType':'application/octet-stream','buffer':b'bad'})
    page.wait_for_function("document.querySelector('#message').textContent.includes('Expected')")
    assert rows().startswith('111')
    fixture=Path(tmp)/'diagnostic.bin'
    subprocess.run(['cargo','run','--locked','--quiet','--bin','diagnostic','--',str(fixture)],cwd=ROOT,check=True)
    page.set_input_files('#romInput',fixture)
    page.wait_for_function("document.querySelector('#romName').textContent==='diagnostic.bin'")
    wait_row('000')
    page.click('#helpBtn')
    page.click('#returnTest')
    page.click('#closePanel')
    for w,h in [(1440,900),(1280,720),(900,768),(390,844),(360,640),(320,568)]:
        page.set_viewport_size({'width':w,'height':h})
        assert page.evaluate('document.documentElement.scrollWidth<=window.innerWidth'),w
        assert page.locator('#keyC').is_visible()
        if h>=640: assert page.locator('.dock').bounding_box()['y']+page.locator('.dock').bounding_box()['height']<=h+2,w
    touch=browser.new_page(viewport={'width':390,'height':844},has_touch=True,is_mobile=True)
    watch(touch)
    touch.goto(url)
    touch.locator('#romName').get_by_text('Diagnostic ROM').wait_for()
    touch.locator('#keyA').tap()
    touch.wait_for_timeout(150)
    touch.locator('#inspect').tap()
    touch.select_option('#memory','0')
    assert touch.locator('#dump').inner_text().split()[1].startswith('1')
    assert not errors,errors
    print(url, 'UI passed with pointer, keyboard, touch, Web Audio, state file, ROM and viewport checks.')
    browser.close()
