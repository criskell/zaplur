const switches = [...document.querySelectorAll('input[data-command]')];

async function ask(command) {
  const [tab] = await chrome.tabs.query({ active: true, currentWindow: true });
  return chrome.tabs.sendMessage(tab.id, command).catch(() => null);
}

function show(status) {
  document.getElementById('controls').hidden = !status;
  document.getElementById('offline').hidden = Boolean(status);
  if (!status) return;
  switches.forEach(input => {
    input.checked = status[input.dataset.state];
    input.disabled = input.dataset.command !== 'KeyZ' && !status.enabled;
    if (input.dataset.command === 'KeyM' && !status.chat) input.disabled = true;
  });
  document.getElementById('chat').textContent = status.chat ? `Tudo de ${status.chat}` : 'Nenhuma conversa aberta';
}

switches.forEach(input => {
  input.onchange = async () => show(await ask(input.dataset.command));
});
ask('status').then(show);
