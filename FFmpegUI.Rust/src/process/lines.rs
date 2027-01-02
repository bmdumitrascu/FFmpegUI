//! Reading a program's output line by line.

use std::io::{BufRead, BufReader, Read};

/// Passes on every line that has something in it, until the stream ends. A carriage
/// return ends a line too, as progress bars use it to redraw.
pub fn read(stream: impl Read, mut each: impl FnMut(&str)) {
    let mut reader = BufReader::new(stream);
    let mut held = Vec::new();
    loop {
        let Ok(chunk) = reader.fill_buf() else { break };
        if chunk.is_empty() {
            break;
        }
        let length = chunk.len();
        for &byte in chunk {
            if byte == b'\n' || byte == b'\r' {
                emit(&held, &mut each);
                held.clear();
            } else {
                held.push(byte);
            }
        }
        reader.consume(length);
    }
    emit(&held, &mut each);
}

fn emit(line: &[u8], each: &mut impl FnMut(&str)) {
    let line = String::from_utf8_lossy(line);
    if !line.trim().is_empty() {
        each(&line);
    }
}
