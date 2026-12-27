//! Opt-in prototype snapshots. Production storage remains the core SQLite database.
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

const MAGIC: &[u8; 8] = b"RUSTCHAT";
const MAX_BYTES: u64 = 64 * 1024 * 1024;

pub struct History {
    path: PathBuf,
}

impl History {
    pub fn new(directory: &Path) -> Self {
        Self {
            path: directory.join("prototype-chat.bin"),
        }
    }

    pub fn load(&self) -> io::Result<Vec<String>> {
        let file = match fs::File::open(&self.path) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(error),
        };
        let mut bytes = Vec::new();
        file.take(MAX_BYTES + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > MAX_BYTES {
            return Err(invalid());
        }
        let mut input = bytes.as_slice();
        let mut magic = [0; 8];
        input.read_exact(&mut magic)?;
        if &magic != MAGIC {
            return Err(invalid());
        }
        let count = read_size(&mut input)?;
        let mut chats = Vec::new();
        for _ in 0..count {
            let len = read_size(&mut input)?;
            if len > input.len() {
                return Err(invalid());
            }
            let (text, remaining) = input.split_at(len);
            chats.push(String::from_utf8(text.to_vec()).map_err(|_| invalid())?);
            input = remaining;
        }
        if !input.is_empty() {
            return Err(invalid());
        }
        Ok(chats)
    }

    pub fn save(&self, chats: &[String]) -> io::Result<()> {
        let total = chats
            .iter()
            .try_fold(12u64, |size, chat| {
                size.checked_add(4)?.checked_add(chat.len() as u64)
            })
            .ok_or_else(invalid)?;
        if total > MAX_BYTES || chats.len() > u32::MAX as usize {
            return Err(invalid());
        }
        let directory = self.path.parent().ok_or_else(invalid)?;
        fs::create_dir_all(directory)?;
        let staging = self.path.with_extension("bin.tmp");
        let mut file = fs::File::create(&staging)?;
        file.write_all(MAGIC)?;
        file.write_all(&(chats.len() as u32).to_le_bytes())?;
        for chat in chats {
            file.write_all(&(chat.len() as u32).to_le_bytes())?;
            file.write_all(chat.as_bytes())?;
        }
        file.sync_all()?;
        drop(file);
        fs::rename(staging, &self.path)
    }
}

fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "Invalid prototype history")
}

fn read_size(input: &mut &[u8]) -> io::Result<usize> {
    let mut bytes = [0; 4];
    input.read_exact(&mut bytes)?;
    Ok(u32::from_le_bytes(bytes) as usize)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_and_reject_corruption() {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("rustudio-history-test-{unique}"));
        fs::create_dir(&dir).unwrap();
        let history = History::new(&dir);
        let chats = vec!["你好\n\n```rust\n42\n```".to_owned(), String::new()];
        history.save(&chats).unwrap();
        assert_eq!(history.load().unwrap(), chats);
        fs::write(&history.path, b"broken").unwrap();
        assert!(history.load().is_err());
        fs::remove_file(&history.path).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}
