// 발음 연습: 낱말을 듣고 따라 말하면 인식한 글과 비교한다. 녹음·인식·기록은 Rust 가 맡는다.
const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const $ = (id) => document.getElementById(id);

// 원어민 음성(Yuna, Samantha)이 말한 것을 인식기가 그대로 적는 것만 두었다. 짝은 비슷한 소리끼리다.
const WORDS = {
  ko: {
    basic: ["안녕하세요", "감사합니다", "회의 자료", "일정 확인", "보고서", "계약서", "고객 지원", "결제 완료", "업데이트", "비밀번호", "읽었습니다", "괜찮아요", "꽃다발", "좋은 아침", "천천히", "확실히", "경제", "외국어", "의견", "팔꿈치"],
    pairs: ["자다", "짜다", "차다", "딸기", "불꽃", "공원", "곰돌이", "산책", "상자", "살", "쌀", "바람", "파랑", "싸움", "거기", "코끼리"],
  },
  en: {
    basic: ["schedule", "meeting", "report", "available", "comfortable", "vegetable", "development", "environment", "particularly", "opportunity", "pronunciation", "restaurant", "temperature", "analysis", "necessary", "important", "February", "Wednesday", "thorough", "language"],
    pairs: ["ship", "light", "right", "fan", "van", "pan", "best", "vest", "think", "three", "tree", "walk", "work", "bad", "bed", "fool", "live", "leave"],
  },
};
const SENTENCES = {
  ko: ["만나서 정말 반갑습니다", "보고서를 금요일까지 보내 주세요", "비밀번호를 다시 확인해 주세요", "약속 시간을 조금 늦출 수 있을까요", "천천히 다시 한번 말씀해 주시겠어요", "오늘 회의는 오후에 시작합니다", "주말에 가족과 함께 공원을 산책했어요", "이 가격에는 부가세가 포함되어 있습니다", "하늘이 맑고 바람이 시원해요", "시장에 가서 과일을 샀어요", "방에 들어가서 빵을 먹었어요", "꼬마가 코끼리 꼬리를 그렸어요"],
  en: ["Could you send me the report by Friday", "I would like to check the schedule again", "Is this seat available", "Can I have the receipt please", "We walk to work every morning", "The meeting has been moved to Friday afternoon", "Please turn right at the next traffic light", "I think this is a really good opportunity", "The weather is particularly nice this Wednesday", "Thank you for your thorough analysis", "The ship is full of sheep", "She sells seashells by the seashore"],
};
/** 연습 녹음은 이만큼에서 스스로 끝낸다 */
const LONGEST = { word: 15000, sentence: 30000 };
/** 녹음이 자리 잡은 뒤에 말하라고 알린다. 앞부분이 조금만 잘려도 아무것도 못 알아듣는다. */
const SETTLE = 400;

let words = [];
let at = 0;
let state = "idle"; // idle, preparing, recording, checking
let timer = null;
let shown = null; // 지금 보여주는 결과
let ui = "ko"; // 화면 언어
const guides = new Map(); // 받은 가이드. 같은 결과를 다시 물어보지 않는다.

const language = () => $("language").value;
const stored = (key, fallback) => {
  try { return JSON.parse(localStorage.getItem(key)) ?? fallback; } catch { return fallback; }
};
const mode = () => $("mode").value;
/** 기록과 직접 입력한 것을 언어·방식별로 나눈다. 단어는 "ko", 문장은 "ko-s" */
const key = () => (mode() === "sentence" ? `${language()}-s` : language());
const mine = () => stored(`practice.mine.${key()}`, []);
const element = (tag, text, className) => Object.assign(document.createElement(tag), { textContent: text, className: className ?? "" });

async function weakWords() {
  return invoke("practice_weak", { language: key() });
}

async function load() {
  let set = $("set").value;
  if (mode() === "sentence" && ["twenty", "pairs"].includes(set)) set = "ten";
  const sentence = mode() === "sentence";
  // 문장 연습에는 20개·헷갈리는 발음 모음이 없다.
  for (const option of $("set").options) option.hidden = option.disabled = sentence && ["twenty", "pairs"].includes(option.value);
  if ($("set").selectedOptions[0].disabled) $("set").value = "ten";
  $("typed").placeholder = t(sentence ? "pTypeSentence" : "pType");
  document.body.classList.toggle("sentence", sentence);
  const lists = sentence ? { basic: SENTENCES[language()] } : WORDS[language()];
  $("add").hidden = set !== "mine"; // 입력창은 직접 입력한 것을 볼 때만
  words = set === "ten" ? lists.basic.slice(0, 10)
    : set === "twenty" ? lists.basic
    : set === "pairs" ? lists.pairs
    : set === "mine" ? mine()
    : (await weakWords()).map((item) => item.word);
  at = 0;
  show();
}

function show(result = null) {
  shown = result;
  const word = words[at];
  $("word").lang = language();
  $("count").textContent = word ? `${at + 1} / ${words.length}` : "";
  $("word").replaceChildren();
  if (!word) {
    $("word").append(element("span", t($("set").value === "weak" ? "pEmptyWeak" : "pEmpty"), "empty"));
  } else if (result) {
    for (const mark of result.marks) $("word").append(element("span", mark.text, mark.ok ? "" : "missed"));
  } else {
    $("word").textContent = word;
  }
  $("result").replaceChildren();
  if (result) {
    const right = result.score === 100;
    $("result").append(
      element("div", `${t("pHeard")}: ${result.heard}`),
      element("strong", right ? t("pRight") : t("pScore").replace("{n}", result.score), right ? "right" : ""));
    if (!right) coach(word, result);
  }
  buttons();
}

/** 빨간 글자가 있는 낱말들 */
function missed(marks) {
  const words = [{ text: "", ok: true }];
  for (const mark of marks) {
    if (mark.text === " ") words.push({ text: "", ok: true });
    else {
      words.at(-1).text += mark.text;
      words.at(-1).ok &&= mark.ok;
    }
  }
  return words.filter((w) => !w.ok).map((w) => w.text);
}

/** 틀린 낱말만 천천히 듣기와 AI 발음 가이드 */
function coach(word, result) {
  const parts = missed(result.marks);
  const row = element("div", "", "buttons");
  const guide = element("div", "", "advice");
  if (parts.length) {
    const again = element("button", t("pListenMissed"));
    again.type = "button";
    again.addEventListener("click", () => invoke("practice_speak", { text: parts.join(". "), voice: $("voice").value, rate: 0.6 }));
    row.append(again);
  }
  const key = JSON.stringify([ui, word, result.heard]);
  const ask = element("button", t("pGuide"));
  ask.type = "button";
  const note = element("small", ""); // 답을 준 AI
  const fill = ({ engine, text }) => {
    ask.hidden = true;
    note.textContent = `AI · ${engine}`;
    guide.textContent = text;
  };
  ask.addEventListener("click", async () => {
    ask.disabled = true;
    guide.textContent = t("pGuideWait");
    try {
      const answer = await invoke("practice_guide", { target: word, heard: result.heard, ui });
      guides.set(key, answer);
      fill(answer);
    } catch (error) {
      ask.disabled = false;
      guide.textContent = String(error);
    }
  });
  row.append(ask);
  if (guides.has(key)) fill(guides.get(key));
  $("result").append(row, note, guide);
}

function buttons() {
  const none = !words[at];
  const busy = state !== "idle";
  $("record").textContent = t({ idle: "pRecord", preparing: "pPreparing", recording: "pFinish", checking: "pChecking" }[state]);
  $("record").disabled = none || state === "checking" || state === "preparing";
  $("listen").disabled = none || busy;
  $("previous").disabled = busy || at === 0;
  $("next").disabled = busy || at >= words.length - 1;
  for (const id of ["language", "mode", "set", "typed", "clear"]) $(id).disabled = busy;
}

function say(text) {
  $("result").replaceChildren(element("div", text));
}

async function history() {
  const items = await weakWords();
  $("weak").replaceChildren(...(items.length ? items.map((item) => {
    const row = element("li", "");
    row.append(element("strong", item.word), element("span", `→ ${item.heard.join(", ")}`), element("small", `${item.right}/${item.tries}`));
    return row;
  }) : [element("li", t("pNone"), "empty")]));
}

async function start() {
  try {
    await invoke("practice_start");
  } catch (error) {
    return say(String(error));
  }
  state = "preparing";
  show();
  say(t("pPreparing"));
  timer = setTimeout(() => {
    state = "recording";
    buttons();
    say(t("pNow"));
    $("result").firstChild.className = "now";
    timer = setTimeout(stop, LONGEST[mode()]);
  }, SETTLE);
}

async function stop() {
  if (state !== "recording") return;
  clearTimeout(timer);
  state = "checking";
  buttons();
  try {
    const result = await invoke("practice_stop", { word: words[at], language: key() });
    state = "idle";
    show(result);
  } catch (error) {
    state = "idle";
    show();
    say(String(error));
  }
  history();
}

function reset() {
  clearTimeout(timer);
  state = "idle";
  show();
}

// 시스템에서 음성을 내려받으면 창을 다시 볼 때 목록에 나타난다. 좋은 음성부터 보여준다.
async function voices() {
  const code = language();
  const found = (await invoke("practice_voices", { language: code }))
    .sort((a, b) => b.quality - a.quality || a.name.localeCompare(b.name));
  if (code !== language()) return; // 그사이 언어를 바꿨다
  $("voice").replaceChildren(...found.map((voice) => new Option(
    `${voice.name.replace(/ \((Premium|Enhanced)\)$/, "")}${code === "en" ? ` (${voice.language})` : ""}${voice.quality > 1 ? ` · ${t(voice.quality > 2 ? "pPremium" : "pEnhanced")}` : ""}`,
    voice.id)));
  const saved = stored(`practice.voice.${code}`, null);
  const best = found.find((voice) => voice.quality > 1) ?? found.find((voice) => ["Yuna", "Samantha"].includes(voice.name)) ?? found[0];
  const chosen = found.find((voice) => voice.id === saved) ?? best;
  if (chosen) $("voice").value = chosen.id;
  soundLabel();
}

/** 접혀 있을 때 고른 음성과 속도를 보여준다 */
function soundLabel() {
  const chosen = (id) => $(id).selectedOptions[0]?.text ?? "";
  $("sound").querySelector("summary").textContent = `${t("pVoice")}: ${chosen("voice")} · ${t("pSpeed")}: ${chosen("speed")}`;
}

const hush = () => invoke("practice_hush");

function speak() {
  invoke("practice_speak", { text: words[at], voice: $("voice").value, rate: Number($("speed").value) });
}

function move(step) {
  if (state !== "idle") return;
  at = Math.min(Math.max(at + step, 0), Math.max(words.length - 1, 0));
  hush();
  show();
}

$("record").addEventListener("click", () => (state === "idle" ? start() : stop()));
$("listen").addEventListener("click", speak);
$("previous").addEventListener("click", () => move(-1));
$("next").addEventListener("click", () => move(1));
$("set").addEventListener("change", load);
$("mode").addEventListener("change", () => {
  localStorage.setItem("practice.mode", JSON.stringify(mode()));
  hush();
  load();
  history();
});
$("language").addEventListener("change", () => {
  localStorage.setItem("practice.language", JSON.stringify(language()));
  hush();
  voices();
  load();
  history();
});
$("voice").addEventListener("change", () => {
  localStorage.setItem(`practice.voice.${language()}`, JSON.stringify($("voice").value));
  soundLabel();
});
$("speed").addEventListener("change", () => {
  localStorage.setItem("practice.speed", JSON.stringify($("speed").value));
  soundLabel();
});
$("add").addEventListener("submit", (event) => {
  event.preventDefault();
  const word = $("typed").value.trim();
  if (!word || state !== "idle") return;
  localStorage.setItem(`practice.mine.${key()}`, JSON.stringify([word, ...mine().filter((w) => w !== word)].slice(0, 100)));
  $("typed").value = "";
  $("set").value = "mine";
  load();
});
$("clear").addEventListener("click", async () => {
  await invoke("practice_clear", { language: key() });
  history();
  if ($("set").value === "weak") load();
});

document.addEventListener("keydown", (event) => {
  if (["INPUT", "SELECT", "SUMMARY", "BUTTON"].includes(event.target.tagName) || event.metaKey || event.ctrlKey) return;
  if (event.code === "Space") { event.preventDefault(); if (!$("record").disabled) $("record").click(); }
  if (event.code === "ArrowLeft") move(-1);
  if (event.code === "ArrowRight") move(1);
  if (event.code === "Escape" && (state === "preparing" || state === "recording")) { invoke("practice_cancel"); reset(); }
});

function setAppearance({ theme, language: code }) {
  ui = code;
  applyTheme(theme);
  applyLanguage(code);
  $("typed").placeholder = t(mode() === "sentence" ? "pTypeSentence" : "pType");
  voices();
  show(shown);
  history();
}

listen("appearance", (e) => setAppearance(e.payload));
listen("practice-reset", reset);
window.addEventListener("focus", voices);
$("language").value = stored("practice.language", "ko");
$("mode").value = stored("practice.mode", "word");
$("speed").value = stored("practice.speed", "1");
invoke("get_appearance").then(setAppearance).then(load);
