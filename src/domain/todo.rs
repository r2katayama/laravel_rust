/// ToDo のタイトルの最大長(文字数)。
pub const TITLE_MAX_LENGTH: usize = 100;

/// ToDo のタイトルとして受け付けられない理由。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TitleError {
    Blank,
    TooLong,
}

/// `raw` の前後の空白を除き、ToDo のタイトルとして返す。
///
/// 空白しか残らない場合は [`TitleError::Blank`] を、[`TITLE_MAX_LENGTH`] 文字を
/// 超える場合は [`TitleError::TooLong`] を返す。
pub fn normalize_title(raw: &str) -> Result<String, TitleError> {
    let title = raw.trim();

    if title.is_empty() {
        return Err(TitleError::Blank);
    }
    if title.chars().count() > TITLE_MAX_LENGTH {
        return Err(TitleError::TooLong);
    }

    Ok(title.to_owned())
}

/// `now` の時点で完了にした ToDo の完了日時を返す。
///
/// `completed_at` は ToDo の現在の完了日時で、未完了なら `None` を渡す。
/// すでに完了している ToDo は、最初に完了した日時を保つ。
///
/// 日時の型 `T` は呼び出し側が選ぶ。
pub fn complete<T>(completed_at: Option<T>, now: T) -> T {
    // 日時の型を固定するとフレームワークの時刻型に依存するため、型引数で受ける...
    completed_at.unwrap_or(now)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_title_is_trimmed() {
        assert_eq!(normalize_title("  牛乳を買う\n"), Ok("牛乳を買う".to_owned()));
        assert_eq!(
            normalize_title("\u{3000}牛乳を買う\u{3000}"),
            Ok("牛乳を買う".to_owned())
        );
    }

    #[test]
    fn inner_whitespace_of_a_title_is_kept() {
        assert_eq!(normalize_title("牛乳を 買う"), Ok("牛乳を 買う".to_owned()));
    }

    #[test]
    fn a_blank_title_is_rejected() {
        assert_eq!(normalize_title(""), Err(TitleError::Blank));
        assert_eq!(normalize_title(" \t\n"), Err(TitleError::Blank));
        assert_eq!(normalize_title("\u{3000}"), Err(TitleError::Blank));
    }

    #[test]
    fn a_title_may_be_as_long_as_the_maximum_length() {
        let longest = "あ".repeat(TITLE_MAX_LENGTH);

        assert_eq!(normalize_title(&longest), Ok(longest.clone()));
        assert_eq!(normalize_title(&format!("{longest}あ")), Err(TitleError::TooLong));
    }

    #[test]
    fn the_length_of_a_title_is_counted_after_trimming() {
        let longest = "a".repeat(TITLE_MAX_LENGTH);

        assert_eq!(normalize_title(&format!("  {longest}  ")), Ok(longest));
    }

    #[test]
    fn completing_an_incomplete_todo_uses_the_current_time() {
        assert_eq!(complete(None, 20), 20);
    }

    #[test]
    fn completing_a_completed_todo_keeps_the_first_completion_time() {
        assert_eq!(complete(Some(10), 20), 10);
    }
}
