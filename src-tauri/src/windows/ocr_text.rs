/// 중국어·일본어는 한 글자씩 나뉘어 오므로 사이를 띄우지 않는다.
pub fn join(words: &[String]) -> String {
    let unspaced = |c: Option<char>| c.is_some_and(|c| matches!(c as u32, 0x3000..=0x30FF | 0x3400..=0x9FFF | 0xFF00..=0xFFEF));
    let mut line = String::new();
    for word in words {
        if !line.is_empty() && !(unspaced(line.chars().last()) && unspaced(word.chars().next())) {
            line.push(' ');
        }
        line.push_str(word);
    }
    line
}

#[cfg(test)]
mod tests {
    #[test]
    fn chinese_and_japanese_are_not_spaced() {
        let join = |words: &[&str]| super::join(&words.iter().map(|w| w.to_string()).collect::<Vec<_>>());
        assert_eq!(join(&["今", "日", "は", "Snapi", "を"]), "今日は Snapi を");
        assert_eq!(join(&["회의", "시작"]), "회의 시작");
    }
}
