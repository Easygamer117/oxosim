use std::collections::VecDeque;
use std::sync::{Mutex, PoisonError};

const MAX_LINES: usize = 1000;

#[derive(Debug, Default)]
pub struct Log(Mutex<Lines>);

#[derive(Debug, Default)]
struct Lines {
    complete: VecDeque<String>,
    current: String,
}

impl Log {
    pub fn write(&self, text: &str) {
        let mut lines = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        for part in text.split_inclusive('\n') {
            lines.current += part.trim_end_matches(['\r', '\n']);
            if part.ends_with('\n') {
                let line = std::mem::take(&mut lines.current);
                lines.complete.push_back(line);
                if lines.complete.len() > MAX_LINES {
                    lines.complete.pop_front();
                }
            }
        }
    }

    pub fn lines(&self) -> Vec<String> {
        let lines = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let current = Some(&lines.current).filter(|line| !line.is_empty());
        lines.complete.iter().chain(current).cloned().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joins_partial_writes() {
        let log = Log::default();
        log.write("a");
        log.write("b\nc\n\nd");
        assert_eq!(log.lines(), ["ab", "c", "", "d"]);
    }

    #[test]
    fn forgets_old_lines() {
        let log = Log::default();
        for i in 0..=MAX_LINES {
            log.write(&format!("{i}\n"));
        }
        assert_eq!(log.lines().len(), MAX_LINES);
        assert_eq!(log.lines()[0], "1");
    }
}
