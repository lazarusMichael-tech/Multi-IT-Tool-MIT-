// Apply persisted theme class synchronously before first paint to prevent Light-mode FOUC.
// Loaded as an external same-origin script to preserve Tauri's strict CSP (no 'unsafe-inline').
try {
  if (localStorage.getItem('mit_theme') !== 'light') {
    document.documentElement.classList.add('dark');
  }
} catch (_) {
  document.documentElement.classList.add('dark');
}
