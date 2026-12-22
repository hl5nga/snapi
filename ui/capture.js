const { invoke } = window.__TAURI__.core;
const box = document.getElementById("box");
let start = null;

const area = (e) => ({
  x: Math.min(start.x, e.clientX),
  y: Math.min(start.y, e.clientY),
  width: Math.abs(e.clientX - start.x),
  height: Math.abs(e.clientY - start.y),
  screen: innerWidth,
});

addEventListener("mousedown", (e) => {
  if (e.button !== 0) return invoke("finish_capture", { area: null });
  start = { x: e.clientX, y: e.clientY };
});
addEventListener("mousemove", (e) => {
  if (!start) return;
  const { x, y, width, height } = area(e);
  Object.assign(box.style, { left: `${x}px`, top: `${y}px`, width: `${width}px`, height: `${height}px` });
  box.hidden = false;
});
addEventListener("mouseup", (e) => {
  if (start) invoke("finish_capture", { area: area(e) });
});
addEventListener("keydown", (e) => {
  if (e.key === "Escape") invoke("finish_capture", { area: null });
});
addEventListener("contextmenu", (e) => e.preventDefault());
