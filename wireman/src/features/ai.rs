use crate::events::InternalStreamData;
use luna_grpc::describe::{comment, json_schema};
use luna_grpc::MethodDescriptor;
use std::process::{Output, Stdio};
use std::time::Duration;
use tokio::io::AsyncWriteExt;
use tokio::process::{Child, Command};
use tokio::sync::mpsc::Sender;

pub fn prompt(
    method: &MethodDescriptor,
    address: &str,
    instructions: Option<&str>,
    request: &str,
    input: &str,
) -> String {
    let schema = json_schema(&method.input());
    let schema = serde_json::to_string_pretty(&schema).unwrap_or_default();
    let task = if input.trim().is_empty() {
        "Fill in the request with realistic values."
    } else {
        input
    };

    let mut prompt = String::from(
        "You fill in a gRPC request. Reply with the request as one JSON object and nothing else.\n\
         The JSON must match the JSON Schema below. Keep the values that are already set unless the task asks otherwise.\n\n",
    );
    if let Some(instructions) = instructions.map(str::trim).filter(|text| !text.is_empty()) {
        prompt.push_str(&format!("Instructions:\n{instructions}\n\n"));
    }
    prompt.push_str(&format!("Method: {}\n", method.full_name()));
    if let Some(description) = comment(&method.parent_file(), method.path()) {
        prompt.push_str(&format!("{description}\n"));
    }
    prompt.push_str(&format!(
        "Server: {address}\n\n\
         JSON Schema of the request:\n{schema}\n\n\
         Current request:\n{request}\n\n\
         Task:\n{task}\n"
    ));
    prompt
}

/// Returns the JSON object in an answer, without code fences or text around it.
pub fn extract_json(answer: &str) -> Option<&str> {
    let start = answer.find('{')?;
    let end = answer.rfind('}')?;
    (start < end).then(|| &answer[start..=end])
}

pub async fn ask(
    command: String,
    timeout: Duration,
    prompt: String,
    sender: Sender<InternalStreamData>,
) {
    let result = match tokio::time::timeout(timeout, run(&command, &prompt)).await {
        Ok(result) => result,
        Err(_) => Err(format!(
            "`{command}` timed out after {}s",
            timeout.as_secs()
        )),
    };
    let _ = sender.send(InternalStreamData::Ai(result)).await;
}

async fn run(command: &str, prompt: &str) -> Result<String, String> {
    let child = shell(command)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|err| format!("Failed to run `{command}`: {err}"))?;
    let mut running = Running(child.id());

    let output = answer(child, prompt).await;
    running.0 = None;

    let output = output.map_err(|err| err.to_string())?;
    if !output.status.success() {
        let errors = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "`{command}` failed ({}): {}",
            output.status,
            errors.trim()
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

async fn answer(mut child: Child, prompt: &str) -> std::io::Result<Output> {
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(prompt.as_bytes()).await?;
    }
    child.wait_with_output().await
}

// Stops everything the command started, like the programs of a pipe, when it is cancelled.
struct Running(Option<u32>);

impl Drop for Running {
    fn drop(&mut self) {
        #[cfg(unix)]
        if let Some(group) = self.0.and_then(|id| libc::pid_t::try_from(id).ok()) {
            // SAFETY: killpg only sends a signal to the process group of the command.
            unsafe { libc::killpg(group, libc::SIGTERM) };
        }
    }
}

#[cfg(not(windows))]
fn shell(command: &str) -> Command {
    let mut shell = Command::new("sh");
    shell.arg("-c").arg(command).process_group(0);
    shell
}

#[cfg(windows)]
fn shell(command: &str) -> Command {
    let mut shell = Command::new("cmd");
    shell.arg("/C").arg(command);
    shell
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_json() {
        struct TestCase {
            name: &'static str,
            given_answer: &'static str,
            expected_json: Option<&'static str>,
        }

        let test_cases = vec![
            TestCase {
                name: "success: plain json",
                given_answer: r#"{"name": "luna"}"#,
                expected_json: Some(r#"{"name": "luna"}"#),
            },
            TestCase {
                name: "success: json in a code fence",
                given_answer: "```json\n{\"name\": \"luna\"}\n```\n",
                expected_json: Some(r#"{"name": "luna"}"#),
            },
            TestCase {
                name: "success: text around the json",
                given_answer: "Here is the request:\n{\"items\": [{\"id\": 1}]}\nHope it helps.",
                expected_json: Some(r#"{"items": [{"id": 1}]}"#),
            },
            TestCase {
                name: "failure: no json",
                given_answer: "I can't help with that.",
                expected_json: None,
            },
        ];

        for test_case in test_cases {
            let json = extract_json(test_case.given_answer);

            assert_eq!(json, test_case.expected_json, "{}", test_case.name);
        }
    }
}
