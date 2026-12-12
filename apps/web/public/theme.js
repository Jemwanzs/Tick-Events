// Applies a saved theme before the first paint, so the page does not flash.
// It is a separate file because the content security policy forbids inline scripts.
// The key is also used in src/shared/ui/theme.ts.
try {
  const saved = localStorage.getItem('tickevents-theme');
  if (saved === 'light' || saved === 'dark') document.documentElement.dataset.theme = saved;
} catch {
  // Storage can be blocked. The page then follows the system setting.
}
