import {createRoot} from 'react-dom/client';
import App from './App.tsx';
import './index.css';
import {initTauriDesktopBridge} from './utils/desktopBridge';

initTauriDesktopBridge();

createRoot(document.getElementById('root')!).render(<App />);
