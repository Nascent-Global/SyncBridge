// Which of the apps' four sets of colours the page wears, and whether it's dark. This runs before
// the page is drawn, so it's never shown in colours that weren't chosen. What was chosen here is
// kept in this browser and goes nowhere. Without a choice the system decides, in Soft violet,
// which is what the apps start in.

(() => {
  'use strict';

  const root = document.documentElement;
  let colour = 'soft';
  let mode = '';
  try {
    const kept = localStorage.getItem('syncbridge.colour');
    if (['today', 'soft', 'indigo', 'plum'].includes(kept)) colour = kept;
    const dark = localStorage.getItem('syncbridge.mode');
    if (dark === 'light' || dark === 'dark') mode = dark;
  } catch (_) {
    // A browser that keeps nothing: the page starts as the system has it.
  }
  root.dataset.colour = colour;
  root.dataset.mode = mode || (matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light');
})();
