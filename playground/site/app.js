const byId = (id) => document.getElementById(id);
const controls = {
  seed: byId("seed"),
  x: byId("origin-x"),
  y: byId("origin-y"),
};

const CHUNK_SIZE = 64;
const VIEWPORT_SIZE = 128;
const MAX_SEED = 18_446_744_073_709_551_615n;

let worker;
let workerReady = false;
let workerBusy = false;
let pendingRequest = null;
let requestSequence = 0;
let latestRequestId = 0;
let loadingTimer = null;
let objectUrl = null;
let renderedPng = null;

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

  return { seed: seed.toString(), x, y };
}

function clearLoadingTimer() {
  if (loadingTimer !== null) {
    window.clearTimeout(loadingTimer);
    loadingTimer = null;
  }
}

function showError(message) {
  clearLoadingTimer();
  byId("error-panel").textContent = message;
  byId("error-panel").hidden = false;
  byId("loading").hidden = true;
  if (!objectUrl) byId("map-image").hidden = true;
  byId("status").textContent = "Generation failed";
  byId("download").disabled = !renderedPng;
}

function updateUrl(settings) {
  const url = new URL(window.location.href);
  url.searchParams.set("seed", settings.seed);
  url.searchParams.set("x", String(settings.x));
  url.searchParams.set("y", String(settings.y));
  url.searchParams.delete("view");
  url.searchParams.delete("zoom");
  window.history.replaceState(null, "", url);
}

function loadUrlSettings() {
  const params = new URLSearchParams(window.location.search);
  const seed = params.get("seed");
  const x = params.get("x");
  const y = params.get("y");

  if (seed !== null) controls.seed.value = seed;
  if (x !== null) controls.x.value = x;
  if (y !== null) controls.y.value = y;
}

function dispatchPendingRequest() {
  if (!workerReady || workerBusy || !pendingRequest) return;

  const request = pendingRequest;
  pendingRequest = null;
  workerBusy = true;
  worker.postMessage({
    id: request.id,
    seed: request.settings.seed,
    x: request.settings.x,
    y: request.settings.y,
    width: VIEWPORT_SIZE,
    height: VIEWPORT_SIZE,
  });
}

function generate() {
  if (!workerReady) return;

  let settings;
  try {
    settings = readSettings();
  } catch (error) {
    latestRequestId = ++requestSequence;
    pendingRequest = null;
    showError(error instanceof Error ? error.message : String(error));
    return;
  }

  const id = ++requestSequence;
  latestRequestId = id;
  pendingRequest = { id, settings };
  byId("error-panel").hidden = true;
  byId("status").textContent = "Preparing map…";
  updateUrl(settings);

  clearLoadingTimer();
  byId("loading").hidden = true;
  loadingTimer = window.setTimeout(() => {
    if (latestRequestId === id) {
      byId("loading").hidden = false;
      byId("map-image").hidden = true;
      byId("status").textContent = "Generating map…";
    }
  }, 500);

  dispatchPendingRequest();
}

async function displayMap(message) {
  if (message.id !== latestRequestId) return;

  const bytes = new Uint8Array(message.png);
  const nextUrl = URL.createObjectURL(new Blob([bytes], { type: "image/png" }));
  const image = byId("map-image");

  try {
    image.src = nextUrl;
    await image.decode();
    if (message.id !== latestRequestId) {
      URL.revokeObjectURL(nextUrl);
      return;
    }

    if (objectUrl) URL.revokeObjectURL(objectUrl);
    objectUrl = nextUrl;
    renderedPng = bytes;
    image.hidden = false;
    byId("loading").hidden = true;
    byId("error-panel").hidden = true;
    byId("download").disabled = false;
    byId("dimensions").textContent = VIEWPORT_SIZE + " × " + VIEWPORT_SIZE +
      " tiles · " + (VIEWPORT_SIZE / CHUNK_SIZE) + " × " +
      (VIEWPORT_SIZE / CHUNK_SIZE) + " chunks";
    byId("status").textContent = "Seed " + message.seed + " · Origin (" +
      message.x + ", " + message.y + ") · " + message.elapsedMs.toFixed(1) + " ms";
  } catch {
    URL.revokeObjectURL(nextUrl);
    if (message.id === latestRequestId) {
      showError("The engine returned image data that the browser could not decode. Try another seed or refresh the page.");
    }
  }
}

function handleWorkerMessage({ data }) {
  if (data.type === "ready") {
    workerReady = true;
    byId("loading").hidden = true;
    byId("status").textContent = "Rust engine ready";
    generate();
    return;
  }

  if (data.type === "init-error") {
    showError(data.message);
    byId("generate").disabled = true;
    return;
  }

  if (data.type !== "result" && data.type !== "error") return;

  workerBusy = false;
  if (data.id === latestRequestId) {
    clearLoadingTimer();
    if (data.type === "error") {
      showError(data.message);
    } else {
      void displayMap(data);
    }
  }

  if (pendingRequest) {
    dispatchPendingRequest();
  }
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
      byId("status").textContent = "Copy failed. Copy the URL from your browser address bar.";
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
worker = new Worker(new URL("./worker.js", import.meta.url), { type: "module" });
worker.addEventListener("message", handleWorkerMessage);
worker.addEventListener("error", (event) => {
  workerReady = false;
  pendingRequest = null;
  showError("The background world generator stopped unexpectedly. Refresh the page to restart it.");
  byId("generate").disabled = true;
  byId("status").textContent = event.message || "Web Worker error";
});
