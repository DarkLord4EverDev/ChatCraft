import init, { render_map } from "./pkg/playground.js";

const byId = (id) => document.getElementById(id);
const controls = {
  seed: byId("seed"),
  x: byId("origin-x"),
  y: byId("origin-y"),
};
const CHUNK_SIZE = 64;
const MAX_MAP_PIXELS = 1_048_576;
const MAX_SEED = 18_446_744_073_709_551_615n;

let wasmReady = false;
let renderedPng = null;
let objectUrl = null;
let viewportSize = 128;
let zoomLevel = 0;
let outputMode = "png";
let generationInProgress = false;

function readSettings() {
  const seedText = controls.seed.value.trim();
  if (!/^[0-9]+$/.test(seedText)) {
    throw new Error("World seed must contain unsigned whole-number digits only.");
  }
  const seed = BigInt(seedText);
  const x = Number(controls.x.value);
  const y = Number(controls.y.value);
  if (seed > MAX_SEED) throw new Error("World seed exceeds the unsigned 64-bit range.");
  if (!Number.isSafeInteger(x) || !Number.isSafeInteger(y)) {
    throw new Error("World coordinates must be safe whole numbers.");
  }
  return { seed, x, y };
}

function dimensionsAt(level = zoomLevel) {
  const side = Math.max(CHUNK_SIZE, viewportSize * (2 ** level));
  const tiles = Math.ceil(side / CHUNK_SIZE) * CHUNK_SIZE;
  return { width: tiles, height: tiles, pixels: tiles * tiles };
}

function maximumZoomOut() {
  for (let level = 8; level >= 0; level -= 1) {
    if (dimensionsAt(level).pixels <= MAX_MAP_PIXELS) return level;
  }
  return 0;
}

function updateScaleControls() {
  const dimensions = dimensionsAt();
  const factor = 2 ** zoomLevel;
  const chunksX = dimensions.width / CHUNK_SIZE;
  const chunksY = dimensions.height / CHUNK_SIZE;
  byId("zoom-range").min = "-1";
  byId("zoom-range").max = String(maximumZoomOut());
  byId("zoom-range").value = String(zoomLevel);
  byId("zoom-value").textContent = factor + "×";
  byId("zoom-description").textContent = dimensions.width + " × " + dimensions.height + " tiles";
  byId("scale-summary").textContent = chunksX + " × " + chunksY + " chunks";
  byId("zoom-in").disabled = zoomLevel <= -1;
  byId("zoom-out").disabled = zoomLevel >= maximumZoomOut();
}

function setOutputMode(mode) {
  outputMode = mode;
  byId("map-title").textContent = mode === "png" ? "Biome map" : "ASCII biome view";
  byId("map-image").hidden = mode !== "png" || !renderedPng;
  byId("ascii-map").hidden = mode !== "ascii" || !byId("ascii-map").textContent;
  byId("download").disabled = mode !== "png" || !renderedPng;
  for (const option of document.querySelectorAll('input[name="output"]')) {
    option.checked = option.value === mode;
  }
}

function showError(message) {
  byId("error-panel").textContent = message;
  byId("error-panel").hidden = false;
  byId("map-image").hidden = true;
  byId("ascii-map").hidden = true;
  byId("status").textContent = "Generation failed";
  byId("download").disabled = true;
}

function setBusy(busy) {
  generationInProgress = busy;
  byId("generate").disabled = busy || !wasmReady;
  byId("generate").querySelector("span:first-child").textContent = busy ? "Generating…" : "Generate map";
}

function updateUrl(settings) {
  const url = new URL(window.location.href);
  url.searchParams.set("seed", settings.seed.toString());
  url.searchParams.set("x", String(settings.x));
  url.searchParams.set("y", String(settings.y));
  url.searchParams.set("view", String(viewportSize));
  url.searchParams.set("zoom", String(zoomLevel));
  url.searchParams.set("output", outputMode);
  window.history.replaceState(null, "", url);
}

function loadUrlSettings() {
  const params = new URLSearchParams(window.location.search);
  const seed = params.get("seed");
  const x = params.get("x");
  const y = params.get("y");
  const view = Number(params.get("view"));
  const zoom = Number(params.get("zoom"));
  const output = params.get("output");

  if (seed !== null) controls.seed.value = seed;
  if (x !== null) controls.x.value = x;
  if (y !== null) controls.y.value = y;
  if ([128, 256, 512].includes(view)) {
    viewportSize = view;
    for (const preset of document.querySelectorAll('input[name="viewport"]')) {
      preset.checked = Number(preset.value) === view;
    }
  }
  if (Number.isInteger(zoom) && zoom >= -1 && zoom <= 8) zoomLevel = zoom;
  if (output === "ascii" || output === "png") outputMode = output;
  if (dimensionsAt().pixels > MAX_MAP_PIXELS) zoomLevel = maximumZoomOut();
}

async function generate() {
  if (!wasmReady || generationInProgress) return;
  setBusy(true);
  byId("error-panel").hidden = true;
  byId("status").textContent = "Generating with the Rust engine…";
  const startedAt = performance.now();

  try {
    const settings = readSettings();
    const size = dimensionsAt();
    const result = render_map(
      settings.seed,
      BigInt(settings.x),
      BigInt(settings.y),
      size.width,
      size.height
    );
    const pngBytes = result.png();
    const ascii = result.ascii();
    renderedPng = pngBytes;

    if (objectUrl) URL.revokeObjectURL(objectUrl);
    objectUrl = URL.createObjectURL(new Blob([pngBytes], { type: "image/png" }));
    byId("map-image").src = objectUrl;
    byId("ascii-map").textContent = ascii;
    byId("dimensions").textContent = size.width + " × " + size.height + " tiles · " +
      (size.width / CHUNK_SIZE) + " × " + (size.height / CHUNK_SIZE) + " chunks";
    byId("status").textContent = "Seed " + settings.seed.toString() + " · Origin (" +
      settings.x + ", " + settings.y + ") · " + (performance.now() - startedAt).toFixed(1) + " ms";
    byId("error-panel").hidden = true;
    setOutputMode(outputMode);
    updateUrl(settings);
  } catch (error) {
    showError(error instanceof Error ? error.message : String(error));
  } finally {
    setBusy(false);
  }
}

function changeZoom(nextLevel) {
  zoomLevel = Math.max(-1, Math.min(maximumZoomOut(), nextLevel));
  updateScaleControls();
  generate();
}

function downloadPng() {
  if (!renderedPng) return;
  const url = URL.createObjectURL(new Blob([renderedPng], { type: "image/png" }));
  const link = document.createElement("a");
  link.href = url;
  link.download = "chatcraft-" + controls.seed.value + "-biomes.png";
  document.body.append(link);
  link.click();
  link.remove();
  window.setTimeout(() => URL.revokeObjectURL(url), 1000);
}

function copyViewLink() {
  let settings;
  try {
    settings = readSettings();
  } catch (error) {
    showError(error instanceof Error ? error.message : String(error));
    return;
  }
  updateUrl(settings);
  const url = window.location.href;
  if (navigator.clipboard && window.isSecureContext) {
    navigator.clipboard.writeText(url).then(() => {
      byId("copy-link").textContent = "Link copied";
      window.setTimeout(() => { byId("copy-link").textContent = "Copy view link"; }, 1600);
    }).catch(() => {
      byId("status").textContent = "Copy failed. You can copy the URL from your browser address bar.";
    });
  } else {
    byId("status").textContent = "Clipboard access unavailable. Copy the URL from your browser address bar.";
  }
}

for (const input of [controls.seed, controls.x, controls.y]) {
  input.addEventListener("change", generate);
  input.addEventListener("keydown", (event) => {
    if (event.key === "Enter") generate();
  });
}

byId("generate").addEventListener("click", generate);
byId("zoom-in").addEventListener("click", () => changeZoom(zoomLevel - 1));
byId("zoom-out").addEventListener("click", () => changeZoom(zoomLevel + 1));
byId("zoom-range").addEventListener("input", (event) => {
  zoomLevel = Number(event.currentTarget.value);
  updateScaleControls();
});
byId("zoom-range").addEventListener("change", generate);

for (const preset of document.querySelectorAll('input[name="viewport"]')) {
  preset.addEventListener("change", () => {
    if (!preset.checked) return;
    viewportSize = Number(preset.value);
    zoomLevel = 0;
    updateScaleControls();
    generate();
  });
}

for (const option of document.querySelectorAll('input[name="output"]')) {
  option.addEventListener("change", () => {
    if (option.checked) {
      setOutputMode(option.value);
      updateUrl(readSettings());
    }
  });
}

byId("random-seed").addEventListener("click", () => {
  const bytes = new Uint32Array(2);
  crypto.getRandomValues(bytes);
  controls.seed.value = ((BigInt(bytes[0]) << 32n) | BigInt(bytes[1])).toString();
  generate();
});
byId("reset-origin").addEventListener("click", () => {
  controls.x.value = "0";
  controls.y.value = "0";
  generate();
});
byId("download").addEventListener("click", downloadPng);
byId("copy-link").addEventListener("click", copyViewLink);

loadUrlSettings();
updateScaleControls();
setOutputMode(outputMode);

try {
  await init();
  wasmReady = true;
  byId("loading").hidden = true;
  await generate();
} catch (error) {
  byId("loading").hidden = true;
  showError("The WebAssembly engine could not start. Refresh the page or check the latest Playground deployment.");
  byId("status").textContent = error instanceof Error ? error.message : String(error);
  byId("generate").disabled = true;
}
