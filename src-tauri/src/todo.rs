//! 할 일 뽑기의 답을 검사하고, 고른 것을 체크리스트·표·캘린더 파일(.ics)로 만든다.
use crate::{clip::Block, i18n::tr};
use serde_json::Value;

#[derive(Clone, Default, Debug, PartialEq, serde::Serialize)]
pub struct Todo {
    pub task: String,
    pub due: Option<String>, // 2026-12-25 또는 2026-12-25T15:00
    pub when: String,        // 원문의 기한 표현
    pub owner: String,
    pub quote: String, // 근거가 된 원문
}

/// 모델의 답(JSON)을 읽는다. 원문에 없는 기한·담당·근거는 지어낸 것으로 보고 비운다.
pub fn parse(reply: &str, material: &str) -> Option<Vec<Todo>> {
    let json = reply.get(reply.find('{')?..=reply.rfind('}')?)?;
    let value: Value = serde_json::from_str(json).ok()?;
    let material = squeeze(material);
    let list = value["tasks"].as_array()?;
    Some(
        list.iter()
            .filter_map(|item| {
                let field = |name: &str| item[name].as_str().unwrap_or("").split_whitespace().collect::<Vec<_>>().join(" ");
                let grounded = |name: &str| Some(field(name)).filter(|v| material.contains(&squeeze(v))).unwrap_or_default();
                let when = grounded("when");
                let due = Some(field("due")).filter(|d| !when.is_empty() && Moment::parse(d).is_some());
                let task = field("task");
                (!task.is_empty()).then(|| Todo { task, due, when, owner: grounded("owner"), quote: grounded("quote") })
            })
            .collect(),
    )
}

/// 띄어쓰기와 대소문자 차이는 무시하고 견준다.
fn squeeze(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).flat_map(char::to_lowercase).collect()
}

fn due_text(todo: &Todo) -> String {
    todo.due.as_ref().map(|d| d.replace('T', " ")).unwrap_or_default()
}

pub fn checklist(todos: &[Todo]) -> String {
    todos
        .iter()
        .map(|t| {
            let notes: Vec<_> = [due_text(t), t.when.clone(), t.owner.clone()].into_iter().filter(|n| !n.is_empty()).collect();
            if notes.is_empty() { format!("☐ {}", t.task) } else { format!("☐ {} ({})", t.task, notes.join(" · ")) }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn table(todos: &[Todo]) -> Block {
    let mut rows = vec![vec![
        tr("할 일", "Task", "Việc cần làm").to_string(),
        tr("기한", "Due", "Hạn").to_string(),
        tr("담당", "Owner", "Phụ trách").to_string(),
        tr("원문", "Source", "Nguyên văn").to_string(),
    ]];
    rows.extend(todos.iter().map(|t| {
        let due = if t.due.is_some() { due_text(t) } else { t.when.clone() };
        vec![t.task.clone(), due, t.owner.clone(), t.quote.clone()]
    }));
    Block { text: None, rows: Some(rows) }
}

/// 날짜와 시각. 시간대는 없다 (보는 사람의 시간).
struct Moment {
    day: i64, // 1970-01-01 부터 센 날
    time: Option<(u32, u32)>,
}

impl Moment {
    fn parse(text: &str) -> Option<Self> {
        let (date, time) = match text.split_once(['T', ' ']) {
            Some((date, time)) => (date, Some(time)),
            None => (text, None),
        };
        let number = |s: &str, digits: usize| {
            (s.len() == digits && s.bytes().all(|b| b.is_ascii_digit())).then(|| s.parse::<u32>().ok()).flatten()
        };
        let parts: Vec<_> = date.split('-').collect();
        let [y, m, d] = parts[..] else { return None };
        let (y, m, d) = (number(y, 4)?, number(m, 2)?, number(d, 2)?);
        let day = days(y.into(), m, d);
        if y < 1970 || !(1..=12).contains(&m) || civil(day) != (y.into(), m, d) {
            return None; // 2월 30일 같은 날
        }
        let time = match time {
            None => None,
            Some(t) => {
                let (h, rest) = t.split_once(':')?;
                let (h, m) = (number(h, 2)?, number(rest.split(':').next()?, 2)?);
                (h < 24 && m < 60).then_some(Some((h, m)))?
            }
        };
        Some(Self { day, time })
    }
}

fn days(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let doy = (153 * (i64::from(m) + if m > 2 { -3 } else { 9 }) + 2) / 5 + i64::from(d) - 1;
    era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468
}

fn civil(day: i64) -> (i64, u32, u32) {
    let z = day + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

/// 모델이 "금요일까지" 를 날짜로 바꿀 때 볼 달력. 작은 모델은 요일 계산을 자주 틀린다.
pub fn calendar(today: &str) -> String {
    const NAMES: [&str; 7] = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"]; // 1970-01-01 은 목요일
    let Some(start) = today.get(..10).and_then(Moment::parse) else {
        return today.into();
    };
    (0..14)
        .map(|n| {
            let (y, m, d) = civil(start.day + n);
            let name = NAMES[(start.day + n).rem_euclid(7) as usize];
            format!("{name} {y:04}-{m:02}-{d:02}{}", if n == 0 { " (today)" } else { "" })
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// 기한이 있는 할 일을 캘린더 일정으로 만든다. 날짜만 있으면 종일 일정이다.
/// `stamp` 는 지금(유닉스 초), `seed` 는 일정마다 다른 이름을 만들 값.
pub fn ics(todos: &[Todo], stamp: u64, seed: &str) -> Option<String> {
    let compact = |day: i64| {
        let (y, m, d) = civil(day);
        format!("{y:04}{m:02}{d:02}")
    };
    let (day, seconds) = ((stamp / 86_400) as i64, stamp % 86_400);
    let now = format!("{}T{:02}{:02}{:02}Z", compact(day), seconds / 3600, seconds / 60 % 60, seconds % 60);
    let mut lines: Vec<String> = ["BEGIN:VCALENDAR", "VERSION:2.0", "PRODID:-//Snapi//Snapi//EN"].map(String::from).into();
    let mut count = 0;
    for (index, todo) in todos.iter().enumerate() {
        let Some(at) = todo.due.as_deref().and_then(Moment::parse) else {
            continue;
        };
        count += 1;
        lines.extend(["BEGIN:VEVENT".into(), format!("UID:{seed}-{index}@snapi"), format!("DTSTAMP:{now}")]);
        match at.time {
            Some((h, m)) => lines.extend([format!("DTSTART:{}T{h:02}{m:02}00", compact(at.day)), "DURATION:PT30M".into()]),
            None => lines.extend([
                format!("DTSTART;VALUE=DATE:{}", compact(at.day)),
                format!("DTEND;VALUE=DATE:{}", compact(at.day + 1)),
                "TRANSP:TRANSPARENT".into(),
            ]),
        }
        lines.push(format!("SUMMARY:{}", escape(&todo.task)));
        let notes: Vec<_> = [&todo.owner, &todo.quote].into_iter().filter(|n| !n.is_empty()).map(String::as_str).collect();
        if !notes.is_empty() {
            lines.push(format!("DESCRIPTION:{}", escape(&notes.join("\n"))));
        }
        lines.push("END:VEVENT".into());
    }
    lines.push("END:VCALENDAR".into());
    (count > 0).then(|| lines.iter().map(|l| fold(l)).collect())
}

/// 화면 글이 새 항목(줄)을 만들지 못하게 한다.
fn escape(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        match c {
            '\\' | ';' | ',' => out.extend(['\\', c]),
            '\n' => out.push_str("\\n"),
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out
}

/// 한 줄은 75바이트까지. 글자 중간에서 자르지 않는다.
fn fold(line: &str) -> String {
    let mut out = String::new();
    let mut width = 0;
    for c in line.chars() {
        if width + c.len_utf8() > 75 {
            out.push_str("\r\n ");
            width = 1;
        }
        out.push(c);
        width += c.len_utf8();
    }
    out + "\r\n"
}

#[cfg(test)]
mod tests {
    use super::*;

    fn todo(task: &str, due: &str) -> Todo {
        Todo { task: task.into(), due: Some(due.into()).filter(|d: &String| !d.is_empty()), ..Default::default() }
    }

    #[test]
    fn invented_due_dates_and_owners_are_dropped() {
        let material = "Minh, please send\nthe report by Friday.";
        let reply = r#"```json
            {"tasks":[
              {"task":"보고서 보내기","due":"2026-12-25","when":"by friday","owner":"Minh","quote":"please send the report by Friday."},
              {"task":"회의 예약","due":"2026-12-24","when":"tomorrow","owner":"An","quote":"book a room"},
              {"task":"날짜 오류","due":"2026-02-30","when":"Friday","owner":null},
              {"task":" "}]}
            ```"#;
        let found = parse(reply, material).unwrap();
        assert_eq!(found.len(), 3);
        assert_eq!((found[0].due.as_deref(), found[0].owner.as_str()), (Some("2026-12-25"), "Minh"));
        assert!(!found[0].quote.is_empty());
        assert_eq!(found[1], todo("회의 예약", ""));
        assert_eq!((found[2].due.as_deref(), found[2].when.as_str()), (None, "Friday"));
        assert_eq!(parse("{\"tasks\":[]}", ""), Some(vec![]));
        assert_eq!(parse("할 일이 없습니다", ""), None);
        assert_eq!(parse("} {", ""), None);
    }

    #[test]
    fn dates_round_trip_and_weekdays_match() {
        for day in (0..80_000).step_by(17) {
            let (y, m, d) = civil(day);
            assert_eq!(days(y, m, d), day);
        }
        let list = calendar("2026-12-22 (Tuesday)");
        assert!(list.starts_with("Tue 2026-12-22 (today), Wed 2026-12-23"));
        assert!(list.contains("Fri 2027-01-01"));
        assert!(Moment::parse("2028-02-29").is_some() && Moment::parse("2026-02-29").is_none());
        assert!(Moment::parse("2026-12-25T24:00").is_none() && Moment::parse("26-1-1").is_none());
    }

    #[test]
    fn calendar_file_is_valid_and_cannot_be_injected() {
        let mut timed = todo("a, b; c\\", "2026-12-31T15:05");
        timed.quote = "x\nEND:VCALENDAR\r\nBEGIN:VEVENT".into();
        let file = ics(&[timed, todo("없음", ""), todo("보고서", "2026-12-31")], 1_798_000_000, "s").unwrap();
        assert_eq!(file.matches("\r\nBEGIN:VEVENT\r\n").count(), 2);
        assert_eq!(file.matches("\r\nEND:VCALENDAR\r\n").count(), 1);
        assert!(file.contains("DTSTART:20261231T150500\r\nDURATION:PT30M"));
        assert!(file.contains("DTSTART;VALUE=DATE:20261231\r\nDTEND;VALUE=DATE:20270101"));
        assert!(file.contains("SUMMARY:a\\, b\\; c\\\\\r\n"));
        assert_eq!(ics(&[todo("없음", "")], 0, "s"), None);

        let long = fold(&"가".repeat(60));
        assert!(long.split("\r\n").all(|l| l.len() <= 75));
        assert_eq!(long.replace("\r\n ", "").trim_end(), "가".repeat(60));
    }

    #[test]
    fn checklist_and_table_keep_the_notes() {
        let mut item = todo("보고서", "2026-12-25T15:00");
        (item.when, item.owner) = ("금요일 3시".into(), "민수".into());
        assert_eq!(checklist(&[item.clone(), todo("청소", "")]), "☐ 보고서 (2026-12-25 15:00 · 금요일 3시 · 민수)\n☐ 청소");
        assert_eq!(table(&[item]).rows.unwrap()[1][..3], ["보고서", "2026-12-25 15:00", "민수"]);
    }
}
