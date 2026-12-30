//! 한글로 받아써진 영어 낱말("버튼")을 영어("button")로 바꾼다. 사전은 두지 않는다.
//! 낱말마다 Apple 번역에 물어보고, 번역의 발음이 한글과 비슷할 때만 영어 낱말로 본다("이번 → this time"은 버린다).
use std::collections::HashMap;

/// 낱말 뒤에 붙는 조사와 "하다"의 끝. 떼어 보고 낱말을 찾는다. 긴 것부터.
const ENDINGS: [&str; 26] = [
    "했습니다", "합니다", "합시다", "에서는", "에서", "으로", "에게", "부터", "까지", "이나", "하고", "해서", "해야",
    "은", "는", "이", "가", "을", "를", "에", "로", "의", "도", "만", "와", "과",
];
/// 번역이 발음만 비슷한 다른 낱말을 주는 것
const KNOWN: [(&str, &str); 1] = [("링크", "link")];
/// 발음이 이만큼 같아야 같은 낱말로 본다.
const ALIKE: f32 = 0.75;

fn hangul(c: char) -> bool {
    ('가'..='힣').contains(&c)
}

/// 낱말 하나를 (앞의 부호, 한글, 나머지)로 나눈다.
fn split(word: &str) -> (&str, &str, &str) {
    let start = word.find(hangul).unwrap_or(word.len());
    let length = word[start..].find(|c| !hangul(c)).unwrap_or(word.len() - start);
    (&word[..start], &word[start..start + length], &word[start + length..])
}

/// (어간, 끝). 통째로 본 것이 맨 앞이다. 한 글자 어간은 헷갈려서 보지 않는다.
fn stems(word: &str) -> impl Iterator<Item = (&str, &str)> {
    let whole = std::iter::once((word, ""));
    let cut = ENDINGS.iter().filter_map(move |end| word.strip_suffix(end).map(|stem| (stem, *end)));
    whole.chain(cut).filter(|(stem, _)| stem.chars().count() >= 2)
}

/// 소리의 뼈대: 비슷한 자음을 한 글자로 묶는다.
fn korean_sound(word: &str) -> Vec<char> {
    const FIRST: [&str; 19] = ["K", "K", "N", "T", "T", "L", "M", "P", "P", "S", "S", "", "S", "S", "S", "K", "T", "P", "H"];
    const LAST: [&str; 28] = [
        "", "K", "K", "K", "N", "N", "N", "T", "L", "K", "M", "P", "L", "T", "P", "L", "M", "P", "P", "T", "T", "N",
        "T", "T", "K", "T", "P", "T",
    ];
    squeeze(word.chars().filter(|&c| hangul(c)).flat_map(|c| {
        let code = c as usize - '가' as usize;
        FIRST[code / 588].chars().chain(LAST[code % 28].chars())
    }))
}

fn english_sound(word: &str) -> Vec<char> {
    let mut w: String = word.to_lowercase().chars().filter(char::is_ascii_alphabetic).collect();
    for (from, to) in [
        ("tion", "sn"), ("sion", "sn"), ("ture", "sr"), ("dge", "s"), ("igh", "i"), ("ph", "p"), ("sh", "s"),
        ("ch", "s"), ("th", "s"), ("ck", "k"), ("ng", "n"), ("qu", "k"), ("x", "ks"), ("ce", "se"), ("ci", "si"),
        ("cy", "sy"), ("ge", "se"),
    ] {
        w = w.replace(from, to);
    }
    let w: Vec<char> = w.chars().collect();
    squeeze(w.iter().enumerate().filter_map(|(at, &c)| match c {
        // 받침 자리의 r 은 소리 나지 않는다.
        'r' if !w.get(at + 1).is_some_and(|n| "aeiouy".contains(*n)) => None,
        'b' | 'f' | 'p' | 'v' => Some('P'),
        'c' | 'g' | 'k' | 'q' => Some('K'),
        'd' | 't' => Some('T'),
        'j' | 's' | 'z' => Some('S'),
        'l' | 'r' => Some('L'),
        'm' => Some('M'),
        'n' => Some('N'),
        'h' => Some('H'),
        _ => None,
    }))
}

fn squeeze(sounds: impl Iterator<Item = char>) -> Vec<char> {
    let mut out: Vec<char> = sounds.collect();
    out.dedup();
    out
}

/// 0(전혀 다름)부터 1(같음)까지
fn alike(korean: &str, english: &str) -> f32 {
    let (a, b) = (korean_sound(korean), english_sound(english));
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.iter().enumerate() {
        let mut corner = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let above = row[j + 1];
            row[j + 1] = (above + 1).min(row[j] + 1).min(corner + usize::from(x != y));
            corner = above;
        }
    }
    1.0 - row[b.len()] as f32 / a.len().max(b.len()) as f32
}

/// `translate` 는 낱말마다 영어 낱말 하나를 돌려준다(아니면 빈 글). 번역을 못 하면 None.
pub fn convert(text: &str, translate: impl FnOnce(&[String]) -> Option<Vec<String>>) -> Option<String> {
    let words: Vec<&str> = text.split(' ').collect();
    let mut asked: Vec<String> = words.iter().flat_map(|w| stems(split(w).1)).map(|(stem, _)| stem.to_string()).collect();
    asked.sort();
    asked.dedup();
    if asked.is_empty() {
        return Some(text.to_string());
    }
    let answers = translate(&asked)?;
    let found: HashMap<&str, &str> = asked.iter().map(String::as_str).zip(answers.iter().map(String::as_str)).collect();
    let out: Vec<String> = words
        .iter()
        .map(|word| {
            let (before, core, after) = split(word);
            let mut best: Option<(f32, &str, &str)> = None;
            for (stem, end) in stems(core) {
                let (score, english) = match KNOWN.iter().find(|(korean, _)| *korean == stem) {
                    Some((_, english)) => (1.0, *english),
                    None => {
                        let english = found.get(stem).copied().unwrap_or_default();
                        (alike(stem, english), english)
                    }
                };
                if score >= ALIKE && best.is_none_or(|(most, ..)| score > most) {
                    best = Some((score, english, end));
                }
            }
            match best {
                Some((_, english, end)) => format!("{before}{english}{end}{after}"),
                None => word.to_string(),
            }
        })
        .collect();
    Some(out.join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fake(words: &[String]) -> Option<Vec<String>> {
        let known = [
            ("토글", "toggle"), ("버튼", "button"), ("이번", "this time"), ("스프린트", "sprint"), ("버그", "bug"),
            ("픽스", "fix"), ("링크", "rink"), ("전환", "conversion"), ("바다", "sea"), ("서버", "server"),
        ];
        Some(words.iter().map(|w| known.iter().find(|(k, _)| k == w).map_or("", |(_, e)| e).to_string()).collect())
    }

    #[test]
    fn only_words_that_sound_alike_become_english() {
        assert_eq!(convert("전환 토글 버튼", fake).unwrap(), "전환 toggle button");
        assert_eq!(convert("이번 스프린트에서 버그를 픽스합시다.", fake).unwrap(), "이번 sprint에서 bug를 fix합시다.");
        assert_eq!(convert("(서버) 링크, 바다", fake).unwrap(), "(server) link, 바다");
    }

    #[test]
    fn nothing_to_ask_or_no_translation() {
        assert_eq!(convert("OK 123", |_| None).unwrap(), "OK 123");
        assert_eq!(convert("버튼", |_| None), None);
    }
}
