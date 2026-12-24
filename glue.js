(() => {
  const STORAGE_KEY = 'zaplur';
  const CHAT_TITLE = '#main [data-testid=conversation-info-header-chat-title], #main header span[dir=auto]';
  const ROWS = '#main [data-testid^="conv-msg-"]';
  const NOTICE_STYLE = [
    'position:fixed', 'bottom:24px', 'left:50%', 'transform:translateX(-50%)', 'z-index:2147483647',
    'padding:10px 18px', 'border-radius:2px', 'border:1px solid #1f4d3c', 'background:#07130f',
    'color:#34d399', 'font:600 14px ui-monospace,monospace', 'box-shadow:0 12px 32px #000a',
  ].join(';');

  const bytes = Uint8Array.from(atob('__WASM__'), c => c.charCodeAt(0));
  const wasm = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports;
  const encoder = new TextEncoder();
  const decoder = new TextDecoder();
  const sheet = new CSSStyleSheet();

  const memory = length => new Uint8Array(wasm.memory.buffer, wasm.buffer(), length);

  function send(text) {
    const encoded = encoder.encode(text);
    const start = wasm.buffer();
    new Uint8Array(wasm.memory.buffer, start, encoded.length).set(encoded);
    return encoded.length;
  }

  const receive = length => decoder.decode(memory(length).slice());
  const openChat = () => document.querySelector(CHAT_TITLE)?.textContent ?? '';
  let renderedChat = null;

  function now() {
    const date = new Date();
    return [date.getMonth() + 1, date.getDate(), date.getHours(), date.getMinutes()]
      .reduce((key, part) => key * 100 + part, date.getFullYear());
  }

  const monthFirst = navigator.language === 'en-US';

  function markNewMessages() {
    const rows = [...document.querySelectorAll(ROWS)];
    const prefixes = rows.map(row =>
      row.querySelector('[data-pre-plain-text]')?.dataset.prePlainText.replaceAll('\n', ' ') ?? '');
    const firstNew = wasm.first_new(send(prefixes.join('\n')), monthFirst);
    rows.forEach((row, index) => {
      const state = firstNew >= 0 && index >= firstNew ? 'new' : 'old';
      if (row.dataset.zaplur !== state) row.dataset.zaplur = state;
    });
  }

  const revealed = new Set();

  function createEye(row, bubble) {
    const eye = document.createElement('button');
    eye.type = 'button';
    eye.className = 'zaplur-eye';
    eye.onclick = event => {
      event.stopPropagation();
      const id = row.dataset.testid;
      if (!revealed.delete(id)) revealed.add(id);
      syncEyes();
    };
    bubble.append(eye);
    return eye;
  }

  function syncEyes() {
    const enabled = Boolean(wasm.enabled());
    for (const row of document.querySelectorAll(ROWS)) {
      const bubble = row.querySelector('[data-testid=msg-container]');
      if (!bubble) continue;
      const existing = bubble.querySelector(':scope > .zaplur-eye');
      if (!enabled) {
        existing?.remove();
        continue;
      }
      const eye = existing ?? createEye(row, bubble);
      const shown = revealed.has(row.dataset.testid);
      bubble.toggleAttribute('data-zaplur-shown', shown);
      eye.title = shown ? 'Ocultar mensagem' : 'Mostrar mensagem';
      eye.setAttribute('aria-label', eye.title);
    }
  }

  function render(chat = openChat()) {
    if (chat !== renderedChat) revealed.clear();
    renderedChat = chat;
    const length = send(chat);
    sheet.replaceSync(receive(wasm.stylesheet(length)));
    markNewMessages();
    syncEyes();
  }

  function save() {
    const length = wasm.serialize();
    localStorage.setItem(STORAGE_KEY, receive(length));
  }

  function notify(message) {
    document.getElementById('zaplur-notice')?.remove();
    const notice = document.createElement('div');
    notice.id = 'zaplur-notice';
    notice.setAttribute('role', 'status');
    notice.style.cssText = NOTICE_STYLE;
    notice.textContent = message;
    document.body.append(notice);
    setTimeout(() => notice.remove(), 1800);
  }

  const shortcuts = {
    KeyZ() {
      return wasm.toggle_enabled(now()) ? 'Zaplur ligado' : 'Zaplur desligado';
    },
    KeyB() {
      return wasm.toggle_list() ? 'Lista tarjada' : 'Lista visível';
    },
    KeyM() {
      const chat = openChat();
      if (!chat) return 'Abra uma conversa ou canal primeiro';
      const hidden = wasm.toggle_chat(send(chat));
      return hidden ? 'Tudo daqui tarjado' : 'Só as antigas tarjadas aqui';
    },
  };

  function apply(action) {
    const message = action();
    revealed.clear();
    save();
    render();
    return message;
  }

  function status() {
    const chat = openChat();
    return {
      enabled: Boolean(wasm.enabled()),
      list: Boolean(wasm.hides_list()),
      chat,
      chatHidden: Boolean(chat && wasm.hides_chat(send(chat))),
    };
  }

  function onPopupRequest({ detail }) {
    const action = shortcuts[detail];
    if (action) apply(action);
    document.dispatchEvent(new CustomEvent('zaplur:status', { detail: JSON.stringify(status()) }));
  }

  function onKeyDown(event) {
    const action = shortcuts[event.code];
    if (!event.altKey || event.ctrlKey || event.metaKey || !action) return;
    event.preventDefault();
    event.stopImmediatePropagation();
    notify(apply(action));
  }

  const saved = localStorage.getItem(STORAGE_KEY) ?? '';
  wasm.load(send(saved), now());
  save();
  document.adoptedStyleSheets = [...document.adoptedStyleSheets, sheet];
  render();
  document.addEventListener('zaplur:request', onPopupRequest);
  addEventListener('keydown', onKeyDown, true);
  new MutationObserver(() => {
    const chat = openChat();
    if (chat !== renderedChat) render(chat);
    else {
      markNewMessages();
      syncEyes();
    }
  }).observe(document.documentElement, { childList: true, subtree: true, characterData: true });
})();
