//! 마우스 아래 웹 페이지에서 본문 글이나 표를 가져온다. 접근성 권한이 필요하다.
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
    Row,
    Cell(Option<usize>), // 몇 번째 열인지
    Text(String),
    Skip,
}

/// 안쪽(좁게)에서 바깥(넓게) 순서의 본문 후보. at 이 지금 고른 것.
#[derive(Debug, Clone)]
pub struct Levels {
    pub texts: Vec<String>,
    pub at: usize,
    pub selected: bool, // 선택한 글을 기준으로 골랐다
    pub table: Option<Vec<Vec<String>>>, // 마우스 아래의 표. 있으면 texts 의 첫 단계가 이 표다
    pub cut: bool,      // 표가 너무 커서 일부만 읽었다
}

/// 표 요소를 행과 칸으로 만든다. 배치에만 쓴 표처럼 보이면 None.
pub fn table_of(node: &Node) -> Option<Vec<Vec<String>>> {
    fn cells(node: &Node, row: &mut Vec<String>) {
        for child in &node.children {
            let Kind::Cell(column) = child.kind else {
                cells(child, row);
                continue;
            };
            let lines = paragraphs(child).into_iter().map(|p| p.text).collect();
            let column = column.filter(|c| (row.len()..1000).contains(c)).unwrap_or(row.len());
            row.resize(column, String::new()); // 위에서 합쳐진 칸은 비워 둔다
            row.push(crate::columns::rejoin(lines).join("\n"));
        }
    }
    fn rows(node: &Node, out: &mut Vec<Vec<String>>) {
        for child in &node.children {
            if child.kind == Kind::Row {
                let mut row = Vec::new();
                cells(child, &mut row);
                out.push(row);
            } else {
                rows(child, out);
            }
        }
    }
    let mut table = Vec::new();
    rows(node, &mut table);
    finish(table)
}

/// 폭을 맞추고, 증감을 나누고, 빈 행과 열을 뺀다.
fn finish(mut table: Vec<Vec<String>>) -> Option<Vec<Vec<String>>> {
    table.retain(|r| r.iter().any(|c| !c.is_empty()));
    let width = table.iter().map(Vec::len).max()?;
    table.iter_mut().for_each(|r| r.resize(width, String::new()));
    let used: Vec<bool> = (0..width).map(|c| table.iter().any(|r| !r[c].is_empty())).collect();
    for row in &mut table {
        let mut column = 0..;
        row.retain(|_| column.next().is_some_and(|c| used[c]));
    }
    let filled: Vec<usize> = table.iter().flatten().filter(|c| !c.is_empty()).map(|c| c.chars().count()).collect();
    if table.len() < 2 || table[0].len() < 2 || filled.iter().sum::<usize>() > filled.len() * 120 {
        return None;
    }
    crate::columns::split(&mut table);
    Some(table)
}

/// 표처럼 꾸민 목록일 수 있는지. 글자의 위치까지 읽는 것은 느려서 먼저 확인한다.
fn may_be_grid(root: &Node, path: &[usize]) -> bool {
    let all = paragraphs(root);
    (0..path.len()).any(|depth| {
        let inside: Vec<_> = all.iter().filter(|p| p.path.starts_with(&path[..depth])).collect();
        let numbers = inside.iter().filter(|p| crate::columns::number(&p.text)).count();
        numbers >= 6 && numbers * 4 >= inside.len()
    })
}

/// 마우스 아래 요소를 감싼 영역을 넓혀 가며 표처럼 놓인 가장 큰 영역을 찾는다.
fn grid_at(texts: &[(Vec<usize>, crate::list::Line)], path: &[usize]) -> Option<Vec<Vec<String>>> {
    let mut best: Option<Vec<Vec<String>>> = None;
    let mut seen = 0;
    for depth in (0..=path.len()).rev() {
        let inside: Vec<_> = texts.iter().filter(|(p, _)| p.starts_with(&path[..depth])).map(|(_, l)| l.clone()).collect();
        if inside.len() == seen {
            continue;
        }
        seen = inside.len();
        match (crate::list::grid(&inside), &best) {
            (Some(next), Some(old)) if next[0].len() != old[0].len() => break,
            (Some(next), _) => best = Some(next),
            (None, Some(_)) => break,
            (None, None) => {}
        }
    }
    finish(best?)
}

/// 표를 첫 단계로 넣는다. "넓게"를 누르면 본문으로 넘어간다.
fn with_table(levels: Option<Levels>, table: Vec<Vec<String>>, cut: bool) -> Levels {
    let mut texts = levels.map_or(Vec::new(), |l| l.texts.into_iter().skip(l.at).collect());
    texts.insert(0, String::new());
    Levels { texts, at: 0, selected: false, table: Some(table), cut }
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
        let block = matches!(node.kind, Kind::Block | Kind::Main | Kind::Row | Kind::Cell(_));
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
    (!texts.is_empty()).then_some(Levels { texts, at, selected: selected.is_some(), table: None, cut: false })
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
    use super::{grid_at, may_be_grid, pick, table_of, with_table, Kind, Levels, Node};
    use crate::list::Line;
    use core_foundation::{
        array::CFArray,
        base::{CFRange, CFType, CFTypeRef, TCFType},
        boolean::CFBoolean,
        string::{CFString, CFStringRef},
    };
    use core_graphics::{
        geometry::{CGPoint, CGRect, CGSize},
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
        fn AXValueGetValue(value: CFTypeRef, kind: u32, out: *mut std::ffi::c_void) -> bool;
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

    /// 칸이 시작하는 열
    fn column(cell: &CFType) -> Option<usize> {
        const RANGE: u32 = 4; // kAXValueCFRangeType
        let value = attribute(cell, "AXColumnIndexRange")?;
        let mut range = CFRange { location: 0, length: 0 };
        let ok = unsafe { AXValueGetValue(value.as_CFTypeRef(), RANGE, (&mut range as *mut CFRange).cast()) };
        if ok { usize::try_from(range.location).ok() } else { None }
    }

    fn frame(element: &CFType) -> Option<CGRect> {
        const POINT: u32 = 1; // kAXValueCGPointType
        const SIZE: u32 = 2; // kAXValueCGSizeType
        let (position, area) = (attribute(element, "AXPosition")?, attribute(element, "AXSize")?);
        let (mut origin, mut size) = (CGPoint::new(0.0, 0.0), CGSize::new(0.0, 0.0));
        let ok = unsafe {
            AXValueGetValue(position.as_CFTypeRef(), POINT, (&mut origin as *mut CGPoint).cast())
                && AXValueGetValue(area.as_CFTypeRef(), SIZE, (&mut size as *mut CGSize).cast())
        };
        // 화면에 보이지 않게 숨긴 안내 글은 크기가 1 이다.
        (ok && size.width > 2.0 && size.height > 2.0).then(|| CGRect::new(&origin, &size))
    }

    fn is_table(element: &CFType) -> bool {
        matches!(string(element, "AXRole").as_str(), "AXTable" | "AXOutline")
    }

    /// 표 안에서는 정렬 버튼 같은 것의 글도 읽는다.
    fn kind_in_table(element: &CFType) -> Kind {
        match string(element, "AXRole").as_str() {
            "AXRow" => Kind::Row,
            "AXCell" | "AXColumnHeader" | "AXRowHeader" => Kind::Cell(column(element)),
            "AXColumn" => Kind::Skip, // 행과 같은 칸이 한 번 더 들어 있다
            "AXButton" | "AXPopUpButton" => {
                let title = string(element, "AXTitle");
                if title.is_empty() { Kind::Inline } else { Kind::Text(title) }
            }
            _ => kind(element),
        }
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
            "AXColumn" => Kind::Skip, // 표의 행에 같은 칸이 들어 있다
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
        table: bool,
        frames: Option<Vec<(Vec<usize>, Line)>>, // 글자의 위치도 읽을 때
    }

    impl<'a> Walk<'a> {
        fn new(hit: &'a CFType, seconds: u64) -> Self {
            let deadline = Instant::now() + Duration::from_secs(seconds);
            Walk { hit, path: Vec::new(), found: Vec::new(), left: 20_000, deadline, table: false, frames: None }
        }

        fn cut(&self) -> bool {
            self.left == 0 || Instant::now() > self.deadline
        }
    }

    fn snapshot(element: &CFType, walk: &mut Walk, depth: usize) -> Node {
        if element == walk.hit {
            walk.found = walk.path.clone();
        }
        let kind = if walk.table { kind_in_table(element) } else { kind(element) };
        if let (Kind::Text(text), Some(frames)) = (&kind, &mut walk.frames) {
            if let Some(rect) = frame(element).filter(|_| !text.trim().is_empty()) {
                let (left, top) = (rect.origin.x, rect.origin.y);
                let line = Line { text: text.clone(), left, right: left + rect.size.width, top, bottom: top + rect.size.height };
                frames.push((walk.path.clone(), line));
            }
        }
        let mut node = Node { kind, children: Vec::new() };
        if matches!(node.kind, Kind::Skip | Kind::Text(_)) || depth > 80 {
            return node;
        }
        for child in children(element) {
            if walk.cut() {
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
        let page = page_of(hit);
        let table = table_around(hit, &page);
        let mut walk = Walk::new(hit, if table.is_some() { 3 } else { 8 });
        let root = snapshot(&page, &mut walk, 0);
        let levels = pick(&root, &walk.found, selection);
        if let Some((table, cut)) = table {
            return Some(with_table(levels, table, cut));
        }
        if levels.as_ref().is_some_and(|l| l.selected) || !may_be_grid(&root, &walk.found) {
            return levels;
        }
        let mut walk = Walk::new(hit, 8);
        walk.frames = Some(Vec::new());
        snapshot(&page, &mut walk, 0);
        match grid_at(walk.frames.as_deref().unwrap_or_default(), &walk.found) {
            Some(table) => Some(with_table(levels, table, walk.cut())),
            None => levels,
        }
    }

    /// 마우스 아래 요소를 감싼 가장 안쪽의 표
    fn table_around(hit: &CFType, page: &CFType) -> Option<(Vec<Vec<String>>, bool)> {
        let mut current = hit.clone();
        for _ in 0..100 {
            if is_table(&current) {
                let mut walk = Walk::new(hit, 12);
                walk.left = 60_000;
                walk.table = true;
                let node = snapshot(&current, &mut walk, 0);
                if let Some(table) = table_of(&node) {
                    return Some((table, walk.cut()));
                }
            }
            if &current == page {
                return None;
            }
            current = attribute(&current, "AXParent")?;
        }
        None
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
            if levels.as_ref().is_some_and(|l| l.selected || l.table.is_some()) {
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

    fn row(cells: Vec<(Option<usize>, Vec<Node>)>) -> Node {
        node(Kind::Row, cells.into_iter().map(|(c, inside)| node(Kind::Cell(c), inside)).collect())
    }

    #[test]
    fn web_table_keeps_repeated_cells_and_merged_columns() {
        let rate = |name: &str, change: &str, percent: &str| {
            row(vec![(None, vec![p(name)]), (None, vec![p("하락"), p(change), p(percent)]), (None, vec![p("N/A")]), (None, vec![p("N/A")])])
        };
        let head = row(vec![(Some(0), vec![p("통화명")]), (Some(1), vec![p("전일대비")]), (Some(3), vec![p("팔 때")])]);
        let body = vec![rate("네팔", "0.04", "(-0.44%)"), rate("노르웨이", "0.48", "(-0.36%)"), rate("덴마크", "0.07", "(-0.04%)")];
        let table = table_of(&node(Kind::Block, vec![node(Kind::Block, vec![head]), node(Kind::Block, body)])).unwrap();
        assert_eq!(table[0], ["통화명", "전일대비", "", "", "팔 때"]);
        assert_eq!(table[1], ["네팔", "-0.04", "-0.44%", "N/A", "N/A"]);
        assert_eq!(table.len(), 4);
    }

    #[test]
    fn layout_tables_are_not_data() {
        let long = "긴 본문 ".repeat(60);
        let layout = node(Kind::Block, vec![row(vec![(None, vec![p(&long)]), (None, vec![p(&long)])]), row(vec![(None, vec![p(&long)]), (None, vec![p(&long)])])]);
        assert!(table_of(&layout).is_none());
        assert!(table_of(&node(Kind::Block, vec![row(vec![(None, vec![p("하나")])])])).is_none());
    }

    #[test]
    fn page_without_text_gives_nothing() {
        assert!(pick(&node(Kind::Block, vec![node(Kind::Skip, vec![])]), &[], None).is_none());
    }
}
