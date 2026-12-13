import init, {
    compress_bytes,
    decompress_bytes,
} from "../pkg/squeny_wasm.js";

const form = document.querySelector("#squeny-form");
const modeSelect = document.querySelector("#mode");
const fileInput = document.querySelector("#input-file");
const status = document.querySelector("#status");
const downloadLink = document.querySelector("#download-link");

let currentUrl;

try {
    await init();
} catch (error) {
    status.textContent = `Could not load the WebAssembly module: ${error.message}`;
    form.querySelector("button[type='submit']").disabled = true;
}

form.addEventListener("submit", async (event) => {
  event.preventDefault();

  const file = fileInput.files[0];
  if (!file) {
    status.textContent = "Choose a file first.";
    return;
  }

  downloadLink.hidden = true;
  if (currentUrl) {
    URL.revokeObjectURL(currentUrl);
    currentUrl = undefined;
  }

  status.textContent = "Processing…";

  try {
    const input = new Uint8Array(await file.arrayBuffer());
    const mode = modeSelect.value;
    const output =
      mode === "compress"
        ? compress_bytes(input)
        : decompress_bytes(input);

    const blob = new Blob([output], { type: "application/octet-stream" });
    currentUrl = URL.createObjectURL(blob);

    downloadLink.href = currentUrl;
    downloadLink.download = getOutputFilename(file.name, mode);
    downloadLink.hidden = false;
    status.textContent = "Done. Your result is ready to download.";
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error);
    status.textContent = `Could not process the file: ${message}`;
  }
});

function getOutputFilename(filename, mode) {
  if (mode === "compress") {
    return `${filename}.sqy`;
  }

  return filename.endsWith(".sqy")
    ? filename.slice(0, -".sqy".length)
    : `${filename}.out`;
}
