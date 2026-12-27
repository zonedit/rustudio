#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    pub role: Role,
    pub content: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    User,
    Assistant,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Delta(String),
    Finished,
    Cancelled,
    Disconnected,
}

/// One replay per request. Once terminal, it never emits additional events.
pub struct Replay {
    chunks: std::vec::IntoIter<String>,
    disconnect_after: Option<usize>,
    emitted: usize,
    terminal: bool,
}

impl Replay {
    pub fn new(chunks: Vec<String>, disconnect_after: Option<usize>) -> Self {
        Self {
            chunks: chunks.into_iter(),
            disconnect_after,
            emitted: 0,
            terminal: false,
        }
    }

    pub fn cancel(&mut self) -> Option<Event> {
        if self.terminal {
            return None;
        }
        self.terminal = true;
        Some(Event::Cancelled)
    }

    pub fn next_event(&mut self) -> Option<Event> {
        if self.terminal {
            return None;
        }
        if self.disconnect_after == Some(self.emitted) {
            self.terminal = true;
            return Some(Event::Disconnected);
        }
        match self.chunks.next() {
            Some(chunk) => {
                self.emitted += 1;
                Some(Event::Delta(chunk))
            }
            None => {
                self.terminal = true;
                Some(Event::Finished)
            }
        }
    }
}

pub fn sample_chunks() -> Vec<String> {
    include_str!("../../../tests/fixtures/chat-replay.txt")
        .replace("\r\n", "\n")
        .trim_end_matches('\n')
        .split("\n---chunk---\n")
        .map(|chunk| chunk.replace("\\n", "\n"))
        .collect()
}

/// Deterministic text-only history for scrolling experiments.
pub fn seed_transcript(message_count: usize) -> String {
    let response = sample_chunks().concat();
    let mut transcript = String::new();
    for index in 0..message_count.min(10_000) {
        if index % 2 == 0 {
            transcript.push_str(&format!("> {index}\n\n"));
        } else {
            transcript.push_str(&response);
        }
        transcript.push_str("\n\n");
    }
    transcript
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn complete_replay_has_one_terminal() {
        let chunks = sample_chunks();
        let mut replay = Replay::new(chunks.clone(), None);
        for chunk in chunks {
            assert_eq!(replay.next_event(), Some(Event::Delta(chunk)));
        }
        assert_eq!(replay.next_event(), Some(Event::Finished));
        assert_eq!(replay.next_event(), None);
        assert_eq!(replay.cancel(), None);
    }

    #[test]
    fn cancellation_prevents_further_deltas() {
        let mut replay = Replay::new(sample_chunks(), None);
        assert!(matches!(replay.next_event(), Some(Event::Delta(_))));
        assert_eq!(replay.cancel(), Some(Event::Cancelled));
        assert_eq!(replay.next_event(), None);
        assert_eq!(replay.cancel(), None);
    }

    #[test]
    fn disconnect_is_terminal() {
        let mut replay = Replay::new(sample_chunks(), Some(0));
        assert_eq!(replay.next_event(), Some(Event::Disconnected));
        assert_eq!(replay.next_event(), None);
    }

    #[test]
    fn seed_contains_requested_messages_and_code() {
        let transcript = seed_transcript(1000);
        assert_eq!(transcript.matches("> ").count(), 500);
        assert_eq!(transcript.matches("```rust").count(), 500);
    }
}
