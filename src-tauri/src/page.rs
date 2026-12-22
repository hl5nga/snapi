//! 마우스 아래 웹 페이지에서 본문 글만 가져온다. 접근성 권한이 필요하다.
//! 화면 요소를 나무 구조로 읽은 뒤, 본문으로 보이는 영역을 고른다.
//! 이미지, 버튼, 메뉴·사이드바·바닥글 영역은 뺀다.

/// 본문을 고를 때 필요한 만큼만 남긴 화면 요소
#[derive(Debug, Default)]
pub struct Node {
    pub kind: Kind,
    pub children: Vec<Node>,
}

#[derive(Debug, Default, PartialEq)]
pub enum Kind {
    #[default]
    Block,
    Main, // 페이지가 본문·기사라고 표시한 영역
    Inline,
    Link,
    Text(String),
    Skip,
}

/// 안쪽(좁게)에서 바깥(넓게) 순서의 본문 후보. at 이 지금 고른 것.
#[derive(Debug, Clone)]
pub struct Levels {
    pub texts: Vec<String>,
    pub at: usize,
    pub selected: bool, // 선택한 글을 기준으로 골랐다
}

const MAX_CHARS: usize = 60_000;

struct Paragraph {
    text: String,
    linked: usize, // 링크에 속한 글자 수
    path: Vec<usize>,
}

impl Paragraph {
    fn length(&self) -> usize {
        self.text.chars().count()
    }
}

fn paragraphs(node: &Node) -> Vec<Paragraph> {
    fn flush(out: &mut Vec<Paragraph>, current: &mut Paragraph) {
        let text = current.text.split_whitespace().collect::<Vec<_>>().join(" ");
        if !text.is_empty() {
            out.push(Paragraph { text, linked: current.linked, path: current.path.clone() });
        }
        current.text.clear();
        current.linked = 0;
    }
    fn walk(node: &Node, linked: bool, path: &mut Vec<usize>, out: &mut Vec<Paragraph>, current: &mut Paragraph) {
        match &node.kind {
            Kind::Skip => return,
            Kind::Text(text) => {
                if current.text.trim().is_empty() {
                    current.path = path.clone();
                }
                current.text.push_str(text);
                if linked {
                    current.linked += text.trim().chars().count();
                }
            }
            _ => {}
        }
        let block = matches!(node.kind, Kind::Block | Kind::Main);
        if block {
            flush(out, current);
        }
        for (index, child) in node.children.iter().enumerate() {
            path.push(index);
            walk(child, linked || node.kind == Kind::Link, path, out, current);
            path.pop();
        }
        if block {
            flush(out, current);
        }
    }
    let mut out = Vec::new();
    let mut current = Paragraph { text: String::new(), linked: 0, path: Vec::new() };
    walk(node, false, &mut Vec::new(), &mut out, &mut current);
    flush(&mut out, &mut current);
    out
}

/// 본문다운 정도: 링크가 적은 긴 문단의 글자 수
fn score(node: &Node) -> usize {
    paragraphs(node)
        .iter()
        .filter(|p| p.length() >= 30 && p.linked * 2 < p.length())
        .map(Paragraph::length)
        .sum()
}

/// 링크 목록(메뉴, 관련 기사)과 바로 반복되는 줄은 뺀다.
fn lines_of(node: &Node) -> Vec<String> {
    let mut lines: Vec<String> = paragraphs(node)
        .into_iter()
        .filter(|p| p.linked * 5 <= p.length() * 4)
        .map(|p| p.text)
        .collect();
    lines.dedup();
    lines
}

fn join(lines: &[String]) -> String {
    lines.join("\n\n").chars().take(MAX_CHARS).collect()
}

fn text_of(node: &Node) -> String {
    join(&lines_of(node))
}

/// 공백 차이는 무시하고 비교한다.
fn squeeze(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

/// 선택한 글이 시작하는 곳
struct Selected {
    start: Vec<usize>, // 시작 문단의 위치
    first: String,     // 선택의 앞부분
}

const KEY: usize = 30;

fn find_selection(root: &Node, path: &[usize], selection: &str) -> Option<Selected> {
    let wanted: Vec<char> = squeeze(selection).chars().collect();
    if wanted.len() < 2 {
        return None;
    }
    let first: String = wanted.iter().take(KEY).collect();

    let all = paragraphs(root);
    let mut joined = String::new();
    let starts: Vec<usize> = all
        .iter()
        .map(|p| {
            let at = joined.len();
            joined.push_str(&squeeze(&p.text));
            at
        })
        .collect();
    let index_of = |byte: usize| starts.partition_point(|&s| s <= byte).saturating_sub(1);
    // 같은 글이 여러 번 나오면 마우스에 가까운 것을 고른다.
    let near = |p: &Paragraph| p.path.iter().zip(path).take_while(|(a, b)| a == b).count();
    let (_, start) = joined
        .match_indices(&first)
        .map(|(byte, _)| (byte, index_of(byte)))
        .max_by_key(|&(byte, i)| (near(&all[i]), std::cmp::Reverse(byte)))?;
    Some(Selected { start: all[start].path.clone(), first })
}

/// 이 줄에 key 의 앞부분(또는 key 전체)이 걸쳐 있는지
fn holds(line: &str, key: &str) -> bool {
    let line = squeeze(line);
    let head: String = key.chars().take(6).collect();
    line.contains(&head) || key.starts_with(&line)
}

/// 본문 뒤에 이어지는 구간의 제목
const AFTER_ARTICLE: [&str; 16] = [
    "관련기사", "댓글", "많이본", "추천기사", "저작권자", "무단전재", "Related", "Comments",
    "Readmore", "Mostread", "Youmayalsolike", "Tinliênquan", "Bàiviếtliênquan", "Bìnhluận",
    "Xemthêm", "Đọcthêm",
];

fn ends_article(line: &str) -> bool {
    let line = squeeze(line).trim_start_matches(['[', '<', '©', 'ⓒ', '■', '▶']).to_string();
    line.chars().count() < 60 && AFTER_ARTICLE.iter().any(|m| line.starts_with(m))
}

/// 시작 문단부터 본문이 끝나는 곳까지
fn from_start(mut lines: Vec<String>, first: &str) -> Vec<String> {
    let Some(start) = lines.iter().position(|l| holds(l, first)) else {
        return Vec::new();
    };
    lines.drain(..start);
    let mut length = 0;
    let end = lines.iter().position(|l| {
        let stop = length >= 200 && ends_article(l);
        length += l.chars().count();
        stop
    });
    lines.truncate(end.unwrap_or(lines.len()));
    lines
}

/// path 는 root 에서 마우스 아래 요소까지의 자식 번호. 찾지 못했으면 비어 있다.
/// 선택한 글이 페이지에 있으면 거기서부터 본문 끝까지 가져온다.
pub fn pick(root: &Node, path: &[usize], selection: Option<&str>) -> Option<Levels> {
    let selected = selection.and_then(|s| find_selection(root, path, s));
    let path = selected.as_ref().map_or(path, |s| &s.start);

    let mut chain = vec![root];
    for &index in path {
        let Some(child) = chain.last().and_then(|n| n.children.get(index)) else {
            break;
        };
        chain.push(child);
    }
    chain.reverse(); // 안쪽부터

    let marked = chain.iter().position(|n| n.kind == Kind::Main && score(n) >= 200);
    let target = marked.unwrap_or_else(|| {
        let whole = score(root);
        chain
            .iter()
            .position(|n| whole > 0 && score(n) * 10 >= whole * 7)
            .unwrap_or(chain.len() - 1)
    });

    let mut texts: Vec<String> = Vec::new();
    let mut at = 0;
    for (i, node) in chain.iter().enumerate() {
        // 선택이 있으면 본문 영역보다 좁은 단계는 두지 않는다.
        if selected.is_some() && i < target {
            continue;
        }
        let text = match &selected {
            Some(s) => join(&from_start(lines_of(node), &s.first)),
            None => text_of(node),
        };
        if !text.is_empty() && texts.last() != Some(&text) {
            texts.push(text);
        }
        if i == target {
            at = texts.len().saturating_sub(1);
        }
    }
    (!texts.is_empty()).then_some(Levels { texts, at, selected: selected.is_some() })
}

#[cfg(target_os = "macos")]
pub use mac::{mouse, read};

#[cfg(not(target_os = "macos"))]
pub fn mouse() -> Option<(f64, f64)> {
    None
}

#[cfg(not(target_os = "macos"))]
pub fn read(_: (f64, f64), _: Option<&str>) -> Option<Levels> {
    None
}

#[cfg(target_os = "macos")]
mod mac {
    use super::{pick, Kind, Levels, Node};
    use core_foundation::{
        array::CFArray,
        base::{CFType, CFTypeRef, TCFType},
        boolean::CFBoolean,
        string::{CFString, CFStringRef},
    };
    use core_graphics::{
        event::CGEvent,
        event_source::{CGEventSource, CGEventSourceStateID},
    };
    use std::{
        thread::sleep,
        time::{Duration, Instant},
    };

    #[link(name = "ApplicationServices", kind = "framework")]
    extern "C" {
        fn AXUIElementCreateSystemWide() -> CFTypeRef;
        fn AXUIElementCreateApplication(pid: i32) -> CFTypeRef;
        fn AXUIElementCopyElementAtPosition(app: CFTypeRef, x: f32, y: f32, element: *mut CFTypeRef) -> i32;
        fn AXUIElementCopyAttributeValue(element: CFTypeRef, attribute: CFStringRef, value: *mut CFTypeRef) -> i32;
        fn AXUIElementSetAttributeValue(element: CFTypeRef, attribute: CFStringRef, value: CFTypeRef) -> i32;
        fn AXUIElementSetMessagingTimeout(element: CFTypeRef, seconds: f32) -> i32;
        fn AXUIElementGetPid(element: CFTypeRef, pid: *mut i32) -> i32;
    }

    /// 화면 왼쪽 위가 원점인 마우스 위치
    pub fn mouse() -> Option<(f64, f64)> {
        let source = CGEventSource::new(CGEventSourceStateID::CombinedSessionState).ok()?;
        let point = CGEvent::new(source).ok()?.location();
        Some((point.x, point.y))
    }

    fn owned(value: CFTypeRef) -> Option<CFType> {
        (!value.is_null()).then(|| unsafe { CFType::wrap_under_create_rule(value) })
    }

    fn attribute(element: &CFType, name: &str) -> Option<CFType> {
        let name = CFString::new(name);
        let mut value: CFTypeRef = std::ptr::null();
        let error = unsafe {
            AXUIElementCopyAttributeValue(element.as_CFTypeRef(), name.as_concrete_TypeRef(), &mut value)
        };
        if error == 0 { owned(value) } else { None }
    }

    fn string(element: &CFType, name: &str) -> String {
        attribute(element, name)
            .and_then(|v| v.downcast::<CFString>())
            .map(|s| s.to_string())
            .unwrap_or_default()
    }

    fn children(element: &CFType) -> Vec<CFType> {
        let Some(array) = attribute(element, "AXChildren").and_then(|v| v.downcast::<CFArray>()) else {
            return Vec::new();
        };
        array
            .iter()
            .map(|item| unsafe { CFType::wrap_under_get_rule(*item as CFTypeRef) })
            .collect()
    }

    fn element_at(point: (f64, f64)) -> Option<CFType> {
        let system = owned(unsafe { AXUIElementCreateSystemWide() })?;
        unsafe { AXUIElementSetMessagingTimeout(system.as_CFTypeRef(), 1.0) };
        let mut element: CFTypeRef = std::ptr::null();
        let error = unsafe {
            AXUIElementCopyElementAtPosition(system.as_CFTypeRef(), point.0 as f32, point.1 as f32, &mut element)
        };
        if error == 0 { owned(element) } else { None }
    }

    /// 요소를 감싼 웹 영역. 웹이 아니면 창 바로 아래 요소.
    fn page_of(element: &CFType) -> CFType {
        let mut current = element.clone();
        for _ in 0..100 {
            if string(&current, "AXRole") == "AXWebArea" {
                break;
            }
            match attribute(&current, "AXParent") {
                Some(parent) if !matches!(string(&parent, "AXRole").as_str(), "AXWindow" | "AXApplication") => {
                    current = parent
                }
                _ => break,
            }
        }
        current
    }

    fn kind(element: &CFType) -> Kind {
        let subrole = string(element, "AXSubrole");
        match subrole.as_str() {
            "AXLandmarkNavigation" | "AXLandmarkComplementary" | "AXLandmarkBanner"
            | "AXLandmarkContentInfo" | "AXLandmarkSearch" => return Kind::Skip,
            "AXLandmarkMain" | "AXDocumentArticle" => return Kind::Main,
            s if s.ends_with("StyleGroup") => return Kind::Inline,
            _ => {}
        }
        match string(element, "AXRole").as_str() {
            "AXStaticText" => Kind::Text(string(element, "AXValue")),
            "AXLink" => Kind::Link,
            "AXImage" | "AXButton" | "AXPopUpButton" | "AXTextField" | "AXTextArea" | "AXComboBox"
            | "AXCheckBox" | "AXRadioButton" | "AXMenu" | "AXMenuBar" | "AXToolbar" | "AXTabGroup"
            | "AXSlider" => Kind::Skip,
            _ => Kind::Block,
        }
    }

    struct Walk<'a> {
        hit: &'a CFType,
        path: Vec<usize>,
        found: Vec<usize>,
        left: usize, // 남은 요소 수
        deadline: Instant,
    }

    fn snapshot(element: &CFType, walk: &mut Walk, depth: usize) -> Node {
        if element == walk.hit {
            walk.found = walk.path.clone();
        }
        let mut node = Node { kind: kind(element), children: Vec::new() };
        if matches!(node.kind, Kind::Skip | Kind::Text(_)) || depth > 80 {
            return node;
        }
        for child in children(element) {
            if walk.left == 0 || Instant::now() > walk.deadline {
                break;
            }
            walk.left -= 1;
            walk.path.push(node.children.len());
            let next = snapshot(&child, walk, depth + 1);
            walk.path.pop();
            node.children.push(next);
        }
        node
    }

    fn extract(hit: &CFType, selection: Option<&str>) -> Option<Levels> {
        let mut walk = Walk {
            hit,
            path: Vec::new(),
            found: Vec::new(),
            left: 20_000,
            deadline: Instant::now() + Duration::from_secs(8),
        };
        let root = snapshot(&page_of(hit), &mut walk, 0);
        pick(&root, &walk.found, selection)
    }

    /// Chrome 과 Electron 앱은 요청받아야 페이지 내용을 알려준다.
    fn wake(element: &CFType) {
        let mut pid = 0;
        if unsafe { AXUIElementGetPid(element.as_CFTypeRef(), &mut pid) } != 0 {
            return;
        }
        let Some(app) = owned(unsafe { AXUIElementCreateApplication(pid) }) else {
            return;
        };
        for name in ["AXManualAccessibility", "AXEnhancedUserInterface"] {
            let name = CFString::new(name);
            unsafe {
                AXUIElementSetAttributeValue(
                    app.as_CFTypeRef(),
                    name.as_concrete_TypeRef(),
                    CFBoolean::true_value().as_CFTypeRef(),
                )
            };
        }
    }

    pub fn read(point: (f64, f64), selection: Option<&str>) -> Option<Levels> {
        let mut woken = false;
        for _ in 0..6 {
            let hit = element_at(point)?;
            let mut pid = 0;
            unsafe { AXUIElementGetPid(hit.as_CFTypeRef(), &mut pid) };
            if pid == std::process::id() as i32 {
                return None;
            }
            let levels = extract(&hit, selection);
            if levels.as_ref().is_some_and(|l| l.selected) {
                return levels;
            }
            // 글이 거의 없으면 페이지 내용이 아직 준비되지 않았을 수 있다.
            if levels.as_ref().is_some_and(|l| l.texts.last().is_some_and(|t| t.chars().count() >= 200)) {
                return levels;
            }
            if !woken {
                wake(&hit);
                woken = true;
            } else if levels.is_some() {
                return levels;
            }
            sleep(Duration::from_millis(500));
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(kind: Kind, children: Vec<Node>) -> Node {
        Node { kind, children }
    }
    fn text(value: &str) -> Node {
        node(Kind::Text(value.into()), vec![])
    }
    fn p(value: &str) -> Node {
        node(Kind::Block, vec![text(value)])
    }
    fn menu() -> Node {
        let item = |name: &str| node(Kind::Block, vec![node(Kind::Link, vec![text(name)])]);
        node(Kind::Block, vec![item("홈"), item("정치"), item("가장 많이 본 뉴스와 광고 모음")])
    }
    const FIRST: &str = "첫 문단입니다. 기사 본문은 이렇게 긴 문장이 여러 번 이어지고 링크가 거의 없습니다.";
    const SECOND: &str = "둘째 문단입니다. 사진 아래에도 본문이 계속 이어지며 광고나 메뉴와는 모양이 다릅니다.";

    /// root → [메뉴, 본문(문단, 이미지, 문단), 사이드 광고]
    fn page(kind: Kind) -> Node {
        let article = node(kind, vec![p(FIRST), node(Kind::Skip, vec![text("사진 설명")]), p(SECOND)]);
        node(Kind::Block, vec![menu(), article, node(Kind::Block, vec![p("광고")])])
    }

    #[test]
    fn article_is_chosen_without_menus_images_and_ads() {
        let levels = pick(&page(Kind::Block), &[1, 0], None).unwrap();
        assert_eq!(levels.texts[levels.at], format!("{FIRST}\n\n{SECOND}"));
        // 한 단계 좁게는 문단 하나, 넓게는 주변 글까지
        assert_eq!(levels.texts[0], FIRST);
        assert!(levels.texts.last().unwrap().contains("광고"));
    }

    fn story() -> Node {
        let article = node(Kind::Block, vec![
            p("경로 > 경제 > 기사"), p("올해 수출 전망"), p(FIRST), p(SECOND), p(FIRST.replace("첫", "셋째").as_str()),
            p(SECOND.replace("둘째", "넷째").as_str()), p(SECOND.replace("둘째", "다섯째").as_str()),
            p("관련 기사"), p("다른 기사 제목입니다"),
        ]);
        node(Kind::Block, vec![menu(), article])
    }

    #[test]
    fn selected_title_starts_the_article_and_related_news_ends_it() {
        let levels = pick(&story(), &[], Some("올해 수출")).unwrap();
        let text = &levels.texts[levels.at];
        assert!(levels.selected);
        assert!(text.starts_with("올해 수출 전망\n\n첫 문단"));
        assert!(text.contains("다섯째") && !text.contains("관련 기사") && !text.contains("경로"));
    }

    #[test]
    fn selection_over_several_paragraphs_is_still_a_starting_point() {
        let selection = format!("{FIRST}\n{}", &SECOND[..SECOND.find("이어지며").unwrap()]);
        let levels = pick(&story(), &[], Some(&selection)).unwrap();
        let text = &levels.texts[levels.at];
        assert!(text.starts_with(FIRST) && text.contains("다섯째"));
    }

    #[test]
    fn selection_from_somewhere_else_is_ignored() {
        let levels = pick(&story(), &[], Some("페이지에 없는 글")).unwrap();
        assert!(!levels.selected);
    }

    #[test]
    fn link_lists_are_left_out() {
        let levels = pick(&page(Kind::Block), &[], None).unwrap();
        assert!(!levels.texts[levels.at].contains("정치"));
    }

    #[test]
    fn inline_parts_stay_in_one_paragraph() {
        let line = node(Kind::Block, vec![
            text("굵은 "),
            node(Kind::Inline, vec![text("글씨")]),
            text("와 "),
            node(Kind::Link, vec![text("링크")]),
            text("가 한 문단"),
        ]);
        assert_eq!(text_of(&line), "굵은 글씨와 링크가 한 문단");
    }

    #[test]
    fn page_without_text_gives_nothing() {
        assert!(pick(&node(Kind::Block, vec![node(Kind::Skip, vec![])]), &[], None).is_none());
    }
}
