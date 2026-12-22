//! 읽은 표를 CSV 나 Excel 파일로 저장한다.

use crate::clip::{self, Block};
use std::{
    fs::OpenOptions,
    io::Write,
    path::{Path, PathBuf},
};

fn tables(blocks: &[Block]) -> Vec<&Vec<Vec<String>>> {
    blocks.iter().filter_map(|b| b.rows.as_ref()).filter(|r| !r.is_empty()).collect()
}

/// Excel 이 한글·베트남어를 읽도록 BOM 을 붙인다.
fn csv(rows: &[Vec<String>]) -> Vec<u8> {
    let mut out = String::from('\u{feff}');
    for row in rows {
        let cells: Vec<_> = row.iter().map(|c| format!("\"{}\"", clip::one_line(c).replace('"', "\"\""))).collect();
        out.push_str(&cells.join(","));
        out.push_str("\r\n");
    }
    out.into_bytes()
}

/// 표마다 시트 하나. 모든 칸을 글자로 넣어 앞자리 0 과 긴 번호를 지키고 수식이 되지 않게 한다.
fn xlsx(tables: &[&Vec<Vec<String>>]) -> Result<Vec<u8>, String> {
    let mut book = rust_xlsxwriter::Workbook::new();
    for rows in tables {
        let sheet = book.add_worksheet();
        for (r, row) in rows.iter().enumerate() {
            for (c, cell) in row.iter().enumerate() {
                sheet.write_string(r as u32, c as u16, cell).map_err(|e| e.to_string())?;
            }
        }
        sheet.autofit();
    }
    book.save_to_buffer().map_err(|e| e.to_string())
}

/// 사용자가 고른 `path` 에 저장한다. CSV 의 나머지 표는 옆에 새 이름으로 만들고 덮어쓰지 않는다.
pub fn save(blocks: &[Block], excel: bool, path: &Path) -> Result<(), String> {
    let tables = tables(blocks);
    if tables.is_empty() {
        return Err("no table".into());
    }
    let error = |e: std::io::Error| e.to_string();
    if excel {
        return std::fs::write(path, xlsx(&tables)?).map_err(error);
    }
    std::fs::write(path, csv(tables[0])).map_err(error)?;
    let mut number = 1;
    for rows in &tables[1..] {
        loop {
            number += 1;
            match OpenOptions::new().write(true).create_new(true).open(sibling(path, number)) {
                Ok(mut file) => {
                    file.write_all(&csv(rows)).map_err(error)?;
                    break;
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(error(e)),
            }
        }
    }
    Ok(())
}

fn sibling(path: &Path, number: usize) -> PathBuf {
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    path.with_file_name(format!("{stem}-{number}.csv"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block(rows: &[&[&str]]) -> Block {
        Block { text: None, rows: Some(rows.iter().map(|r| r.iter().map(|c| c.to_string()).collect()).collect()) }
    }

    #[test]
    fn csv_has_bom_quotes_and_no_formulas() {
        let out = String::from_utf8(csv(block(&[&["=1+1", "a\"b", "007"]]).rows.as_ref().unwrap())).unwrap();
        assert_eq!(out, "\u{feff}\"'=1+1\",\"a\"\"b\",\"007\"\r\n");
    }

    #[test]
    fn extra_tables_never_overwrite() {
        let dir = std::env::temp_dir().join(format!("snapi-save-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("t-2.csv"), "mine").unwrap();
        let blocks = [block(&[&["a"]]), block(&[&["b"]])];
        save(&blocks, false, &dir.join("t.csv")).unwrap();
        assert_eq!(std::fs::read_to_string(dir.join("t-2.csv")).unwrap(), "mine");
        assert!(dir.join("t-3.csv").exists());
        save(&blocks, true, &dir.join("t.xlsx")).unwrap();
        assert!(std::fs::read(dir.join("t.xlsx")).unwrap().starts_with(b"PK"));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
