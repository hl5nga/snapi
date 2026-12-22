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
  resetExtra();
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
    showEngines(value.engine);
    $("target").value = value.target;
    $("copy").classList.toggle("primary", !value.replaceable);
    $("replace").hidden = !value.replaceable;
    $("replace").disabled = false;
    $("copy").textContent = t("copy");
    $("copy").title = "⌘C";
  }
  const tools = ok || (note && value.tools && value.preview);
  $("tools").hidden = !tools;
  $("translateNote").hidden = !note;
  $("copyNote").hidden = !note;
  $("copyNote").textContent = t("copy");
  const page = note ? value.page : null;
  $("wider").hidden = !page;
  $("narrower").hidden = !page;
  $("wider").disabled = !page?.wider;
  $("narrower").disabled = !page?.narrower;
  $("preview").classList.toggle("prose", Boolean(page));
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

// 쓸 수 있는 엔진이 둘 이상이면 이름 대신 고를 수 있게 한다.
async function showEngines(current) {
  $("engine").hidden = true;
  $("engineName").hidden = false;
  const engines = (await invoke("get_engines")) ?? [];
  if (panel.kind !== "success" || panel.value.engine !== current || engines.length < 2) return;
  if (!engines.includes(current)) engines.unshift(current);
  $("engine").replaceChildren(...engines.map((id) => new Option(ENGINES[id] ?? "Apple", id)));
  $("engine").value = current;
  $("engine").title = current === "apple" ? t("appleEngine") : "";
  $("engine").hidden = false;
  $("engineName").hidden = true;
  fit();
}

function showDisclosure() {
  const open = showOriginal && !$("toggleOriginal").hidden;
  $("original").hidden = !open;
  $("toggleOriginal").setAttribute("aria-expanded", String(open));
  $("toggleOriginal").textContent = `${open ? "▾" : "▸"} ${t("original")}`;
}

// 글이 많을수록 넓게, 높이는 내용에 맞춘다. 아래 칸은 따로 스크롤된다.
function fit() {
  const length = $("translation").textContent.length + $("preview").textContent.length;
  const extra = $("extra").hidden ? 0 : $("extraText").textContent.length;
  const wideTable = !$("preview").hidden && !$("preview").classList.contains("prose") && $("preview").scrollWidth > $("preview").clientWidth;
  const most = Math.max(length, extra);
  const width = wideTable || most > 1200 ? 640 : most > 400 ? 520 : 420;

  const foot = $("bar").hidden ? $("actions") : $("bar");
  const tools = $("tools").hidden ? 0 : $("tools").offsetHeight + 10;
  const below = $("extra").hidden ? 0 : Math.max(160, $("extraText").offsetHeight + 52) + 10;
  invoke("fit_window", { width, height: $("content").offsetHeight + below + tools + foot.offsetHeight + 58 });
}

// 요약·할 일은 같은 창의 결과 아래에 펼친다.
let extraRun = 0;

function resetExtra() {
  extraRun += 1;
  $("extra").hidden = true;
  for (const id of ["translateNote", "summarize", "findTasks"]) $(id).disabled = false;
}

const TITLES = { summary: "summarize", tasks: "findTasks", translate: "translate" };
const BELOW = ["translateNote", "summarize", "findTasks"];

async function runTask(kind) {
  const run = ++extraRun;
  const title = t(TITLES[kind]);
  $("extra").hidden = false;
  $("extraTitle").textContent = title;
  $("extraText").textContent = t("working");
  $("extraCopy").hidden = true;
  for (const id of BELOW) $(id).disabled = true;
  fit();
  try {
    const result = await invoke("run_task", { task: kind === "translate" ? null : kind });
    if (run !== extraRun) return;
    $("extraTitle").textContent = `${title} · ${ENGINES[result.engine] ?? "Apple"}`;
    $("extraText").textContent = result.truncated ? `${result.text}\n${t("truncated")}` : result.text;
    $("extraCopy").hidden = false;
    $("extraCopy").textContent = t("copy");
  } catch (error) {
    if (run !== extraRun) return;
    $("extra").hidden = !error;
    $("extraText").textContent = String(error);
  }
  for (const id of BELOW) $(id).disabled = false;
  document.querySelector(".extra-scroll").scrollTop = 0;
  fit();
}

function replaceSelection() {
  if ($("replace").hidden || $("replace").disabled || panel.kind !== "success") return;
  $("replace").disabled = true;
  invoke("replace_selection");
}

$("wider").addEventListener("click", () => invoke("page_step", { step: 1 }));
$("narrower").addEventListener("click", () => invoke("page_step", { step: -1 }));
$("replace").addEventListener("click", replaceSelection);
$("summarize").addEventListener("click", () => runTask("summary"));
$("findTasks").addEventListener("click", () => runTask("tasks"));
$("translateNote").addEventListener("click", () => runTask("translate"));
$("copyNote").addEventListener("click", copy);
$("extraCopy").addEventListener("click", async () => {
  await navigator.clipboard.writeText($("extraText").textContent);
  $("extraCopy").textContent = t("copied");
});

async function copy() {
  if (panel.kind === "success") {
    await navigator.clipboard.writeText($("translation").textContent);
    $("copy").textContent = t("copied");
  } else if (panel.kind === "note" && panel.value.preview) {
    await navigator.clipboard.writeText($("preview").textContent);
    $("copyNote").textContent = t("copied");
  }
}

$("toggleOriginal").addEventListener("click", () => {
  showOriginal = !showOriginal;
  localStorage.setItem("showOriginal", showOriginal ? "1" : "0");
  showDisclosure();
  fit();
});
$("copy").addEventListener("click", copy);
$("engine").addEventListener("change", (e) => invoke("retry", { engine: e.target.value }));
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
  } else if (e.metaKey && e.key === "Enter") {
    e.preventDefault();
    replaceSelection();
  } else if (e.key === "Enter" && e.target === document.body) {
    copy();
  }
});

function setAppearance({ language, theme }) {
  applyTheme(theme);
  applyLanguage(language);
  render(panel);
}

const resized = new ResizeObserver(fit);
for (const id of ["content", "extraText", "tools", "bar", "actions"]) resized.observe($(id));

listen("panel", (e) => render(e.payload));
listen("appearance", (e) => setAppearance(e.payload));
invoke("get_appearance").then(setAppearance).then(() => invoke("get_panel")).then(render);
