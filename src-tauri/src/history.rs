//! 최근 번역. 메모리에만 두고 앱을 끄면 사라진다.

const LIMIT: usize = 20;

/// 기록으로 넘어갈 때 버릴 것을 버리는 항목
pub trait Archive {
    /// 이미지, 비밀번호가 든 코드, 교체할 곳은 최신 결과에만 둔다.
    fn archive(&mut self);
}

pub struct History<T> {
    entries: Vec<T>, // 뒤가 최신
    at: usize,
}

/// 결과 창에 보여줄 위치 (1부터)
#[derive(Clone, Copy, serde::Serialize, Debug, PartialEq)]
pub struct Place {
    pub at: usize,
    pub count: usize,
}

impl<T: Archive + Clone> History<T> {
    pub const fn new() -> Self {
        Self { entries: Vec::new(), at: 0 }
    }

    pub fn push(&mut self, entry: T) {
        self.archive();
        if self.entries.len() == LIMIT {
            self.entries.remove(0);
        }
        self.entries.push(entry);
        self.at = self.entries.len() - 1;
    }

    pub fn archive(&mut self) {
        if let Some(last) = self.entries.last_mut() {
            last.archive();
        }
    }

    pub fn place(&self) -> Place {
        Place { at: (self.at + 1).min(self.entries.len()), count: self.entries.len() }
    }

    /// 0 이면 지금 자리, 음수면 이전, 양수면 다음 항목
    pub fn step(&mut self, step: i32) -> Option<T> {
        let last = self.entries.len().checked_sub(1)?;
        self.at = self.at.saturating_add_signed(step.signum() as isize).min(last);
        self.entries.get(self.at).cloned()
    }

    pub fn latest(&mut self) -> Option<T> {
        self.at = self.entries.len().checked_sub(1)?;
        self.step(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Debug, PartialEq)]
    struct Item(usize, bool);
    impl Archive for Item {
        fn archive(&mut self) {
            self.1 = false;
        }
    }

    #[test]
    fn steps_stay_inside_and_new_results_go_to_the_end() {
        let mut h = History::new();
        assert_eq!(h.step(-1), None);
        assert_eq!(h.latest(), None);
        assert_eq!(h.place(), Place { at: 0, count: 0 });
        for i in 0..3 {
            h.push(Item(i, true));
        }
        assert_eq!(h.step(1), Some(Item(2, true)));
        assert_eq!(h.step(-1), Some(Item(1, false)));
        assert_eq!(h.step(-1), Some(Item(0, false)));
        assert_eq!(h.step(-1), Some(Item(0, false)));
        assert_eq!(h.place(), Place { at: 1, count: 3 });
        h.push(Item(3, true));
        assert_eq!(h.place(), Place { at: 4, count: 4 });
    }

    #[test]
    fn oldest_entries_are_dropped() {
        let mut h = History::new();
        for i in 0..LIMIT + 5 {
            h.push(Item(i, true));
        }
        assert_eq!(h.place().count, LIMIT);
        assert_eq!(h.entries[0].0, 5);
        assert_eq!(h.latest(), Some(Item(LIMIT + 4, true)));
    }
}
