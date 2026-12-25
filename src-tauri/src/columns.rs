//! 한 칸에 여러 줄이 쌓인 목록형 화면(증권, 거래 내역, 상품 목록)을 열로 나눈다.
//! `▲ 3,100(+1.71%)` 처럼 한 줄에 붙은 증감과 등락률도 나눈다.
//! 대부분의 행이 같은 모양이고 숫자 줄이 있을 때만 나눈다. 주소처럼 글만 여러 줄이면 그대로 둔다.

/// 모든 행의 길이가 같아야 한다.
pub fn split(rows: &mut [Vec<String>]) {
    let width = rows.first().map_or(0, Vec::len);
    for column in (0..width).rev() {
        if let Some(parts) = stacked(rows, column) {
            for (row, cells) in rows.iter_mut().zip(parts) {
                row.splice(column..=column, cells);
            }
        }
    }
}

fn mostly(part: usize, whole: usize) -> bool {
    part * 5 >= whole * 4
}

/// 나눌 만한 열이면 행마다 새 칸들을 돌려준다.
fn stacked(rows: &[Vec<String>], column: usize) -> Option<Vec<Vec<String>>> {
    let cells: Vec<Vec<&str>> = rows
        .iter()
        .map(|r| r[column].lines().map(str::trim).filter(|l| !l.is_empty()).collect())
        .collect();
    let count = cells.iter().map(Vec::len).max().filter(|n| (1..=4).contains(n))?;
    let same: Vec<_> = cells.iter().filter(|c| c.len() == count).collect();
    // 첫 행의 한 줄짜리 칸은 머리글일 수 있어 세지 않는다.
    let filled = cells.iter().enumerate().filter(|(i, c)| !c.is_empty() && !(*i == 0 && c.len() == 1 && change(c[0]).is_none())).count();
    let same: Vec<_> = same.into_iter().filter(|c| count > 1 || c.as_slice() != cells[0] || change(c[0]).is_some()).collect();
    if same.len() < 3 || !mostly(same.len(), filled) {
        return None;
    }
    let most = |test: &dyn Fn(&str) -> bool, line: usize| mostly(same.iter().filter(|c| test(c[line])).count(), same.len());
    let changes: Vec<bool> = (0..count).map(|i| most(&|l| change(l).is_some(), i)).collect();
    if !changes.contains(&true) && (count == 1 || !(0..count).any(|i| most(&|l| number(l), i))) {
        return None;
    }
    Some(
        cells
            .iter()
            .zip(rows)
            .map(|(lines, row)| {
                let mut out = Vec::new();
                for (i, &is_change) in changes.iter().enumerate() {
                    let line = lines.get(i).copied().unwrap_or("");
                    if !is_change {
                        out.push(line.to_string());
                        continue;
                    }
                    match change(line) {
                        Some(found) => {
                            let prices: Vec<f64> = row.iter().flat_map(|c| c.lines()).filter_map(value).collect();
                            let (amount, percent) = found.cells(&prices);
                            out.extend([amount, percent]);
                        }
                        None => out.extend([line.to_string(), String::new()]),
                    }
                }
                out
            })
            .collect(),
    )
}

/// 웹 페이지에서는 `▼` `0.10` `(-0.13%)` 가 따로 떨어져 온다. 이으면 증감이 되는 줄들을 한 줄로 만든다.
pub fn rejoin(lines: Vec<String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut at = 0;
    while at < lines.len() {
        let end = (at + 2..=(at + 3).min(lines.len())).rev().find(|&end| change(&lines[at..end].concat()).is_some());
        let end = end.unwrap_or(at + 1);
        out.push(lines[at..end].concat());
        at = end;
    }
    out
}

/// 숫자, 금액, 날짜, 시각처럼 숫자로 된 줄
pub fn number(line: &str) -> bool {
    line.contains(|c: char| c.is_ascii_digit())
        && line.chars().all(|c| c.is_ascii_digit() || c.is_whitespace() || ",.+-−%()/:₩$€¥₫원".contains(c))
}

fn value(text: &str) -> Option<f64> {
    let digits: String = text.chars().filter(|c| !(c.is_whitespace() || ",₩$€¥₫원".contains(*c))).collect();
    digits.starts_with(|c: char| c.is_ascii_digit()).then(|| digits.parse().ok())?
}

/// `▲ 3,100(+1.71%)` 같은 증감
struct Change {
    amount: String,
    sign: &'static str,
    percent: String,
}

/// 화살표는 •, ·, 4, ₩ 처럼 잘못 읽히므로 방향은 괄호 안의 부호를 먼저 믿는다. 방향을 알 수 없으면 None.
fn change(line: &str) -> Option<Change> {
    let line = line.replace(['−', '–'], "-").replace('（', "(").replace('）', ")").replace("O(", "0(");
    let (left, right) = line.split_once('(')?;
    let right = right.trim().trim_end_matches(')').trim_end().strip_suffix('%')?.trim();
    let percent = right.trim_start_matches(['+', '-']);
    let left = left.trim().trim_end_matches('원').trim_end();
    let start = left.rfind(|c: char| !(c.is_ascii_digit() || c == ',' || c == '.')).map_or(0, |i| {
        i + left[i..].chars().next().map_or(0, char::len_utf8)
    });
    let (mark, amount) = left.split_at(start);
    let mark = mark.trim();
    if mark.chars().count() > 2 || mark.contains(['$', '€', '¥', '₫']) {
        return None;
    }
    let zero = value(amount)? == 0.0;
    value(percent)?;
    let arrow = if mark.contains(['▲', '△', '↑', '+']) || mark == "상승" {
        "+"
    } else if mark.contains(['▼', '▽', '↓', '-']) || mark == "하락" {
        "-"
    } else {
        ""
    };
    let signed = if right.starts_with('+') { "+" } else if right.starts_with('-') { "-" } else { "" };
    let sign = if signed.is_empty() { arrow } else { signed };
    if (!arrow.is_empty() && arrow != sign) || (sign.is_empty() && !zero) {
        return None;
    }
    Some(Change { amount: amount.to_string(), sign, percent: percent.to_string() })
}

impl Change {
    /// (증감, 등락률). 화살표가 숫자로 읽혀 앞에 붙었으면 금액과 등락률로 계산해 확인된 때만 뗀다.
    fn cells(&self, prices: &[f64]) -> (String, String) {
        let rest = self.amount.get(1..).unwrap_or("").trim_start_matches(',');
        let amount = if !self.fits(&self.amount, prices) && self.fits(rest, prices) { rest } else { &self.amount };
        (format!("{}{amount}", self.sign), format!("{}{}%", self.sign, self.percent))
    }

    fn fits(&self, amount: &str, prices: &[f64]) -> bool {
        let (Some(amount), Some(percent)) = (value(amount), value(&self.percent)) else { return false };
        let decimals = self.percent.split_once('.').map_or(0, |(_, d)| d.len());
        let slack = 1.01 / 10f64.powi(decimals as i32); // 반올림과 버림을 모두 받아들인다
        let amount = if self.sign == "-" { -amount } else { amount };
        prices.iter().any(|price| {
            let before = price - amount;
            before > 0.0 && ((amount / before * 100.0).abs() - percent).abs() < slack
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(rows: &[&[&str]]) -> Vec<Vec<String>> {
        let mut rows: Vec<Vec<String>> = rows.iter().map(|r| r.iter().map(|c| c.to_string()).collect()).collect();
        split(&mut rows);
        rows
    }

    #[test]
    fn stock_list_becomes_columns_and_misread_arrows_are_removed() {
        let rows = run(&[
            &["삼성전자", "183,900\n• 3,100(+1.71%)"],
            &["SK하이닉스", "1,175,000\n·2,000(-0.17%)"],
            &["현대차", "326,000\n49,500(+3.00%)"],
            &["제논", "24,250\n4 16,250(+203.13%)"],
            &["두산에너빌리티", "55,000\n▼ 900(−1.61%)"],
        ]);
        assert_eq!(
            rows,
            [
                ["삼성전자", "183,900", "+3,100", "+1.71%"],
                ["SK하이닉스", "1,175,000", "-2,000", "-0.17%"],
                ["현대차", "326,000", "+9,500", "+3.00%"],
                ["제논", "24,250", "+16,250", "+203.13%"],
                ["두산에너빌리티", "55,000", "-900", "-1.61%"],
            ]
        );
    }

    #[test]
    fn numbers_that_cannot_be_checked_stay_as_read() {
        // 계산이 맞지 않으면 숫자를 바꾸지 않는다.
        assert_eq!(change("49,500(+3.00%)").unwrap().cells(&[999.0]).0, "+49,500");
        assert_eq!(change("4,100(+4.27%)").unwrap().cells(&[100_100.0]).0, "+4,100");
        assert_eq!(change("0(0.00%)").unwrap().cells(&[]), ("0".into(), "0.00%".into()));
        // 방향을 모르거나 서로 다르면 나누지 않는다.
        assert!(change("• 3,100(1.71%)").is_none());
        assert!(change("▼ 3,100(+1.71%)").is_none());
        assert!(change("전일대비 3,100(+1.71%)").is_none());
        assert!(change("(+1.71%)").is_none());
    }

    #[test]
    fn a_change_in_its_own_column_is_split_and_checked_with_the_row() {
        let rows = run(&[
            &["채권명", "현재가", "전일대비", "기준 시간"],
            &["미국 국채 10년", "5.0280", "▼0.0004(-0.01%)", "실시간"],
            &["한국 국채 10년", "3.6440", "40.0050 (+0.14%)", "실시간"],
            &["일본 국채 10년", "2.7340", "₩0.0050(+0.18%)", "실시간"],
            &["중국 국채 10년", "1.5300", "O(0.00%)", "실시간"],
        ]);
        assert_eq!(rows[0], ["채권명", "현재가", "전일대비", "", "기준 시간"]);
        assert_eq!(rows[1][2..4], ["-0.0004", "-0.01%"]);
        assert_eq!(rows[2][2..4], ["+0.0050", "+0.14%"]);
        assert_eq!(rows[3][2..4], ["+0.0050", "+0.18%"]);
        assert_eq!(rows[4][2..4], ["0", "0.00%"]);
    }

    #[test]
    fn pieces_of_a_change_are_joined() {
        let join = |parts: &[&str]| rejoin(parts.iter().map(|p| p.to_string()).collect());
        assert_eq!(join(&["75.20", "하락", "0.10", "(-0.13%)"]), ["75.20", "하락0.10(-0.13%)"]);
        assert_eq!(join(&["0.10", "(-0.13%)"]), ["0.10(-0.13%)"]);
        assert_eq!(join(&["서울", "10.5"]), ["서울", "10.5"]);
        assert_eq!(change("하락0.10(0.13%)").unwrap().sign, "-");
    }

    #[test]
    fn a_row_that_differs_keeps_its_text() {
        let rows = run(&[
            &["이름", "현재가"],
            &["가", "1,000\n▲ 10(+1.01%)"],
            &["나", "2,000\n▲ 10(+0.50%)"],
            &["다", "3,000\n▲ 10(+0.33%)"],
            &["라", "4,000\n거래정지"],
            &["마", "5,000\n▲ 10(+0.20%)"],
        ]);
        assert_eq!(rows[0], ["이름", "현재가", "", ""]);
        assert_eq!(rows[4], ["라", "4,000", "거래정지", ""]);
        assert_eq!(rows[5], ["마", "5,000", "+10", "+0.20%"]);
    }

    #[test]
    fn other_lists_split_only_when_a_line_is_a_number() {
        let bank = run(&[&["편의점\n12.24 14:03", "-4,500원\n95,500원"], &["월급\n12.25 09:00", "+100원\n95,600원"], &["카페\n12.25 10:00", "-600원\n95,000원"]]);
        assert_eq!(bank[0], ["편의점", "12.24 14:03", "-4,500원", "95,500원"]);
        let text: &[&[&str]] = &[&["본사", "서울시 중구\n세종대로 1"], &["지사", "부산시 해운대구\n센텀로 2"], &["공장", "대구시 북구\n공단로 3"]];
        assert_eq!(run(text), text);
        // 두 행뿐이거나 줄 수가 들쭉날쭉하면 그대로 둔다.
        let few: &[&[&str]] = &[&["a", "1\n2"], &["b", "3\n4"]];
        assert_eq!(run(few), few);
        let mixed: &[&[&str]] = &[&["1\n2"], &["1\n2"], &["1\n2"], &["1"], &["1"], &["1"]];
        assert_eq!(run(mixed), mixed);
        split(&mut []);
    }
}
