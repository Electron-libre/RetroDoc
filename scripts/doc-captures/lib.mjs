// Helpers to drive a running `retrodoc ui` like a person: a visible pointer, eased moves, slow typing,
// recordings turned into GIFs (docs/dev/web-ui.md, "Captures of the user docs").
// BASE: the URL of `retrodoc ui` (default http://127.0.0.1:8741); OUT: the directory of the captures;
// CHROME: the Chrome binary (default /usr/bin/google-chrome-stable).
import { execFileSync } from 'child_process';
import fs from 'fs';
import path from 'path';
import puppeteer from 'puppeteer-core';

export const BASE = process.env.BASE ?? 'http://127.0.0.1:8741';
export const OUT = process.env.OUT ?? 'captures';
fs.mkdirSync(OUT, { recursive: true });
export const W = 1280;
export const H = 800;

const CURSOR = `
(() => {
  const install = () => {
    if (document.getElementById('__cursor')) return;
    const c = document.createElement('div');
    c.id = '__cursor';
    c.innerHTML = '<svg width="22" height="22" viewBox="0 0 22 22"><path d="M3 2 L3 18 L7.5 14 L10.5 20.5 L13 19.4 L10 13 L16 13 Z" fill="#fff" stroke="#111" stroke-width="1.4" stroke-linejoin="round"/></svg>';
    Object.assign(c.style, {position:'fixed', left:'0px', top:'0px', zIndex:2147483647, pointerEvents:'none', transition:'transform .08s'});
    const pos = JSON.parse(sessionStorage.getItem('__cursor') || '[640,400]');
    c.style.left = pos[0] + 'px'; c.style.top = pos[1] + 'px';
    document.documentElement.appendChild(c);
    document.addEventListener('mousemove', e => {
      c.style.left = e.clientX + 'px'; c.style.top = e.clientY + 'px';
      try { sessionStorage.setItem('__cursor', JSON.stringify([e.clientX, e.clientY])); } catch {}
    }, true);
    document.addEventListener('mousedown', () => c.style.transform = 'scale(.8)', true);
    document.addEventListener('mouseup', () => c.style.transform = '', true);
  };
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', install); else install();
})();`;

export async function launch() {
  const browser = await puppeteer.launch({
    executablePath: process.env.CHROME ?? '/usr/bin/google-chrome-stable',
    headless: true,
    defaultViewport: { width: W, height: H },
    args: [`--window-size=${W},${H}`, '--hide-scrollbars', '--force-color-profile=srgb'],
  });
  const page = await browser.newPage();
  await page.evaluateOnNewDocument(CURSOR);
  page.mouseAt = [640, 400];
  return { browser, page };
}

export const pause = ms => new Promise(r => setTimeout(r, ms));

export async function go(page, p) {
  await page.goto(BASE + p, { waitUntil: 'networkidle0' });
  await pause(300);
}

/** Moves the pointer to the middle of `sel` (or an element handle) with an eased path, scrolling it into view first. */
export async function moveTo(page, sel, { steps = 25, dx = 0.5, dy = 0.5 } = {}) {
  const el = typeof sel === 'string' ? await page.waitForSelector(sel, { visible: true }) : sel;
  await scrollIntoView(page, el);
  const box = await el.boundingBox();
  const [x0, y0] = page.mouseAt;
  const x1 = box.x + box.width * dx, y1 = box.y + box.height * dy;
  for (let i = 1; i <= steps; i++) {
    const t = i / steps, e = t < .5 ? 2 * t * t : 1 - Math.pow(-2 * t + 2, 2) / 2;
    await page.mouse.move(x0 + (x1 - x0) * e, y0 + (y1 - y0) * e);
    await pause(16);
  }
  page.mouseAt = [x1, y1];
  return el;
}

export async function click(page, sel, opts) {
  await moveTo(page, sel, opts);
  await pause(250);
  await page.mouse.down(); await pause(90); await page.mouse.up();
  await pause(400);
}

/** Clicks a link and waits for the page it opens. */
export async function clickNav(page, sel, opts) {
  await Promise.all([page.waitForNavigation({ waitUntil: 'networkidle0' }), click(page, sel, opts)]);
  await pause(400);
}

export async function type(page, sel, text, delay = 45) {
  await click(page, sel);
  await page.keyboard.type(text, { delay });
  await pause(300);
}

/** Scrolls smoothly so that `el` sits in the upper third of the window, when it is not in view already. Scrolls the
 * box that holds it when one does (the review panel), else the window. */
export async function scrollIntoView(page, el, force = false) {
  const box = await el.boundingBox();
  if (!force && box && box.y > 70 && box.y + Math.min(box.height, 200) < H - 40) return;
  await page.evaluate((e, ms) => new Promise(done => {
    let box = e.parentElement;
    while (box && !(/(auto|scroll)/.test(getComputedStyle(box).overflowY) && box.scrollHeight > box.clientHeight)) box = box.parentElement;
    const r = e.getBoundingClientRect();
    const y0 = box ? box.scrollTop : window.scrollY;
    const top = box ? box.getBoundingClientRect().top : 0;
    const target = Math.max(0, y0 + r.top - top - window.innerHeight / 4);
    const t0 = performance.now();
    const step = now => {
      const t = Math.min(1, (now - t0) / ms), k = t < .5 ? 2 * t * t : 1 - Math.pow(-2 * t + 2, 2) / 2;
      const y = y0 + (target - y0) * k;
      box ? box.scrollTo(0, y) : window.scrollTo(0, y);
      t < 1 ? requestAnimationFrame(step) : done();
    };
    requestAnimationFrame(step);
  }), el, 700);
  await pause(250);
}

export async function smoothScroll(page, target, ms = 700) {
  await page.evaluate((target, ms) => new Promise(done => {
    const y0 = window.scrollY, t0 = performance.now();
    const step = now => {
      const t = Math.min(1, (now - t0) / ms), e = t < .5 ? 2 * t * t : 1 - Math.pow(-2 * t + 2, 2) / 2;
      window.scrollTo(0, y0 + (target - y0) * e);
      t < 1 ? requestAnimationFrame(step) : done();
    };
    requestAnimationFrame(step);
  }), target, ms);
  await pause(250);
}

export async function scrollTo(page, sel) {
  const el = await page.waitForSelector(sel, { visible: true });
  await scrollIntoView(page, el, true);
  return el;
}

/** A still of the window, or of the element `clip` with a margin. */
export async function shot(page, name, { clip, margin = 16, fullPage = false } = {}) {
  const file = path.join(OUT, name + '.png');
  await page.evaluate(() => { const c = document.getElementById('__cursor'); if (c) c.style.display = 'none'; });
  if (clip) {
    const el = await page.waitForSelector(clip, { visible: true });
    const b = await el.evaluate(e => { const r = e.getBoundingClientRect(); return { x: r.x + scrollX, y: r.y + scrollY, width: r.width, height: r.height }; });
    await page.screenshot({ path: file, clip: { x: Math.max(0, b.x - margin), y: Math.max(0, b.y - margin), width: b.width + 2 * margin, height: b.height + 2 * margin } });
  } else {
    await page.screenshot({ path: file, fullPage });
  }
  await page.evaluate(() => { const c = document.getElementById('__cursor'); if (c) c.style.display = ''; });
  console.log('shot', file);
}

/** Records what `fn` does into `<name>.gif` (and keeps the webm), `speed` > 1 to quicken it. */
export async function record(page, name, fn, { speed = 1, width = 880, fps = 10 } = {}) {
  const webm = path.join(OUT, name + '.webm');
  const rec = await page.screencast({ path: webm });
  await pause(500);
  await fn();
  await pause(900);
  await rec.stop();
  const gif = path.join(OUT, name + '.gif');
  const filters = `setpts=PTS/${speed},fps=${fps},scale=${width}:-1:flags=lanczos,split[a][b];[a]palettegen=max_colors=64:stats_mode=diff[p];[b][p]paletteuse=dither=none:diff_mode=rectangle`;
  execFileSync('ffmpeg', ['-y', '-loglevel', 'error', '-i', webm, '-vf', filters, gif]);
  console.log('gif', gif, (fs.statSync(gif).size / 1024).toFixed(0) + ' KiB');
}
