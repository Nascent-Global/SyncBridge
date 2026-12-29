// The download page asks GitHub for SyncBridge's releases and shows them: the newest one as two
// papers to take, one for the computer and one for the phone, and every one in a list.
//
// What GitHub answers comes from outside, so it's checked before it's shown. A tag and a file's
// name may only hold letters, digits, dots, dashes and underscores, the address of a download is
// put together here from those two and never taken as it came, and a release's notes become
// text on the page, never markup.

(() => {
  'use strict';

  const REPO = 'Nascent-Global/Syncbridge';
  const WEB = 'https://github.com/' + REPO;
  const ASK = 'https://api.github.com/repos/' + REPO + '/releases?per_page=100';
  // Where the last answer is remembered in this browser, so the page is full at once next time.
  const KEPT = 'syncbridge.releases.1';

  // The file of a release for each system. `tried` follows the table in the README: when a
  // system has been tried on a real computer, say so there and here.
  const SYSTEMS = {
    android: { file: 'SyncBridge-android.apk', name: 'Android', needs: 'Android 12 or later', tried: true },
    mac: { file: 'SyncBridge-mac-arm64.zip', name: 'Mac', needs: 'A Mac with Apple silicon, macOS 13 or later', tried: true },
    windows: { file: 'SyncBridge-windows-x86_64.zip', name: 'Windows', needs: 'Windows 10 or 11, on a 64-bit Intel or AMD computer', tried: false },
    linux: { file: 'SyncBridge-linux-x86_64.tar.gz', name: 'Linux', needs: 'Linux on a 64-bit Intel or AMD computer', tried: false },
  };
  const OTHER_FILES = {
    'install.sh': 'The script that installs on a Mac or on Linux',
    'SHA256SUMS': 'The checksums, as a file',
  };
  // Parts of a release's notes that this page already says in its own words.
  const SAID_HERE = /^(downloads?|install(ing)?|checksums?)\b/i;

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

  function day(iso) {
    const when = new Date(iso);
    if (!iso || Number.isNaN(when.getTime())) return '';
    return new Intl.DateTimeFormat(undefined, { day: 'numeric', month: 'long', year: 'numeric' }).format(when);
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
      const notes = typeof one.body === 'string' ? one.body.slice(0, 20000) : '';
      const sums = sumsIn(notes);
      const files = [];
      for (const asset of Array.isArray(one.assets) ? one.assets.slice(0, 40) : []) {
        if (!asset || typeof asset.name !== 'string' || !NAME.test(asset.name)) continue;
        const digest = typeof asset.digest === 'string' && /^sha256:[0-9a-f]{64}$/.test(asset.digest) ? asset.digest.slice(7) : '';
        files.push({
          name: asset.name,
          size: Number.isFinite(asset.size) ? asset.size : 0,
          url: WEB + '/releases/download/' + one.tag_name + '/' + asset.name,
          sum: digest || sums[asset.name] || '',
        });
      }
      files.sort((a, b) => place(a.name) - place(b.name));
      releases.push({
        tag: one.tag_name,
        early: one.prerelease === true,
        at: typeof one.published_at === 'string' ? one.published_at : '',
        notes,
        files,
      });
    }
    return releases;
  }

  // Where a file stands in a release's list: the four systems first, then the rest as it came.
  function place(name) {
    const at = Object.values(SYSTEMS).findIndex((system) => system.file === name);
    return at < 0 ? Object.keys(SYSTEMS).length : at;
  }

  // The checksums a release's notes list: 64 hex digits, spaces, a file's name.
  function sumsIn(notes) {
    const sums = {};
    for (const line of notes.split(/\r?\n/)) {
      const found = /^\s*([0-9a-f]{64})\s+([A-Za-z0-9._-]{1,80})\s*$/.exec(line);
      if (found) sums[found[2]] = found[1];
    }
    return sums;
  }

  // What's worth remembering of the answer: only what `checked` reads.
  function slim(answer) {
    return answer.slice(0, 100).map((one) => ({
      tag_name: one.tag_name,
      draft: one.draft === true,
      prerelease: one.prerelease === true,
      published_at: one.published_at,
      body: typeof one.body === 'string' ? one.body.slice(0, 20000) : '',
      assets: (Array.isArray(one.assets) ? one.assets : []).slice(0, 40).map((a) => ({ name: a.name, size: a.size, digest: a.digest })),
    }));
  }

  function remembered() {
    try {
      const kept = JSON.parse(localStorage.getItem(KEPT) || 'null');
      const releases = kept && checked(kept.list);
      return releases && releases.length ? { releases, at: Number(kept.at) || 0 } : null;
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

  // ---- A release's notes, as text -----------------------------------------------------------

  // `code`, **strong** and [words](https://address). Everything else stays as it was written.
  function inline(text) {
    const parts = [];
    const find = /`([^`\n]+)`|\*\*([^*\n]+)\*\*|\[([^\]\n]+)\]\((https:\/\/[^\s)]+)\)/g;
    let from = 0;
    let found;
    while ((found = find.exec(text))) {
      if (found.index > from) parts.push(text.slice(from, found.index));
      if (found[1] !== undefined) parts.push(el('code', null, found[1]));
      else if (found[2] !== undefined) parts.push(el('strong', null, ...inline(found[2])));
      else parts.push(el('a', { href: found[4], rel: 'noopener noreferrer' }, found[3]));
      from = find.lastIndex;
    }
    if (from < text.length) parts.push(text.slice(from));
    return parts;
  }

  const cells = (line) => line.trim().replace(/^\||\|$/g, '').split('|').map((cell) => cell.trim());

  // The notes are Markdown as GitHub's release pages write it. This reads headings, lists,
  // tables, code and paragraphs, and leaves out the parts the page says itself.
  function notesOf(text) {
    const out = document.createDocumentFragment();
    const lines = text.replace(/\r\n?/g, '\n').split('\n');
    const fence = /^\s*```/;
    const bullet = /^\s*[-*]\s+(.*)$/;
    const numbered = /^\s*\d+[.)]\s+(.*)$/;
    const heading = /^\s{0,3}#{1,6}\s+(.*?)\s*#*\s*$/;
    const row = /^\s*\|.*\|\s*$/;
    const rule = /^\s*\|[\s:|-]+\|\s*$/;
    // Before the first heading is the sentence about what SyncBridge is, which the page has.
    let shown = false;
    let i = 0;

    while (i < lines.length) {
      const line = lines[i];
      let found;

      if (fence.test(line)) {
        const code = [];
        i += 1;
        while (i < lines.length && !fence.test(lines[i])) code.push(lines[i++]);
        i += 1;
        if (shown) out.append(el('pre', null, el('code', null, code.join('\n'))));
        continue;
      }
      if ((found = heading.exec(line))) {
        shown = !SAID_HERE.test(found[1]);
        if (shown) out.append(el('h4', null, ...inline(found[1])));
        i += 1;
        continue;
      }
      if (!shown || !line.trim()) {
        i += 1;
        continue;
      }
      if (row.test(line) && i + 1 < lines.length && rule.test(lines[i + 1])) {
        const head = el('tr', null, ...cells(line).map((cell) => el('th', { scope: 'col' }, ...inline(cell))));
        const body = el('tbody');
        i += 2;
        while (i < lines.length && row.test(lines[i])) {
          body.append(el('tr', null, ...cells(lines[i]).map((cell) => el('td', null, ...inline(cell)))));
          i += 1;
        }
        out.append(el('div', { class: 'table' }, el('table', null, el('thead', null, head), body)));
        continue;
      }
      if (bullet.test(line) || numbered.test(line)) {
        const kind = bullet.test(line) ? bullet : numbered;
        const list = el(kind === bullet ? 'ul' : 'ol');
        while (i < lines.length && (found = kind.exec(lines[i]))) {
          let words = found[1];
          i += 1;
          // A line that goes on, indented, belongs to the same point.
          while (i < lines.length && /^\s{2,}\S/.test(lines[i]) && !kind.test(lines[i])) words += ' ' + lines[i++].trim();
          list.append(el('li', null, ...inline(words)));
        }
        out.append(list);
        continue;
      }
      const words = [];
      while (i < lines.length && lines[i].trim() && !fence.test(lines[i]) && !heading.test(lines[i]) && !bullet.test(lines[i]) && !numbered.test(lines[i]) && !row.test(lines[i])) {
        words.push(lines[i++].trim());
      }
      out.append(el('p', null, ...inline(words.join(' '))));
    }
    return out;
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
  let computer = ['mac', 'windows', 'linux'].includes(thisSystem) ? thisSystem : '';
  let releases = [];

  // ---- The newest version: the two papers ---------------------------------------------------

  function fileFor(release, system) {
    return release && release.files.find((file) => file.name === SYSTEMS[system].file);
  }

  function setGet(link, file) {
    if (file) {
      link.href = file.url;
      link.hidden = false;
    } else {
      link.removeAttribute('href');
      link.hidden = true;
    }
  }

  function drawPapers() {
    const newest = releases[0];

    // The computer's paper.
    const system = computer && SYSTEMS[computer];
    const file = computer ? fileFor(newest, computer) : null;
    for (const radio of document.querySelectorAll('input[name="computer"]')) radio.checked = radio.value === computer;
    if (!system) {
      $('computer-needs').textContent = 'Open this page on your computer, or choose it here.';
    } else if (newest && !file) {
      $('computer-needs').textContent = 'Version ' + version(newest.tag) + ' has no download for ' + system.name + '. An older version in the list below may have one.';
    } else {
      $('computer-needs').textContent = system.needs + (system.tried ? '' : '. Untested');
    }
    $('computer-get-words').textContent = system ? 'Download for ' + system.name : 'Download';
    $('computer-file').textContent = file ? [file.name, size(file.size)].filter(Boolean).join(', ') : '';
    setGet($('computer-get'), file);

    // The phone's paper.
    const apk = fileFor(newest, 'android');
    $('phone-needs').textContent = newest && !apk ? 'Version ' + version(newest.tag) + ' has no download for Android. An older version in the list below may have one.' : SYSTEMS.android.needs;
    $('phone-hint').textContent =
      thisSystem === 'iphone' ? 'There is no SyncBridge for iPhone. It works with an Android phone.' : thisSystem === 'android' ? '' : 'It’s easiest to open this page on the phone and download it there.';
    $('phone-file').textContent = apk ? [apk.name, size(apk.size)].filter(Boolean).join(', ') : '';
    setGet($('phone-get'), apk);

    // Setting up: only the chosen computer's lines, or all of them when none is chosen.
    for (const how of document.querySelectorAll('.how')) {
      how.hidden = Boolean(computer) && !how.dataset.for.split(' ').includes(computer);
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

  // ---- Every version: the list --------------------------------------------------------------

  function about(release, newest) {
    return [day(release.at), release.early ? 'Pre-release' : '', newest ? 'The newest' : ''].filter(Boolean).join(' · ');
  }

  function describe(name) {
    for (const system of Object.values(SYSTEMS)) {
      if (system.file === name) return system.needs + (system.tried ? '' : '. Untested');
    }
    return OTHER_FILES[name] || '';
  }

  function versionRow(release, newest, open) {
    const body = el('div', { class: 'v-body' });

    const notes = notesOf(release.notes);
    if (notes.childNodes.length) body.append(el('div', { class: 'notes' }, notes));

    if (release.files.length) {
      const files = el('ul', { class: 'files' });
      for (const file of release.files) {
        const item = el('li', null, el('a', { href: file.url }, file.name));
        const what = describe(file.name);
        if (what) item.append(el('span', { class: 'for' }, what));
        if (file.size) item.append(el('span', { class: 'size' }, size(file.size)));
        files.append(item);
      }
      body.append(el('div', null, el('h4', null, 'Files'), files));

      const sums = release.files.filter((file) => file.sum);
      if (sums.length) {
        body.append(
          el('details', { class: 'sums' }, el('summary', null, 'Checksums (SHA-256)'), el('pre', null, sums.map((file) => file.sum + '  ' + file.name).join('\n')))
        );
      }
    } else {
      body.append(el('p', null, 'This version has no files to download.'));
    }

    body.append(el('p', { class: 'v-link' }, el('a', { href: WEB + '/releases/tag/' + release.tag, rel: 'noopener' }, 'Version ' + version(release.tag) + ' on GitHub')));

    const row = el(
      'details',
      { class: 'version', 'data-tag': release.tag },
      el('summary', null, el('span', { class: 'v-num' }, version(release.tag)), el('span', { class: 'v-meta' }, about(release, newest)), icon('caret', 20)),
      body
    );
    row.open = open;
    return row;
  }

  function drawVersions() {
    const list = $('versions-list');
    // What someone opened stays open when the list is drawn again.
    const rows = Array.from(list.querySelectorAll('.version'));
    const wasOpen = new Set(rows.filter((row) => row.open).map((row) => row.dataset.tag));
    const first = rows.length === 0;
    list.replaceChildren(...releases.map((release, at) => versionRow(release, at === 0, first ? at === 0 : wasOpen.has(release.tag))));
  }

  // ---- Showing what's known -----------------------------------------------------------------

  function show(found, note) {
    releases = found;
    const newest = releases[0];
    setLatest('here', 'SyncBridge ' + version(newest.tag), [day(newest.at), newest.early ? 'A pre-release' : ''].filter(Boolean).join('. ') + (note ? '. ' + note : '.'));
    drawPapers();
    drawVersions();
    $('versions-state').textContent = releases.length === 1 ? 'This is the first version.' : 'The newest is on top. Each one keeps its files and what was new in it.';
  }

  function showNothing(title, words) {
    releases = [];
    setLatest('failed', title, words);
    drawPapers();
    $('versions-list').replaceChildren();
    $('versions-state').textContent = words;
  }

  async function ask() {
    const kept = remembered();
    if (kept) show(kept.releases);
    else {
      setLatest('looking', 'The newest version', 'Asking GitHub which version is the newest.');
      $('versions-state').textContent = 'The list comes from GitHub.';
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

  for (const radio of document.querySelectorAll('input[name="computer"]')) {
    radio.addEventListener('change', () => {
      computer = radio.value;
      drawPapers();
    });
  }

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

  if (thisSystem === 'android' || thisSystem === 'iphone') $('feeds').classList.add('phone-first');
  drawPapers();
  ask();
})();
