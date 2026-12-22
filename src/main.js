const { invoke } = window.__TAURI__.core;

const dropZone = document.getElementById("dropZone");
const fileInput = document.getElementById("fileInput");
const output = document.getElementById("output");

dropZone.addEventListener('click', () => fileInput.click());

fileInput.addEventListener('change', (e) => {
  if(e.target.files.length) {
    handleLocalFile(e.target.files[0]);
  }
});

dropZone.addEventListener('dragover', (e) => {
  e.preventDefault();
  dropZone.classList.add('dragover');
});

dropZone.addEventListener('dragleave', () => {
  dropZone.classList.remove('dragover');
});

dropZone.addEventListener('drop', (e) => {
  e.preventDefault();
  dropZone.classList.remove('dragover');

  if(e.dataTransfer.files.length > 0) {
    handleLocalFile(e.dataTransfer.files[0]);
  }

  else {
    const droppedUrl = e.dataTransfer.getData('text/uri-list') || e.dataTransfer.getData('text/plain');
    if(droppedUrl) {
      output.textContent = `Web URL captured: ${droppedUrl}`;
    }
  }
});

async function handleLocalFile(file){
  const buffer = await file.arrayBuffer();
  const bytes = Array.from(new Uint8Array(buffer));
  console.log("test")
  const results = await invoke('analyze_file', {
    name: file.name, 
    data: bytes
  });

  output.textContent = results

}
