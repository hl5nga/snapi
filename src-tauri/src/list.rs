//! 표로 인식되지 않은 목록형 화면(어두운 바탕의 종목 목록, 거래 내역)을 글자의 위치로 행과 칸을 찾아 표로 만든다.
use crate::columns;

/// 화면의 글 한 줄. 좌표는 왼쪽 위가 0 이다.
#[derive(Clone, Debug, serde::Deserialize)]
pub struct Line {
    pub text: String,
    pub left: f64,
    pub right: f64,
    pub top: f64,
    pub bottom: f64,
}

impl Line {
    fn height(&self) -> f64 {
        self.bottom - self.top
    }
}

/// 겹치거나 사이가 gap 보다 좁은 구간을 하나로 합친다.
fn merge(mut spans: Vec<(f64, f64)>, gap: f64) -> Vec<(f64, f64)> {
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out: Vec<(f64, f64)> = Vec::new();
    for span in spans {
        match out.last_mut() {
            Some(last) if span.0 < last.1 + gap => last.1 = last.1.max(span.1),
            _ => out.push(span),
        }
    }
    out
}

/// 같은 모양의 행이 되풀이되고 한 칸에 숫자 줄이 쌓인 목록일 때만 표로 만든다. 일반 글과 코드는 None.
pub fn table(lines: &[Line]) -> Option<Vec<Vec<String>>> {
    let mut spans = merge(lines.iter().map(|l| (l.left, l.right)).collect(), 0.0);
    let inside = |span: (f64, f64)| lines.iter().filter(move |l| l.left >= span.0 && l.right <= span.1);
    // 이름 왼쪽의 로고 속 작은 글자는 뺀다.
    if spans.len() > 2 {
        let tallest = |span| inside(span).map(Line::height).fold(0.0, f64::max);
        let shortest = inside(spans[1]).map(Line::height).fold(f64::MAX, f64::min);
        if tallest(spans[0]) < shortest * 0.75 {
            spans.remove(0);
        }
    }
    if spans.len() < 2 {
        return None;
    }
    let kept: Vec<&Line> = spans.iter().flat_map(|&s| inside(s)).collect();
    let rows = records(&kept)?;
    let mut table: Vec<Vec<String>> = rows
        .iter()
        .map(|row| {
            spans
                .iter()
                .map(|&span| {
                    let mut cell: Vec<_> = inside(span)
                        .filter(|l| (row.0..row.1).contains(&((l.top + l.bottom) / 2.0)))
                        .collect();
                    cell.sort_by(|a, b| a.top.total_cmp(&b.top));
                    cell.iter().map(|l| l.text.as_str()).collect::<Vec<_>>().join("\n")
                })
                .collect()
        })
        .collect();
    let full = table.iter().filter(|r| r.iter().filter(|c| !c.is_empty()).count() > 1).count();
    if full * 5 < table.len() * 4 {
        return None;
    }
    columns::split(&mut table);
    (table[0].len() > spans.len()).then_some(table)
}

/// 웹 페이지에서 표처럼 꾸민 목록. 글자의 위치로 행과 칸을 찾는다. 칸이 셋 이상이고 숫자가 많을 때만 표로 본다.
pub fn grid(lines: &[Line]) -> Option<Vec<Vec<String>>> {
    let mut heights: Vec<f64> = lines.iter().map(Line::height).collect();
    heights.sort_by(f64::total_cmp);
    let height = *heights.get(heights.len() / 2)?;
    let spans = merge(lines.iter().map(|l| (l.left, l.right)).collect(), height * 0.6);
    let all: Vec<&Line> = lines.iter().collect();
    let rows = records(&all)
        .unwrap_or_else(|| merge(lines.iter().map(|l| (l.top + l.height() * 0.1, l.bottom - l.height() * 0.1)).collect(), 0.0));
    if spans.len() < 3 || rows.len() < 3 {
        return None;
    }
    let mut table = vec![vec![Vec::<&Line>::new(); spans.len()]; rows.len()];
    for line in lines {
        let middle = (line.top + line.bottom) / 2.0;
        let row = rows.iter().position(|r| (r.0..=r.1).contains(&middle))?;
        let column = spans.iter().position(|s| line.left >= s.0 && line.right <= s.1)?;
        table[row][column].push(line);
    }
    let table: Vec<Vec<String>> = table.into_iter().map(|row| row.into_iter().map(cell).collect()).collect();
    let filled = |row: &Vec<String>| row.iter().filter(|c| !c.is_empty()).count();
    let full = table.iter().filter(|r| filled(r) * 3 >= spans.len() * 2).count();
    let numbers = table.iter().flatten().filter(|c| c.lines().any(columns::number)).count();
    let cells: usize = table.iter().map(filled).sum();
    (full * 5 >= table.len() * 4 && numbers * 3 >= cells).then_some(table)
}

/// 한 칸의 글. 같은 높이의 조각은 잇고 아래에 있는 글은 줄을 바꾼다.
fn cell(mut parts: Vec<&Line>) -> String {
    parts.sort_by(|a, b| a.top.total_cmp(&b.top));
    let mut rows: Vec<Vec<&Line>> = Vec::new();
    for part in parts {
        match rows.last_mut() {
            Some(row) if (part.top + part.bottom) / 2.0 < row[0].bottom => row.push(part),
            _ => rows.push(vec![part]),
        }
    }
    let line = |mut row: Vec<&Line>| {
        row.sort_by(|a, b| a.left.total_cmp(&b.left));
        row.iter().map(|l| l.text.trim()).collect::<Vec<_>>().join(" ")
    };
    rows.into_iter().map(line).collect::<Vec<_>>().join("\n")
}

/// 행의 위아래 범위. 줄 사이가 좁은 것끼리 묶고, 묶음의 크기가 모두 같아야 한다.
fn records(lines: &[&Line]) -> Option<Vec<(f64, f64)>> {
    // 글자 상자는 실제 글자보다 조금 크므로 줄여서 비교한다.
    let bands = merge(lines.iter().map(|l| (l.top + l.height() * 0.1, l.bottom - l.height() * 0.1)).collect(), 0.0);
    let gaps: Vec<f64> = bands.windows(2).map(|w| w[1].0 - w[0].1).collect();
    let small = gaps.iter().copied().fold(f64::MAX, f64::min);
    let large = gaps.iter().copied().fold(0.0, f64::max);
    let mut rows: Vec<Vec<(f64, f64)>> = Vec::new();
    for (i, &band) in bands.iter().enumerate() {
        if i > 0 && large > small * 1.8 && gaps[i - 1] < (small + large) / 2.0 {
            rows.last_mut()?.push(band);
        } else {
            rows.push(vec![band]);
        }
    }
    (rows.len() >= 3 && rows.iter().all(|r| r.len() == rows[0].len()))
        .then(|| rows.iter().map(|r| (r[0].0, r[r.len() - 1].1)).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(text: &str, left: f64, right: f64, top: f64, height: f64) -> Line {
        Line { text: text.into(), left, right, top, bottom: top + height }
    }

    #[test]
    fn stock_list_with_logos() {
        let mut lines = Vec::new();
        for (i, (logo, name, price, change)) in [
            ("NAVER", "네이버", "214,500", "v 1,500(-0.69%)"),
            ("KB", "KB금융", "128,300", "A 2,100(+1.66%)"),
            ("LG", "LG전자", "97,800", "A 4,400（+4.71%）"),
        ]
        .into_iter()
        .enumerate()
        {
            let y = i as f64 * 56.0;
            lines.push(line(price, 260.0, 325.0, y + 8.0, 20.0));
            lines.push(line(logo, 12.0, 38.0, y + 24.0, 8.0));
            lines.push(line(name, 52.0, 100.0, y + 18.0, 19.0));
            lines.push(line(change, 230.0, 325.0, y + 30.0, 14.0));
        }
        assert_eq!(
            table(&lines).unwrap(),
            [["네이버", "214,500", "-1,500", "-0.69%"], ["KB금융", "128,300", "+2,100", "+1.66%"], ["LG전자", "97,800", "+4,400", "+4.71%"]]
        );
    }

    #[test]
    fn two_line_records_are_grouped() {
        let mut lines = Vec::new();
        for (i, (a, b, c, d)) in [("편의점", "12.24 14:03", "-4,500원", "95,500원"), ("월급", "12.25 09:00", "+100원", "95,600원"), ("카페", "12.25 10:20", "-600원", "95,000원")]
            .into_iter()
            .enumerate()
        {
            let y = i as f64 * 56.0;
            lines.push(line(a, 14.0, 60.0, y + 8.0, 19.0));
            lines.push(line(b, 14.0, 80.0, y + 31.0, 14.0));
            lines.push(line(c, 260.0, 325.0, y + 8.0, 19.0));
            lines.push(line(d, 270.0, 325.0, y + 31.0, 14.0));
        }
        assert_eq!(table(&lines).unwrap()[1], ["월급", "12.25 09:00", "+100원", "95,600원"]);
    }

    #[test]
    fn web_list_that_only_looks_like_a_table() {
        let mut lines = vec![
            line("통화명", 10.0, 50.0, 4.0, 14.0), line("기준율", 160.0, 200.0, 4.0, 14.0),
            line("전일대비", 300.0, 350.0, 4.0, 14.0), line("살 때", 420.0, 450.0, 4.0, 14.0),
        ];
        for (i, (name, rate, change, percent, buy)) in [
            ("남아프리카", "75.20", "0.10", "(-0.13%)", "81.21"), ("네팔", "8.97", "0.04", "(-0.44%)", "N/A"),
            ("노르웨이", "134.21", "0.48", "(-0.36%)", "N/A"), ("러시아", "16.27", "0.11", "(+0.68%)", "17.81"),
        ].into_iter().enumerate() {
            let y = 40.0 + i as f64 * 40.0;
            lines.extend([
                line(name, 40.0, 100.0, y, 18.0), line(rate, 150.0, 200.0, y, 18.0), line(change, 260.0, 290.0, y, 18.0),
                line(percent, 293.0, 350.0, y, 18.0), line(buy, 400.0, 450.0, y, 18.0),
            ]);
        }
        let mut table = grid(&lines).unwrap();
        columns::split(&mut table);
        assert_eq!(table[0], ["통화명", "기준율", "전일대비", "", "살 때"]);
        assert_eq!(table[2], ["네팔", "8.97", "-0.04", "-0.44%", "N/A"]);
        assert_eq!(table.len(), 5);
        let cards: Vec<_> = (0..9).map(|i| line("기사 제목", (i % 3) as f64 * 100.0, (i % 3) as f64 * 100.0 + 60.0, (i / 3) as f64 * 40.0, 18.0)).collect();
        assert!(grid(&cards).is_none());
        assert!(grid(&[]).is_none());
    }

    #[test]
    fn text_and_code_are_not_tables() {
        let code: Vec<_> = (0..6)
            .flat_map(|i| [line(&(i + 1).to_string(), 5.0, 10.0, i as f64 * 20.0, 14.0), line("let a = 1", 30.0, 90.0, i as f64 * 20.0, 14.0)])
            .collect();
        assert!(table(&code).is_none());
        let text: Vec<_> = (0..6).map(|i| line("긴 문장입니다", 5.0, 200.0, i as f64 * 20.0, 14.0)).collect();
        assert!(table(&text).is_none());
        assert!(table(&[]).is_none());
    }
}
