const {invoke} = window.__TAURI__.core;
const {listen} = window.__TAURI__.event;
const {open} = window.__TAURI__.dialog;

const dropZone = document.getElementById("dropZone");
const output = document.getElementById("output");

//Click to select a file part
dropZone.addEventListener("click", async () => {
  try{
    const path = await open({
      multiple: false,
      directory: false
    });

    if (path) {
      await handleLocalFile(path);
    }
  } catch (error) {
    output.textContent = `Error: &{error}`;
  }
});

// File enters the window
listen("tauri://drag-enter", (event) => {
    console.log("Drag entered:", event.payload);
    dropZone.classList.add("dragover");
});

// File moves within the window
listen("tauri://drag-over", (event) => {
    dropZone.classList.add("dragover");
});

// File leaves the window
listen("tauri://drag-leave", (event) => {
    console.log("Drag left");
    dropZone.classList.remove("dragover");
});

// File is dropped
listen("tauri://drag-drop", async (event) => {
    console.log("File dropped:", event.payload);

    dropZone.classList.remove("dragover");

    const paths = event.payload.paths;

    if (paths.length > 0) {
        console.log("File path:", paths[0]);
        await handleLocalFile(paths[0]);
    }
}).then(() => {
    console.log("Drop listener registered");
}).catch((error) => {
    console.error("Listener registration failed:", error);
});

async function handleLocalFile(path) {
  try {
    console.log("File path:", path);

    const result = await invoke("analyze_file", {
      path: path
    });

    console.log(result);

    output.textContent = 
      `File: ${result.file.name}
      Path: ${result.file.path}
      Size: ${result.file.size} bytes
      Extension: ${result.file.extension}
      MIME Type: ${result.file.mime_type}
      Options: ${result.conversion_options
        .map(option => option.target_format)
        .join(", ")}`;

  } catch (error) {
    console.error(error);
    output.textContent = `Error: ${error}`;
  }
}