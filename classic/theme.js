// Only the appearance preference is stored here; workspace data stays in the vault.
(() => {
  const key = 'it-organizer.appearance';
  const system = window.matchMedia('(prefers-color-scheme: dark)');
  let preferred;
  try { preferred = localStorage.getItem(key); } catch {}
  if (!['light', 'dark'].includes(preferred)) preferred = null;
  let current = preferred || (system.matches ? 'dark' : 'light');
  const controls = () => `<div class="theme-switch" role="group" aria-label="Darstellung"><button type="button" data-theme="light" aria-pressed="${current === 'light'}">Hell</button><button type="button" data-theme="dark" aria-pressed="${current === 'dark'}">Dunkel</button></div>`;
  function paint() {
    document.documentElement.dataset.theme = current;
    document.querySelector('meta[name="theme-color"]')?.setAttribute('content', current === 'light' ? '#f5f7f9' : '#080b0f');
    document.querySelectorAll('[data-theme]').forEach(button => {
      if (button.tagName === 'BUTTON') button.setAttribute('aria-pressed', String(button.dataset.theme === current));
    });
  }
  function set(value) {
    if (!['light', 'dark'].includes(value)) return;
    preferred = current = value;
    try { localStorage.setItem(key, value); } catch {}
    paint();
  }
  window.organizerTheme = { get: () => current, set, controls };
  paint();
  document.addEventListener('click', event => {
    const button = event.target.closest('button[data-theme]');
    if (button) set(button.dataset.theme);
  });
  system.addEventListener('change', () => {
    if (!preferred) { current = system.matches ? 'dark' : 'light'; paint(); }
  });
})();
