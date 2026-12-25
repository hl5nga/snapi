const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const $ = (id) => document.getElementById(id);

// 모델 출력은 항상 textContent 로만 넣는다 (HTML 로 해석하지 않음).
let panel = { kind: "loading" };
let showOriginal = localStorage.getItem("showOriginal") === "1";

const ENGINES = { claude: "Claude", gemini: "Gemini", chatgpt: "ChatGPT" };

function render(next) {
  panel = next;
  const { kind, value } = panel;
  const ok = kind === "success";
  const draft = ok && value.draft; // 번역이 아니라 선택한 글을 다듬는 중
  const failed = kind === "failure";
  const note = kind === "note";
  resetExtra();
  stopSpeech();
  $("guide").hidden = true;
  $("content").removeAttribute("aria-busy");
  $("translation").textContent = ok ? value.translation : failed ? value.message : note ? value.summary : t("loading");
  $("preview").textContent = note ? value.preview : "";
  $("preview").hidden = !(note && value.preview);
  $("truncated").hidden = !(ok && value.truncated);
  $("content").classList.remove("refining");
  showRefined(ok && value.refined ? t("refinedWith").replace("{style}", styleName(value.refined.style)).replace("{engine}", ENGINES[value.refined.engine] ?? t("onDevice")) : "");
  $("original").textContent = ok ? value.original : "";
  $("toggleOriginal").hidden = !(ok && value.original) || (draft && !value.refined);
  showDisclosure();
  $("bar").hidden = !ok;
  if (ok) {
    $("engineName").textContent = ENGINES[value.engine] ?? t("appleEngine");
    for (const id of ["engineName", "engine", "tone", "target"]) $(id).hidden = draft;
    if (!draft) showEngines(value.engine);
    $("target").value = value.target;
    $("tone").value = value.tone;
    $("copy").classList.toggle("primary", !value.replaceable);
    $("replace").hidden = !value.replaceable;
    $("replace").disabled = false;
    $("copy").textContent = t("copy");
  }
  const tools = ok || (note && value.tools && value.preview);
  $("tools").hidden = !tools;
  $("summarize").hidden = draft;
  $("findTasks").hidden = draft;
  $("useImage").hidden = !(ok && value.from_image);
  $("speak").hidden = !(ok && canSpeak);
  $("translateNote").hidden = !note;
  $("copyNote").hidden = !note;
  $("copyNote").textContent = t("copy");
  const page = note ? value.page : null;
  $("wider").hidden = !page;
  $("narrower").hidden = !page;
  $("wider").disabled = !page?.wider;
  $("narrower").disabled = !page?.narrower;
  $("preview").classList.toggle("prose", Boolean(page) && !page.table);
  $("actions").hidden = !failed;
  $("sendImage").hidden = !(failed && value.fix === "image");
  showRefine(next);
  showOthers(next);
  showHistory(next);
  showCopied(next);
  showCodes(next);
  const capture = failed && value.fix === "capture";
  $("openSettings").hidden = !(failed && value.fix) || capture || value.fix === "image";
  $("openSettings").textContent = t(failed && value.fix === "settings" ? "openSettings" : "openSystemSettings");
  $("captureArea").hidden = !capture;
  $("captureArea").textContent = t("imageShortcut");
  $("retry").hidden = failed && value.fix === "screen"; // 다시 실행해야 풀린다
  $("translation").classList.toggle("error", failed);
  const loading = kind === "loading" || (note && value.tools && !value.preview);
  $("spinner").hidden = !loading;
  $("cancelHint").hidden = !loading;
  $("widths").hidden = loading;
  $("content").classList.toggle("loading", loading);
  $("restart").hidden = !(failed && value.fix === "screen");
  fit();
}

// 번역이 도착하는 대로 보여준다. 다 오면 render 가 결과로 바꾼다.
function showPartial(text) {
  if (panel.kind !== "loading") return;
  $("translation").textContent = text;
  $("spinner").hidden = true;
  $("content").classList.remove("loading");
  $("content").setAttribute("aria-busy", "true"); // 조각마다 읽어 주지 않게
}

// 실패하면 쓸 수 있는 다른 엔진을 바로 고르게 한다.
async function showOthers(shown) {
  $("others").hidden = true;
  $("others").replaceChildren();
  const { kind, value } = shown;
  if (kind !== "failure" || !value.engine) return;
  const engines = ((await invoke("get_engines")) ?? []).filter((id) => id !== value.engine);
  if (panel !== shown || !engines.length) return;
  $("others").replaceChildren(
    ...engines.map((engine) => button(t("withEngine").replace("{engine}", ENGINES[engine] ?? "Apple"), () => invoke("retry", { engine }))),
  );
  $("others").firstChild.dataset.shortcut = "KeyE";
  $("others").hidden = false;
  labelKeys();
  fit();
}

// 번역문을 정해진 형식으로 다듬는다. 글을 어디로 보내는지 메뉴 이름에 적는다.
const styleName = (style) => (STYLES.includes(style) ? t(`style_${style}`) : style.replace("custom:", ""));

function showRefined(text) {
  $("refined").textContent = text;
  $("refined").hidden = !text;
}

async function showRefine(shown) {
  $("refine").hidden = true;
  $("styleButtons").hidden = true;
  $("styleButtons").replaceChildren();
  if (shown.kind !== "success") return;
  const { engine, custom } = await invoke("get_refine");
  if (panel !== shown) return;
  if (shown.value.draft) return showStyleButtons(shown, engine, custom);
  const place = engine && (engine === "apple" || engine !== shown.value.engine) ? ` · ${ENGINES[engine] ?? t("onDevice")}` : "";
  const title = new Option(`${t("refine")}${place}`, "", true, true);
  title.disabled = true;
  const options = STYLES.map((id) => new Option(t(`style_${id}`), id));
  if (custom.length) {
    const group = document.createElement("optgroup");
    group.label = t("myStyles");
    group.append(...custom.map((name) => new Option(name, `custom:${name}`)));
    options.push(group);
  }
  $("refine").replaceChildren(title, ...options);
  $("refine").disabled = false;
  $("refine").hidden = false;
  fit();
}

// 선택한 글을 바로 다듬을 때는 형식을 버튼으로 펼친다. 글은 버튼을 누를 때 보낸다.
function showStyleButtons(shown, engine, custom) {
  const styles = [...STYLES, ...custom.map((name) => `custom:${name}`)];
  $("styleButtons").replaceChildren(
    ...styles.map((style, index) => {
      const element = button(styleName(style), () => refineWith(style));
      if (index < 9) element.dataset.shortcut = `Digit${index + 1}`;
      element.setAttribute("aria-pressed", String(style === shown.value.refined?.style));
      return element;
    }),
  );
  $("styleButtons").hidden = false;
  if (!shown.value.refined) showRefined(engine ? t(engine === "apple" ? "refineHere" : "refineWhere").replace("{engine}", ENGINES[engine]) : t("refineNoAi"));
  labelKeys();
  fit();
}

async function refineWith(style) {
  const shown = panel;
  const controls = [$("refine"), ...$("styleButtons").children];
  const before = $("refined").textContent;
  for (const control of controls) control.disabled = true;
  stopSpeech();
  showRefined(t("refining").replace("{style}", styleName(style)));
  $("content").classList.add("refining");
  let problem = "";
  try {
    await invoke("refine", { style });
  } catch (error) {
    problem = String(error);
  }
  if (panel !== shown) return; // 다듬은 글이나 다른 결과가 떴다
  $("content").classList.remove("refining");
  showRefined(problem || before);
  for (const control of controls) control.disabled = false;
}

$("refine").addEventListener("change", ({ target }) => {
  const style = target.value;
  target.value = "";
  refineWith(style);
});

// 최근 번역 사이를 오간다. 실패했을 때는 마지막 번역으로 돌아간다.
async function showHistory(shown) {
  $("history").hidden = true;
  $("previousResult").hidden = true;
  const { kind } = shown;
  if (kind !== "success" && kind !== "failure") return;
  const { at, count } = await invoke("get_history");
  if (panel !== shown) return;
  $("previousResult").hidden = kind !== "failure" || !count;
  $("history").hidden = kind !== "success" || count < 2;
  $("place").textContent = `${at} / ${count}`;
  $("older").disabled = at <= 1;
  $("newer").disabled = at >= count;
  fit();
}

// 쓸 수 있는 엔진이 둘 이상이면 이름 대신 고를 수 있게 한다.
async function showEngines(current) {
  const shown = panel;
  $("engine").hidden = true;
  $("engineName").hidden = false;
  $("tone").hidden = true;
  const engines = (await invoke("get_engines")) ?? [];
  if (panel !== shown) return;
  showTones($("tone"), current, engines);
  if (engines.length < 2) return fit();
  if (!engines.includes(current)) engines.unshift(current);
  $("engine").replaceChildren(...engines.map((id) => new Option(ENGINES[id] ?? "Apple", id)));
  $("engine").value = current;
  $("engine").title = current === "apple" ? t("appleEngine") : "";
  $("engine").hidden = false;
  $("engineName").hidden = true;
  fit();
}

// Apple 번역은 말투를 지원하지 않는다. 고르면 AI 로 보내 다시 번역하므로 어디로 보내는지 적는다.
function showTones(select, current, engines) {
  const ai = current === "apple" ? engines.find((id) => id !== "apple") : null;
  select.hidden = current === "apple" && !ai;
  for (const option of select.options) {
    const name = t(option.dataset.i18n);
    option.textContent = ai && option.value !== "default" ? `${name} · ${ENGINES[ai]}` : name;
  }
  select.dataset.engine = ai ?? "";
}

function button(label, action) {
  const element = document.createElement("button");
  element.type = "button";
  element.textContent = label;
  element.addEventListener("click", () => action(element));
  return element;
}

function line(tag, className, text) {
  const element = document.createElement(tag);
  element.className = className;
  element.textContent = text;
  return element;
}

// 방금 읽은 글·표와 담기 목록에 쓰는 버튼
let copied = null;

async function showCopied(shown) {
  copied = null;
  for (const id of ["items", "addMore", "saveCsv", "saveExcel", "clearBasket"]) $(id).hidden = true;
  const { kind, value } = shown;
  if (kind !== "note" || !value.tools || !value.preview || (value.page && !value.page.table)) return;
  const found = await invoke("get_copied");
  if (panel !== shown || !found) return;
  copied = found;
  const basket = found.items.length > 0;
  $("addMore").hidden = !found.room;
  $("saveCsv").hidden = !found.table;
  $("saveExcel").hidden = !found.table;
  $("clearBasket").hidden = !basket;
  $("copyNote").textContent = t(basket ? "copyAll" : "copy");
  $("items").hidden = !basket;
  $("items").replaceChildren(
    ...found.items.map((text, index) => {
      const item = document.createElement("li");
      const up = button("↑", () => invoke("edit_basket", { index, up: true }));
      up.disabled = index === 0;
      up.title = t("moveUp");
      const remove = button("✕", () => invoke("edit_basket", { index, up: false }));
      remove.title = t("delete");
      item.append(line("span", "item-text", `${index + 1}. ${text}`), up, remove);
      return item;
    }),
  );
  fit();
}

// QR·바코드. 주소는 도메인을 크게 보여주고 누를 때만 연다.
async function showCodes(shown) {
  $("codes").hidden = true;
  $("codes").replaceChildren();
  if (shown.kind === "loading") return;
  const found = (await invoke("get_codes")) ?? [];
  if (panel !== shown || !found.length) return;
  const copyButton = (label, args) =>
    button(label, async (element) => {
      await invoke("copy_code", args);
      element.textContent = t("copied");
    });
  const rows = found.map((code, index) => {
    const item = document.createElement("li");
    item.append(line("small", "", code.kind));
    if (code.domain) item.append(line("strong", "domain", code.domain));
    item.append(line("div", "code-text", code.text));
    const actions = line("div", "code-actions", "");
    actions.append(copyButton(t("copy"), { index, password: false }));
    if (code.secret) actions.append(copyButton(t("copyPassword"), { index, password: true }));
    if (code.domain) actions.append(button(t("openLink"), () => invoke("open_code", { index })));
    item.append(actions);
    return item;
  });
  if (found.length > 1) {
    const all = document.createElement("li");
    all.className = "all";
    all.append(copyButton(t("copyAll"), { index: null, password: false }));
    rows.push(all);
  }
  $("codes").replaceChildren(...rows);
  $("codes").hidden = false;
  fit();
}

async function save(excel) {
  const shown = panel;
  try {
    const name = await invoke("save_table", { excel });
    if (name && panel === shown) $("translation").textContent = `${t("saved")}: ${name}`;
  } catch (error) {
    if (panel === shown) $("translation").textContent = `${t("saveFailed")}: ${error}`;
  }
  fit();
}

function showDisclosure() {
  const open = showOriginal && !$("toggleOriginal").hidden;
  $("original").hidden = !open;
  $("toggleOriginal").setAttribute("aria-expanded", String(open));
  $("toggleOriginal").textContent = `${open ? "▾" : "▸"} ${t("original")}`;
}

// 단축키는 창이 선택돼 있을 때만 동작한다. 버튼에는 data-shortcut 을 적고 화면 표시는 CSS 가 붙인다.
let mac = true;
function labelKeys() {
  for (const button of document.querySelectorAll("[data-shortcut]")) button.dataset.key = keyLabel(button.dataset.shortcut, mac);
}

// 버튼이 없는 단축키는 창 아래에 모아 보여준다.
function showKeys() {
  const list = [["Esc", t("keyClose")]];
  if (panel.kind === "success" || (panel.kind === "note" && panel.value.preview)) list.push([mac ? "↩" : "Enter", t("copy")]);
  if (!$("bar").hidden) {
    if (!$("engine").hidden) list.push([keyLabel("KeyE", mac), t("engine")]);
    if (!$("target").hidden) list.push([keyLabel("KeyL", mac), t("language")]);
    if (!$("refine").hidden) list.push([keyLabel("Digit3", mac), t("refine")]);
  }
  const guide = button("", toggleGuide);
  guide.className = "plain";
  guide.setAttribute("aria-expanded", String(!$("guide").hidden));
  guide.append(line("kbd", "", keyLabel("Slash", mac)), ` ${t("keyGuide")}`);
  $("keys").replaceChildren(
    ...list.map(([key, name]) => {
      const entry = document.createElement("span");
      entry.append(line("kbd", "", key), ` ${name}`);
      return entry;
    }),
    guide,
  );
  // 읽는 중에는 "Esc로 닫기" 안내가 따로 있다.
  $("keys").hidden = !$("cancelHint").hidden;
}

// 전체 단축키 안내를 결과 아래에 펼친다.
function toggleGuide() {
  const open = $("guide").hidden;
  $("guide").hidden = !open;
  if (open) $("guide").replaceChildren(line("small", "", t("guideNote")), ...guideNodes(mac));
  fit();
  if (open) $("guide").scrollIntoView({ block: "nearest" });
}

function pressShortcut(e) {
  if (!(mac ? e.metaKey : e.ctrlKey) || e.altKey) return false;
  if (e.code === "Slash") {
    toggleGuide();
    return true;
  }
  const step = { Equal: 1, NumpadAdd: 1, Minus: -1, NumpadSubtract: -1 }[e.code];
  if (step) {
    stepWidth(step);
    return true;
  }
  if (e.code === "Digit0" || e.code === "Numpad0") {
    setWidth("normal");
    return true;
  }
  if (e.code === "KeyE" && !e.shiftKey && !$("bar").hidden && !$("engine").hidden) {
    const select = $("engine");
    select.selectedIndex = (select.selectedIndex + 1) % select.options.length;
    select.dispatchEvent(new Event("change"));
    return true;
  }
  if (e.code === "KeyL" && !e.shiftKey && !$("bar").hidden && !$("target").hidden) {
    $("target").focus();
    return true;
  }
  if (e.code === "Digit3" && !e.shiftKey && !$("tools").hidden && !$("refine").hidden) {
    $("refine").focus();
    return true;
  }
  const code = e.code === "NumpadEnter" ? "Enter" : e.code;
  const spec = e.shiftKey ? `shift+${code}` : code;
  if (spec === "KeyC") return false; // 드래그해 둔 글은 그대로 복사되게 따로 처리한다
  const button = [...document.querySelectorAll(`[data-shortcut="${spec}"]`)].find((b) => b.offsetParent && !b.disabled);
  button?.click();
  return Boolean(button);
}

// 창 폭. 기본은 글의 양에 맞추고, 나머지는 고른 폭으로 고정한다. 다음에도 그대로 쓴다.
const WIDTHS = { normal: 0, wide: 800, extra: 1080 };
const WIDTH_NAMES = Object.keys(WIDTHS);
let widthName = localStorage.getItem("windowWidth");
if (!WIDTH_NAMES.includes(widthName)) widthName = "normal";

function showWidths() {
  for (const button of $("widths").children) {
    const { width } = button.dataset;
    const key = { normal: "Digit0", wide: "Equal", extra: "Equal" }[width];
    const label = `${t("windowWidth")}: ${t(`width_${width}`)}`;
    button.setAttribute("aria-pressed", String(width === widthName));
    button.setAttribute("aria-label", label);
    button.title = `${label} (${keyLabel(key, mac)})`;
  }
}

function setWidth(name) {
  widthName = name;
  localStorage.setItem("windowWidth", name);
  showWidths();
  fit();
}

function stepWidth(step) {
  const at = WIDTH_NAMES.indexOf(widthName) + step;
  setWidth(WIDTH_NAMES[Math.max(0, Math.min(WIDTH_NAMES.length - 1, at))]);
}
for (const button of $("widths").children) button.addEventListener("click", () => setWidth(button.dataset.width));

// 줄을 바꾸지 않는 글의 가장 긴 줄. 창 폭과 상관없는 값이라야 창이 넓어졌다 좁아졌다 하지 않는다.
function textWidth(element) {
  const range = document.createRange();
  range.selectNodeContents(element);
  return range.getBoundingClientRect().width;
}

// 글이 많을수록 넓게, 높이는 내용에 맞춘다. 아래 칸은 따로 스크롤된다.
function fit() {
  showKeys();
  const length = $("translation").textContent.length + $("preview").textContent.length;
  const extra = $("extra").hidden ? 0 : $("extraBody").textContent.length;
  const wideTable = !$("preview").hidden && !$("preview").classList.contains("prose") && textWidth($("preview")) > 420 - 32;
  const most = Math.max(length, extra);
  const crowded = !$("bar").hidden && (!$("tone").hidden || !$("styleButtons").hidden); // 말투나 형식 버튼이 들어가게
  const width = WIDTHS[widthName] || (wideTable || most > 1200 ? 640 : most > 400 || crowded ? 520 : 420);

  const foot = $("bar").hidden ? $("actions") : $("bar");
  const tools = $("tools").hidden ? 0 : $("tools").offsetHeight + 10;
  const below = $("extra").hidden ? 0 : Math.max(160, $("extraBody").offsetHeight + 52 + $("todoActions").offsetHeight) + 10;
  // 글 칸은 최소 높이(56px)보다 줄지 않는다.
  resize(width, Math.max(56, $("content").offsetHeight) + below + tools + foot.offsetHeight + 58 + ($("foot").offsetHeight ? $("foot").offsetHeight + 10 : 0));
}

// macOS 는 요청한 높이에 타이틀 바를 포함하기도 한다. 실제 화면 높이를 재서 모자란 만큼 더한다.
let chrome = 0;
let resizeRun = 0;

async function resize(width, height) {
  const run = ++resizeRun;
  const wanted = Math.max(180, height);
  await invoke("fit_window", { width, height: wanted + chrome });
  await new Promise((done) => setTimeout(done, 150));
  // 화면 높이 제한에 걸릴 만큼 큰 창은 재지 않는다.
  if (run !== resizeRun || wanted > screen.availHeight * 0.7) return;
  const short = wanted - innerHeight;
  if (short > 1 && chrome + short <= 60) {
    chrome += short;
    await invoke("fit_window", { width, height: wanted + chrome });
  }
}

// 요약·할 일은 같은 창의 결과 아래에 펼친다.
let extraRun = 0;

function resetExtra() {
  extraRun += 1;
  $("extra").hidden = true;
  for (const id of ["translateNote", "summarize", "findTasks"]) $(id).disabled = false;
}

// 요약·할 일을 맡길 AI 를 바꾼다. 지금 것이 실패했을 때도 다른 것을 고를 수 있다.
let lastTask = null;

async function showTaskEngines(run, current) {
  const engines = (await invoke("get_task_engines")) ?? [];
  if (run !== extraRun) return;
  const select = $("extraEngine");
  select.replaceChildren(...engines.map((id) => new Option(ENGINES[id] ?? t("onDevice"), id)));
  if (!engines.includes(current)) {
    select.prepend(new Option(t("chooseEngine"), "", true, true));
    select.firstChild.disabled = true;
  } else {
    select.value = current;
  }
  select.hidden = select.options.length < 2;
}

// 할 일: 고른 것만 복사하거나 저장한다. 번호는 Rust 가 가진 목록의 순서다.
const pickedTodos = () => [...$("todos").querySelectorAll("input:checked")].map((box) => Number(box.value));

function showTodos(todos) {
  $("todos").replaceChildren(
    ...todos.map((todo, index) => {
      const item = document.createElement("li");
      const label = document.createElement("label");
      const box = Object.assign(document.createElement("input"), { type: "checkbox", value: index, checked: true });
      box.dataset.due = todo.due ? "1" : "";
      const body = document.createElement("div");
      body.append(line("div", "todo-task", todo.task));
      const notes = [todo.due?.replace("T", " "), todo.when, todo.owner].filter(Boolean).join(" · ");
      if (notes) body.append(line("div", "todo-notes", notes));
      if (todo.quote) body.append(line("small", "", `“${todo.quote}”`));
      label.append(box, body);
      item.append(label);
      return item;
    }),
  );
  $("todos").hidden = !todos.length;
  $("extraText").hidden = todos.length > 0 && !$("extraText").textContent;
  $("todoActions").hidden = !todos.length;
  countTodos();
}

function countTodos() {
  const picked = pickedTodos().length;
  $("extraCopy").disabled = !picked;
  $("extraCopy").textContent = t("copy");
  $("todoTable").disabled = !picked;
  $("todoTable").textContent = t("copyTable");
  $("todoCalendar").disabled = !$("todos").querySelector('input[data-due="1"]:checked');
  $("todoCalendar").title = $("todoCalendar").disabled ? t("noDue") : "";
  $("todoCalendar").textContent = t("saveCalendar");
}
$("todos").addEventListener("change", countTodos);
$("todoTable").addEventListener("click", async () => {
  await invoke("copy_todos", { picked: pickedTodos(), table: true });
  $("todoTable").textContent = t("copied");
});
$("todoCalendar").addEventListener("click", async () => {
  const run = extraRun;
  try {
    const name = await invoke("save_calendar", { picked: pickedTodos() });
    if (name && run === extraRun) $("todoCalendar").textContent = t("saved");
  } catch (error) {
    if (run === extraRun) $("extraTitle").textContent = `${t("saveFailed")}: ${error}`;
  }
});

// 소리 내어 읽기. 기기에 설치된 음성만 쓴다.
const canSpeak = "speechSynthesis" in window;
const SPEECH = { Korean: "ko-KR", English: "en-US", Vietnamese: "vi-VN", Japanese: "ja-JP", "Simplified Chinese": "zh-CN" };
const GOOD_VOICES = ["Yuna", "Samantha", "Linh", "Kyoko", "Tingting"]; // macOS 목록의 앞에는 효과음 같은 음성도 있다
let speaking = null;
let extraLanguage = "";

function voiceFor(language) {
  const code = SPEECH[language];
  if (!code) return null;
  const voices = speechSynthesis.getVoices().filter((v) => v.localService);
  const same = voices.filter((v) => v.lang.replace("_", "-") === code);
  const near = voices.filter((v) => v.lang.slice(0, 2) === code.slice(0, 2));
  return same.find((v) => GOOD_VOICES.includes(v.name)) ?? same[0] ?? near[0];
}

function stopSpeech() {
  speaking = null;
  if (canSpeak) speechSynthesis.cancel();
  $("speak").textContent = t("speak");
  $("extraSpeak").textContent = t("speak");
}

function speak(element, text, language) {
  const again = speaking === element;
  stopSpeech();
  if (again) return; // 한 번 더 누르면 멈춘다
  const voice = voiceFor(language);
  if (!voice) {
    element.textContent = t("noVoice");
    return fit();
  }
  speaking = element;
  element.textContent = t("stop");
  // 줄마다 나눠 읽어 문단 사이를 쉬게 한다.
  const parts = text.split("\n").filter((part) => part.trim());
  parts.forEach((part, index) => {
    const speech = new SpeechSynthesisUtterance(part);
    speech.voice = voice;
    speech.lang = voice.lang;
    if (index === parts.length - 1) speech.onend = () => speaking === element && speech === lastSpeech && stopSpeech();
    speech.onerror = () => speech === lastSpeech && stopSpeech();
    lastSpeech = speech;
    speechSynthesis.speak(speech);
  });
}
let lastSpeech = null; // 멈춘 뒤 늦게 온 신호와 구분한다
if (canSpeak) speechSynthesis.getVoices(); // 목록은 처음 물어본 뒤에 채워진다
$("speak").addEventListener("click", () => speak($("speak"), panel.value.translation, panel.value.target));
$("extraSpeak").addEventListener("click", () => speak($("extraSpeak"), $("extraText").textContent, extraLanguage));

const TITLES = { summary: "summarize", tasks: "findTasks", translate: "translate" };
const BELOW = ["translateNote", "summarize", "findTasks"];

async function runTask(kind, { tone = null, engine = null } = {}) {
  const run = ++extraRun;
  const title = t(TITLES[kind]);
  lastTask = kind;
  stopSpeech();
  showTodos([]);
  $("extraText").hidden = false;
  $("extraEngine").hidden = true;
  $("extraSpeak").hidden = true;
  $("extra").hidden = false;
  $("extraTitle").textContent = title;
  $("extraText").textContent = t("working");
  $("extraCopy").hidden = true;
  $("extraTone").hidden = true;
  for (const id of BELOW) $(id).disabled = true;
  fit();
  try {
    const result = await invoke("run_task", { task: kind === "translate" ? null : kind, tone, engine });
    const engines = result.tone ? await invoke("get_engines") : [];
    if (run !== extraRun) return;
    if (result.tone) {
      showTones($("extraTone"), result.engine, engines);
      $("extraTone").value = result.tone;
      $("extraTone").dataset.current = result.engine;
    }
    const local = kind === "translate" ? "Apple" : t("onDevice");
    $("extraTitle").textContent = `${title} · ${ENGINES[result.engine] ?? local}`;
    const text = result.todos && !result.todos.length ? t("noTodos") : result.text;
    $("extraText").textContent = [text, result.truncated && t("truncated")].filter(Boolean).join("\n");
    if (result.todos) showTodos(result.todos);
    $("extraCopy").hidden = Boolean(result.todos && !result.todos.length);
    if (!result.todos) $("extraCopy").disabled = false;
    $("extraCopy").textContent = t("copy");
    extraLanguage = result.target;
    $("extraSpeak").hidden = !canSpeak || Boolean(result.todos);
    if (kind !== "translate") showTaskEngines(run, result.engine).then(fit);
  } catch (error) {
    if (run !== extraRun) return;
    $("extra").hidden = !error;
    $("extraText").textContent = String(error);
    if (error && kind !== "translate") showTaskEngines(run, null).then(fit);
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
$("extraTone").append(...[...$("tone").options].map((option) => option.cloneNode(true)));
$("extraTone").addEventListener("change", ({ target }) =>
  runTask("translate", { tone: target.value, engine: target.dataset.engine || target.dataset.current }),
);
$("translateNote").addEventListener("click", () => runTask("translate"));
$("copyNote").addEventListener("click", copy);
$("addMore").addEventListener("click", () => invoke("add_more"));
$("saveCsv").addEventListener("click", () => save(false));
$("saveExcel").addEventListener("click", () => save(true));
$("clearBasket").addEventListener("click", () => invoke("clear_basket"));
$("extraEngine").addEventListener("change", ({ target }) => runTask(lastTask, { engine: target.value }));
$("extraCopy").addEventListener("click", async () => {
  if (!$("todos").hidden) await invoke("copy_todos", { picked: pickedTodos(), table: false });
  else await navigator.clipboard.writeText($("extraText").textContent);
  $("extraCopy").textContent = t("copied");
});

async function copy() {
  if (panel.kind === "success") {
    await navigator.clipboard.writeText($("translation").textContent);
    $("copy").textContent = t("copied");
  } else if (panel.kind === "note" && panel.value.preview) {
    // 표는 칸이 나뉘게 앱에서 HTML 과 함께 넣는다.
    if (!copied || !(await invoke("copy_copied"))) await navigator.clipboard.writeText($("preview").textContent);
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
$("tone").addEventListener("change", (e) => invoke("retry", { tone: e.target.value, engine: e.target.dataset.engine || null }));
$("useImage").addEventListener("click", () => invoke("retry", { image: true }));
$("sendImage").addEventListener("click", () => invoke("retry", { image: true }));
$("older").addEventListener("click", () => invoke("history_step", { step: -1 }));
$("newer").addEventListener("click", () => invoke("history_step", { step: 1 }));
$("previousResult").addEventListener("click", () => invoke("history_step", { step: 0 }));
$("retry").addEventListener("click", () => invoke("retry"));
$("restart").addEventListener("click", () => invoke("restart_app"));
document.addEventListener("keydown", (e) => {
  const mod = e.metaKey || e.ctrlKey;
  if (e.key === "Escape" || (mod && e.code === "KeyW")) {
    e.preventDefault();
    stopSpeech();
    invoke("close_panel");
  } else if (pressShortcut(e)) {
    e.preventDefault();
  } else if (mod && !e.shiftKey && e.code === "KeyC" && !String(getSelection())) {
    e.preventDefault();
    copy(); // 드래그해 둔 글이 없으면 번역 전체
  } else if (e.key === "Enter" && !mod && e.target === document.body) {
    copy();
  }
});

// ⌘(Windows 는 Ctrl)를 누르고 있으면 버튼의 단축키를 진하게 보여준다.
const holding = (on) => document.body.classList.toggle("holding", on);
addEventListener("keydown", (e) => e.key === (mac ? "Meta" : "Control") && holding(true));
addEventListener("keyup", (e) => e.key === (mac ? "Meta" : "Control") && holding(false));
addEventListener("blur", () => holding(false));

function setAppearance({ mac: isMac, language, theme }) {
  mac = isMac;
  labelKeys();
  document.documentElement.classList.toggle("windows", !mac);
  applyTheme(theme);
  applyLanguage(language);
  showWidths();
  render(panel);
}

const resized = new ResizeObserver(fit);
for (const id of ["content", "extraBody", "tools", "bar", "actions", "foot"]) resized.observe($(id));

listen("panel", (e) => render(e.payload));
listen("quiet", stopSpeech);
listen("partial", (e) => showPartial(e.payload));
listen("appearance", (e) => setAppearance(e.payload));
invoke("get_appearance").then(setAppearance).then(() => invoke("get_panel")).then(render);
