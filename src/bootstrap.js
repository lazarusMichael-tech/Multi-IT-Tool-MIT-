import './styles.css';
import init from './pkg/mit_ui.js';
import wasmUrl from './pkg/mit_ui_bg.wasm?url';

init({ module_or_path: wasmUrl }).catch((err) => {
  console.error('Failed to initialize Multi IT Tool WASM runtime:', err);
});
