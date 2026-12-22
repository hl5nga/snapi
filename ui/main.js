const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const { getCurrentWindow } = window.__TAURI__.window;
const $ = (id) => document.getElementById(id);

// 모델 출력은 항상 textContent 로만 넣는다 (HTML 로 해석하지 않음).
let panel = { kind: "loading" };
let showOriginal = localStorage.getItem("showOriginal") === "1";

const ENGINES = { claude: "Claude", gemini: "Gemini", chatgpt: "ChatGPT" };

function render(next) {
  panel = next;
  const { kind, value } = panel;
  const ok = kind === "success";
  const failed = kind === "failure";
  const note = kind === "note";
  $("translation").textContent = ok ? value.translation : failed ? value.message : note ? value.summary : t("loading");
  $("preview").textContent = note ? value.preview : "";
  $("preview").hidden = !(note && value.preview);
  $("truncated").hidden = !(ok && value.truncated);
  $("original").textContent = ok ? value.original : "";
  $("toggleOriginal").hidden = !(ok && value.original);
  showDisclosure();
  $("bar").hidden = !ok;
  if (ok) {
    $("engineName").textContent = ENGINES[value.engine] ?? t("appleEngine");
    $("target").value = value.target;
    $("copy").textContent = t("copy");
    $("copy").title = "⌘C";
  }
  $("actions").hidden = !failed;
  const capture = failed && value.fix === "capture";
  $("openSettings").hidden = !(failed && value.fix) || capture;
  $("openSettings").textContent = t(failed && value.fix === "settings" ? "openSettings" : "openSystemSettings");
  $("captureArea").hidden = !capture;
  $("captureArea").textContent = t("imageShortcut");
  $("retry").hidden = failed && value.fix === "screen"; // 다시 실행해야 풀린다
  $("translation").classList.toggle("error", failed);
  const loading = kind === "loading" || (note && !value.preview);
  $("spinner").hidden = !loading;
  $("cancelHint").hidden = !loading;
  $("content").classList.toggle("loading", loading);
  $("restart").hidden = !(failed && value.fix === "screen");
  fit();
}

function showDisclosure() {
  const open = showOriginal && !$("toggleOriginal").hidden;
  $("original").hidden = !open;
  $("toggleOriginal").setAttribute("aria-expanded", String(open));
  $("toggleOriginal").textContent = `${open ? "▾" : "▸"} ${t("original")}`;
}

// 창 높이 = 내용 + 아래 버튼 줄 + 여백
function fit() {
  const foot = $("bar").hidden ? $("actions") : $("bar");
  invoke("fit_height", { height: $("content").offsetHeight + foot.offsetHeight + 56 });
}

async function copy() {
  if (panel.kind !== "success") return;
  await navigator.clipboard.writeText($("translation").textContent);
  $("copy").textContent = t("copied");
}

$("toggleOriginal").addEventListener("click", () => {
  showOriginal = !showOriginal;
  localStorage.setItem("showOriginal", showOriginal ? "1" : "0");
  showDisclosure();
  fit();
});
$("copy").addEventListener("click", copy);
$("target").addEventListener("change", (e) => invoke("retry", { language: e.target.value }));
$("openSettings").addEventListener("click", () => invoke("open_system_settings", { pane: panel.value.fix }));
$("captureArea").addEventListener("click", () => invoke("capture_area"));
$("retry").addEventListener("click", () => invoke("retry"));
$("restart").addEventListener("click", () => invoke("restart_app"));
document.addEventListener("keydown", (e) => {
  if (e.key === "Escape" || (e.metaKey && e.code === "KeyW")) {
    e.preventDefault();
    getCurrentWindow().hide();
  } else if (e.metaKey && e.code === "KeyC" && !String(getSelection())) {
    e.preventDefault();
    copy(); // 드래그해 둔 글이 없으면 번역 전체
  } else if (e.key === "Enter" && e.target === document.body) {
    copy();
  }
});

function setAppearance({ language, theme }) {
  applyTheme(theme);
  applyLanguage(language);
  render(panel);
}

listen("panel", (e) => render(e.payload));
listen("appearance", (e) => setAppearance(e.payload));
invoke("get_appearance").then(setAppearance).then(() => invoke("get_panel")).then(render);
