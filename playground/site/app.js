import init, { render_png, render_ascii } from "./pkg/playground.js";

const byId = (id) => document.getElementById(id);
const controls = {
  seed: byId("seed"),
  x: byId("origin-x"),
  y: byId("origin-y"),
  width: byId("width"),
  height: byId("height")
};

let wasmReady = false;
let currentPng = null;
let displayMode = "png";
let objectUrl = null;
let zoomLevel = 0;
const CHUNK_SIZE = 64;
const MAX_MAP_PIXELS = 1_048_576;

function readSettings() {
  const seedText = controls.seed.value.trim();
  if (!/^[0-9]+$/.test(seedText)) {
    throw new Error("Seed must be an unsigned whole number.");
  }

  const seed = BigInt(seedText);
  const x = Number(controls.x.value);
  const y = Number(controls.y.value);
  const width = Number(controls.width.value);
  const height = Number(controls.height.value);

  if (
    seed > 18446744073709551615n ||
    !Number.isSafeInteger(x) ||
    !Number.isSafeInteger(y) ||
    !Number.isInteger(width) ||
    !Number.isInteger(height)
  ) {
    throw new Error("Enter a valid unsigned 64-bit seed and map coordinates.");
  }

  return { seed, x, y, width, height };
}

function mapDimensions(level = zoomLevel) {
  const factor = 2 ** level;
  const width = Math.max(CHUNK_SIZE, Math.ceil((Number(controls.width.value) * factor) / CHUNK_SIZE) * CHUNK_SIZE);
  const height = Math.max(CHUNK_SIZE, Math.ceil((Number(controls.height.value) * factor) / CHUNK_SIZE) * CHUNK_SIZE);
  return { width, height };
}

function maxZoomOutLevel() {
  let level = 0;
  for (let candidate = 1; candidate <= 8; candidate += 1) {
    const dimensions = mapDimensions(candidate);
    if (dimensions.width * dimensions.height > MAX_MAP_PIXELS) break;
    level = candidate;
  }
  return level;
}

function updateZoomControls() {
  const dimensions = mapDimensions();
  const factor = 2 ** zoomLevel;
  byId("zoom-level").textContent = factor + "× · " + (dimensions.width / CHUNK_SIZE) + " × " + (dimensions.height / CHUNK_SIZE) + " chunks";
  byId("zoom-in").disabled = zoomLevel <= -1;
  byId("zoom-out").disabled = zoomLevel >= maxZoomOutLevel();
  byId("zoom-range").min = "-1";
  byId("zoom-range").max = String(maxZoomOutLevel());
  byId("zoom-range").value = String(zoomLevel);
  byId("zoom-range-value").textContent = factor + "×";
}

function showMode(mode) {
  displayMode = mode;
  byId("show-png").checked = mode === "png";
  byId("show-ascii").checked = mode === "ascii";
  byId("map-image").hidden = mode !== "png";
  byId("ascii-map").hidden = mode !== "ascii";
  byId("download").disabled = mode !== "png" || !currentPng;
  byId("preview-title").textContent = mode === "png" ? "Biome overview" : "ASCII biome map";
}

async function generate() {
  if (!wasmReady) return;

  const button = byId("generate");
  const status = byId("status");
  button.disabled = true;
  status.textContent = "Generating with the Rust engine…";

  try {
    const { seed, x, y } = readSettings();
    const { width, height } = mapDimensions();
    const pngBytes = render_png(seed, BigInt(x), BigInt(y), width, height);
    const ascii = render_ascii(seed, BigInt(x), BigInt(y), width, height);
    currentPng = pngBytes;

    if (objectUrl) URL.revokeObjectURL(objectUrl);
    objectUrl = URL.createObjectURL(new Blob([pngBytes], { type: "image/png" }));
    byId("map-image").src = objectUrl;
    byId("ascii-map").textContent = ascii;
    byId("dimensions").textContent = `${width} × ${height} tiles · ${width / CHUNK_SIZE} × ${height / CHUNK_SIZE} chunks`;
    status.textContent = `Seed ${seed.toString()} · Origin (${x}, ${y}) · generated locally`;
    showMode(displayMode);
  } catch (error) {
    status.textContent = error instanceof Error ? error.message : String(error);
  } finally {
    button.disabled = false;
  }
}

for (const input of [controls.seed, controls.x, controls.y]) {
  input.addEventListener("change", generate);
}


byId("generate").addEventListener("click", generate);
byId("zoom-in").addEventListener("click", () => { zoomLevel = Math.max(-1, zoomLevel - 1); updateZoomControls(); generate(); });
byId("zoom-out").addEventListener("click", () => { zoomLevel = Math.min(maxZoomOutLevel(), zoomLevel + 1); updateZoomControls(); generate(); });
byId("zoom-range").addEventListener("input", (event) => {
  zoomLevel = Number(event.currentTarget.value);
  updateZoomControls();
});
byId("zoom-range").addEventListener("change", generate);

for (const preset of document.querySelectorAll('input[name="viewport"]')) {
  preset.addEventListener("change", () => {
    if (!preset.checked) return;
    const size = Number(preset.value);
    controls.width.value = String(size);
    controls.height.value = String(size);
    zoomLevel = 0;
    updateZoomControls();
    generate();
  });
}

for (const option of document.querySelectorAll('input[name="map-display"]')) {
  option.addEventListener("change", () => {
    if (option.checked) showMode(option.value);
  });
}

byId("random-seed").addEventListener("click", () => {
  const bytes = new Uint32Array(2);
  crypto.getRandomValues(bytes);
  controls.seed.value = ((BigInt(bytes[0]) << 32n) | BigInt(bytes[1])).toString();
  generate();
});


byId("download").addEventListener("click", () => {
  if (!currentPng) return;

  const blob = new Blob([currentPng], { type: "image/png" });
  const url = URL.createObjectURL(blob);
  const link = document.createElement("a");
  link.href = url;
  link.download = `chatcraft-${controls.seed.value}-biomes.png`;
  link.click();
  URL.revokeObjectURL(url);
});

updateZoomControls();

try {
  await init();
  wasmReady = true;
  byId("loading").hidden = true;
  await generate();
} catch (error) {
  byId("loading").textContent = "Could not initialize the WebAssembly engine. Check that the playground build completed correctly.";
  byId("status").textContent = error instanceof Error ? error.message : String(error);
  byId("generate").disabled = true;
}
