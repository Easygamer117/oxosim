use std::sync::mpsc::SyncSender;

/// Splits the output of a program into lines. It can arrive in pieces that even
/// split characters.
pub struct LineSender {
    lines: SyncSender<String>,
    current: Vec<u8>,
}

impl LineSender {
    pub fn new(lines: SyncSender<String>) -> Self {
        Self {
            lines,
            current: Vec::new(),
        }
    }

    pub fn write(&mut self, text: &[u8]) {
        for part in text.split_inclusive(|&byte| byte == b'\n') {
            self.current.extend(part);
            if part.ends_with(b"\n") {
                self.send();
            }
        }
    }

    fn send(&mut self) {
        let line = std::mem::take(&mut self.current);
        let line = String::from_utf8_lossy(&line);
        let line = line.trim_end_matches(['\r', '\n']).replace('\t', "    ");
        // This fails if the interface is gone.
        let _ = self.lines.send(line);
    }
}

impl Drop for LineSender {
    fn drop(&mut self) {
        if !self.current.is_empty() {
            self.send();
        }
    }
}

pub fn wrap(line: &str, width: usize) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut rest = line;
    while let Some((end, _)) = rest.char_indices().nth(width.max(1)) {
        let (part, remaining) = rest.split_at(end);
        parts.push(part);
        rest = remaining;
    }
    parts.push(rest);
    parts
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::sync_channel;

    #[test]
    fn joins_pieces_and_keeps_an_incomplete_last_line() {
        let (sender, lines) = sync_channel(10);
        let mut output = LineSender::new(sender);
        output.write(b"a\xc3");
        output.write(b"\xa4b\r\nc\n\nd");
        drop(output);
        assert_eq!(lines.iter().collect::<Vec<_>>(), ["aäb", "c", "", "d"]);
    }

    #[test]
    fn wraps_long_lines() {
        assert_eq!(wrap("grün!", 3), ["grü", "n!"]);
        assert_eq!(wrap("abc", 3), ["abc"]);
        assert_eq!(wrap("", 3), [""]);
        assert_eq!(wrap("ab", 0), ["a", "b"]);
    }
}
