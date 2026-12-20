import { getCurrentWebview } from '@tauri-apps/api/webview';
import { invoke } from '@tauri-apps/api/core';
import { open } from '@tauri-apps/plugin-dialog';

const dropZone = document.getElementById('dropZone');
const fileList = document.getElementById('fileList');

// 1. CLICK: Open native file dialog to get actual file paths
dropZone.addEventListener('click', async () => {
  const selected = await open({
    multiple: true,
    // Optional: filter by file types
    // filters: [{ name: 'Images', extensions: ['png', 'jpg', 'webp'] }]
  });

  if (selected) {
    // 'open' returns a string[] when multiple: true, or string when multiple: false
    const paths = Array.isArray(selected) ? selected : [selected];
    handleFiles(paths);
  }
});

// 2. DRAG & DROP: Listen to Tauri's native window drag-drop events
const webview = getCurrentWebview();
await webview.onDragDropEvent((event) => {
  if (event.payload.type === 'over' || event.payload.type === 'enter') {
    dropZone.classList.add('dropZone--over');
  } else if (event.payload.type === 'drop') {
    dropZone.classList.remove('dropZone--over');
    // event.payload.paths contains the exact OS file paths!
    handleFiles(event.payload.paths);
  } else {
    // 'leave' or cancelled
    dropZone.classList.remove('dropZone--over');
  }
});

// 3. Display file names and send paths to Rust
async function handleFiles(paths) {
  // Extract just the file names for the UI
  const names = paths.map((p) => p.split(/[/\\]/).pop()).join(', ');
  fileList.textContent = `Selected: ${names}`;

  // Pass the array of file paths directly to your Rust backend
  try {
    const result = await invoke('convert_files', { paths });
    console.log('Conversion result:', result);
  } catch (err) {
    console.error('Conversion failed:', err);
  }
}

//everything above this line was from GoogleAI. 

