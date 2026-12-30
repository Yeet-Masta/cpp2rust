// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use std::io::{Read as _, Seek as _, SeekFrom, Write as _};

use crate::format::{Spec, format_float, format_integer};

/// The functions that read and write a standard stream, which it shares with
/// the C library.
#[derive(Clone, Copy)]
pub struct StandardStream {
    pub get: fn() -> Option<u8>,
    pub write: fn(&[u8]) -> bool,
    pub flush: fn(),
}

enum Source {
    None,
    Standard(StandardStream),
    File(std::fs::File),
    // The contents are in the buffer.
    String,
}

/// The C++ streams: std::istream, std::ostream, and the classes that inherit
/// from them.
pub struct Stream {
    source: Source,
    mode: i32,
    // The contents of a string stream, or the bytes read from a file and not
    // consumed yet.
    buffer: Vec<u8>,
    read_pos: usize,
    write_pos: usize,
    // The bytes to write to a file.
    pending: Vec<u8>,
    state: i32,
    flags: i32,
    width: i64,
    precision: i64,
    fill: u8,
    count: i64,
}

impl Stream {
    pub const GOOD: i32 = 0;
    pub const BAD: i32 = 1;
    pub const EOF: i32 = 2;
    pub const FAIL: i32 = 4;

    pub const APP: i32 = 1;
    pub const ATE: i32 = 2;
    pub const BINARY: i32 = 4;
    pub const IN: i32 = 8;
    pub const OUT: i32 = 16;
    pub const TRUNC: i32 = 32;

    pub const BOOLALPHA: i32 = 1;
    pub const DEC: i32 = 1 << 1;
    pub const FIXED: i32 = 1 << 2;
    pub const HEX: i32 = 1 << 3;
    pub const INTERNAL: i32 = 1 << 4;
    pub const LEFT: i32 = 1 << 5;
    pub const OCT: i32 = 1 << 6;
    pub const RIGHT: i32 = 1 << 7;
    pub const SCIENTIFIC: i32 = 1 << 8;
    pub const SHOWBASE: i32 = 1 << 9;
    pub const SHOWPOINT: i32 = 1 << 10;
    pub const SHOWPOS: i32 = 1 << 11;
    pub const SKIPWS: i32 = 1 << 12;
    pub const UNITBUF: i32 = 1 << 13;
    pub const UPPERCASE: i32 = 1 << 14;
    pub const ADJUSTFIELD: i32 = Self::LEFT | Self::RIGHT | Self::INTERNAL;
    pub const BASEFIELD: i32 = Self::DEC | Self::OCT | Self::HEX;
    pub const FLOATFIELD: i32 = Self::SCIENTIFIC | Self::FIXED;

    fn with_source(source: Source, mode: i32) -> Self {
        Self {
            source,
            mode,
            buffer: Vec::new(),
            read_pos: 0,
            write_pos: 0,
            pending: Vec::new(),
            state: Self::GOOD,
            flags: Self::SKIPWS | Self::DEC,
            width: 0,
            precision: 6,
            fill: b' ',
            count: 0,
        }
    }

    pub fn standard(stream: StandardStream) -> Self {
        Self::with_source(Source::Standard(stream), Self::IN | Self::OUT)
    }

    /// A file stream without a file.
    pub fn closed() -> Self {
        Self::with_source(Source::None, 0)
    }

    pub fn from_bytes(contents: Vec<u8>, mode: i32) -> Self {
        let mut stream = Self::with_source(Source::String, mode);
        stream.set_contents(contents);
        stream
    }

    pub fn from_file(path: &[u8], mode: i32) -> Self {
        let mut stream = Self::closed();
        stream.open(path, mode);
        stream
    }

    pub fn open(&mut self, path: &[u8], mode: i32) {
        use std::os::unix::ffi::OsStrExt;
        let file = if self.is_open() {
            None
        } else {
            let mode = if mode & Self::APP != 0 {
                mode | Self::OUT
            } else {
                mode
            };
            let writes = mode & Self::OUT != 0;
            let keeps = mode & (Self::IN | Self::APP) != 0 && mode & Self::TRUNC == 0;
            std::fs::OpenOptions::new()
                .read(mode & Self::IN != 0)
                .write(writes)
                .append(mode & Self::APP != 0)
                .create(writes && (!keeps || mode & Self::APP != 0))
                .truncate(writes && !keeps)
                .open(std::ffi::OsStr::from_bytes(path))
                .ok()
        };
        let Some(mut file) = file else {
            self.state |= Self::FAIL;
            return;
        };
        if mode & Self::ATE != 0 {
            let _ = file.seek(SeekFrom::End(0));
        }
        self.source = Source::File(file);
        self.mode = mode;
        self.buffer.clear();
        self.read_pos = 0;
        self.state = Self::GOOD;
    }

    pub fn is_open(&self) -> bool {
        matches!(self.source, Source::File(_))
    }

    pub fn close(&mut self) {
        if self.is_open() {
            self.flush();
            self.source = Source::None;
        } else {
            self.state |= Self::FAIL;
        }
    }

    /// The contents of a string stream.
    pub fn contents(&self) -> &[u8] {
        &self.buffer
    }

    pub fn set_contents(&mut self, contents: Vec<u8>) {
        self.write_pos = if self.mode & (Self::ATE | Self::APP) != 0 {
            contents.len()
        } else {
            0
        };
        self.read_pos = 0;
        self.buffer = contents;
    }

    // The state.

    pub fn state(&self) -> i32 {
        self.state
    }

    pub fn set_state(&mut self, state: i32) {
        self.state |= state;
    }

    pub fn clear(&mut self, state: i32) {
        self.state = state;
    }

    pub fn is_good(&self) -> bool {
        self.state == Self::GOOD
    }

    pub fn is_eof(&self) -> bool {
        self.state & Self::EOF != 0
    }

    pub fn is_failed(&self) -> bool {
        self.state & (Self::FAIL | Self::BAD) != 0
    }

    pub fn flags(&self) -> i32 {
        self.flags
    }

    /// Replaces the flags of the mask, and returns the old flags.
    pub fn set_flags(&mut self, flags: i32, mask: i32) -> i32 {
        let old = self.flags;
        self.flags = (old & !mask) | (flags & mask);
        old
    }

    /// Applies a manipulator that only changes flags, like std::hex.
    pub fn with_flags(&mut self, flags: i32, mask: i32) {
        self.set_flags(flags, mask);
    }

    pub fn width(&self) -> i64 {
        self.width
    }

    pub fn set_width(&mut self, width: i64) -> i64 {
        std::mem::replace(&mut self.width, width)
    }

    pub fn precision(&self) -> i64 {
        self.precision
    }

    pub fn set_precision(&mut self, precision: i64) -> i64 {
        std::mem::replace(&mut self.precision, precision)
    }

    pub fn fill(&self) -> u8 {
        self.fill
    }

    pub fn set_fill(&mut self, fill: u8) -> u8 {
        std::mem::replace(&mut self.fill, fill)
    }

    /// The number of characters that the last unformatted input read.
    pub fn count(&self) -> i64 {
        self.count
    }

    // Output.

    /// Writes the bytes as they are.
    pub fn write_bytes(&mut self, bytes: &[u8]) {
        if self.state != Self::GOOD {
            self.state |= Self::FAIL;
            return;
        }
        let written = match &mut self.source {
            Source::None => false,
            Source::Standard(stream) => (stream.write)(bytes),
            Source::File(_) if self.mode & Self::OUT == 0 => false,
            Source::File(file) => {
                // The file is ahead of what the program has read.
                let unread = self.buffer.len() - self.read_pos;
                if unread != 0 {
                    let _ = file.seek(SeekFrom::Current(-(unread as i64)));
                }
                self.buffer.clear();
                self.read_pos = 0;
                self.pending.extend_from_slice(bytes);
                true
            }
            Source::String if self.mode & Self::OUT == 0 => false,
            Source::String => {
                if self.mode & Self::APP != 0 {
                    self.write_pos = self.buffer.len();
                }
                let overwritten = bytes.len().min(self.buffer.len() - self.write_pos);
                let end = self.write_pos + overwritten;
                self.buffer[self.write_pos..end].copy_from_slice(&bytes[..overwritten]);
                self.buffer.extend_from_slice(&bytes[overwritten..]);
                self.write_pos += bytes.len();
                true
            }
        };
        if !written {
            self.state |= Self::BAD;
        } else if self.pending.len() >= 1 << 16 || self.flags & Self::UNITBUF != 0 {
            self.flush();
        }
    }

    pub fn flush(&mut self) {
        match &mut self.source {
            Source::Standard(stream) => (stream.flush)(),
            Source::File(file) if !self.pending.is_empty() => {
                if file.write_all(&self.pending).is_err() {
                    self.state |= Self::BAD;
                }
                self.pending.clear();
            }
            _ => {}
        }
    }

    pub fn endl(&mut self) {
        self.write_bytes(b"\n");
        self.flush();
    }

    pub fn put(&mut self, value: impl StreamPut) {
        value.put(self);
    }

    // Writes the bytes padded to the width, which is reset. The fill goes after
    // the first `prefix` bytes when it is internal.
    fn put_padded(&mut self, bytes: &[u8], prefix: usize) {
        let width = std::mem::take(&mut self.width).max(0) as usize;
        let fill = vec![self.fill; width.saturating_sub(bytes.len())];
        let split = match self.flags & Self::ADJUSTFIELD {
            Self::LEFT => bytes.len(),
            Self::INTERNAL => prefix,
            _ => 0,
        };
        let mut padded = Vec::with_capacity(bytes.len() + fill.len());
        padded.extend_from_slice(&bytes[..split]);
        padded.extend_from_slice(&fill);
        padded.extend_from_slice(&bytes[split..]);
        self.write_bytes(&padded);
    }

    fn put_number(&mut self, number: &[u8]) {
        let mut prefix = usize::from(number.starts_with(b"-") || number.starts_with(b"+"));
        if number[prefix..].starts_with(b"0x") || number[prefix..].starts_with(b"0X") {
            prefix += 2;
        }
        self.put_padded(number, prefix);
    }

    // `bits` are those of the value in its own type, which hexadecimal and octal
    // numbers show.
    fn put_integer(&mut self, negative: bool, magnitude: u64, bits: u64, signed: bool) {
        let mut spec = Spec {
            alt: self.flags & Self::SHOWBASE != 0,
            ..Spec::default()
        };
        let mut number = Vec::new();
        match self.flags & Self::BASEFIELD {
            Self::HEX if self.flags & Self::UPPERCASE != 0 => {
                format_integer(&mut number, &spec, b'X', false, bits)
            }
            Self::HEX => format_integer(&mut number, &spec, b'x', false, bits),
            Self::OCT => format_integer(&mut number, &spec, b'o', false, bits),
            _ => {
                spec.plus = signed && self.flags & Self::SHOWPOS != 0;
                format_integer(&mut number, &spec, b'd', negative, magnitude)
            }
        }
        self.put_number(&number);
    }

    fn put_float(&mut self, value: f64) {
        let format = self.flags & Self::FLOATFIELD;
        let mut conversion = match format {
            Self::FIXED => b'f',
            Self::SCIENTIFIC => b'e',
            0 => b'g',
            _ => b'a',
        };
        if self.flags & Self::UPPERCASE != 0 {
            conversion = conversion.to_ascii_uppercase();
        }
        let spec = Spec {
            plus: self.flags & Self::SHOWPOS != 0,
            alt: self.flags & Self::SHOWPOINT != 0,
            precision: (format != Self::FLOATFIELD).then(|| {
                // A negative precision is the default one.
                usize::try_from(self.precision).unwrap_or(6)
            }),
            ..Spec::default()
        };
        let mut number = Vec::new();
        format_float(&mut number, &spec, conversion, value);
        self.put_number(&number);
    }

    /// Writes characters padded to the width.
    pub fn put_str(&mut self, bytes: &[u8]) {
        self.put_padded(bytes, 0);
    }

    pub fn put_address(&mut self, address: usize) {
        let mut number = Vec::new();
        let spec = Spec {
            alt: true,
            ..Spec::default()
        };
        format_integer(&mut number, &spec, b'x', false, address as u64);
        self.put_number(&number);
    }

    // Input.

    /// The next byte, which stays in the stream.
    fn peek_byte(&mut self) -> Option<u8> {
        if self.read_pos < self.buffer.len() {
            return Some(self.buffer[self.read_pos]);
        }
        match &mut self.source {
            Source::Standard(stream) => {
                let byte = (stream.get)()?;
                self.buffer.clear();
                self.buffer.push(byte);
                self.read_pos = 0;
            }
            Source::File(_) if self.mode & Self::IN == 0 => return None,
            Source::File(_) => {
                self.flush();
                let Source::File(file) = &mut self.source else {
                    unreachable!()
                };
                // The last byte may be put back.
                let kept = self.buffer.last().copied();
                self.buffer.clear();
                self.buffer.extend(kept);
                self.read_pos = self.buffer.len();
                let start = self.buffer.len();
                self.buffer.resize(start + (1 << 16), 0);
                let len = file.read(&mut self.buffer[start..]).unwrap_or(0);
                self.buffer.truncate(start + len);
            }
            Source::None | Source::String => return None,
        }
        self.buffer.get(self.read_pos).copied()
    }

    fn next_byte(&mut self) -> Option<u8> {
        let byte = self.peek_byte()?;
        self.read_pos += 1;
        Some(byte)
    }

    // Prepares the input, and returns whether to read it.
    fn begin_input(&mut self, skips: bool) -> bool {
        if self.state != Self::GOOD {
            self.state |= Self::FAIL;
            return false;
        }
        if skips && self.flags & Self::SKIPWS != 0 {
            self.skip_whitespace();
            if self.state != Self::GOOD {
                self.state |= Self::FAIL;
                return false;
            }
        }
        true
    }

    pub fn skip_whitespace(&mut self) {
        loop {
            match self.peek_byte() {
                Some(byte) if is_space(byte) => self.read_pos += 1,
                Some(_) => break,
                None => {
                    self.state |= Self::EOF;
                    break;
                }
            }
        }
    }

    /// Reads a value with `operator>>`.
    pub fn extract<T: StreamGet>(&mut self, value: &mut T) {
        if self.begin_input(true) {
            T::extract(self, value);
        }
    }

    /// Reads a word, which `operator>>` stores in a string.
    pub fn extract_word(&mut self) -> Option<Vec<u8>> {
        if !self.begin_input(true) {
            return None;
        }
        let limit = std::mem::take(&mut self.width);
        let limit = if limit > 0 {
            limit as usize
        } else {
            usize::MAX
        };
        let mut word = Vec::new();
        while word.len() < limit {
            match self.peek_byte() {
                Some(byte) if is_space(byte) => break,
                Some(byte) => {
                    word.push(byte);
                    self.read_pos += 1;
                }
                None => {
                    self.state |= Self::EOF;
                    break;
                }
            }
        }
        if word.is_empty() {
            self.state |= Self::FAIL;
        }
        Some(word)
    }

    pub fn extract_string(&mut self, value: &mut Vec<libc::c_char>) {
        if let Some(word) = self.extract_word() {
            *value = crate::bytes_to_string(word);
        }
    }

    // Reads the characters that may be part of a number.
    fn number_text(&mut self, is_part: impl Fn(&[u8], u8) -> bool) -> Vec<u8> {
        let mut text = Vec::new();
        loop {
            match self.peek_byte() {
                Some(byte) if is_part(&text, byte) => {
                    text.push(byte);
                    self.read_pos += 1;
                }
                Some(_) => break,
                None => {
                    self.state |= Self::EOF;
                    break;
                }
            }
        }
        text
    }

    // The sign and the magnitude of an integer, or None if there is no number.
    // The magnitude saturates.
    fn integer(&mut self) -> Option<(bool, u128)> {
        let mut base = match self.flags & Self::BASEFIELD {
            Self::HEX => 16,
            Self::OCT => 8,
            Self::DEC => 10,
            _ => 0,
        };
        let text = self.number_text(|text, byte| {
            let digits = text.strip_prefix(b"-").or(text.strip_prefix(b"+"));
            let digits = digits.unwrap_or(text);
            match byte {
                b'+' | b'-' => text.is_empty(),
                b'x' | b'X' => digits == b"0" && (base == 16 || base == 0),
                _ if base == 0 => {
                    let base = match digits {
                        [b'0', b'x' | b'X', ..] => 16,
                        [b'0', ..] => 8,
                        _ => 10,
                    };
                    (byte as char).is_digit(base)
                }
                _ => (byte as char).is_digit(base),
            }
        });
        let negative = text.starts_with(b"-");
        let mut digits = &text[usize::from(negative || text.starts_with(b"+"))..];
        if let [b'0', b'x' | b'X', rest @ ..] = digits {
            digits = rest;
            base = 16;
        } else if base == 0 {
            base = if digits.starts_with(b"0") { 8 } else { 10 };
        }
        if digits.is_empty() {
            return None;
        }
        let magnitude = digits.iter().fold(0u128, |value, &digit| {
            let digit = (digit as char).to_digit(base).unwrap();
            (value * base as u128 + digit as u128).min(1 << 100)
        });
        Some((negative, magnitude))
    }

    fn float(&mut self) -> Option<f64> {
        let text = self.number_text(|text, byte| {
            let exponent = text.iter().position(|b| matches!(b, b'e' | b'E'));
            match byte {
                b'0'..=b'9' => true,
                b'+' | b'-' => match exponent {
                    Some(at) => at + 1 == text.len(),
                    None => text.is_empty(),
                },
                b'.' => exponent.is_none() && !text.contains(&b'.'),
                b'e' | b'E' => exponent.is_none() && text.iter().any(u8::is_ascii_digit),
                _ => false,
            }
        });
        std::str::from_utf8(&text).unwrap().parse().ok()
    }

    /// The next byte, or -1.
    pub fn get(&mut self) -> i32 {
        self.count = 0;
        if !self.begin_input(false) {
            return -1;
        }
        match self.next_byte() {
            Some(byte) => {
                self.count = 1;
                byte as i32
            }
            None => {
                self.state |= Self::EOF | Self::FAIL;
                -1
            }
        }
    }

    /// Reads one character, which stays as it is if there is none.
    pub fn get_char(&mut self, value: &mut impl crate::CChar) {
        if let Ok(byte) = u8::try_from(self.get()) {
            *value = crate::CChar::from_byte(byte);
        }
    }

    pub fn peek(&mut self) -> i32 {
        self.count = 0;
        if !self.begin_input(false) {
            return -1;
        }
        match self.peek_byte() {
            Some(byte) => byte as i32,
            None => {
                self.state |= Self::EOF;
                -1
            }
        }
    }

    pub fn unget(&mut self) {
        self.count = 0;
        self.state &= !Self::EOF;
        if self.begin_input(false) {
            if self.read_pos > 0 {
                self.read_pos -= 1;
            } else {
                self.state |= Self::BAD;
            }
        }
    }

    pub fn putback(&mut self, byte: u8) {
        self.unget();
        if self.state == Self::GOOD && self.mode & Self::OUT != 0 {
            self.buffer[self.read_pos] = byte;
        } else if self.state == Self::GOOD && self.buffer[self.read_pos] != byte {
            self.read_pos += 1;
            self.state |= Self::BAD;
        }
    }

    /// Reads the characters before the delimiter, which is dropped, for
    /// std::getline with a string.
    pub fn line(&mut self, delimiter: u8) -> Option<Vec<u8>> {
        if !self.begin_input(false) {
            return None;
        }
        let mut line = Vec::new();
        loop {
            match self.next_byte() {
                Some(byte) if byte == delimiter => break,
                Some(byte) => line.push(byte),
                None => {
                    self.state |= Self::EOF;
                    if line.is_empty() {
                        self.state |= Self::FAIL;
                    }
                    break;
                }
            }
        }
        Some(line)
    }

    pub fn get_line(&mut self, value: &mut Vec<libc::c_char>, delimiter: u8) {
        if let Some(line) = self.line(delimiter) {
            *value = crate::bytes_to_string(line);
        }
    }

    /// Reads a line of less than `size` characters, for std::istream::getline
    /// and, if the delimiter is to stay in the stream, std::istream::get.
    pub fn bounded_line(&mut self, size: i64, delimiter: u8, consumes: bool) -> Vec<u8> {
        self.count = 0;
        let mut line = Vec::new();
        if !self.begin_input(false) {
            return line;
        }
        loop {
            match self.peek_byte() {
                None => {
                    self.state |= Self::EOF;
                    break;
                }
                Some(byte) if byte == delimiter => {
                    if consumes {
                        self.read_pos += 1;
                        self.count += 1;
                    }
                    break;
                }
                Some(_) if line.len() as i64 + 1 >= size => {
                    if consumes {
                        self.state |= Self::FAIL;
                    }
                    break;
                }
                Some(byte) => {
                    line.push(byte);
                    self.read_pos += 1;
                    self.count += 1;
                }
            }
        }
        if self.count == 0 {
            self.state |= Self::FAIL;
        }
        line
    }

    pub fn ignore(&mut self, count: i64, delimiter: i32) {
        self.count = 0;
        if self.begin_input(false) {
            while count == i64::MAX || self.count < count {
                let Some(byte) = self.next_byte() else {
                    self.state |= Self::EOF;
                    break;
                };
                self.count += 1;
                if byte as i32 == delimiter {
                    break;
                }
            }
        }
    }

    /// Reads exactly `size` bytes, or fails after those that there are.
    pub fn read_bytes(&mut self, size: usize) -> Vec<u8> {
        self.count = 0;
        if !self.begin_input(false) {
            return Vec::new();
        }
        let bytes: Vec<u8> = std::iter::from_fn(|| self.next_byte()).take(size).collect();
        if bytes.len() < size {
            self.state |= Self::EOF | Self::FAIL;
        }
        self.count = bytes.len() as i64;
        bytes
    }

    /// Reads all of the bytes, for std::istreambuf_iterator.
    pub fn read_to_end(&mut self) -> Vec<u8> {
        std::iter::from_fn(|| self.next_byte()).collect()
    }

    // The positions. A file has only one for both reading and writing.

    pub fn read_position(&mut self) -> i64 {
        if self.is_failed() {
            return -1;
        }
        match &mut self.source {
            Source::String => self.read_pos as i64,
            Source::File(file) => {
                let unread = (self.buffer.len() - self.read_pos) as i64;
                let pending = self.pending.len() as i64;
                file.stream_position()
                    .map_or(-1, |at| at as i64 - unread + pending)
            }
            _ => -1,
        }
    }

    pub fn write_position(&mut self) -> i64 {
        match self.source {
            Source::String if !self.is_failed() => self.write_pos as i64,
            _ => self.read_position(),
        }
    }

    fn seek(&mut self, offset: i64, whence: i32, current: usize) -> Option<usize> {
        match &mut self.source {
            Source::String => {
                let start = match whence {
                    0 => 0,
                    1 => current,
                    _ => self.buffer.len(),
                };
                let to = usize::try_from(start as i64 + offset).ok()?;
                (to <= self.buffer.len()).then_some(to)
            }
            Source::File(_) => {
                self.flush();
                let Source::File(file) = &mut self.source else {
                    unreachable!()
                };
                let unread = (self.buffer.len() - self.read_pos) as i64;
                self.buffer.clear();
                self.read_pos = 0;
                file.seek(match whence {
                    0 => SeekFrom::Start(u64::try_from(offset).ok()?),
                    1 => SeekFrom::Current(offset - unread),
                    _ => SeekFrom::End(offset),
                })
                .ok()?;
                Some(0)
            }
            _ => None,
        }
    }

    pub fn seek_read(&mut self, offset: i64, whence: i32) {
        self.state &= !Self::EOF;
        if !self.is_failed() {
            match self.seek(offset, whence, self.read_pos) {
                Some(to) => self.read_pos = to,
                None => self.state |= Self::FAIL,
            }
        }
    }

    pub fn seek_write(&mut self, offset: i64, whence: i32) {
        if !self.is_failed() {
            match self.seek(offset, whence, self.write_pos) {
                Some(to) => self.write_pos = to,
                None => self.state |= Self::FAIL,
            }
        }
    }

    pub fn take(&mut self) -> Self {
        std::mem::replace(self, Self::closed())
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        if self.is_open() {
            self.flush();
        }
    }
}

fn is_space(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t'..=b'\r')
}

/// The types that the `operator<<` of std::ostream writes.
pub trait StreamPut {
    fn put(self, stream: &mut Stream);
}

/// The types that the `operator>>` of std::istream reads.
pub trait StreamGet: Sized {
    fn extract(stream: &mut Stream, value: &mut Self);
}

macro_rules! impl_stream_integer {
    ($($ty:ty => $unsigned:ty),*) => {$(
        impl StreamPut for $ty {
            #[allow(unused_comparisons)]
            fn put(self, stream: &mut Stream) {
                stream.put_integer(
                    self < 0,
                    (self as i128).unsigned_abs() as u64,
                    self as $unsigned as u64,
                    <$ty>::MIN != 0,
                );
            }
        }

        impl StreamGet for $ty {
            #[allow(clippy::unnecessary_cast)]
            fn extract(stream: &mut Stream, value: &mut Self) {
                let Some((negative, magnitude)) = stream.integer() else {
                    *value = 0;
                    stream.state |= Stream::FAIL;
                    return;
                };
                let signed = <$ty>::MIN != 0;
                let number = magnitude as i128 * if negative { -1 } else { 1 };
                *value = if !signed && magnitude <= <$ty>::MAX as u128 {
                    // An unsigned number is negated after it is read.
                    number as $ty
                } else if let Ok(number) = <$ty>::try_from(number) {
                    number
                } else {
                    stream.state |= Stream::FAIL;
                    if signed && negative { <$ty>::MIN } else { <$ty>::MAX }
                };
            }
        }
    )*};
}

impl_stream_integer!(i16 => u16, u16 => u16, i32 => u32, u32 => u32, i64 => u64, u64 => u64,
                     isize => usize, usize => usize);

macro_rules! impl_stream_float {
    ($($ty:ty),*) => {$(
        impl StreamPut for $ty {
            fn put(self, stream: &mut Stream) {
                stream.put_float(self as f64);
            }
        }

        impl StreamGet for $ty {
            fn extract(stream: &mut Stream, value: &mut Self) {
                *value = match stream.float() {
                    Some(number) => number as $ty,
                    None => {
                        stream.state |= Stream::FAIL;
                        0.0
                    }
                };
            }
        }
    )*};
}

impl_stream_float!(f32, f64);

impl StreamPut for Vec<i8> {
    fn put(self, stream: &mut Stream) {
        stream.put_str(&crate::string_bytes(&self));
    }
}

impl StreamPut for bool {
    fn put(self, stream: &mut Stream) {
        if stream.flags & Stream::BOOLALPHA == 0 {
            (self as i32).put(stream);
        } else {
            stream.put_str(if self { b"true" } else { b"false" });
        }
    }
}

impl StreamGet for bool {
    fn extract(stream: &mut Stream, value: &mut Self) {
        if stream.flags & Stream::BOOLALPHA == 0 {
            let number = stream.integer();
            *value = !matches!(number, None | Some((_, 0)));
            if !matches!(number, Some((false, 0 | 1))) {
                stream.state |= Stream::FAIL;
            }
            return;
        }
        let is_part = |text: &[u8], byte| {
            let text = [text, &[byte]].concat();
            b"true".starts_with(&text) || b"false".starts_with(&text)
        };
        let mut text = Vec::new();
        while text != b"true" && text != b"false" {
            match stream.peek_byte() {
                Some(byte) if is_part(&text, byte) => {
                    text.push(byte);
                    stream.read_pos += 1;
                }
                byte => {
                    if byte.is_none() {
                        stream.state |= Stream::EOF;
                    }
                    stream.state |= Stream::FAIL;
                    break;
                }
            }
        }
        *value = text == b"true";
    }
}

macro_rules! impl_stream_char {
    ($($ty:ty),*) => {$(
        impl StreamPut for $ty {
            fn put(self, stream: &mut Stream) {
                stream.put_str(&[self as u8]);
            }
        }

        impl StreamGet for $ty {
            fn extract(stream: &mut Stream, value: &mut Self) {
                match stream.next_byte() {
                    Some(byte) => *value = byte as $ty,
                    None => stream.state |= Stream::EOF | Stream::FAIL,
                }
            }
        }
    )*};
}

impl_stream_char!(i8, u8);

/// The result of std::setw.
#[derive(Clone, Copy)]
pub struct SetWidth(pub i32);

/// The result of std::setprecision.
#[derive(Clone, Copy)]
pub struct SetPrecision(pub i32);

/// The result of std::setfill.
#[derive(Clone, Copy)]
pub struct SetFill(pub i8);

impl StreamPut for SetWidth {
    fn put(self, stream: &mut Stream) {
        stream.width = self.0 as i64;
    }
}

impl StreamPut for SetPrecision {
    fn put(self, stream: &mut Stream) {
        stream.precision = self.0 as i64;
    }
}

impl StreamPut for SetFill {
    fn put(self, stream: &mut Stream) {
        stream.fill = self.0 as u8;
    }
}

impl StreamGet for SetWidth {
    fn extract(stream: &mut Stream, value: &mut Self) {
        stream.width = value.0 as i64;
    }
}

impl crate::ByteRepr for Stream {}

impl crate::Destructible for Stream {
    fn destroy(this: crate::LvalueRef<Self>) {
        let old = this.as_pointer().with_mut(Stream::take);
        drop(old);
    }
}

impl crate::DestructibleUnsafe for Stream {
    unsafe fn destroy(this: crate::LvalueRefUnsafe<Self>) {
        unsafe { drop((*this.as_ptr()).take()) }
    }
}

impl crate::ZeroInitialization for Stream {
    fn zero_init() -> Self {
        Self::closed()
    }
}

impl crate::ZeroInitializationUnsafe for Stream {
    unsafe fn zero_init() -> Self {
        Stream::closed()
    }
}

#[cfg(test)]
mod stream_tests {
    use super::*;

    fn output(write: impl Fn(&mut Stream)) -> String {
        let mut stream = Stream::from_bytes(Vec::new(), Stream::OUT);
        write(&mut stream);
        String::from_utf8(stream.contents().to_vec()).unwrap()
    }

    fn input(text: &str) -> Stream {
        Stream::from_bytes(text.as_bytes().to_vec(), Stream::IN)
    }

    #[test]
    fn numbers_follow_the_flags() {
        assert_eq!(
            output(|s| {
                s.put(1.0 / 3.0);
                s.put(b' ');
                s.put(1e10);
            }),
            "0.333333 1e+10"
        );
        assert_eq!(
            output(|s| {
                s.with_flags(Stream::HEX, Stream::BASEFIELD);
                s.put(-1i32);
                s.set_flags(Stream::SHOWBASE, Stream::SHOWBASE);
                s.put(b' ');
                s.put(255i32);
            }),
            "ffffffff 0xff"
        );
        assert_eq!(
            output(|s| {
                s.with_flags(Stream::FIXED, Stream::FLOATFIELD);
                s.put(SetPrecision(2));
                s.put(2.0);
            }),
            "2.00"
        );
    }

    #[test]
    fn the_width_applies_once() {
        assert_eq!(
            output(|s| {
                s.put(SetWidth(4));
                s.put(7i32);
                s.put(8i32);
            }),
            "   78"
        );
        assert_eq!(
            output(|s| {
                s.with_flags(Stream::INTERNAL, Stream::ADJUSTFIELD);
                s.put(SetFill(b'0' as i8));
                s.put(SetWidth(5));
                s.put(-7i32);
            }),
            "-0007"
        );
    }

    #[test]
    fn input_sets_the_state() {
        let mut stream = input(" 12 abc 99999999999 x");
        let (mut number, mut other) = (0i32, 5i32);
        stream.extract(&mut number);
        assert_eq!((number, stream.is_good()), (12, true));
        assert_eq!(stream.extract_word(), Some(b"abc".to_vec()));
        stream.extract(&mut other);
        assert_eq!((other, stream.is_failed()), (i32::MAX, true));
        stream.clear(0);
        stream.extract(&mut other);
        assert_eq!((other, stream.state()), (0, Stream::FAIL));
    }

    #[test]
    fn the_last_number_reaches_the_end() {
        let mut stream = input("-2.5e1");
        let mut number = 0.0;
        stream.extract(&mut number);
        assert_eq!((number, stream.state()), (-25.0, Stream::EOF));
        stream.extract(&mut number);
        assert!(stream.is_failed());
    }

    #[test]
    fn lines() {
        let mut stream = input("a\n\nb");
        assert_eq!(stream.line(b'\n'), Some(b"a".to_vec()));
        assert_eq!(stream.line(b'\n'), Some(Vec::new()));
        assert_eq!(stream.line(b'\n'), Some(b"b".to_vec()));
        assert!(!stream.is_failed());
        assert_eq!(stream.line(b'\n'), None);
        assert!(stream.is_failed());
    }

    #[test]
    fn a_file_is_written_and_read() {
        let path = std::env::temp_dir().join(format!("libcc2rs-stream-{}", std::process::id()));
        let name = path.to_str().unwrap().as_bytes().to_vec();
        let mut stream = Stream::from_file(&name, Stream::OUT);
        stream.put(41i32);
        stream.endl();
        drop(stream);
        Stream::from_file(&name, Stream::OUT | Stream::APP).put(b'z');
        let mut stream = Stream::from_file(&name, Stream::IN);
        assert_eq!(stream.line(b'\n'), Some(b"41".to_vec()));
        assert_eq!(stream.read_position(), 3);
        stream.seek_read(1, 0);
        assert_eq!(stream.get(), b'1' as i32);
        assert_eq!(stream.read_to_end(), b"\nz");
        std::fs::remove_file(path).unwrap();
        assert!(Stream::from_file(&name, Stream::IN).is_failed());
    }
}
