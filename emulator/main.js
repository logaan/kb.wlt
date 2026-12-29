import { makeDisplay } from "./display.js";
import { character, inputLabel, keyBit, keyEdges, physicalCodes, positions, readBaseKeys, usageLabel } from "./keys.js";

const element = id => document.getElementById(id);
const runtime = element("runtime");
const output = element("text-output");
const lastReport = element("last-report");
const mode = element("mode");
const viewer = element("display-viewer");
const enlargedDisplay = element("enlarged-display");
const prospector = element("prospector");
const toucanDisplay = element("toucan-display");
const boards = document.querySelector(".boards");
const usbLink = element("usb-link");
const toucanUsbLink = element("toucan-usb-link");
const prospectorLink = element("prospector-link");
const bluetoothLink = element("bluetooth-link");
const leftLink = element("left-link");
const rightLink = element("right-link");
const leftBattery = element("left-battery");
const rightBattery = element("right-battery");
const bootloaderLinks = [[1, leftLink], [2, rightLink], [4, prospectorLink]];
const decoder = new TextDecoder();
const storageKey = "kb.wlt.toucan.settings";
const transportKey = "kb.wlt.toucan.transport";
const targets = ["Prospector", "BT 1", "BT 2", "BT 3", "BT 4", "BT 5", "USB"];
const disconnected = 1;
const connecting = 2;
const connected = 3;
const navigation = ["up", "down", "left", "right", "enter", "escape"];
const actionTags = { press: 0, release: 1, tap: 2, "release-all": 3 };
const start = performance.now();

const keycaps = positions.map(key => {
  const button = document.createElement("button");
  button.type = "button";
  button.className = "key";
  button.style.setProperty("--key-x", key.x);
  button.style.setProperty("--key-y", key.y);
  button.style.setProperty("--key-angle", `${key.angle}deg`);
  button.disabled = true;
  if (key.row === 3 || key.column === (key.left ? 0 : 5)) button.dataset.alternate = "";
  element(key.left ? "left-keys" : "right-keys").append(button);
  return button;
});

function makeDotCell(dot) {
  const cell = document.createElement("span");
  cell.className = "dot-cell";
  cell.setAttribute("aria-hidden", "true");
  for (const position of [1, 2, 3, 7, 4, 5, 6, 8]) {
    const mark = document.createElement("span");
    if (position === dot) mark.className = "active-dot";
    cell.append(mark);
  }
  return cell;
}

function updateLegends(braille, thumbs, base, dots, shortcuts) {
  mode.textContent = braille ? "Braille" : "QWERTY";
  element("reference-help").hidden = !braille;
  element("viewer-reference-help").hidden = !braille;
  for (const [position, keycap] of keycaps.entries()) {
    const mask = braille ? dots[position] : 0;
    const dot = mask && mask < 256 ? Math.log2(mask) + 1 : 0;
    const input = inputLabel(positions[position].code);
    const toggle = Boolean(thumbs & keyBit(position));
    const label = toggle ? "BRL" : mask === 256 ? "Space" : braille && shortcuts[position] ? String(shortcuts[position]) : base[position] && !braille ? usageLabel(base[position]) : "";
    const description = dot ? String.fromCodePoint(0x2800 | mask) : toggle ? "Braille layer" : label || "Unassigned";
    keycap.toggleAttribute("data-dot", dot !== 0);
    keycap.toggleAttribute("data-layer-switch", toggle);
    keycap.setAttribute("aria-label", `${description} (${input})`);
    keycap.replaceChildren(dot ? makeDotCell(dot) : label);
  }
}

function registerProspectorGestures(canvas, enabled, navigate) {
  let gesture;
  canvas.addEventListener("pointerdown", event => {
    if (!enabled() || gesture || event.button !== 0) return;
    event.preventDefault();
    canvas.setPointerCapture(event.pointerId);
    gesture = { id: event.pointerId, x: event.clientX, y: event.clientY, start: event.timeStamp };
  });
  canvas.addEventListener("pointerup", event => {
    if (gesture?.id !== event.pointerId) return;
    const x = event.clientX - gesture.x;
    const y = event.clientY - gesture.y;
    const distance = Math.max(Math.abs(x), Math.abs(y));
    const held = event.timeStamp - gesture.start >= 550;
    gesture = undefined;
    if (!enabled()) return;
    if (distance < 16) navigate(held ? 5 : 4);
    else if (Math.abs(x) > Math.abs(y)) navigate(x < 0 ? 2 : 3);
    else navigate(y < 0 ? 0 : 1);
  });
  for (const type of ["pointercancel", "lostpointercapture"]) {
    canvas.addEventListener(type, event => {
      if (gesture?.id === event.pointerId) gesture = undefined;
    });
  }
  canvas.addEventListener("contextmenu", event => {
    if (enabled()) event.preventDefault();
  });
}

function replaceOutput(usage, modifiers) {
  if (modifiers & 0xdd) return;
  const { value, selectionStart, selectionEnd } = output;
  const start = document.activeElement === output ? selectionStart : value.length;
  const end = document.activeElement === output ? selectionEnd : value.length;
  const text = character(usage, Boolean(modifiers & 0x22));
  if (text !== undefined) {
    output.setRangeText(text, start, end, "end");
  } else if (usage === 42) {
    const removeFrom = start === end ? Math.max(start - 1, 0) : start;
    output.setRangeText("", removeFrom, end, "end");
  } else if (usage === 76) {
    output.setRangeText("", start, start === end ? Math.min(end + 1, value.length) : end, "start");
  } else if (usage === 79 || usage === 80) {
    const next = usage === 79 ? Math.min(end + 1, value.length) : Math.max(start - 1, 0);
    output.setSelectionRange(next, next);
  }
  if (document.activeElement !== output) output.scrollTop = output.scrollHeight;
}

function reportSink() {
  let usages = [];
  let modifiers = 0;
  let consumer = 0;
  let keyboard = new Uint8Array(8);

  function updateReport() {
    const hex = Array.from(keyboard, byte => byte.toString(16).padStart(2, "0")).join(" ");
    lastReport.value = consumer ? `${hex} · Consumer ${consumer.toString(16)}` : hex;
  }

  return {
    keyboard_report(report) {
      const bytes = new Uint8Array(8);
      new DataView(bytes.buffer).setBigUint64(0, report, true);
      modifiers = bytes[0];
      const next = [...bytes.subarray(2)].filter(usage => usage > 3);
      for (const usage of next) {
        if (!usages.includes(usage)) replaceOutput(usage, modifiers);
      }
      keyboard = bytes;
      usages = next;
      updateReport();
    },

    consumer_report(report) {
      consumer = report;
      updateReport();
    },

    repeat(usage) {
      if (usages.includes(usage)) replaceOutput(usage, modifiers);
    },
  };
}

async function loadCore(path, imports) {
  const response = await fetch(new URL(`./components/${path}`, import.meta.url));
  if (!response.ok) throw new Error(`Missing build output ${path}`);
  return (await WebAssembly.instantiateStreaming(response, imports)).instance.exports;
}


function stepResult(output) {
  const kind = output.kind === "sticky" ? 1n << 31n : 0n;
  const packed = output.kind === "idle" ? 0n
    : kind | BigInt(output.consumer) << 16n | BigInt(output.modifiers) << 8n | BigInt(output.usage);
  return packed << 32n | BigInt(output.state.chord) << 16n | BigInt(output.state.held);
}

function storedSettings(adapter) {
  return new Uint8Array(adapter.memory.buffer, adapter.settings_buffer(), adapter.settings_len());
}

function loadSettings(adapter) {
  try {
    const value = localStorage.getItem(storageKey);
    if (value) {
      const bytes = Uint8Array.from(atob(value), byte => byte.charCodeAt(0));
      if (bytes.length === adapter.settings_len()) {
        storedSettings(adapter).set(bytes);
        adapter.load_settings();
      }
    }
  } catch (error) {
    console.warn("Toucan settings could not be loaded", error);
  }
}

function saveSettings(adapter) {
  try {
    localStorage.setItem(storageKey, btoa(String.fromCharCode(...storedSettings(adapter))));
  } catch (error) {
    console.warn("Toucan settings could not be saved", error);
  }
}

function batteryValue(field) {
  return field.value === "" ? 255 : Math.min(100, Math.max(0, field.valueAsNumber));
}

function sizeDisplay(canvas, availableWidth, zoom, ratio) {
  const scale = Math.max(1, Math.min(zoom * Math.round(ratio), Math.floor(availableWidth * ratio / canvas.width)));
  canvas.style.width = `${Math.ceil(canvas.width * scale / ratio * 64) / 64}px`;
  canvas.style.height = `${Math.ceil(canvas.height * scale / ratio * 64) / 64}px`;
  canvas.style.left = "0px";
  canvas.style.top = "0px";
}

function alignDisplay(canvas, cssGrid, ratio) {
  const hasWholeCssSide = [canvas.style.width, canvas.style.height].some(side => Number.isInteger(parseFloat(side)));
  const grid = hasWholeCssSide ? cssGrid : 1 / ratio;
  const { left, top } = canvas.getBoundingClientRect();
  canvas.style.left = `${Math.round(left / grid) * grid - left}px`;
  canvas.style.top = `${Math.round(top / grid) * grid - top}px`;
}

function resizeDisplays() {
  const ratio = window.devicePixelRatio;
  const grid = [1, 2, 3, 4, 5, 6, 7, 8].find(step => Math.abs(step * ratio - Math.round(step * ratio)) < 0.00001) ?? 1 / ratio;
  const receiverFrame = getComputedStyle(prospector.parentElement);
  const receiverInset = parseFloat(receiverFrame.paddingLeft) + parseFloat(receiverFrame.paddingRight)
    + parseFloat(receiverFrame.borderLeftWidth) + parseFloat(receiverFrame.borderRightWidth);
  sizeDisplay(prospector, boards.clientWidth - receiverInset, 1, ratio);
  sizeDisplay(toucanDisplay, boards.clientWidth / 2, 1, ratio);
  const desktop = boards.parentElement;
  desktop.style.setProperty("--mip-width", toucanDisplay.style.width);
  desktop.style.setProperty("--mip-height", toucanDisplay.style.height);
  alignDisplay(prospector, grid, ratio);
  alignDisplay(toucanDisplay, grid, ratio);
  if (!viewer.hidden) {
    sizeDisplay(enlargedDisplay, viewer.querySelector("header").clientWidth, 2, ratio);
    alignDisplay(enlargedDisplay, grid, ratio);
  }
}

async function run() {
  const mip = await import("./components/toucan-left.js");
  const tft = await import("./components/toucan-prospector.js");
  const modules = new Map();
  function loadModule(path) {
    if (!modules.has(path)) {
      const url = new URL(`./components/${path}`, import.meta.url);
      modules.set(path, WebAssembly.compileStreaming(fetch(url)));
    }
    return modules.get(path);
  }
  const [receiver, left] = await Promise.all([tft.instantiate(loadModule, {}), mip.instantiate(loadModule, {})]);
  const { keyboard, braille, display } = left;
  const sink = reportSink();
  const adapter = await loadCore("toucan-adapter.wasm", {
    host: {
      guest_step: (held, chord, keys) => stepResult(braille.step({ held, chord }, keys)),
      guest_map_cell: braille.mapCell,
      guest_navigate: (screen, selected, cell, width, height, hostSwitch) =>
        display.navigate(screen, selected, cell, { width, height, hostSwitch: !!hostSwitch }),
      guest_navigate_action: (screen, selected, action, width, height, hostSwitch, ownReceiver) =>
        (ownReceiver ? receiver.display : display).navigateAction(
          screen, selected, navigation[action], { width, height, hostSwitch: !!hostSwitch }),
      keyboard_report: report => {
        if (hostReady()) sink.keyboard_report(report);
      },
      consumer_report: report => {
        if (hostReady()) sink.consumer_report(report);
      },
      request_bootloader: (devices, receiverOnly) => {
        const accepted = devices & (receiverOnly ? 4 : bootloaderDevices());
        queueMicrotask(() => safely(() => enterBootloader(accepted)));
        return accepted;
      },
      request_target: target => queueMicrotask(() => safely(() => setTarget(target))),
    },
  });

  loadSettings(adapter);
  const drawProspector = makeDisplay(element("prospector"), 0, adapter);
  const drawToucanDisplay = makeDisplay(element("toucan-display"), 1, adapter);
  const baseKeys = readBaseKeys(keyboard);
  const thumbs = adapter.braille_thumbs();
  const shortcuts = positions.map((_, position) => adapter.shortcut_number(keyBit(position)));
  const dots = positions.map((_, position) => adapter.braille_mask(keyBit(position)));
  const inputs = new Map();
  let componentState = new Uint8Array();
  let previousKeys = 0n;
  let brailleActive = false;
  let previousToucanDisplay = "";
  let previousProspector = "";
  let target;
  let previousHostReady;
  let displayedCanvas;
  let previewButton;
  let wakeAt;
  let renderQueued = false;
  let timer;
  let failed = false;

  function drawEnlargedDisplay() {
    if (viewer.hidden) return;
    enlargedDisplay.getContext("2d").drawImage(displayedCanvas, 0, 0);
  }

  function closeDisplay() {
    viewer.hidden = true;
    previewButton.setAttribute("aria-expanded", "false");
    previewButton.focus({ preventScroll: true });
  }

  function openDisplay(button, id, title) {
    if (!viewer.hidden && previewButton === button) {
      closeDisplay();
      return;
    }
    previewButton?.setAttribute("aria-expanded", "false");
    previewButton = button;
    previewButton.setAttribute("aria-expanded", "true");
    displayedCanvas = element(id);
    enlargedDisplay.dataset.panel = id;
    enlargedDisplay.width = displayedCanvas.width;
    enlargedDisplay.height = displayedCanvas.height;
    element("display-title").textContent = title;
    viewer.hidden = false;
    resizeDisplays();
    drawEnlargedDisplay();
    enlargedDisplay.focus({ preventScroll: true });
    viewer.scrollIntoView({ block: "nearest" });
    resizeDisplays();
  }

  function hostReady() {
    return hostConnection() === connected;
  }

  function hostConnection() {
    if (!leftLink.checked) return disconnected;
    if (target === 0) {
      if (!prospectorDocked()) return connecting;
      return usbLink.checked ? connected : disconnected;
    }
    if (target === 6) return toucanUsbLink.checked ? connected : disconnected;
    return bluetoothLink.checked ? connected : connecting;
  }

  function clearHostReports() {
    sink.keyboard_report(0n);
    sink.consumer_report(0);
  }

  function clearKeymapState() {
    componentState = new Uint8Array();
    previousKeys = 0n;
    wakeAt = undefined;
  }

  function updateHostConnection() {
    const ready = hostReady();
    if (ready !== previousHostReady) {
      previousHostReady = ready;
      adapter.host_connection_changed();
      clearKeymapState();
      clearHostReports();
    }
  }

  function prospectorDocked() {
    return leftLink.checked && prospectorLink.checked;
  }

  function bootloaderDevices() {
    return (leftLink.checked ? 1 : 0)
      | (leftLink.checked && rightLink.checked ? 2 : 0)
      | (prospectorDocked() ? 4 : 0);
  }

  function showBoardLinks() {
    for (const [side, field] of [["left", leftLink], ["right", rightLink]]) {
      document.querySelector(`.board-${side}`).toggleAttribute("data-disconnected", !field.checked);
    }
  }

  function enterBootloader(devices) {
    for (const [device, field] of bootloaderLinks) {
      if ((devices & device) === 0) continue;
      field.checked = false;
      field.labels[0].querySelector(".bootloader-status").hidden = false;
    }
    showBoardLinks();
    updateViewport();
    updateHostConnection();
    if (!leftLink.checked) {
      cancel();
    } else {
      update();
    }
  }

  function updateViewport() {
    const activePanel = element(prospectorDocked() ? "prospector" : "toucan-display");
    adapter.receiver_link_changed(prospectorDocked());
    adapter.set_viewport(activePanel.width, activePanel.height);
  }

  function readModel() {
    const model = new Uint8Array(adapter.memory.buffer, adapter.model_bytes(), adapter.model_len()).slice();
    const detail = decoder.decode(new Uint8Array(adapter.memory.buffer, adapter.model_detail(), adapter.model_detail_len()));
    return { model, detail, key: Array.from(model).join(",") + "|" + detail };
  }

  function render() {
    renderQueued = false;
    const state = hostConnection();
    const links = Number(leftLink.checked) | Number(rightLink.checked && leftLink.checked) << 1;
    adapter.update_model(links, batteryValue(leftBattery), batteryValue(rightBattery), target, state, false);
    const toucanDisplay = readModel();
    if (toucanDisplay.key !== previousToucanDisplay) {
      drawToucanDisplay(display, toucanDisplay.model, toucanDisplay.detail);
      previousToucanDisplay = toucanDisplay.key;
    }
    if (!prospectorDocked()) {
      adapter.update_model(0, 255, 255, 255, disconnected, true);
    }
    const prospector = readModel();
    if (prospector.key !== previousProspector) {
      drawProspector(receiver.display, prospector.model, prospector.detail);
      previousProspector = prospector.key;
    }
    drawEnlargedDisplay();
  }

  function safely(callback) {
    if (failed) return;
    try {
      callback();
    } catch (error) {
      failed = true;
      clearInterval(timer);
      reportFailure(error);
    }
  }

  function updateDisplay() {
    if (renderQueued) return;
    renderQueued = true;
    requestAnimationFrame(() => safely(render));
  }

  function navigateReceiver(action) {
    if (!prospectorLink.labels[0].querySelector(".bootloader-status").hidden) return;
    safely(() => {
      adapter.set_bootloader_devices(bootloaderDevices());
      const change = adapter.receiver_navigate(action);
      if (change & 1) saveSettings(adapter);
      if (change & 2) clearKeymapState();
      update();
    });
  }

  function update(ready = leftLink.checked) {
    const nowMs = (performance.now() - start) >>> 0;
    let matrix = 0n;
    for (const position of inputs.values()) {
      if (positions[position].left ? leftLink.checked : rightLink.checked) matrix |= keyBit(position);
    }
    adapter.set_bootloader_devices(bootloaderDevices());
    const matrixResult = adapter.matrix(matrix, nowMs, ready);
    if (matrixResult < 0n) saveSettings(adapter);
    const keys = BigInt.asUintN(positions.length, matrixResult);
    for (const [position, keycap] of keycaps.entries()) {
      keycap.toggleAttribute("data-pressed", Boolean(matrix & keyBit(position)));
    }

    const nextLayer = Boolean(adapter.braille_active());
    if (!ready || nextLayer !== brailleActive) {
      clearKeymapState();
    }
    if (nextLayer !== brailleActive) {
      brailleActive = nextLayer;
      updateLegends(brailleActive, thumbs, baseKeys, dots, shortcuts);
    }

    if (ready && brailleActive) {
      if (adapter.braille_update(keys, nowMs)) saveSettings(adapter);
    } else if (ready && (keys !== previousKeys || (wakeAt !== undefined && ((nowMs - wakeAt) | 0) >= 0))) {
      const result = keyboard.process(componentState, { events: keyEdges(previousKeys, keys, nowMs), nowMs });
      const [state, actions] = keyboard.transformOutput(result.state, result.actions);
      componentState = state;
      wakeAt = result.wakeAtMs;
      for (const { tag, val } of actions) adapter.key_action(actionTags[tag], val?.usage ?? 0, val?.modifiers ?? 0);
    }
    previousKeys = keys;
    updateDisplay();
  }

  function press(source, position) {
    if (inputs.has(source)) return;
    inputs.set(source, position);
    safely(update);
  }

  function release(source) {
    if (inputs.delete(source)) safely(update);
  }

  function cancel() {
    inputs.clear();
    safely(() => {
      update(false);
      clearHostReports();
    });
  }

  function setTarget(selected) {
    target = selected;
    adapter.set_host_target(target);
    previousHostReady = hostReady();
    clearHostReports();
    updateViewport();
    element("route").value = targets[target];
    const outputTransport = target === 0 || target === 6 ? "USB" : "Bluetooth";
    element("output-heading").textContent = outputTransport + " output";
    lastReport.setAttribute("aria-label", "Last " + outputTransport + " report");
    try {
      localStorage.setItem(transportKey, String(target));
    } catch (error) {
      console.warn("Toucan transport could not be saved", error);
    }
    updateDisplay();
  }

  try {
    const stored = localStorage.getItem(transportKey);
    const selected = stored === "bluetooth" ? 1 : Number(stored);
    setTarget(Number.isInteger(selected) && selected >= 0 && selected < targets.length ? selected : 0);
  } catch (error) {
    console.warn("Toucan transport could not be loaded", error);
    setTarget(0);
  }

  updateLegends(false, thumbs, baseKeys, dots, shortcuts);
  keycaps.forEach((keycap, position) => {
    keycap.disabled = false;
    keycap.addEventListener("pointerdown", event => {
      if (event.button !== 0) return;
      event.preventDefault();
      keycap.setPointerCapture(event.pointerId);
      press(`pointer:${event.pointerId}`, position);
    });
    for (const type of ["pointerup", "lostpointercapture"]) {
      keycap.addEventListener(type, event => release(`pointer:${event.pointerId}`));
    }
    keycap.addEventListener("pointercancel", cancel);
    keycap.addEventListener("click", event => {
      if (event.detail !== 0) return;
      const source = `button:${position}`;
      press(source, position);
      release(source);
    });
  });

  window.addEventListener("keydown", event => {
    if (!viewer.hidden && viewer.contains(event.target) && event.code === "Escape") {
      event.preventDefault();
      closeDisplay();
      return;
    }
    const position = physicalCodes.get(event.code);
    if (position === undefined || event.isComposing || event.target.closest?.(".links")) return;
    const nativeControl = event.target.closest?.(".clear, .screen-toggle");
    if (nativeControl && ["Enter", "Space", "Tab"].includes(event.code)) return;
    if (event.code === "Tab" && event.shiftKey) return;
    event.preventDefault();
    if (event.repeat) {
      if (!brailleActive) sink.repeat(baseKeys[position]);
    } else {
      press(event.code, position);
    }
  });
  window.addEventListener("keyup", event => {
    if (inputs.has(event.code)) {
      event.preventDefault();
      release(event.code);
    }
  });
  window.addEventListener("blur", () => {
    if (inputs.size) cancel();
  });
  document.addEventListener("visibilitychange", () => {
    if (document.hidden && inputs.size) cancel();
  });

  for (const field of [leftLink, rightLink, usbLink, toucanUsbLink, prospectorLink, bluetoothLink]) {
    field.addEventListener("change", () => {
      const bootloader = field.labels[0].querySelector(".bootloader-status");
      if (bootloader && field.checked && !bootloader.hidden) {
        bootloader.hidden = true;
        if (field === leftLink) adapter.restart_keyboard();
        if (field === prospectorLink) adapter.restart_receiver();
      }
      showBoardLinks();
      updateViewport();
      updateHostConnection();
      if (field === leftLink || field === rightLink) {
        cancel();
      } else {
        safely(update);
      }
    });
  }
  for (const field of [leftBattery, rightBattery]) field.addEventListener("input", updateDisplay);
  registerProspectorGestures(prospector, () => true, navigateReceiver);
  registerProspectorGestures(enlargedDisplay, () => !viewer.hidden && displayedCanvas === prospector, navigateReceiver);
  element("zoom-prospector").addEventListener("click", event => openDisplay(event.currentTarget, "prospector", "Prospector"));
  element("zoom-toucan-display").addEventListener("click", event => openDisplay(event.currentTarget, "toucan-display", "Toucan display"));
  element("close-viewer").addEventListener("click", closeDisplay);
  element("clear").addEventListener("click", () => {
    output.value = "";
    output.focus();
  });

  resizeDisplays();
  const displaySize = new ResizeObserver(() => requestAnimationFrame(resizeDisplays));
  displaySize.observe(boards);
  displaySize.observe(viewer);
  function watchPixelRatio() {
    matchMedia(`(resolution: ${window.devicePixelRatio}dppx)`).addEventListener("change", () => {
      resizeDisplays();
      watchPixelRatio();
    }, { once: true });
  }
  watchPixelRatio();
  render();
  sink.keyboard_report(0n);
  runtime.dataset.status = "ready";
  runtime.textContent = "Components ready";
  timer = setInterval(() => {
    if (inputs.size || brailleActive || wakeAt !== undefined) safely(update);
  }, 32);
}

function reportFailure(error) {
  runtime.dataset.status = "error";
  runtime.textContent = `Emulator stopped. ${error.message}`;
  for (const tip of keycaps) tip.disabled = true;
  console.error(error);
}

run().catch(reportFailure);
