chrome.runtime.onMessage.addListener((command, _sender, respond) => {
  const reply = ({ detail }) => respond(JSON.parse(detail));
  document.addEventListener('zaplur:status', reply, { once: true });
  document.dispatchEvent(new CustomEvent('zaplur:request', { detail: command }));
  document.removeEventListener('zaplur:status', reply);
});
