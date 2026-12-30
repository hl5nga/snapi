//! 받아써 넣은 글의 기록과, 그것을 다시 부르는 말. 기록은 메모리에만 두고 앱을 끄면 사라진다.
use std::collections::VecDeque;

const MOST: usize = 10;
/// 화면 아래 목록에 보여주는 개수
pub const LISTED: usize = 5;

#[derive(Default)]
pub struct History(VecDeque<String>);

impl History {
    pub fn push(&mut self, text: String) {
        self.0.push_front(text);
        self.0.truncate(MOST);
    }

    /// 1 이 가장 최근
    pub fn get(&self, back: usize) -> Option<String> {
        self.0.get(back.checked_sub(1)?).cloned()
    }

    pub fn recent(&self) -> Vec<String> {
        self.0.iter().take(LISTED).cloned().collect()
    }
}

#[derive(Debug, PartialEq)]
pub enum Command {
    Recall(usize),
    List,
}

/// 말 전체가 정해진 표현일 때만 명령이다. 문장 속의 "이전 거"는 평소처럼 받아쓴다.
pub fn command(heard: &str) -> Option<Command> {
    let said: String = heard.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_lowercase();
    match said.as_str() {
        "목록" | "목록보여줘" | "history" | "showhistory" | "lịchsử" => return Some(Command::List),
        "previous" | "previousone" | "theonebefore" | "câutrước" => return Some(Command::Recall(1)),
        "secondprevious" => return Some(Command::Recall(2)),
        "thirdprevious" => return Some(Command::Recall(3)),
        _ => {}
    }
    let before = ["거", "것", "꺼"].iter().find_map(|end| said.strip_suffix(end))?;
    if before == "이전" || before == "방금" {
        return Some(Command::Recall(1));
    }
    // "전 꺼", "전전 꺼", "전전전 꺼". 인식기가 "거"나 "것"으로 적기도 한다.
    let count = before.chars().count();
    if (1..=MOST).contains(&count) && before.chars().all(|c| c == '전') {
        return Some(Command::Recall(count));
    }
    // "두 번째 전", "3번째 전"
    let nth = before.strip_suffix("번째전")?;
    let words = ["첫", "두", "세", "네", "다섯", "여섯", "일곱", "여덟", "아홉", "열"];
    let n = words.iter().position(|w| *w == nth).map(|i| i + 1).or_else(|| nth.parse().ok())?;
    (1..=MOST).contains(&n).then_some(Command::Recall(n))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_whole_phrase_is_a_command() {
        for (said, back) in [("전 꺼.", 1), ("전 거", 1), ("전 전 꺼", 2), ("전전전 꺼", 3), ("이전 거.", 1), ("방금 거", 1), ("전전 거", 2), ("전 전 전 거", 3), ("두 번째 전 거", 2), ("3번째 전 것", 3)] {
            assert_eq!(command(said), Some(Command::Recall(back)), "{said}");
        }
        assert_eq!(command("목록."), Some(Command::List));
        for said in ["이전 거 확인해 주세요", "그 전에 먹은 거", "목록을 정리했습니다", "전", "거", "꺼", "전부 꺼"] {
            assert_eq!(command(said), None, "{said}");
        }
    }

    #[test]
    fn newest_comes_first_and_old_ones_drop() {
        let mut history = History::default();
        assert_eq!(history.get(1), None);
        for n in 1..=12 {
            history.push(n.to_string());
        }
        assert_eq!(history.get(1).as_deref(), Some("12"));
        assert_eq!(history.get(10).as_deref(), Some("3"));
        assert_eq!(history.get(11), None);
        assert_eq!(history.get(0), None);
        assert_eq!(history.recent(), ["12", "11", "10", "9", "8"]);
    }
}
