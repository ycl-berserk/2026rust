'use strict';

const $ = selector => document.querySelector(selector);
const $$ = selector => Array.from(document.querySelectorAll(selector));
const repo = 'https://github.com/Heng-gi/tcanvas-rs';

function selectInGroup(button) {
  for (const item of button.parentElement.querySelectorAll('button')) {
    item.setAttribute('aria-pressed', item === button);
  }
}

function setMenu(open) {
  $('#nav').classList.toggle('open', open);
  $('#menu').setAttribute('aria-expanded', open);
}
$('#menu').onclick = () => setMenu(!$('#nav').classList.contains('open'));
document.addEventListener('click', event => {
  if (!event.target.closest('#menu')) setMenu(false);
});
const links = $$('#nav a');
function markSection() {
  const current = links.filter(a => $(a.hash).getBoundingClientRect().top < 160).pop();
  for (const a of links) {
    if (a === current) a.setAttribute('aria-current', 'location');
    else a.removeAttribute('aria-current');
  }
}
window.addEventListener('scroll', markSection, { passive: true });
markSection();

// Only the three pointers move. The illustration is a still from the film.
if (matchMedia('(hover:hover) and (prefers-reduced-motion:no-preference)').matches) {
  const scene = $('.hero');
  const pointers = $$('.pointer');
  scene.onpointermove = event => {
    const box = scene.getBoundingClientRect();
    const x = (event.clientX - box.left) / box.width - 0.5;
    const y = (event.clientY - box.top) / box.height - 0.5;
    pointers.forEach((pointer, i) => {
      const distance = [30, -22, 18][i];
      pointer.style.translate = (x * distance) + 'px ' + (y * distance) + 'px';
    });
  };
  scene.onpointerleave = () => pointers.forEach(p => p.style.translate = '');
}

for (const tab of $$('[data-view]')) {
  tab.onclick = () => {
    selectInGroup(tab);
    for (const img of $$('.preview img')) img.hidden = img.id !== tab.dataset.view;
  };
}

const viewer = $('#viewer');
const video = $('video');
const enlarged = $('#viewer img');
function openViewer(film) {
  const image = $('.preview img:not([hidden])');
  video.hidden = $('#videoLink').hidden = !film;
  enlarged.hidden = film;
  if (!film) {
    enlarged.src = image.src;
    enlarged.alt = image.alt;
  }
  viewer.setAttribute('aria-label', film ? '中文宣传片' : image.alt);
  viewer.showModal();
  viewer.scrollTo(0, 0);
  if (film) video.play().catch(() => { /* Native controls allow manual playback. */ });
}
for (const button of $$('[data-film]')) button.onclick = () => openViewer(true);
$('#zoom').onclick = $('.preview').onclick = () => openViewer(false);
$('.dismiss').onclick = () => viewer.close();
viewer.onclick = e => { if (e.target === viewer) viewer.close(); };
viewer.onclose = () => {
  video.pause();
  if (video.readyState > 0) video.currentTime = 0;
};

// Generate a fresh sample room locally. Keep it stable when switching clients.
const room = Array.from(crypto.getRandomValues(new Uint8Array(12)), n => n.toString(16).padStart(2, '0')).join('');
const steps = ['git clone ' + repo + '.git', 'cd tcanvas-rs'];
const launch = 'cargo run --locked -p tcanvas-cli -- ';
const commands = {
  web: [...steps, 'pnpm --dir frontend install --frozen-lockfile', 'pnpm --dir frontend build',
    launch + '--bind 127.0.0.1 --room "' + room + '"'],
  tui: [...steps, launch + '--tui --room "' + room + '" --file ./tui.tcanvas']
};
const webHelp = $('#nextStep').cloneNode(true);
let mode = 'web';
function setMode(button) {
  selectInGroup(button);
  mode = button.dataset.mode;
  $('#commands').replaceChildren(...commands[mode].map(line => {
    const span = document.createElement('span');
    span.className = 'line';
    span.textContent = line;
    return span;
  }));
  if (mode === 'web') $('#nextStep').replaceWith(webHelp.cloneNode(true));
  else $('#nextStep').textContent = '在交互式终端中启动，输入 :new text notes 新建笔记，按 i 编辑，Esc 返回，:q 保存退出。';
}
for (const button of $$('[data-mode]')) button.onclick = () => setMode(button);
setMode($('[data-mode="web"]'));
let timer;
function notify(message) {
  clearTimeout(timer);
  $('#toast').textContent = message;
  timer = setTimeout(() => $('#toast').textContent = '', 2800);
}
$('[data-copy]').onclick = async () => {
  try {
    await navigator.clipboard.writeText(commands[mode].join('\n'));
    notify('启动命令已复制，请勿公开房间口令');
  } catch {
    const range = document.createRange();
    range.selectNodeContents($('#commands'));
    getSelection().removeAllRanges();
    getSelection().addRange(range);
    notify('命令已选中，请手动复制');
  }
};

const search = $('#search');
let manual = [];
let group = 0;
function renderManual() {
  const query = search.value.trim().toLowerCase();
  const terms = query.split(/[\s+]+/).filter(Boolean);
  const items = [];
  manual.forEach((section, index) => {
    if (!terms.length && index !== group) return;
    for (const item of section.items) {
      const content = [section.title, item.title, item.text, ...(item.keys || [])].join(' ').toLowerCase();
      if (terms.every(term => content.includes(term))) items.push(item);
    }
  });
  $$('#groups button').forEach((button, index) => {
    button.setAttribute('aria-pressed', !terms.length && group === index);
  });
  $('#results').textContent = terms.length ? (items.length ? '找到 ' + items.length + ' 项操作' : '没有匹配的操作，试试「终端」或「文件」。') : '';
  $('#operations').replaceChildren(...items.map(item => {
    const entry = document.createElement('article');
    entry.className = 'entry';
    const heading = document.createElement('h3');
    heading.textContent = item.title;
    if (item.keys) {
      const combo = document.createElement('span');
      for (const key of item.keys) {
        const kbd = document.createElement('kbd');
        kbd.textContent = key;
        combo.append(kbd);
      }
      heading.append(combo);
    }
    const p = document.createElement('p');
    p.textContent = item.text;
    entry.append(heading, p);
    return entry;
  }));
}
async function setupManual() {
  try {
    const response = await fetch('./manual.json');
    if (!response.ok) throw new Error('Manual unavailable');
    manual = await response.json();
    manual.forEach((section, index) => {
      const button = document.createElement('button');
      button.textContent = section.title;
      button.onclick = () => {
        search.value = '';
        group = index;
        renderManual();
      };
      $('#groups').append(button);
    });
    search.oninput = renderManual;
    renderManual();
  } catch {
    $('#results').textContent = '手册暂时无法加载，请打开完整用户手册。';
    search.disabled = true;
  }
}
setupManual();
document.addEventListener('keydown', event => {
  if (viewer.open) return;
  if (event.key === 'Escape') {
    setMenu(false);
    if (document.activeElement === search) {
      search.value = '';
      renderManual();
      search.blur();
    }
  }
  if (event.key === '/' && !event.ctrlKey && !event.metaKey && !event.altKey && event.target.tagName !== 'INPUT') {
    event.preventDefault();
    setMenu(false);
    $('#manual').scrollIntoView();
    search.focus({ preventScroll: true });
  }
});

const slider = $('.compare input');
slider.oninput = () => {
  $('.compare').style.setProperty('--position', slider.value + '%');
  slider.setAttribute('aria-valuetext', '高斯滤波 ' + slider.value + '%，双边滤波 ' + (100 - slider.value) + '%');
};
slider.oninput();
