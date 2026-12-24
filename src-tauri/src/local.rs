//! 기기 내 모델(Apple Intelligence)로 요약하고 할 일을 뽑는다. 글은 이 Mac 밖으로 나가지 않는다.
use crate::{apple, translator::Task};

/// 한 번에 읽을 수 있는 양(4,096토큰)에서 지시문과 답의 자리를 뺀 크기. 영문 네 글자를 한 토큰으로 본다.
const PIECE: usize = 2000 * 4;
/// 너무 긴 글은 앞부분만 다룬다.
const MOST: usize = 8;

/// 줄 → 띄어쓰기 → 글자 순서로 자를 곳을 찾는다.
fn pieces(text: &str, limit: usize) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = text.trim();
    while !rest.is_empty() {
        let mut size = 0;
        let end = rest
            .char_indices()
            .find(|(_, c)| {
                size += if c.is_ascii() { 1 } else { 4 };
                size > limit
            })
            .map_or(rest.len(), |(at, _)| at);
        let cut = if end == rest.len() {
            end
        } else {
            let head = &rest[..end];
            head.rfind('\n').or_else(|| head.rfind(' ')).filter(|at| *at > end / 2).unwrap_or(end)
        };
        out.push(rest[..cut].trim());
        rest = rest[cut..].trim_start();
    }
    out
}

/// 답과, 글이 길어 뒷부분을 뺐는지를 돌려준다. `wanted` 가 거짓이면 그만둔다.
pub fn analyze(task: Task, text: &str, system: &str, wanted: impl Fn() -> bool) -> Result<(Vec<String>, bool), String> {
    let structured = task == Task::Tasks;
    let all = pieces(text, PIECE);
    let mut replies = Vec::new();
    for piece in all.iter().take(MOST) {
        if !wanted() {
            return Err(String::new());
        }
        replies.push(apple::respond(system, piece, structured)?);
    }
    if task == Task::Summary && replies.len() > 1 {
        replies = vec![apple::respond(system, &replies.join("\n"), false)?];
    }
    Ok((replies, all.len() > MOST))
}

/// 글을 다듬는다. 긴 글은 나눠 고친 뒤 잇는다.
pub fn rewrite(text: &str, system: &str, wanted: impl Fn() -> bool) -> Result<(String, bool), String> {
    let all = pieces(text, PIECE);
    let mut replies = Vec::new();
    for piece in all.iter().take(MOST) {
        if !wanted() {
            return Err(String::new());
        }
        replies.push(apple::respond(system, piece, false)?);
    }
    Ok((replies.join("\n"), all.len() > MOST))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_text_is_split_without_losing_anything() {
        let text = format!("{}\n{}", "word ".repeat(300), "가나다 라마바\n".repeat(100));
        let parts = pieces(&text, 400);
        assert!(parts.len() > 3);
        assert!(parts.iter().all(|p| !p.is_empty() && p.chars().map(|c| if c.is_ascii() { 1 } else { 4 }).sum::<usize>() <= 400));
        let bare = |s: &str| s.split_whitespace().collect::<String>();
        assert_eq!(bare(&parts.concat()), bare(&text));
        assert_eq!(pieces(&"가".repeat(250), 400).len(), 3); // 띄어쓰기가 없어도 멈추지 않는다
        assert_eq!(pieces("짧은 글", 400), ["짧은 글"]);
        assert!(pieces(" \n", 400).is_empty());
    }
}
