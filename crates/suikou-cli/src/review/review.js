// レビューの画面。選択した範囲へコメントを置く。
//
// 文字列を本文へ入れるときは textContent を使う。受け取った本文を HTML
// として解釈しない。
(() => {
  const BOX = ['article.md-content__inner', 'article', 'main'];
  const root = BOX.map((s) => document.querySelector(s)).find(Boolean);
  if (!root) return;

  const state = { comments: [] };

  // ページの背景の明るさから配色を選ぶ。生成器ごとに異なるテーマの印には依存しない。
  const applyScheme = () => {
    let dark = window.matchMedia('(prefers-color-scheme: dark)').matches;
    for (const n of [document.body, document.documentElement]) {
      const m = getComputedStyle(n).backgroundColor.match(/[\d.]+/g);
      if (!m || (m.length > 3 && Number(m[3]) === 0)) continue;
      dark = 0.2126 * m[0] + 0.7152 * m[1] + 0.0722 * m[2] < 128;
      break;
    }
    document.documentElement.classList.toggle('suikou-dark', dark);
  };
  applyScheme();
  const watch = { attributes: true, attributeFilter: ['class', 'style', 'data-md-color-scheme', 'data-theme'] };
  const observer = new MutationObserver(applyScheme);
  observer.observe(document.documentElement, watch);
  observer.observe(document.body, watch);
  window.matchMedia('(prefers-color-scheme: dark)').addEventListener('change', applyScheme);

  const el = (tag, cls, text) => {
    const n = document.createElement(tag);
    if (cls) n.className = cls;
    if (text !== undefined) n.textContent = text;
    return n;
  };

  const panel = el('div', 'suikou-panel');
  const count = el('div', 'suikou-count', 'コメント 0件');
  const toggle = el('button', 'suikou-btn', '一覧');
  const finish = el('button', 'suikou-btn', '完了');
  const sheet = el('div', 'suikou-sheet');
  sheet.hidden = true;
  panel.append(count, toggle, finish, sheet);
  document.body.append(panel);

  // 置いた箇所を一覧にする。多いときは画面から辿れないと探せない。
  const redrawSheet = () => {
    sheet.textContent = '';
    if (!state.comments.length) {
      sheet.append(el('div', 'suikou-item', 'まだ置いていない'));
      return;
    }
    for (const c of state.comments) {
      const item = el('div', 'suikou-item');
      const q = el('span', 'suikou-quote', c.quote);
      const b = el('span', '', ` ${c.body}`);
      item.append(q, b);
      if (!c.resolved) item.append(el('span', 'suikou-warn', ' 位置が未確定'));
      item.addEventListener('click', () => {
        const mark = [...document.querySelectorAll('.suikou-mark')].find(
          (m) => m.textContent === c.quote,
        );
        if (mark) mark.scrollIntoView({ block: 'center', behavior: 'smooth' });
      });
      sheet.append(item);
    }
  };

  toggle.addEventListener('click', () => {
    sheet.hidden = !sheet.hidden;
    if (!sheet.hidden) redrawSheet();
  });

  const refresh = () => {
    const open = state.comments.filter((c) => !c.resolved).length;
    count.textContent =
      `コメント ${state.comments.length}件` +
      (open ? ` / 位置が未確定 ${open}件` : '');
    if (!sheet.hidden) redrawSheet();
  };

  const blockOf = (node) => {
    let n = node.nodeType === 3 ? node.parentElement : node;
    while (n && n !== root && !/^(P|LI|H[1-6]|TD|TH|PRE|FIGCAPTION|BLOCKQUOTE)$/.test(n.tagName)) {
      n = n.parentElement;
    }
    return n && n !== root ? n : null;
  };

  const scopeOf = (quote, block) => {
    if (block && quote.trim() === block.textContent.trim()) return 'block';
    if (/[。．.\n]/.test(quote)) return 'line';
    return 'word';
  };

  let bubble = null;
  const close = () => {
    if (bubble) bubble.remove();
    bubble = null;
  };

  document.addEventListener('mouseup', (ev) => {
    if (bubble && bubble.contains(ev.target)) return;
    const sel = window.getSelection();
    const quote = sel ? String(sel) : '';
    close();
    if (!quote.trim()) return;
    const range = sel.getRangeAt(0);
    const block = blockOf(range.startContainer);
    if (!block || !root.contains(block)) return;

    const text = block.textContent;
    // ブロックの先頭から選択の開始までの距離を測る。indexOf では同じ語が
    // 複数あるときに1つ目を指してしまう。
    const head = document.createRange();
    head.selectNodeContents(block);
    head.setEnd(range.startContainer, range.startOffset);
    const at = head.toString().length;
    const before = text.slice(Math.max(0, at - 40), at);
    const after = text.slice(at + quote.length, at + quote.length + 40);

    bubble = el('div', 'suikou-bubble');
    const kinds = el('div', 'suikou-kinds');
    let scope = scopeOf(quote, block);
    for (const k of ['word', 'line', 'block']) {
      const b = el('button', 'suikou-kind' + (k === scope ? ' on' : ''), k);
      b.addEventListener('click', () => {
        scope = k;
        for (const o of kinds.children) o.classList.toggle('on', o.textContent === k);
      });
      kinds.append(b);
    }
    const area = el('textarea', 'suikou-text');
    area.placeholder = 'ここをどう直すか';
    const cancel = el('button', 'suikou-btn', '取消');
    const place = el('button', 'suikou-btn primary', '置く');
    const row = el('div', 'suikou-row');
    row.append(cancel, place);
    bubble.append(kinds, area, row);

    const rect = range.getBoundingClientRect();
    bubble.style.top = `${rect.bottom + window.scrollY + 6}px`;
    bubble.style.left = `${rect.left + window.scrollX}px`;
    document.body.append(bubble);
    area.focus();

    cancel.addEventListener('click', close);
    place.addEventListener('click', async () => {
      const body = area.value.trim();
      if (!body) return;
      const payload = {
        page: location.pathname,
        scope,
        quote,
        block: text,
        before,
        after,
        body,
      };
      const res = await fetch('/__review/comment', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(payload),
      });
      if (res.ok) {
        const c = await res.json();
        state.comments.push(c);
        mark(c);
        refresh();
      }
      close();
    });
  });

  finish.addEventListener('click', async () => {
    const res = await fetch('/__review/finish', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: '{}',
    });
    if (!res.ok) {
      count.textContent = 'まだコメントが無い';
      return;
    }
    count.textContent = `完了。${state.comments.length}件を記録した`;
    // 以後のコメントは別の記録へ入る。画面の状態も分ける。
    state.comments = [];
  });

  // 置いたコメントの箇所へ下線を引く。
  const mark = (c) => {
    const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
    while (walker.nextNode()) {
      const node = walker.currentNode;
      const at = node.data.indexOf(c.quote);
      if (at < 0) continue;
      const range = document.createRange();
      range.setStart(node, at);
      range.setEnd(node, at + c.quote.length);
      const span = el('span', 'suikou-mark');
      span.title = c.body;
      span.addEventListener('click', async () => {
        if (!window.confirm(`このコメントを取り消す\n\n${c.body}`)) return;
        const res = await fetch('/__review/delete', {
          method: 'POST',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify({ id: c.id }),
        });
        if (!res.ok) return;
        state.comments = state.comments.filter((x) => x.id !== c.id);
        span.replaceWith(document.createTextNode(span.textContent));
        refresh();
      });
      try {
        range.surroundContents(span);
      } catch (_) {
        /* 要素をまたぐ選択には印を付けない */
      }
      return;
    }
  };

  // 基準の版から変わった範囲を赤字にする。図の中は対象にしない。図は赤を
  // 意味のある色として使うことがあり、差分の色と区別できなくなる。
  const applyChanges = (list) => {
    const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT, {
      acceptNode(n) {
        const p = n.parentElement;
        if (!p || p.closest('svg, script, style, .suikou-bubble, .suikou-panel')) {
          return NodeFilter.FILTER_REJECT;
        }
        return NodeFilter.FILTER_ACCEPT;
      },
    });
    // 空白を畳んだ文字列を作り、各文字がどの節点のどこにあるかを覚える。
    let text = '';
    const map = [];
    let lastSpace = true;
    while (walker.nextNode()) {
      const n = walker.currentNode;
      for (let i = 0; i < n.data.length; i++) {
        const ch = n.data[i];
        if (/\s/.test(ch)) {
          if (lastSpace) continue;
          text += ' ';
          lastSpace = true;
        } else {
          text += ch;
          lastSpace = false;
        }
        map.push([n, i]);
      }
    }
    const ranges = [];
    for (const c of list) {
      const at = text.indexOf(c.text);
      if (at < 0) continue;
      ranges.push([at + c.from, at + c.from + c.len, c.was || '', c.from === 0 && c.len === c.text.length && !c.was]);
    }
    // 後ろから囲む。前から囲むと、分割された節点の位置がずれる。
    ranges.sort((x, y) => y[0] - x[0]);
    for (const [s, e, was, whole] of ranges) {
      // 削っただけの箇所には印を1つ置く。カーソルを当てると削った文字列が出る。
      if (e === s) {
        if (!was || !map[s]) continue;
        const [node, off] = map[s];
        const range = document.createRange();
        range.setStart(node, off);
        range.collapse(true);
        const gone = el('span', 'suikou-new suikou-gone', '‸');
        gone.dataset.was = `削除: ${was}`;
        range.insertNode(gone);
        continue;
      }
      let i = e - 1;
      while (i >= s) {
        const [node, off] = map[i];
        let j = i;
        while (j - 1 >= s && map[j - 1][0] === node) j--;
        const range = document.createRange();
        range.setStart(node, map[j][1]);
        range.setEnd(node, off + 1);
        // 空白だけの範囲は囲まない。表のセルの間にある空白を囲むと、行の中に
        // 余分なセルが生まれて表が崩れる。
        if (range.toString().trim()) {
          try {
            const span = el('span', 'suikou-new');
            span.dataset.was = whole ? '新しく書いた文' : was ? `変更前: ${was}` : '追加した箇所';
            range.surroundContents(span);
          } catch (_) {
            /* 囲めない範囲は強調しない */
          }
        }
        i = j - 1;
      }
    }
  };

  const loadChanges = () =>
    fetch('/__review/changes?page=' + encodeURIComponent(location.pathname))
      .then((r) => r.json())
      .then(applyChanges)
      .catch(() => {});

  fetch('/__review/comments')
    .then((r) => r.json())
    .then((list) => {
      state.comments = list.filter((c) => c.page === location.pathname);
      for (const c of state.comments) mark(c);
      refresh();
    })
    .catch(() => {})
    .then(loadChanges);
})();
