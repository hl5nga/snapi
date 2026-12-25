//! 화면에서 읽은 글과 표를 클립보드에 넣을 모양으로 만든다.
//! 표는 HTML 과 탭 구분 텍스트를 함께 넣어 스프레드시트에서 칸이 나뉘게 한다.

#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
pub struct Block {
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub rows: Option<Vec<Vec<String>>>,
}

/// 화면 표에서 자주 생기는 인식 잡음을 정리한다.
pub fn tidy(mut blocks: Vec<Block>) -> Vec<Block> {
    for rows in blocks.iter_mut().filter_map(|b| b.rows.as_mut()) {
        let width = rows.iter().map(Vec::len).max().unwrap_or(0);
        rows.iter_mut().for_each(|r| r.resize(width, String::new()));
        crate::columns::split(rows);
        let width = rows.first().map_or(0, Vec::len);
        // 머리글 옆의 정렬 표시(⌄)는 기호로 읽힌다.
        if let Some(header) = rows.first_mut() {
            for cell in header {
                if let Some((name, mark)) = cell.rsplit_once(' ') {
                    if matches!(mark, "•" | "~" | "-" | "⌄" | "˅" | "∨") {
                        *cell = name.to_string();
                    }
                }
            }
        }
        // 상태 표시 점(● 실시간)은 뺀다.
        for column in 0..width {
            let dotted = |c: &str| c.starts_with("• ") || c.starts_with("· ") || c.starts_with("● ");
            if rows.iter().filter(|r| dotted(&r[column])).count() * 2 > rows.len() {
                for row in rows.iter_mut().filter(|r| dotted(&r[column])) {
                    row[column] = row[column].chars().skip(2).collect();
                }
            }
        }
        // 이름 앞의 국기나 아이콘은 행마다 다른 기호로 읽힌다. 같은 기호만 있으면 뜻이 있는 표시로 보고 둔다.
        for column in 0..width {
            let mut marks: Vec<char> = rows.iter().filter_map(|r| icon(&r[column])).map(|(mark, _)| mark).collect();
            marks.sort_unstable();
            marks.dedup();
            if marks.len() > 1 {
                for row in rows.iter_mut() {
                    if let Some((_, name)) = icon(&row[column]) {
                        row[column] = name.to_string();
                    }
                }
            }
        }
        // 숫자가 있는 열에서 홀로 선 O 는 0 이다.
        for column in 0..width {
            let numbers = rows.iter().any(|r| r[column].starts_with(|c: char| c.is_ascii_digit()));
            for row in rows.iter_mut() {
                let cell = &mut row[column];
                if numbers && (cell == "O" || cell.starts_with("O ")) {
                    cell.replace_range(..1, "0");
                }
            }
        }
        // 아이콘만 있는 열처럼 통째로 빈 열과 행은 뺀다.
        let used: Vec<usize> = (0..width).filter(|&c| rows.iter().any(|r| !r[c].is_empty())).collect();
        rows.retain(|r| r.iter().any(|c| !c.is_empty()));
        for row in rows.iter_mut() {
            *row = used.iter().map(|&c| std::mem::take(&mut row[c])).collect();
        }
    }
    blocks
}

/// `※ 이름` 처럼 기호 하나가 글 앞에 따로 떨어져 있으면 (기호, 글)
fn icon(cell: &str) -> Option<(char, &str)> {
    let (mark, name) = cell.split_once([' ', '\n'])?;
    let mut chars = mark.chars();
    let mark = chars.next().filter(|c| !c.is_alphanumeric() && !"+-−=₩$€¥₫#".contains(*c))?;
    (chars.next().is_none() && name.trim_start().starts_with(char::is_alphabetic)).then(|| (mark, name.trim_start()))
}

/// 화면의 글은 믿을 수 없는 자료다. 붙여 넣을 때 수식으로 실행되지 않게 한다.
fn defuse(value: &str) -> String {
    let mut chars = value.chars();
    let dangerous = match chars.next() {
        Some('=' | '@') => true,
        Some('+' | '-') => chars.next().is_some_and(|c| c.is_alphabetic() || c == '('),
        _ => false,
    };
    if dangerous {
        format!("'{value}")
    } else {
        value.to_string()
    }
}

pub fn one_line(cell: &str) -> String {
    defuse(cell.replace(['\t', '\r', '\n'], " ").trim())
}

fn escape(value: &str) -> String {
    value.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

pub fn plain(blocks: &[Block]) -> String {
    blocks
        .iter()
        .filter_map(|block| match &block.rows {
            Some(rows) => Some(
                rows.iter()
                    .map(|row| row.iter().map(|c| one_line(c)).collect::<Vec<_>>().join("\t"))
                    .collect::<Vec<_>>()
                    .join("\n"),
            ),
            None => block
                .text
                .as_ref()
                .map(|t| t.lines().map(defuse).collect::<Vec<_>>().join("\n")),
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

pub fn html(blocks: &[Block]) -> String {
    let mut out = String::from("<meta charset=\"utf-8\">");
    for block in blocks {
        if let Some(rows) = &block.rows {
            out.push_str("<table border=\"1\" style=\"border-collapse:collapse\">");
            for row in rows {
                out.push_str("<tr>");
                for cell in row {
                    let cell = one_line(cell);
                    // 0 으로 시작하는 번호는 숫자로 바뀌지 않게 한다.
                    let code = cell.len() > 1 && cell.starts_with('0') && cell.bytes().all(|b| b.is_ascii_digit());
                    let style = if code { " style='mso-number-format:\"\\@\"'" } else { "" };
                    out.push_str(&format!("<td{style}>{}</td>", escape(&cell)));
                }
                out.push_str("</tr>");
            }
            out.push_str("</table>");
        } else if let Some(text) = &block.text {
            let lines: Vec<_> = text.lines().map(|l| escape(&defuse(l))).collect();
            out.push_str(&format!("<p>{}</p>", lines.join("<br>")));
        }
    }
    out
}

/// 첫 표의 (행, 열). 표가 없으면 None.
pub fn table_size(blocks: &[Block]) -> Option<(usize, usize)> {
    let rows = blocks.iter().find_map(|b| b.rows.as_ref())?;
    Some((rows.len(), rows.iter().map(Vec::len).max().unwrap_or(0)))
}

#[cfg(target_os = "macos")]
pub fn write(blocks: &[Block]) -> bool {
    use objc2_app_kit::{NSPasteboard, NSPasteboardTypeHTML, NSPasteboardTypeString};
    use objc2_foundation::NSString;

    let pasteboard = NSPasteboard::generalPasteboard();
    pasteboard.clearContents();
    let ok = unsafe { pasteboard.setString_forType(&NSString::from_str(&plain(blocks)), NSPasteboardTypeString) };
    // 표가 없으면 일반 텍스트만 넣어 붙여 넣는 곳의 서식을 따르게 한다.
    if table_size(blocks).is_some() {
        unsafe { pasteboard.setString_forType(&NSString::from_str(&html(blocks)), NSPasteboardTypeHTML) };
    }
    ok
}

#[cfg(windows)]
pub fn write(blocks: &[Block]) -> bool {
    let Ok(mut clipboard) = arboard::Clipboard::new() else {
        return false;
    };
    if table_size(blocks).is_some() {
        clipboard.set_html(html(blocks), Some(plain(blocks))).is_ok()
    } else {
        clipboard.set_text(plain(blocks)).is_ok()
    }
}

#[cfg(not(any(target_os = "macos", windows)))]
pub fn write(_: &[Block]) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table(rows: &[&[&str]]) -> Vec<Block> {
        let rows = rows.iter().map(|r| r.iter().map(|c| c.to_string()).collect()).collect();
        vec![Block { text: None, rows: Some(rows) }]
    }

    #[test]
    fn table_becomes_tabs_and_cells() {
        let t = table(&[&["a", "b\nc"], &["", "1,500"]]);
        assert_eq!(plain(&t), "a\tb c\n\t1,500");
        assert!(html(&t).contains("<tr><td></td><td>1,500</td></tr>"));
        assert_eq!(table_size(&t), Some((2, 2)));
    }

    #[test]
    fn file_list_noise_is_removed() {
        let t = table(&[&["", "Name •", "File size ~"], &["", "Attachments", "O items"], &["", "Plan", "7.68 KB"]]);
        assert_eq!(plain(&tidy(t)), "Name\tFile size\nAttachments\t0 items\nPlan\t7.68 KB");
    }

    #[test]
    fn icons_read_as_symbols_are_removed_only_when_they_differ() {
        let t = table(&[&["미국", "• 실시간"], &["※\n한국", "• 실시간"], &[") 일본", "• 2시간 지연"], &["• 독일", "• 실시간"]]);
        assert_eq!(plain(&tidy(t)), "미국\t실시간\n한국\t실시간\n일본\t2시간 지연\n독일\t실시간");
        let t = table(&[&["★ 중요"], &["보통"], &["★ 급함"], &["- 1"]]);
        assert_eq!(plain(&tidy(t)), "★ 중요\n보통\n★ 급함\n- 1");
    }

    #[test]
    fn screen_text_cannot_become_a_formula_or_markup() {
        let t = table(&[&["=HYPERLINK(1)", "-3", "+5%", "-cmd", "<b>", "007"]]);
        assert_eq!(plain(&t), "'=HYPERLINK(1)\t-3\t+5%\t'-cmd\t<b>\t007");
        let h = html(&t);
        assert!(h.contains("<td>&lt;b&gt;</td>"));
        assert!(h.contains("mso-number-format"));
    }
}
