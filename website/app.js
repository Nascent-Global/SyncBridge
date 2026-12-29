// The download page asks GitHub for SyncBridge's releases and shows them: the newest one as a
// download on each system's line, and the older ones in a small list behind a button there.
// Until GitHub answers, and when it doesn't, the page shows the list it has: the one this
// browser remembered, or the one that was published with the page, whichever is newer.
//
// What GitHub answers comes from outside, so it's checked before it's shown. So are the two
// kept lists. A tag and a file's
// name may only hold letters, digits, dots, dashes and underscores, and the address of a
// download is put together here from those two and never taken as it came.

(() => {
  'use strict';

  const REPO = 'Nascent-Global/Syncbridge';
  const WEB = 'https://github.com/' + REPO;
  const ASK = 'https://api.github.com/repos/' + REPO + '/releases?per_page=100';
  // Where the last answer is remembered in this browser, so the page is full at once next time.
  const KEPT = 'syncbridge.releases.1';
  // The list as GitHub gave it when the page was published. It sits next to the page, so
  // reading it asks GitHub nothing. It's for a first visit from a network that has used up the
  // questions GitHub answers in an hour.
  const SAVED = 'releases.json';

  // The file of a release for each system, in the order the page shows them. From 1.0.0 on the
  // download for Windows and for Linux is the program itself; up to 0.4.0 it was an archive.
  // A release is looked through for the first name first. Only these exact names are taken.
  const SYSTEMS = {
    android: { files: ['SyncBridge-android.apk'], name: 'Android' },
    mac: { files: ['SyncBridge-mac-arm64.zip'], name: 'Mac' },
    windows: { files: ['SyncBridge-windows-x86_64.exe', 'SyncBridge-windows-x86_64.zip'], name: 'Windows' },
    linux: { files: ['SyncBridge-linux-x86_64', 'SyncBridge-linux-x86_64.tar.gz'], name: 'Linux' },
  };

  // A release's file for a system, or nothing if it has none.
  function fileFor(release, system) {
    for (const name of SYSTEMS[system].files) {
      const file = release.files.find((one) => one.name === name);
      if (file) return file;
    }
    return undefined;
  }

  const $ = (id) => document.getElementById(id);

  // ---- Small helpers for building the page ------------------------------------------------

  function el(tag, attrs, ...children) {
    const node = document.createElement(tag);
    for (const [key, value] of Object.entries(attrs || {})) node.setAttribute(key, value);
    node.append(...children);
    return node;
  }

  function icon(name, size) {
    const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
    svg.setAttribute('width', size);
    svg.setAttribute('height', size);
    svg.setAttribute('aria-hidden', 'true');
    const use = document.createElementNS('http://www.w3.org/2000/svg', 'use');
    use.setAttribute('href', '#i-' + name);
    svg.append(use);
    return svg;
  }

  function size(bytes) {
    if (!(bytes > 0)) return '';
    // The space before the unit doesn't break, so "MB" never stands alone on a line.
    if (bytes >= 1e6) return (bytes / 1e6).toFixed(1) + '\u00a0MB';
    return Math.max(1, Math.round(bytes / 1e3)) + '\u00a0KB';
  }

  function day(iso, month) {
    const when = new Date(iso);
    if (!iso || Number.isNaN(when.getTime())) return '';
    return new Intl.DateTimeFormat(undefined, { day: 'numeric', month: month || 'long', year: 'numeric' }).format(when);
  }

  // "v0.4.0" is version "0.4.0".
  const version = (tag) => tag.replace(/^v(?=\d)/, '');

  // ---- Checking what GitHub answered --------------------------------------------------------

  const NAME = /^[A-Za-z0-9._-]{1,80}$/;

  // Turns GitHub's answer, or the copy remembered from last time, into the few things the page
  // shows. Anything that isn't shaped as expected is left out. Returns null if it isn't a list.
  function checked(answer) {
    if (!Array.isArray(answer)) return null;
    const releases = [];
    for (const one of answer.slice(0, 100)) {
      if (!one || one.draft || typeof one.tag_name !== 'string' || !NAME.test(one.tag_name)) continue;
      const files = [];
      for (const asset of Array.isArray(one.assets) ? one.assets.slice(0, 40) : []) {
        if (!asset || typeof asset.name !== 'string' || !NAME.test(asset.name)) continue;
        files.push({
          name: asset.name,
          size: Number.isFinite(asset.size) ? asset.size : 0,
          url: WEB + '/releases/download/' + one.tag_name + '/' + asset.name,
        });
      }
      releases.push({
        tag: one.tag_name,
        early: one.prerelease === true,
        at: typeof one.published_at === 'string' ? one.published_at : '',
        files,
      });
    }
    return releases;
  }

  // What's worth remembering of the answer: only what `checked` reads.
  function slim(answer) {
    return answer.slice(0, 100).map((one) => ({
      tag_name: one.tag_name,
      draft: one.draft === true,
      prerelease: one.prerelease === true,
      published_at: one.published_at,
      assets: (Array.isArray(one.assets) ? one.assets : []).slice(0, 40).map((a) => ({ name: a.name, size: a.size })),
    }));
  }

  // A kept list and when GitHub gave it, or nothing if it isn't shaped as expected or is empty.
  function read(kept) {
    const releases = kept && checked(kept.list);
    return releases && releases.length ? { releases, at: Number(kept.at) || 0 } : null;
  }

  function remembered() {
    try {
      return read(JSON.parse(localStorage.getItem(KEPT) || 'null'));
    } catch (_) {
      return null;
    }
  }

  // The list that was published with the page. A page without one just asks GitHub.
  async function published() {
    try {
      const answer = await fetch(SAVED, { credentials: 'omit', cache: 'no-cache' });
      return answer.ok ? read(await answer.json()) : null;
    } catch (_) {
      return null;
    }
  }

  function remember(answer) {
    try {
      localStorage.setItem(KEPT, JSON.stringify({ at: Date.now(), list: slim(answer) }));
    } catch (_) {
      // A browser that keeps nothing: the page asks again next time.
    }
  }

  // ---- Which system is this -----------------------------------------------------------------

  function here() {
    const agent = navigator.userAgent || '';
    const platform = (navigator.userAgentData && navigator.userAgentData.platform) || navigator.platform || '';
    if (/Android/i.test(agent)) return 'android';
    if (/iPhone|iPad|iPod/i.test(agent) || (/Mac/i.test(platform) && navigator.maxTouchPoints > 1)) return 'iphone';
    if (/CrOS/.test(agent)) return '';
    if (/Mac/i.test(platform)) return 'mac';
    if (/Win/i.test(platform)) return 'windows';
    if (/Linux|X11/i.test(platform)) return 'linux';
    return '';
  }

  const thisSystem = here();
  const known = thisSystem in SYSTEMS;
  let releases = [];

  const paperOf = (system) => document.querySelector('.feed[data-system="' + system + '"]');

  // This device's system comes first, then the phone it goes with, then the rest. The two that
  // this visitor needs have the filled button, and the others a quieter one. Where the system
  // isn't known, all four are equal.
  function arrange() {
    const order = Object.keys(SYSTEMS);
    if (known && thisSystem !== 'android') {
      order.splice(order.indexOf(thisSystem), 1);
      order.unshift(thisSystem);
    }
    $('feeds').append(...order.map(paperOf));
    for (const system of order) {
      const button = paperOf(system).querySelector('.get');
      const mine = !known || system === thisSystem || system === 'android';
      button.classList.toggle('filled', mine);
      button.classList.toggle('tonal', !mine);
    }
    $('latest-note').hidden = thisSystem !== 'iphone';
    // The one line for a terminal is for a Mac and for Linux. Someone on another system
    // isn't shown it.
    $('terminal').hidden = known && thisSystem !== 'mac' && thisSystem !== 'linux';
  }

  // ---- The older versions under a download ----------------------------------------------------

  // The list opens over the page where the browser can do that, so nothing under it moves.
  // Elsewhere it opens in its place.
  const floats = typeof HTMLElement.prototype.showPopover === 'function';

  // Under its button, or over it when there's no room below, and never off the screen.
  function place(menu, toggle, width, height) {
    const at = toggle.getBoundingClientRect();
    const left = Math.max(8, Math.min(at.left + at.width / 2 - width / 2, innerWidth - width - 8));
    const below = at.bottom + 4;
    const over = at.top - 4 - height;
    menu.style.left = left + 'px';
    menu.style.top = (below + height > innerHeight - 8 && over > 8 ? over : below) + 'px';
  }

  function olderFor(system) {
    const spot = paperOf(system).querySelector('.older');
    const older = releases
      .slice(1)
      .map((release) => ({ release, file: fileFor(release, system) }))
      .filter((one) => one.file);
    if (!older.length) {
      spot.replaceChildren();
      return;
    }

    const id = 'older-' + system;
    const menu = el(
      'div',
      { class: 'menu', id, 'aria-label': 'Older versions for ' + SYSTEMS[system].name },
      ...older.map(({ release, file }) =>
        el('a', { href: file.url }, el('span', { class: 'v' }, version(release.tag)), el('span', { class: 'd' }, [day(release.at, 'short'), size(file.size)].filter(Boolean).join(' · ')))
      )
    );
    const called = 'Older versions for ' + SYSTEMS[system].name;
    const toggle = el('button', { class: 'icon-btn older-toggle', type: 'button', 'aria-label': called, title: 'Older versions' }, icon('history', 22));

    if (floats) {
      menu.setAttribute('popover', '');
      toggle.setAttribute('popovertarget', id);
      // Before it shows, from what it will measure, so it never shows in the wrong place.
      toggle.addEventListener('click', () => place(menu, toggle, Math.min(256, innerWidth - 16), older.length * (matchMedia('(pointer: coarse)').matches ? 48 : 40) + 16));
      menu.addEventListener('toggle', (event) => {
        if (event.newState !== 'open') return;
        const box = menu.getBoundingClientRect();
        place(menu, toggle, box.width, box.height);
      });
    } else {
      menu.classList.add('in-place');
      menu.hidden = true;
      toggle.setAttribute('aria-expanded', 'false');
      toggle.setAttribute('aria-controls', id);
      toggle.addEventListener('click', () => {
        menu.hidden = !menu.hidden;
        toggle.setAttribute('aria-expanded', String(!menu.hidden));
      });
    }
    spot.replaceChildren(toggle, menu);
  }

  // A list that's open stays where it was put, so it closes when the page moves under it.
  function closeLists() {
    if (!floats) return;
    for (const menu of document.querySelectorAll('.menu:popover-open')) menu.hidePopover();
  }
  addEventListener('scroll', closeLists, { passive: true });
  addEventListener('resize', closeLists);

  // ---- The newest version under each logo -----------------------------------------------------

  function draw() {
    const newest = releases[0];
    const got = new Set();
    for (const [system, { name: called }] of Object.entries(SYSTEMS)) {
      const paper = paperOf(system);
      const button = paper.querySelector('.get');
      const none = paper.querySelector('.none');
      const file = newest && fileFor(newest, system);
      if (file) got.add(file.name);
      if (file) {
        button.href = file.url;
        button.setAttribute('aria-label', 'Download SyncBridge ' + version(newest.tag) + ' for ' + called + (file.size ? ', ' + size(file.size) : ''));
      } else {
        button.removeAttribute('href');
      }
      // How big it is stands in the button, after its word.
      button.dataset.size = file ? size(file.size) : '';
      button.hidden = !file;
      none.textContent = newest && !file ? 'Not in version ' + version(newest.tag) : '';
      none.hidden = !newest || Boolean(file);
      olderFor(system);
    }

    // What to do with a download is said on the line of the system this visitor is on, and
    // only while that file is the download: an older release's archive is opened another way.
    for (const words of document.querySelectorAll('.then[data-file]')) {
      const system = words.closest('.feed').dataset.system;
      words.hidden = system !== thisSystem || !got.has(words.dataset.file);
    }

    const news = $('whats-new');
    news.hidden = !newest;
    if (newest) {
      news.href = WEB + '/releases/tag/' + newest.tag;
      news.textContent = 'What’s new in ' + version(newest.tag);
    }
  }

  // `state` is "looking", "here" or "failed". The papers only come out when there's a release.
  function setLatest(state, title, words) {
    const latest = $('latest');
    latest.dataset.state = state;
    $('latest-title').textContent = title;
    $('latest-state').textContent = words;
    $('latest-actions').hidden = state !== 'failed';
    for (const paper of latest.querySelectorAll('.paper')) paper.inert = state !== 'here';
  }

  function show(found, note) {
    releases = found;
    const newest = releases[0];
    setLatest('here', 'SyncBridge ' + version(newest.tag), [day(newest.at), newest.early ? 'A pre-release' : ''].filter(Boolean).join('. ') + (note ? '. ' + note : '.'));
    draw();
  }

  function showNothing(title, words) {
    releases = [];
    setLatest('failed', title, words);
    draw();
  }

  async function ask() {
    let kept = remembered();
    if (kept) show(kept.releases);
    else setLatest('looking', 'The newest version', 'Asking GitHub which version is the newest.');

    const saved = await published();
    if (saved && (!kept || saved.at > kept.at)) {
      kept = saved;
      show(kept.releases);
    }

    let failure;
    try {
      const answer = await fetch(ASK, { headers: { Accept: 'application/vnd.github+json' }, credentials: 'omit', referrerPolicy: 'no-referrer' });
      if (answer.ok) {
        const list = await answer.json();
        const found = checked(list);
        if (found && found.length) {
          remember(list);
          show(found);
          return;
        }
        if (found) {
          showNothing('No version yet', 'SyncBridge has no release on GitHub yet. It can be built from its source.');
          return;
        }
        failure = 'GitHub answered with something this page can’t read.';
      } else if (answer.status === 403 || answer.status === 429) {
        failure = 'GitHub answers only so many questions an hour from one network, and that number is used up. Try again later, or open the releases on GitHub.';
      } else {
        failure = 'GitHub couldn’t give the list just now. Try again, or open the releases on GitHub.';
      }
    } catch (_) {
      failure = 'GitHub couldn’t be reached. Check the connection and try again, or open the releases on GitHub.';
    }

    if (kept) {
      const since = day(new Date(kept.at).toISOString());
      show(kept.releases, 'GitHub couldn’t be asked just now, so this is what it said' + (since ? ' on ' + since : ' last time'));
    } else {
      showNothing('The list didn’t arrive', failure);
    }
  }

  // ---- What can be pressed ------------------------------------------------------------------

  $('again').addEventListener('click', ask);

  // Copying the one line. Without a clipboard to write to, the line is selected instead, so
  // the usual keys copy it.
  const copy = $('copy');
  copy.hidden = false;
  let copied = 0;
  copy.addEventListener('click', async () => {
    const line = $('one-line');
    let words = 'Copied';
    try {
      await navigator.clipboard.writeText(line.textContent);
    } catch (_) {
      const range = document.createRange();
      range.selectNodeContents(line);
      const selection = getSelection();
      selection.removeAllRanges();
      selection.addRange(range);
      words = 'Selected';
    }
    $('copy-words').textContent = words;
    $('copy-icon').setAttribute('href', '#i-check');
    clearTimeout(copied);
    copied = setTimeout(() => {
      $('copy-words').textContent = 'Copy';
      $('copy-icon').setAttribute('href', '#i-copy');
    }, 2000);
  });

  // ---- The colours, and light or dark -----------------------------------------------------------

  // theme.js has written both on the root before the page was drawn. Here they're changed: the
  // same four sets the apps offer under "Colour", and light or dark, which starts as the system
  // has it. A choice is kept in this browser.
  const root = document.documentElement;
  const COLOURS = ['today', 'soft', 'indigo', 'plum'];
  const systemDark = matchMedia('(prefers-color-scheme: dark)');
  const system = () => (systemDark.matches ? 'dark' : 'light');

  function kept(key) {
    try {
      return localStorage.getItem(key);
    } catch (_) {
      return null;
    }
  }

  function keep(key, value) {
    try {
      if (value) localStorage.setItem(key, value);
      else localStorage.removeItem(key);
    } catch (_) {
      // A browser that keeps nothing: the choice lasts as long as the page.
    }
  }

  // Makes the controls say what the page wears now.
  function dress() {
    const dark = root.dataset.mode === 'dark';
    const words = dark ? 'Switch to light' : 'Switch to dark';
    $('mode').setAttribute('aria-label', words);
    $('mode').title = words;
    $('mode-icon').setAttribute('href', dark ? '#i-sun' : '#i-moon');
    for (const one of document.querySelectorAll('#hues input')) one.checked = one.value === root.dataset.colour;
    // The browser's own frame takes the colour around the pane.
    const around = getComputedStyle(root).getPropertyValue('--container').trim();
    if (around) $('theme-colour').setAttribute('content', around);
  }

  $('hues').addEventListener('change', (event) => {
    const colour = event.target.value;
    if (!COLOURS.includes(colour)) return;
    root.dataset.colour = colour;
    keep('syncbridge.colour', colour);
    dress();
  });

  $('mode').addEventListener('click', () => {
    const to = root.dataset.mode === 'dark' ? 'light' : 'dark';
    root.dataset.mode = to;
    // Chosen back to what the system has, the page follows the system again.
    keep('syncbridge.mode', to === system() ? '' : to);
    dress();
  });

  systemDark.addEventListener('change', () => {
    if (kept('syncbridge.mode')) return;
    root.dataset.mode = system();
    dress();
  });

  $('hues').hidden = false;
  $('mode').hidden = false;
  dress();

  arrange();
  ask();
})();
