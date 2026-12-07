use chrono::{SecondsFormat, Utc};
use uuid::Uuid;

const SHORT_ID_LENGTH: usize = 8;

/// Replaces `{{uuid}}`, `{{uuidv7}}`, `{{shortId}}` and `{{now}}` with fresh values,
/// a new one for every occurrence. Other placeholders stay as they are.
pub fn fill(text: &str) -> String {
    let mut filled = String::with_capacity(text.len());
    let mut rest = text;

    while let Some(start) = rest.find("{{") {
        let Some(length) = rest[start..].find("}}") else {
            break;
        };
        let placeholder = &rest[start..start + length + 2];
        filled.push_str(&rest[..start]);
        filled.push_str(&value(&placeholder[2..length]).unwrap_or_else(|| placeholder.to_string()));
        rest = &rest[start + length + 2..];
    }

    filled.push_str(rest);
    filled
}

fn value(name: &str) -> Option<String> {
    match name.trim() {
        "uuid" => Some(Uuid::new_v4().to_string()),
        "uuidv7" => Some(Uuid::now_v7().to_string()),
        "shortId" => Some(
            std::iter::repeat_with(fastrand::alphanumeric)
                .take(SHORT_ID_LENGTH)
                .collect(),
        ),
        "now" => Some(Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fill() {
        struct TestCase {
            name: &'static str,
            given_text: &'static str,
            expected_length: usize,
        }

        let test_cases = vec![
            TestCase {
                name: "success: uuid",
                given_text: r#""{{uuid}}""#,
                expected_length: 38,
            },
            TestCase {
                name: "success: uuidv7",
                given_text: r#""{{uuidv7}}""#,
                expected_length: 38,
            },
            TestCase {
                name: "success: short id",
                given_text: r#""{{shortId}}""#,
                expected_length: 10,
            },
            TestCase {
                name: "success: now",
                given_text: r#""{{now}}""#,
                expected_length: 26,
            },
            TestCase {
                name: "success: keep unknown placeholders",
                given_text: r#""{{foo}}""#,
                expected_length: 9,
            },
            TestCase {
                name: "success: keep unclosed placeholders",
                given_text: r#""{{uuid""#,
                expected_length: 8,
            },
        ];

        for test_case in test_cases {
            let filled = fill(test_case.given_text);

            assert_eq!(
                filled.len(),
                test_case.expected_length,
                "{}",
                test_case.name
            );
        }
    }
}
