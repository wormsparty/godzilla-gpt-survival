const canvas = document.querySelector("#game");
const surface = document.querySelector("#surface");
const overlay = document.querySelector("#touch");
const stick = document.querySelector("#stick");
const axes = { x: 0, y: 0, dx: 0, dy: 0 };
const taps = new Set();
let active = matchMedia("(pointer: coarse)").matches || !canvas.requestPointerLock;
let page, move, look;

// Winit sizes the backing buffer from the CSS box and devicePixelRatio.
// Keep the full viewport, but limit the number of pixels drawn on dense screens.
function resize() {
  const scale = active ? Math.max(1, devicePixelRatio * Math.max(innerWidth, innerHeight) / 1280) : 1;
  surface.style.width = surface.style.height = 100 / scale + "%";
  surface.style.transform = "scale(" + scale + ")";
}
resize();
window.addEventListener("resize", resize);
canvas.addEventListener("contextmenu", event => event.preventDefault());
canvas.addEventListener("pointerdown", event => {
  if (!active && event.pointerType !== "mouse") {
    active = true;
    document.exitPointerLock?.();
    resize();
  }
});
canvas.addEventListener("click", async () => {
  if (active || document.pointerLockElement === canvas) return;
  canvas.focus();
  try {
    await canvas.requestPointerLock();
  } catch (error) {
    console.warn(error);
  }
});

export function axis(name) {
  const value = axes[name];
  if (name === "dx" || name === "dy") axes[name] = 0;
  return value;
}

export function button(name) {
  if (name === "active") return active;
  if (name === "run") return stick.classList.contains("running");
  if (name === "aim" || name === "inventory") {
    return overlay.querySelector('[data-key="' + name + '"]').getAttribute("aria-pressed") === "true";
  }
  return taps.delete(name);
}

function releaseStick() {
  move = null;
  axes.x = axes.y = 0;
  stick.classList.remove("running");
  stick.firstElementChild.style.transform = "";
}
function reset() {
  releaseStick();
  look = null;
  axes.dx = axes.dy = 0;
  taps.clear();
  for (const toggle of overlay.querySelectorAll("[aria-pressed]")) {
    toggle.setAttribute("aria-pressed", "false");
  }
}

export function display(next, resume, temporary) {
  if (page !== next) {
    reset();
    page = next;
    overlay.hidden = page === "desktop";
    for (const panel of overlay.children) panel.hidden = panel.id !== page;
  }
  overlay.querySelector("[data-key=start]").textContent = resume ? "Reprendre" : "Commencer";
  document.querySelector("#temporary").hidden = !temporary;
  window.dispatchEvent(new Event("game-ready"));
}

function pause() {
  if (page !== "play") return;
  reset();
  taps.add("pause");
}
window.addEventListener("blur", pause);
document.addEventListener("visibilitychange", () => { if (document.hidden) pause(); });
overlay.addEventListener("contextmenu", event => event.preventDefault());
function activate(target) {
  const key = target.dataset.key;
  if (!key) return;
  if (key === "pause") return pause();
  if (target.hasAttribute("aria-pressed")) {
    target.setAttribute("aria-pressed", String(!button(key)));
  } else {
    taps.add(key);
  }
}
// Browsers may omit click for the second finger while the stick is held.
// Keep click for menus so a cancelled gesture cannot confirm a restart.
overlay.addEventListener("click", event => {
  if (page !== "play" || event.detail === 0) activate(event.target);
});

function drag(event) {
  if (event.pointerId === move?.id) {
    const x = event.clientX - move.x;
    const y = event.clientY - move.y;
    const distance = Math.hypot(x, y);
    const ratio = Math.min(1, distance / move.radius);
    const strength = ratio < 0.13 ? 0 : Math.min(1, ratio * 1.6);
    axes.x = strength * x / (distance || 1);
    axes.y = strength * y / (distance || 1);
    stick.classList.toggle("running", ratio >= 0.88);
    const scale = Math.min(1, move.radius / (distance || 1));
    stick.firstElementChild.style.transform = 'translate(' + x * scale + 'px,' + y * scale + 'px)';
  } else if (event.pointerId === look?.id) {
    // A swipe over half the screen turns roughly 120 degrees at default sensitivity.
    const speed = 1400 / overlay.clientWidth;
    axes.dx += (event.clientX - look.x) * speed;
    axes.dy += (event.clientY - look.y) * speed;
    look.x = event.clientX;
    look.y = event.clientY;
  }
}
overlay.addEventListener("pointerdown", event => {
  if (page !== "play") return;
  if (event.target.closest("button")) {
    activate(event.target);
    return;
  }
  const id = event.pointerId;
  if (event.target === stick && !move) {
    const box = stick.getBoundingClientRect();
    move = { id, x: box.left + box.width / 2, y: box.top + box.height / 2, radius: box.width * 0.38 };
    drag(event);
  } else if (event.target.id === "play" && !look) {
    look = { id, x: event.clientX, y: event.clientY };
  } else return;
  overlay.setPointerCapture(id);
});
overlay.addEventListener("pointermove", drag);
function release(event) {
  if (event.pointerId === move?.id) releaseStick();
  if (event.pointerId === look?.id) look = null;
}
for (const type of ["pointerup", "pointercancel", "lostpointercapture"]) {
  overlay.addEventListener(type, release);
}
