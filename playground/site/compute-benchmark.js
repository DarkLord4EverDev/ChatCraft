const vertexSource = [
  "#version 300 es",
  "precision highp float;",
  "out vec2 v_uv;",
  "void main() {",
  "  vec2 p = vec2(float((gl_VertexID << 1) & 2), float(gl_VertexID & 2));",
  "  v_uv = p * 0.5;",
  "  gl_Position = vec4(p - 1.0, 0.0, 1.0);",
  "}"
].join("\n");
const shaderSource = [
  "#version 300 es",
  "precision highp float;",
  "in vec2 v_uv;",
  "out vec4 outColor;",
  "uniform float u_iterations;",
  "void main() {",
  "  vec2 p = v_uv * 3.0 - 1.5;",
  "  float value = 0.0;",
  "  float amplitude = 0.5;",
  "  for (int i = 0; i < 64; i++) {",
  "    if (float(i) >= u_iterations) break;",
  "    p = abs(p) / max(dot(p, p), 0.18) - 0.72;",
  "    value += abs(sin(p.x * 1.7 + p.y * 1.3)) * amplitude;",
  "    amplitude *= 0.91;",
  "  }",
  "  outColor = vec4(fract(value), fract(value * 1.7), fract(value * 2.3), 1.0);",
  "}"
].join("\n");
function percentile(values, fraction) {
  if (!values.length) return null;
  const sorted = [...values].sort((a, b) => a - b);
  return sorted[Math.min(sorted.length - 1, Math.ceil(sorted.length * fraction) - 1)];
}
function cpuShader(width, height, iterations) {
  let checksum = 0;
  const started = performance.now();
  for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) {
    let px = (x + 0.5) / width * 3 - 1.5;
    let py = (y + 0.5) / height * 3 - 1.5;
    let value = 0, amplitude = 0.5;
    for (let i = 0; i < iterations; i++) {
      const divisor = Math.max(px * px + py * py, 0.18);
      px = Math.abs(px) / divisor - 0.72;
      py = Math.abs(py) / divisor - 0.72;
      value += Math.abs(Math.sin(px * 1.7 + py * 1.3)) * amplitude;
      amplitude *= 0.91;
    }
    checksum += value;
  }
  return { elapsedMs: performance.now() - started, checksum: Number(checksum.toFixed(3)) };
}
function compile(gl, type, source) {
  const shader = gl.createShader(type);
  gl.shaderSource(shader, source);
  gl.compileShader(shader);
  if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) {
    const message = gl.getShaderInfoLog(shader) || "Shader compilation failed.";
    gl.deleteShader(shader);
    throw new Error(message);
  }
  return shader;
}
function createGpuContext(width, height, iterations) {
  const canvas = typeof OffscreenCanvas !== "undefined" ? new OffscreenCanvas(width, height) : document.createElement("canvas");
  canvas.width = width; canvas.height = height;
  const gl = canvas.getContext("webgl2", { alpha: false, antialias: false, depth: false, stencil: false, powerPreference: "high-performance" });
  if (!gl) return null;
  const vao = gl.createVertexArray();
  gl.bindVertexArray(vao);
  const program = gl.createProgram();
  const vertex = compile(gl, gl.VERTEX_SHADER, vertexSource);
  const fragment = compile(gl, gl.FRAGMENT_SHADER, shaderSource);
  gl.attachShader(program, vertex); gl.attachShader(program, fragment); gl.linkProgram(program);
  gl.deleteShader(vertex); gl.deleteShader(fragment);
  if (!gl.getProgramParameter(program, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(program) || "GPU benchmark program failed to link.");
  const texture = gl.createTexture();
  gl.bindTexture(gl.TEXTURE_2D, texture);
  gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA8, width, height);
  const framebuffer = gl.createFramebuffer();
  gl.bindFramebuffer(gl.FRAMEBUFFER, framebuffer);
  gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, texture, 0);
  if (gl.checkFramebufferStatus(gl.FRAMEBUFFER) !== gl.FRAMEBUFFER_COMPLETE) throw new Error("GPU benchmark framebuffer is incomplete.");
  gl.useProgram(program);
  gl.uniform1f(gl.getUniformLocation(program, "u_iterations"), iterations);
  return { gl, vao, program, texture, framebuffer, timer: gl.getExtension("EXT_disjoint_timer_query_webgl2") };
}
function waitForQuery(gl, timer, query) {
  return new Promise((resolve) => {
    const poll = () => {
      if (!gl.getQueryParameter(query, gl.QUERY_RESULT_AVAILABLE)) { setTimeout(poll, 0); return; }
      const disjoint = gl.getParameter(timer.GPU_DISJOINT_EXT);
      const nanoseconds = gl.getQueryParameter(query, gl.QUERY_RESULT);
      gl.deleteQuery(query);
      resolve(disjoint ? null : nanoseconds / 1e6);
    };
    setTimeout(poll, 0);
  });
}
function waitForFence(gl, sync, startedAt) {
  return new Promise((resolve) => {
    let pollCount = 0;
    const poll = () => {
      pollCount++;
      const status = gl.clientWaitSync(sync, 0, 0);
      if (status === gl.ALREADY_SIGNALED || status === gl.CONDITION_SATISFIED) {
        gl.deleteSync(sync);
        resolve({ completionMs: performance.now() - startedAt, pollCount });
      } else if (status === gl.WAIT_FAILED || performance.now() - startedAt > 10000) {
        gl.deleteSync(sync);
        resolve({ completionMs: null, pollCount });
      } else setTimeout(poll, 0);
    };
    setTimeout(poll, 0);
  });
}
async function gpuShader(width, height, iterations, samples) {
  let context;
  try { context = createGpuContext(width, height, iterations); }
  catch (error) { return { available: false, reason: error.message, timerQuerySupported: false, gpuMedianMs: null, submitMedianMs: null, gpuMegapixelsPerSecond: null, disjointSamples: 0 }; }
  if (!context) return { available: false, reason: "WebGL 2 unavailable", timerQuerySupported: false, gpuMedianMs: null, submitMedianMs: null, gpuMegapixelsPerSecond: null, disjointSamples: 0 };
  const { gl, timer } = context;
  gl.bindFramebuffer(gl.FRAMEBUFFER, context.framebuffer);
  gl.viewport(0, 0, width, height);
  const gpuTimes = [], submitTimes = [], completionTimes = [], pollCounts = [];
  let disjointSamples = 0;
  for (let index = 0; index < samples + 2; index++) {
    let query = null;
    const started = performance.now();
    if (timer) { query = gl.createQuery(); gl.beginQuery(timer.TIME_ELAPSED_EXT, query); }
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    if (timer) gl.endQuery(timer.TIME_ELAPSED_EXT);
    const fence = timer ? null : gl.fenceSync(gl.SYNC_GPU_COMMANDS_COMPLETE, 0);
    gl.flush();
    const submittedAt = performance.now();
    if (index >= 2) submitTimes.push(submittedAt - started);
    if (query) {
      const elapsed = await waitForQuery(gl, timer, query);
      if (index >= 2) { if (elapsed === null) disjointSamples++; else gpuTimes.push(elapsed); }
    } else if (fence) {
      const result = await waitForFence(gl, fence, started);
      if (index >= 2) {
        if (result.completionMs !== null) completionTimes.push(result.completionMs);
        pollCounts.push(result.pollCount);
      }
    }
  }
  gl.deleteFramebuffer(context.framebuffer); gl.deleteTexture(context.texture); gl.deleteProgram(context.program); gl.deleteVertexArray(context.vao);
  const gpuMedianMs = percentile(gpuTimes, .5);
  return { available: true, reason: null, timerQuerySupported: !!timer, gpuMedianMs,
    submitMedianMs: percentile(submitTimes, .5), gpuSamples: gpuTimes.length,
    completionMedianMs: percentile(completionTimes, .5), completionP95Ms: percentile(completionTimes, .95),
    completionSamples: completionTimes.length, fencePollMedian: percentile(pollCounts, .5),
    disjointSamples, gpuMegapixelsPerSecond: gpuMedianMs > 0 ? width * height / gpuMedianMs / 1000 : null };
}
export async function runComputeComparison({ width = 160, height = 160, iterations = 28, samples = 5 } = {}) {
  const cpuTimes = [], checksums = [];
  for (let index = 0; index < samples + 1; index++) {
    const result = cpuShader(width, height, iterations);
    if (index > 0) { cpuTimes.push(result.elapsedMs); checksums.push(result.checksum); }
    await new Promise((resolve) => setTimeout(resolve, 0));
  }
  const cpuMedianMs = percentile(cpuTimes, .5);
  const cpu = { width, height, iterations, samples: cpuTimes.length, medianMs: cpuMedianMs,
    p95Ms: percentile(cpuTimes, .95), megapixelsPerSecond: cpuMedianMs > 0 ? width * height / cpuMedianMs / 1000 : 0,
    checksum: checksums[checksums.length - 1] };
  const gpu = await gpuShader(width, height, iterations, samples);
  return { workload: "deterministic iterative shader field", width, height, iterations, samples, cpu, gpu };
}
