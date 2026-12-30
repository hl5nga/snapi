const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const $ = (id) => document.getElementById(id);

let view;          // Rust 에서 받은 설정
let mac = true;
let models = {};   // 제공자별 모델 이름

function showEngine() {
  const ai = $("engine").value === "ai";
  for (const element of document.querySelectorAll(".ai")) element.hidden = !ai;
  for (const element of document.querySelectorAll(".apple")) element.hidden = ai;
  showAuth();
}

// Apple 번역은 말투를 지원하지 않아 기본으로 두고 잠근다.
function showTone() {
  const apple = $("engine").value === "apple";
  if (apple) $("tone").value = "default";
  $("tone").disabled = apple;
  $("toneHint").textContent = t(apple ? "toneApple" : "toneHint");
}

// ChatGPT 만 구독 로그인을 고를 수 있다.
function showAuth() {
  showTone();
  const ai = $("engine").value === "ai";
  const gpt = $("provider").value === "chatgpt";
  const plan = gpt && $("chatgptAuth").value === "subscription";
  for (const element of document.querySelectorAll(".gpt")) element.hidden = !(ai && gpt);
  document.querySelector(".plan").hidden = !(ai && plan);
  document.querySelector(".keyrow").hidden = !(ai && !plan);
  const signedIn = view.chatgptSignedIn;
  $("planStatus").textContent = t(signedIn ? "planIn" : "planOut");
  $("planButton").textContent = signedIn ? t("signOut") : "Continue with ChatGPT";
  $("planUsage").hidden = !signedIn;
  $("planButton").classList.toggle("primary", !signedIn);
}
$("planButton").addEventListener("click", async () => {
  $("planButton").disabled = true;
  $("message").textContent = view.chatgptSignedIn ? "" : t("planWaiting");
  try {
    await invoke(view.chatgptSignedIn ? "chatgpt_sign_out" : "chatgpt_sign_in");
    $("message").textContent = "";
    await load();
  } catch (error) {
    $("message").textContent = String(error);
  }
  $("planButton").disabled = false;
});
$("planUsage").addEventListener("click", () => invoke("open_chatgpt_usage"));
$("chatgptAuth").addEventListener("change", () => { showAuth(); save(); });

function showProvider() {
  const provider = $("provider").value;
  $("model").value = models[provider];
  $("apiKey").value = "";
  const saved = { claude: view.hasClaudeKey, gemini: view.hasGeminiKey, chatgpt: view.hasOpenaiKey }[provider];
  $("apiKey").placeholder = t(saved ? "keySaved" : "keyEmpty");
  $("deleteKey").hidden = !saved;
  disarmDelete();
  const company = { claude: "Anthropic", gemini: "Google", chatgpt: "OpenAI" }[provider];
  const keyOnly = provider === "chatgpt" ? "" : ` · ${t("keyOnly")}`;
  $("sendNote").textContent = `${saved ? "" : `! ${t("keyNeeded")} · `}${t(mac ? "sendNote" : "sendNoteWin").replace("{company}", company)}${keyOnly}`;
  showAuth();
}

// 실수로 지우지 않도록 두 번 눌러야 삭제한다.
let deleteArmed = false;
function disarmDelete() {
  deleteArmed = false;
  $("deleteKey").textContent = t("delete");
}
$("deleteKey").addEventListener("click", async () => {
  if (!deleteArmed) {
    deleteArmed = true;
    $("deleteKey").textContent = t("deleteConfirm");
    return;
  }
  try {
    await invoke("delete_api_key", { provider: $("provider").value });
    await load();
  } catch (error) {
    $("message").textContent = String(error);
  }
});
$("deleteKey").addEventListener("blur", disarmDelete);
$("welcomeDone").addEventListener("click", () => { $("welcome").hidden = true; save(); });

function translatePage(code) {
  applyLanguage(code);
  $("settingsGuide").replaceChildren(...guideNodes(mac));
  for (const [value, name, saved] of [["claude", "Claude", view.hasClaudeKey], ["gemini", "Gemini", view.hasGeminiKey], ["chatgpt", "ChatGPT", view.hasOpenaiKey]]) {
    $("provider").querySelector(`[value="${value}"]`).textContent = saved ? `${name} (${t("keyMark")})` : name;
  }
  showProvider();
  for (const input of document.querySelectorAll(".shortcut")) showShortcut(input);
  showTerms();
  showStyles();
  showUpdate();
  showVoice();
  refreshStatus();
}

// 새 버전. 받는 것과 설치는 다운로드 페이지에서 사용자가 한다.
function showUpdate(status = "") {
  $("version").textContent = `Snapi ${view.version}`;
  $("updateStatus").textContent = view.update ? t("updateFound").replace("{version}", view.update) : status;
  $("updateButton").textContent = t(view.update ? "download" : "checkNow");
  $("updateButton").classList.toggle("primary", Boolean(view.update));
}
$("updateButton").addEventListener("click", async () => {
  if (view.update) return invoke("open_download");
  $("updateButton").disabled = true;
  $("updateStatus").textContent = t("checking");
  try {
    view.update = await invoke("check_update");
    showUpdate(t("upToDate"));
  } catch {
    showUpdate(t("checkFailed"));
  }
  $("updateButton").disabled = false;
});

// 용어집과 다듬기 형식의 한 줄에 쓰는 입력 칸과 삭제 버튼
function itemField(item, name, label, index, most) {
  const input = Object.assign(document.createElement("input"), { value: item[name], placeholder: t(label), maxLength: most, spellcheck: false });
  input.setAttribute("aria-label", `${t(label)} ${index + 1}`);
  input.addEventListener("input", () => { item[name] = input.value; });
  input.addEventListener("change", () => save());
  return input;
}

function removeButton(items, index, show) {
  const remove = Object.assign(document.createElement("button"), { type: "button", className: "reset", textContent: "✕", title: t("delete") });
  remove.setAttribute("aria-label", `${t("delete")} ${index + 1}`);
  remove.addEventListener("click", () => { items.splice(index, 1); show(); save(); });
  return remove;
}

// 용어집. 두 칸을 모두 채운 줄만 저장한다.
const MOST_TERMS = 200;
let terms = [];
const filledTerms = () => terms.filter((term) => term.from.trim() && term.to.trim());

function showTerms() {
  $("terms").replaceChildren(...terms.map((term, index) => {
    const row = document.createElement("div");
    row.className = "row term";
    const field = (name, label) => itemField(term, name, label, index, 100);
    const arrow = Object.assign(document.createElement("span"), { textContent: "→" });
    arrow.setAttribute("aria-hidden", "true");
    const select = document.createElement("select");
    select.append(new Option(t("allLanguages"), ""), ...[...$("language").options].map((o) => new Option(o.text, o.value)));
    select.value = term.language;
    select.setAttribute("aria-label", `${t("language")} ${index + 1}`);
    select.addEventListener("change", () => { term.language = select.value; save(); });
    row.append(field("from", "termFrom"), arrow, field("to", "termTo"), select, removeButton(terms, index, showTerms));
    return row;
  }));
  $("terms").hidden = !terms.length;
  $("addTerm").disabled = terms.length >= MOST_TERMS;
}
$("addTerm").addEventListener("click", () => {
  terms.push({ from: "", to: "", language: "" });
  showTerms();
  $("terms").lastChild.querySelector("input").focus();
});

// 다듬기 형식. 이름이 있는 줄만 저장한다.
const MOST_STYLES = 20;
let styles = [];

function showStyles() {
  $("builtInStyles").textContent = STYLES.map((id) => t(`style_${id}`)).join(", ");
  $("styles").replaceChildren(...styles.map((style, index) => {
    const row = document.createElement("div");
    row.className = "row term";
    const name = itemField(style, "name", "styleNameHint", index, 30);
    name.classList.add("short");
    row.append(name, itemField(style, "how", "styleHowHint", index, 300), removeButton(styles, index, showStyles));
    return row;
  }));
  $("styles").hidden = !styles.length;
  $("addStyle").disabled = styles.length >= MOST_STYLES;
}
$("addStyle").addEventListener("click", () => {
  styles.push({ name: "", how: "" });
  showStyles();
  $("styles").lastChild.querySelector("input").focus();
});

// Gemini 를 고르면 받아쓴 글이 Google 로 간다. 키가 없으면 어디서 넣는지 알려준다.
function showVoice() {
  const tidy = $("voiceTidy").value;
  const missing = tidy === "gemini" && !view.hasGeminiKey;
  $("voiceHint").textContent = t(missing ? "voiceNeedsKey" : tidy === "gemini" ? "voiceOn" : "voiceOff");
}
$("voiceTidy").addEventListener("change", () => { showVoice(); save(); });

function showOpacity() {
  $("opacityValue").textContent = `${$("resultOpacity").value}%`;
}

// Windows 에는 없는 기능을 숨기고 단축키 기본값을 바꾼다.
function showPlatform(value) {
  mac = value;
  document.documentElement.classList.toggle("windows", !mac);
  if (!mac) Object.assign(DEFAULTS, { textShortcut: "Control+Alt+KeyT", imageShortcut: "Control+Alt+KeyI", copyShortcut: "Control+Alt+KeyM", refineShortcut: "Control+Alt+KeyY" });
}

async function load() {
  showPlatform((await invoke("get_appearance")).mac);
  view = await invoke("get_settings");
  const s = view.settings;
  models = { claude: s.claudeModel, gemini: s.geminiModel, chatgpt: s.openaiModel };
  for (const id of ["language", "theme", "resultOpacity", "uiLanguage", "engine", "provider", "chatgptAuth", "sendLanguage", "tone", "textShortcut", "refineShortcut", "imageShortcut", "copyShortcut", "pageShortcut", "voiceShortcut", "voiceLanguage"]) $(id).value = s[id];
  $("voiceTidy").value = s.voiceTidy;
  $("voiceSound").checked = s.voiceSound;
  $("voiceEnglish").checked = s.voiceEnglish;
  // 고른 적이 없으면 settings.rs 의 voice_locale 과 같은 규칙으로 보여준다.
  if (!s.voiceLanguage) $("voiceLanguage").value = s.uiLanguage === "ko" || s.language === "Korean" ? "Korean" : "English";
  $("autostart").checked = view.autostart;
  $("checkUpdates").checked = s.checkUpdates;
  $("engine").querySelector('[value="apple"]').disabled = !view.appleAvailable;
  applyTheme(s.theme);
  $("welcome").hidden = !view.firstRun;
  // Apple 번역을 쓸 수 없으면 API 키를 안내한다.
  $("welcome2").dataset.i18n = view.appleAvailable ? "welcome2" : "welcome2Ai";
  $("welcome3").dataset.i18n = mac ? "welcome3" : "welcome3Win";
  showOpacity();
  showEngine();
  terms = s.glossary ?? [];
  styles = s.styles ?? [];

  translatePage(s.uiLanguage);
  showTitle();
}

// 바꾸는 즉시 저장한다. 실패하면 저장된 값으로 되돌리고 이유를 보여준다.
let saving = Promise.resolve();
function save(apiKey = "") {
  const settings = {
    language: $("language").value,
    uiLanguage: $("uiLanguage").value,
    theme: $("theme").value,
    resultOpacity: Number($("resultOpacity").value),
    checkUpdates: $("checkUpdates").checked,
    engine: $("engine").value,
    provider: $("provider").value,
    claudeModel: models.claude,
    geminiModel: models.gemini,
    openaiModel: models.chatgpt,
    chatgptAuth: $("chatgptAuth").value,
    sendLanguage: $("sendLanguage").value,
    tone: $("tone").value,
    glossary: filledTerms(),
    styles: styles.filter((style) => style.name.trim()),
    textShortcut: $("textShortcut").value,
    refineShortcut: $("refineShortcut").value,
    imageShortcut: $("imageShortcut").value,
    copyShortcut: $("copyShortcut").value,
    pageShortcut: $("pageShortcut").value,
    voiceShortcut: $("voiceShortcut").value,
    voiceLanguage: $("voiceLanguage").value,
    voiceTidy: $("voiceTidy").value,
    voiceSound: $("voiceSound").checked,
    voiceEnglish: $("voiceEnglish").checked,
  };
  const autostart = $("autostart").checked;
  saving = saving.then(async () => {
    try {
      await invoke("save_settings", { settings, apiKey, autostart });
      view.settings = settings;
      view.autostart = autostart;
      $("message").textContent = "";
      if (apiKey) await load();
    } catch (error) {
      await load();
      $("message").textContent = String(error);
    }
  });
}

function commitKey() {
  const key = $("apiKey").value.trim();
  if (!key) return;
  $("apiKey").value = "";
  save(key);
}

$("form").addEventListener("submit", (e) => e.preventDefault());
for (const id of ["language", "sendLanguage", "tone", "theme", "resultOpacity", "autostart", "checkUpdates", "voiceLanguage", "voiceSound", "voiceEnglish"]) $(id).addEventListener("change", () => save());
$("uiLanguage").addEventListener("change", (e) => { translatePage(e.target.value); showTitle(); save(); });
$("theme").addEventListener("change", (e) => applyTheme(e.target.value));
$("resultOpacity").addEventListener("input", showOpacity);
$("engine").addEventListener("change", () => { showEngine(); save(); });
$("provider").addEventListener("change", () => { showProvider(); save(); });
$("model").addEventListener("change", () => {
  const provider = $("provider").value;
  const model = $("model").value.trim();
  if (!model) { $("model").value = models[provider]; return; }
  models[provider] = model;
  save();
});
$("apiKey").addEventListener("change", commitKey);
window.addEventListener("blur", commitKey);
listen("settings-changed", load); // 메뉴에서 바꾼 경우

// 권한과 언어팩 상태. 시스템 설정에서 돌아오면 다시 확인한다.
let statusRequest = 0;
async function refreshStatus() {
  if (!view) return;
  const id = ++statusRequest;
  const language = $("language");
  const status = await invoke("get_status", { language: language.value });
  if (id !== statusRequest) return; // 늦게 온 이전 결과는 버린다
  const source = new Intl.DisplayNames([uiLanguage], { type: "language" }).of(status.packSource);
  const target = language.options[language.selectedIndex].text;
  $("packLabel").textContent = `${t("pack")}: ${source} → ${target}`;
  $("packStatus").textContent = t({ installed: "packReady", needed: "needed", unsupported: "unsupported" }[status.pack]);
  $("modelStatus").textContent = t({ ready: "modelReady", off: "modelOff", preparing: "modelPreparing" }[status.model] ?? "unsupported");
  $("modelOpen").hidden = !["off", "preparing"].includes(status.model);
  $("packOpen").hidden = status.pack !== "needed" || $("engine").value === "ai";
  for (const [name, ok] of [["access", status.accessibility], ["screen", status.screen]]) {
    $(`${name}Status`).textContent = t(ok ? "allowed" : "needed");
    $(`${name}Open`).hidden = ok;
  }
}
window.addEventListener("focus", refreshStatus);
$("language").addEventListener("change", refreshStatus);
$("engine").addEventListener("change", refreshStatus);
for (const [button, pane] of [["packOpen", "language"], ["modelOpen", "intelligence"], ["accessOpen", "accessibility"], ["screenOpen", "screen"]]) {
  $(button).addEventListener("click", () => invoke("open_system_settings", { pane }));
}

// 단축키: 저장 값은 "Alt+Shift+KeyT", 화면에는 "⌥⇧T"
const DEFAULTS = { textShortcut: "Alt+Shift+KeyT", refineShortcut: "Alt+Shift+KeyY", imageShortcut: "Alt+Shift+KeyI", copyShortcut: "Alt+Shift+KeyM", pageShortcut: "Alt+Shift+KeyH", voiceShortcut: "Fn" };
const MODIFIERS = [["Control", "⌃"], ["Alt", "⌥"], ["Shift", "⇧"], ["Super", "⌘"]];
const KEYS = {
  Space: "Space", Enter: "↩", Backspace: "⌫", Delete: "⌦", Tab: "⇥",
  ArrowUp: "↑", ArrowDown: "↓", ArrowLeft: "←", ArrowRight: "→",
  Minus: "-", Equal: "=", BracketLeft: "[", BracketRight: "]", Backslash: "\\",
  Semicolon: ";", Quote: "'", Comma: ",", Period: ".", Slash: "/", Backquote: "`",
};
let recording = null;

function prettyShortcut(value) {
  const parts = value.split("+");
  const code = parts.pop();
  const held = MODIFIERS.filter(([name]) => parts.includes(name));
  const key = KEYS[code] ?? code.replace(/^(Key|Digit)/, "");
  if (mac) return held.map(([, symbol]) => symbol).join("") + key;
  return [...held.map(([name]) => ({ Control: "Ctrl", Super: "Win" })[name] ?? name), key].join("+");
}

function showShortcut(input) {
  input.textContent = input === recording ? t("recording") : prettyShortcut(input.value);
  // 기본값이면 되돌릴 것이 없다.
  document.querySelector(`[data-for="${input.id}"]`).hidden = input.value === DEFAULTS[input.id];
}

function stopRecording() {
  const input = recording;
  if (!input) return;
  recording = null;
  showShortcut(input);
  invoke("resume_shortcuts");
}

for (const input of document.querySelectorAll(".shortcut")) {
  input.addEventListener("click", async () => {
    if (recording === input) return;
    stopRecording();
    input.focus(); // macOS WebKit 은 버튼을 눌러도 초점을 주지 않는다
    recording = input;
    showShortcut(input);
    await invoke("pause_shortcuts");
  });
  input.addEventListener("blur", stopRecording);
  input.addEventListener("keydown", (e) => {
    if (recording !== input || e.key === "Tab") return;
    e.preventDefault();
    if (e.key === "Escape") return stopRecording();
    if (/^(Shift|Control|Alt|Meta)/.test(e.code)) return;
    if (!(e.ctrlKey || e.altKey || e.metaKey)) return; // 일반 타이핑과 겹치지 않게
    const parts = [e.ctrlKey && "Control", e.altKey && "Alt", e.shiftKey && "Shift", e.metaKey && "Super", e.code];
    input.value = parts.filter(Boolean).join("+");
    stopRecording();
    save();
  });
}
window.addEventListener("blur", stopRecording);
for (const button of document.querySelectorAll(".reset")) {
  button.addEventListener("click", () => {
    stopRecording();
    const input = $(button.dataset.for);
    input.value = DEFAULTS[input.id];
    showShortcut(input);
    save();
  });
}

// 사이드바에서 화면을 고른다.
const tabs = [...document.querySelectorAll("[data-pane]")];
let pane = "general";

function showTitle() {
  // 일반 화면은 큰 머리 카드가 제목을 대신한다.
  const tab = $(`tab-${pane}`);
  $("paneTitle").textContent = pane === "general" ? "" : tab.textContent.trim();
}

function selectPane(name) {
  pane = name;
  for (const tab of tabs) {
    const selected = tab.dataset.pane === name;
    tab.setAttribute("aria-selected", String(selected));
    tab.tabIndex = selected ? 0 : -1;
  }
  for (const section of document.querySelectorAll(".pane")) section.hidden = section.id !== `pane-${name}`;
  showTitle();
  $("message").textContent = "";
  document.querySelector(".scroll").scrollTop = 0;
  refreshStatus();
}

for (const [index, tab] of tabs.entries()) {
  tab.addEventListener("click", () => selectPane(tab.dataset.pane));
  tab.addEventListener("keydown", (e) => {
    const step = { ArrowUp: -1, ArrowDown: 1 }[e.key];
    if (!step) return;
    e.preventDefault();
    const next = tabs[(index + step + tabs.length) % tabs.length];
    selectPane(next.dataset.pane);
    next.focus();
  });
}

// 창이 비활성이면 선택 행을 회색으로 (macOS 표준)
window.addEventListener("blur", () => document.body.classList.add("inactive"));
window.addEventListener("focus", () => document.body.classList.remove("inactive"));

// 앱이 설정 창을 연 이유가 있으면 그 화면과 안내를 보여준다.
async function showNotice() {
  const notice = await invoke("take_notice");
  if (!notice) return;
  selectPane(notice.pane);
  $("message").textContent = notice.message;
}
listen("notice", showNotice);

selectPane("general");
load().then(showNotice);

// 창 높이는 지금 화면의 내용만큼만 쓴다.
new ResizeObserver(() => {
  invoke("fit_settings", { height: document.querySelector(".toolbar").offsetHeight + $("form").offsetHeight });
}).observe($("form"));
