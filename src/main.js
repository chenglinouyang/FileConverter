const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const { open, save } = window.__TAURI__.dialog;

//screens
const dropScreen = document.getElementById("dropScreen");
const conversionScreen = document.getElementById("conversionScreen");
const loadingSection = document.getElementById("loadingSection");
const progressText = document.getElementById("progressText");

//buttons
const dropZone = document.getElementById("dropZone");
const backButton = document.getElementById("backButton");
const convertButton = document.getElementById("convertButton");

//file information
const fileName = document.getElementById("fileName");
const fileDetails = document.getElementById("fileDetails");
const output = document.getElementById("output");
const imageInfoSection = document.getElementById("imageInfoSection");
const imageResolution = document.getElementById("imageResolution");
const imageMegapixels = document.getElementById("imageMegapixels");
const imageAspectRatio = document.getElementById("imageAspectRatio");
const imageColorType = document.getElementById("imageColorType");
const imageChannels = document.getElementById("imageChannels");
const imageBitDepth = document.getElementById("imageBitDepth");
const imageBitsPerPixel = document.getElementById("imageBitsPerPixel");
const imageAlpha = document.getElementById("imageAlpha");
const imageMimeType = document.getElementById("imageMimeType");
const resolutionPreview = document.getElementById("resolutionPreview");
const resolutionPreviewText = document.getElementById("resolutionPreviewText");

//Conversion settings
const conversionForm = document.getElementById("conversionForm");
const formatSelect = document.getElementById("formatSelect");
const modeSection = document.getElementById("modeSection");
const modeSelect = document.getElementById("modeSelect");
const qualitySection = document.getElementById("qualitySection");
const qualityInput = document.getElementById("qualityInput");
const compressionSection = document.getElementById("compressionSection");
const compressionSelect = document.getElementById("compressionSelect");
const speedSection = document.getElementById("speedSection");
const speedInput = document.getElementById("speedInput");
const targetSizeSection = document.getElementById("targetSizeSection");
const targetSizeInput = document.getElementById("targetSizeInput");
const resizeSection = document.getElementById("resizeSection");
const resizeMethod = document.getElementById("resizeMethod");
const resizeDimensionsSection = document.getElementById("resizeDimensionsSection");
const resizePercentageSection = document.getElementById("resizePercentageSection");
const resizeFilterSection = document.getElementById("resizeFilterSection");
const widthInput = document.getElementById("widthInput");
const heightInput = document.getElementById("heightInput");
const percentageInput = document.getElementById("percentageInput");
const aspectRatioInput = document.getElementById("aspectRatioInput");
const resizeFilterSelect = document.getElementById("resizeFilterSelect");
const autoResizeSection = document.getElementById("autoResizeSection");
const autoResizeInput = document.getElementById("autoResizeInput");
const colorTypeSection = document.getElementById("colorTypeSection");
const colorTypeSelect = document.getElementById("colorTypeSelect");
const backgroundSection = document.getElementById("backgroundSection");
const backgroundModeSelect = document.getElementById("backgroundModeSelect");
const backgroundColorSection = document.getElementById("backgroundColorSection");
const backgroundColorInput = document.getElementById("backgroundColorInput");

//application state
let currentFile = null;
let currentImageInfo = null;
let conversionOptions = [];
let busy = false;

const colorTypeLabels = {
  l8: "Grayscale (8-bit)",
  la8: "Grayscale + Alpha (8-bit)",
  rgb8: "RGB (8-bit)",
  rgba8: "RGBA (8-bit)",
  l16: "Grayscale (16-bit)",
  la16: "Grayscale + Alpha (16-bit)",
  rgb16: "RGB (16-bit)",
  rgba16: "RGBA (16-bit)"
};

const opaqueColorTypes = [
    "l8",
    "rgb8",
    "l16",
    "rgb16"
];

//drag enters
listen("tauri://drag-enter", () => {
  if (!dropScreen.hidden && !busy) {
    dropZone.classList.add("dragover");
  }
});

//drag leaves
listen("tauri://drag-leave", () => {
  dropZone.classList.remove("dragover");
});

//file dropped
listen("tauri://drag-drop", (event) => {
  dropZone.classList.remove("dragover");

  if (dropScreen.hidden || busy) {
    return;
  }

  const paths = event.payload.paths;

  if (paths.length > 1) {
    output.textContent = "Please select one file at a time.";
    return;
  }

  if (paths.length === 1) {
    runTask(() => handleLocalFile(paths[0]));
  }
});

async function handleLocalFile(path) {
  output.textContent = "Analyzing file...";

  const result = await invoke("analyze_file", {
    path: path
  });

  currentFile = result.file;
  currentImageInfo = result.image_info ?? null;
  conversionOptions = result.conversion_options;

  console.log(result);

  if (conversionOptions.length === 0) {
    output.textContent = "No supported conversions found.";
    return;
  }

  //display file information
  fileName.textContent = currentFile.name;

  fileDetails.textContent =
    `${currentFile.extension.toUpperCase()} · ` +
    `${currentFile.size.toLocaleString()} bytes`;

  displayImageInfo();
  //clear previous format options
  formatSelect.replaceChildren();

  formatSelect.add(
    new Option("Choose a format", "")
  );

  //populate supported target formats
  for (const option of conversionOptions) {
    formatSelect.add(
      new Option(
        option.target_format.toUpperCase(),
        option.target_format
      )
    );
  }

  updateSettings();

  //switch screens
  dropScreen.hidden = true;
  conversionScreen.hidden = false;

  output.textContent = "";
}

//event listerners

formatSelect.addEventListener("change", updateSettings);
modeSelect.addEventListener("change", updateQuality);
widthInput.addEventListener("input", updateResolutionPreview);
heightInput.addEventListener("input", updateResolutionPreview);
percentageInput.addEventListener("input", updateResolutionPreview);
aspectRatioInput.addEventListener("change", updateResolutionPreview);
autoResizeInput.addEventListener("change", updateResolutionPreview);

colorTypeSelect.addEventListener(
  "change",
  updateBackgroundAvailability
);

backgroundModeSelect.addEventListener(
  "change",
  updateBackgroundAvailability
);

targetSizeInput.addEventListener("input", updateQuality);

conversionForm.addEventListener("submit", (event) => {
  event.preventDefault();

  runTask(convertFile);
});

backButton.addEventListener("click", () => {
  currentFile = null;
  currentImageInfo = null;
  conversionOptions = [];

  imageInfoSection.hidden = true;

  conversionForm.reset();

  output.textContent = "";

  conversionScreen.hidden = true;
  dropScreen.hidden = false;
});

resizeMethod.addEventListener("change", updateResizeControls);

//click to select a file
dropZone.addEventListener("click", () => {
  runTask(async () => {
    const path = await open({
      multiple: false,
      directory: false
    });

    if (path) {
      await handleLocalFile(path);
    }
  });
});


function getSelectedOption() {
  return conversionOptions.find(option =>
    option.target_format === formatSelect.value
  );
}

function updateSettings() {
  const selected = getSelectedOption();
  
  colorTypeSelect.replaceChildren(new Option("Automatic", ""));
  colorTypeSection.hidden = true;

  for (const colorType of selected?.supported_color_types ?? []) {
    colorTypeSelect.add(
      new Option(
        colorTypeLabels[colorType] ?? colorType,
        colorType
      )
    );
  }
 
  speedInput.value = "";
  speedSection.hidden = selected?.default_speed == null;
  speedInput.placeholder = selected?.default_speed != null
    ? `Default: ${selected.default_speed}`
    : "Use default";

  modeSelect.replaceChildren();
  qualityInput.value = "";

  compressionSelect.value = "";
  compressionSection.hidden = !selected?.supports_compression;

  targetSizeInput.value = "";
  targetSizeSection.hidden = true;

  resizeMethod.value = "none";
  resizeSection.hidden = true;

  autoResizeInput.checked = false;
  autoResizeSection.hidden = true; 

  widthInput.value = "";
  heightInput.value = "";
  percentageInput.value = "";
  aspectRatioInput.checked = true;
  resizeFilterSelect.value = "";

  backgroundModeSelect.value = "discard";
  backgroundColorInput.value = "#ffffff";

  backgroundSection.hidden = true;
  backgroundColorSection.hidden = true;

  updateResizeControls(); 

  if (!selected) {
    modeSection.hidden = true;
    qualitySection.hidden = true;
    return;
  }

  //populate supported conversion modes
  for (const mode of selected.supported_modes) {
    modeSelect.add(
      new Option(
        mode === "lossless"
          ? "Lossless (pixels only)"
          : mode.charAt(0).toUpperCase() + mode.slice(1),
        mode
      )
    );
  }

  //prefer Auto when available
  if (selected.supported_modes.includes("auto")) {
    modeSelect.value = "auto";
  }

  //only show the dropdown if there is a choice
  modeSection.hidden = selected.supported_modes.length <= 1;

  updateQuality();
}

function updateQuality() {
  const selected = getSelectedOption();

  //quality availability
  qualitySection.hidden =
    !selected?.supports_quality ||
    modeSelect.value === "lossless";

  if (qualitySection.hidden) {
    qualityInput.value = "";
  }

  //target size avaiability
  targetSizeSection.hidden = 
    !selected?.supports_target_size ||
    modeSelect.value === "lossless";

  if (targetSizeSection.hidden) {
    targetSizeInput.value = "";
  }

  //update quality placeholder
  if (
    !targetSizeSection.hidden &&
    targetSizeInput.value !== ""
   ) {
    qualityInput.placeholder = "Maximum: 100";
   } else if (
    modeSelect.value === "auto" &&
    selected?.supported_modes.includes("lossless") &&
    selected?.supported_modes.includes("lossy")
   ) {
    qualityInput.placeholder = "Blank = lossless";
   } else {
    qualityInput.placeholder = selected?.default_quality != null
      ? `Default: ${selected.default_quality}`
      : "use default";
  }

  updateResizeAvailability();
  updateAutoResizeAvailability();
  updateColorAvailability();
}

async function convertFile() {
  const selected = getSelectedOption();

  if (!currentFile || !selected) {
    return;
  }

  const format = selected.target_format;
  const resize = getResizeSettings();

  //remove original file extension
  const baseName = currentFile.name.replace(/\.[^.]+$/, "");

  //ask user where to save the converted file
  const outputPath = await save({
    defaultPath: `${baseName}_converted.${format}`,
    filters: [
      {
        name: format.toUpperCase(),
        extensions: [format]
      }
    ]
  });

  if (!outputPath) {
    return;
  }

  if (!outputPath.toLowerCase().endsWith(`.${format.toLowerCase()}`)) {
    throw new Error(`Output filename must end with .${format}`);
  }

  //blank quality means use the Rust default
  let quality = null;

  if (!qualitySection.hidden && qualityInput.value !== "") {
    quality = Number(qualityInput.value);
  }

  let targetSizeBytes = null;

  if(!targetSizeSection.hidden && targetSizeInput.value !== "") {
    const sizeKB = Number(targetSizeInput.value);
    if(
      !Number.isInteger(sizeKB) ||
      sizeKB <= 0 ||
      !Number.isSafeInteger(sizeKB * 1000)
    ) {
      throw new Error("Enter a valid positive file size");
    }
    targetSizeBytes = sizeKB * 1000;
  }

  const settings = {
    input_path: currentFile.path,
    output_path: outputPath,
    target_format: format,
    mode: modeSelect.value,
    quality: quality,

    compression: 
      compressionSection.hidden ||
      compressionSelect.value === ""
        ? null
        : compressionSelect.value,

    speed:
      speedSection.hidden ||
      speedInput.value === ""
        ? null
        : Number(speedInput.value),

    target_size_bytes: targetSizeBytes,

    resize: resize,
    
    allow_auto_resize: 
      targetSizeBytes !== null &&
      !autoResizeSection.hidden && 
      autoResizeInput.checked,

    color_type:
      colorTypeSection.hidden ||
      colorTypeSelect.value === ""
        ? null
        : colorTypeSelect.value,

    background_color:
      !backgroundSection.hidden &&
      backgroundModeSelect.value === "blend"
        ? backgroundColorInput.value
        : null,
  };

  console.log(settings);

  output.textContent = "";
  loadingSection.hidden = false;

  progressText.textContent = "Preparing conversion...";

  //Register the progress event listener
  const unlisten = await listen(
    "conversion-progress", 
    (event) => {
      progressText.textContent = event.payload;
    }
  );

  const startTime = performance.now();

  let result;

  try {
    result = await invoke("convert_file", {
      settings: settings
    });
  } finally {
    unlisten();
  }

  const endTime = performance.now();

  const conversionTime = (endTime - startTime) / 1000;

  const originalSize = currentFile.size;
  const convertedSize = result.output_size;
  const sizeDifference = originalSize - convertedSize;
  let sizeChangeText = "Unavailable";

  if (originalSize > 0) {
    const percentage = Math.abs(sizeDifference) / originalSize * 100;

    if(sizeDifference > 0) {
      sizeChangeText = `${percentage.toFixed(2)}% smaller`;
    } else if(sizeDifference < 0) {
      sizeChangeText = `${percentage.toFixed(2)}% larger`;
    } else {
      sizeChangeText = "No Change";
    }
  }


  output.textContent =
    `Conversion completed!\n\n` +
    `Original size: ${originalSize.toLocaleString()} bytes\n` +
    `Converted size: ${convertedSize.toLocaleString()} bytes\n` +
    `Size change: ${sizeChangeText}\n\n` +
    `Original resolution: ${currentImageInfo.width} x ${currentImageInfo.height}\n` +
    `Final resolution: ${result.output_width} x ${result.output_height}\n\n` +
    `Conversion time: ${conversionTime.toFixed(2)} seconds\n\n` +
    `Saved to: ${result.output_path}`;
}

async function runTask(task) {
  if (busy) {
    return;
  }

  busy = true;

  setBusyState(true);

  try {
    await task();
  } catch (error) {
    console.error(error);
    output.textContent = `Error: ${error}`;
  } finally {
    busy = false;

    loadingSection.hidden = true;
    progressText.textContent = "Preparing conversion...";

    setBusyState(false);
  }
}

function setBusyState(isBusy) {
  dropZone.disabled = isBusy;
  backButton.disabled = isBusy;
  convertButton.disabled = isBusy;

  formatSelect.disabled = isBusy;
  modeSelect.disabled = isBusy;
  qualityInput.disabled = isBusy;
  compressionSelect.disabled = isBusy;
  speedInput.disabled = isBusy;
  targetSizeInput.disabled = isBusy;
  colorTypeSelect.disabled = isBusy;

  convertButton.textContent = isBusy 
    ? "Processing..."
    : "Convert"; 

  resizeSection.disabled = isBusy;

  autoResizeInput.disabled = isBusy;

  backgroundModeSelect.disabled = isBusy;
  backgroundColorInput.disabled = isBusy;
}

function updateResizeControls() {
  const method = resizeMethod.value;
  resizeDimensionsSection.hidden = method !== "dimensions";
  resizePercentageSection.hidden = method !== "percentage";
  resizeFilterSection.hidden = method === "none";

  if (resizeDimensionsSection.hidden) {
    widthInput.value = "";
    heightInput.value = "";
    aspectRatioInput.checked = true;
  }

  if (resizePercentageSection.hidden) {
    percentageInput.value = "";
  }

  if (resizeFilterSection.hidden) {
    resizeFilterSelect.value = "";
  }

  updateResolutionPreview();
}

function updateResizeAvailability() {
  const selected = getSelectedOption();
  resizeSection.hidden =
    !selected?.supports_resize ||
    modeSelect.value === "lossless";

  if (resizeSection.hidden) {
    resizeMethod.value = "none";
  }

  updateResizeControls();
}

function getResizeSettings() {
  if(resizeSection.hidden || resizeMethod.value === "none") {
    return null;
  }
  let width = null;
  let height = null;
  let percent = null;

  if(resizeMethod.value === "dimensions") {
    width = widthInput.value === ""
      ? null
      : Number(widthInput.value);
    
    height = heightInput.value === ""
      ? null
      : Number(heightInput.value);
    
    if(width === null && height === null) {
      return null;
    }

    if (!aspectRatioInput.checked && (width === null || height === null)) {
      throw new Error("Enter both dimensions when aspect ratio is unlocked");
    }    

    for (const dimensions of [width, height]) {
      if (dimensions !== null && (
        !Number.isInteger(dimensions) ||
        dimensions < 1 ||
        dimensions > 16383
      )) {
        throw new Error("Invalid image dimensions");
      }
    } 
  } else if (resizeMethod.value === "percentage") {
    if (percentageInput.value === "") {
      return null;
    }

    percent = Number(percentageInput.value);

    if(!Number.isInteger(percent) || percent < 1 || percent > 400) {
      throw new Error("Percentage must be between 1 and 400");
    }
  }

  return {
    width: width,
    height: height,
    percent: percent,
    keep_aspect_ratio: aspectRatioInput.checked,
    filter: resizeFilterSelect.value === ""
      ? null
      : resizeFilterSelect.value
  };
}

function calculateExpectedDimensions() {
  const originalWidth = currentImageInfo.width;
  const originalHeight = currentImageInfo.height;

  let width = originalWidth;
  let height = originalHeight;

  const resize = getResizeSettings();

  //no resizing requested
  if(!resize) {
    return {width, height};
  }

  //percentage-based resizing.
  if(resize.percent !== null) {
    const scale = resize.percent / 100 

    width = originalWidth * scale;
    height = originalHeight * scale; 

    //custom dimension
  } else if (resize.keep_aspect_ratio) {
    let scale;

    if (resize.width !== null && resize.height !== null) {
      scale = Math.min(
        resize.width / originalWidth,
        resize.height / originalHeight
      );
    } else if (resize.width != null) {
      scale = resize.width / originalWidth;
    } else {
      scale = resize.height / originalHeight;
    }

    width = originalWidth * scale;
    height = originalHeight * scale; 
  } else {
    width = resize.width;
    height = resize.height;
  }

  //round dimension and prevent zero-sized img
  width = Math.max(1, Math.round(width));
  height = Math.max(1, Math.round(height));

  //match Rust dimension limit
  if (width > 16383 || height > 16383 || width * height > 40_000_000) {
    throw new Error("Requested image dimensions are too large");
  }

  return {width, height};
}

function updateResolutionPreview() {
  resolutionPreview.hidden = !currentImageInfo || resizeSection.hidden;

  if(resolutionPreview.hidden) {
    return;
  }

  try {
    const {width, height} = calculateExpectedDimensions();

    const megapixels = (width * height) / 1_000_000;

    resolutionPreviewText.textContent = 
      `Original: ${currentImageInfo.width} x ${currentImageInfo.height}\n` +
      `Expected: ${width} x ${height}\n` +
      `Megapixels: ${megapixels.toFixed(2)} MP`;
    
    if (!autoResizeSection.hidden && autoResizeInput.checked) {
      resolutionPreviewText.textContent += "\nAutomatic resizing may further reduce resolution.";
    }
  } catch (error) {
    resolutionPreviewText.textContent = error.message;
  }
}

function updateAutoResizeAvailability() {
  const selected = getSelectedOption();

  autoResizeSection.hidden = 
    !selected?.supports_resize ||
    !selected?.supports_target_size ||
    targetSizeSection.hidden ||
    targetSizeInput.value === "" ||
    modeSelect.value === "lossless";
  
  if(autoResizeSection.hidden) {
    autoResizeInput.checked = false;
  }
  updateResolutionPreview();
}

function displayImageInfo() {
  imageInfoSection.hidden = currentImageInfo === null;

  if (!currentImageInfo) {
    return;
  }

  const info = currentImageInfo;

  imageResolution.textContent = `${info.width} x ${info.height}`;
  imageMegapixels.textContent = `${info.megapixels.toFixed(2)} MP`;
  imageAspectRatio.textContent = info.aspect_ratio;
  imageColorType.textContent = info.color_type;
  imageChannels.textContent = info.channels;
  imageBitDepth.textContent = `${info.bits_per_channel}-bit`;
  imageBitsPerPixel.textContent = `${info.bits_per_pixel}-bit`;
  imageAlpha.textContent = info.has_alpha ? "Yes" : "No";
  imageMimeType.textContent = currentFile.mime_type;
}

function updateColorAvailability() {
  const selected = getSelectedOption();

  colorTypeSection.hidden =
    !selected?.supported_color_types?.length ||
    modeSelect.value === "lossless";

  if (colorTypeSection.hidden) {
    colorTypeSelect.value = "";
  }

  updateBackgroundAvailability();
}

function updateBackgroundAvailability() {
  const selected = getSelectedOption();

  const opaqueColor = opaqueColorTypes.includes(colorTypeSelect.value);

  backgroundSection.hidden = 
    !currentImageInfo?.has_alpha ||
    !selected?.supports_background ||
    modeSelect.value === "lossless" ||
    (
      !selected?.background_on_auto_color &&
      !opaqueColor
    );
  
  if (backgroundSection.hidden) {
    backgroundModeSelect.value = "discard";
    backgroundColorInput.value = "#ffffff";
  }

  backgroundColorSection.hidden = 
    backgroundSection.hidden || 
    backgroundModeSelect.value !== "blend";
}