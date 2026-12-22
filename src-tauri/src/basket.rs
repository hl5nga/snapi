//! "더 담기": 여러 번 읽은 글과 표를 하나로 잇는다.

use crate::clip::Block;

pub const LIMIT: usize = 30;

enum Unit {
    /// (줄, 새 문단의 첫 줄)
    Line(String, bool),
    Row(Vec<String>),
}

impl Unit {
    fn same(&self, other: &Unit) -> bool {
        match (self, other) {
            (Unit::Line(a, _), Unit::Line(b, _)) => a.trim() == b.trim(),
            (Unit::Row(a), Unit::Row(b)) => a == b,
            _ => false,
        }
    }
}

fn units(blocks: &[Block]) -> Vec<Unit> {
    let mut out = Vec::new();
    for block in blocks {
        if let Some(rows) = &block.rows {
            out.extend(rows.iter().cloned().map(Unit::Row));
        } else if let Some(text) = &block.text {
            out.extend(text.lines().enumerate().map(|(i, l)| Unit::Line(l.to_string(), i == 0)));
        }
    }
    out
}

/// 열 수가 같은 표는 잇고, 반복된 머리글과 경계에서 겹친 줄은 한 번만 남긴다.
pub fn merge(items: &[Vec<Block>]) -> Vec<Block> {
    let mut all: Vec<Unit> = Vec::new();
    for item in items {
        let mut next = units(item);
        // 끝에 있는 표의 머리글이 다음 것에도 있으면 뺀다.
        if let (Some(Unit::Row(last)), Some(Unit::Row(first))) = (all.last(), next.first()) {
            let width = last.len();
            let header = all.iter().rev().map_while(|u| match u {
                Unit::Row(r) if r.len() == width => Some(r),
                _ => None,
            });
            if header.last() == Some(first) {
                next.remove(0);
            }
        }
        // 화면을 겹쳐 읽으면 앞의 끝과 뒤의 처음이 같다.
        let overlap = (1..=all.len().min(next.len()))
            .rev()
            .find(|&n| all[all.len() - n..].iter().zip(&next[..n]).all(|(a, b)| a.same(b)))
            .unwrap_or(0);
        all.extend(next.into_iter().skip(overlap));
    }

    let mut blocks: Vec<Block> = Vec::new();
    for unit in all {
        match unit {
            Unit::Row(row) => match blocks.last_mut().and_then(|b| b.rows.as_mut()) {
                Some(rows) if rows[0].len() == row.len() => rows.push(row),
                _ => blocks.push(Block { text: None, rows: Some(vec![row]) }),
            },
            Unit::Line(line, start) => match blocks.last_mut().and_then(|b| b.text.as_mut()) {
                Some(text) if !start => {
                    text.push('\n');
                    text.push_str(&line);
                }
                _ => blocks.push(Block { text: Some(line), rows: None }),
            },
        }
    }
    blocks
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clip::plain;

    fn text(value: &str) -> Vec<Block> {
        vec![Block { text: Some(value.into()), rows: None }]
    }

    fn table(rows: &[&[&str]]) -> Vec<Block> {
        let rows = rows.iter().map(|r| r.iter().map(|c| c.to_string()).collect()).collect();
        vec![Block { text: None, rows: Some(rows) }]
    }

    #[test]
    fn overlapping_lines_appear_once() {
        assert_eq!(plain(&merge(&[text("a\nb\nc"), text("b\nc\nd")])), "a\nb\nc\nd");
        assert_eq!(plain(&merge(&[text("a"), text("b")])), "a\n\nb");
    }

    #[test]
    fn tables_join_without_repeated_header_or_rows() {
        let first = table(&[&["n", "v"], &["a", "1"], &["b", "2"]]);
        let second = table(&[&["n", "v"], &["b", "2"], &["c", "3"]]);
        assert_eq!(plain(&merge(&[first, second])), "n\tv\na\t1\nb\t2\nc\t3");
    }

    #[test]
    fn different_widths_and_text_stay_separate() {
        let merged = merge(&[table(&[&["a", "b"]]), table(&[&["x"]]), text("memo")]);
        assert_eq!(merged.len(), 3);
    }
}
