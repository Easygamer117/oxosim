use std::collections::VecDeque;
use std::sync::{Mutex, PoisonError};

const MAX_LINES: usize = 1000;

#[derive(Debug, Default)]
pub struct Log(Mutex<Lines>);

#[derive(Debug, Default)]
struct Lines {
    complete: VecDeque<String>,
    current: Vec<u8>,
}

impl Log {
    /// Text can arrive in pieces that even split characters.
    pub fn write(&self, text: &[u8]) {
        let mut lines = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        for part in text.split_inclusive(|&byte| byte == b'\n') {
            lines.current.extend(part);
            if part.ends_with(b"\n") {
                let line = std::mem::take(&mut lines.current);
                lines.complete.push_back(decode(&line));
                if lines.complete.len() > MAX_LINES {
                    lines.complete.pop_front();
                }
            }
        }
    }

    pub fn lines(&self) -> Vec<String> {
        let lines = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let current = Some(decode(&lines.current)).filter(|line| !line.is_empty());
        lines.complete.iter().cloned().chain(current).collect()
    }
}

fn decode(line: &[u8]) -> String {
    let text = String::from_utf8_lossy(line);
    text.trim_end_matches(['\r', '\n']).to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joins_partial_writes() {
        let log = Log::default();
        log.write(b"a\xc3");
        log.write(b"\xa4b\r\nc\n\nd");
        assert_eq!(log.lines(), ["aäb", "c", "", "d"]);
    }

    #[test]
    fn forgets_old_lines() {
        let log = Log::default();
        for i in 0..=MAX_LINES {
            log.write(format!("{i}\n").as_bytes());
        }
        assert_eq!(log.lines().len(), MAX_LINES);
        assert_eq!(log.lines()[0], "1");
    }
}
