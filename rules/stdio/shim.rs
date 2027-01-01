// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::fd::{size_of_write, wait_for_fd, would_block};
use crate::{AnyPtr, FdRegistry, Ptr, VaArg, cpp2rust_errno};
use std::cell::RefCell;
use std::collections::HashMap;
use std::os::unix::process::ExitStatusExt;
use std::process::{Child, Command, Stdio};

pub struct CFile {
    pub fd: i32,
    pub eof: bool,
    pub err: bool,
    // The characters of ungetc, the next one last.
    unread: Vec<u8>,
    memory: Option<Memory>,
}

// Where a stream in memory writes the contents of its file, which is a
// temporary one.
enum Memory {
    // The buffer of fmemopen.
    Buffer {
        // The program may have none.
        buffer: Option<Ptr<u8>>,
        size: usize,
        was_full: bool,
        is_written: bool,
    },
    // Where open_memstream stores its buffer and the length of it.
    Growing(Ptr<Ptr<i8>>, Ptr<usize>),
    // The same for open_wmemstream.
    GrowingWide(Ptr<Ptr<i32>>, Ptr<usize>),
}

impl CFile {
    pub fn new(fd: i32) -> Self {
        CFile {
            fd,
            eof: false,
            err: false,
            unread: Vec::new(),
            memory: None,
        }
    }

    pub fn open(path: &[u8], mode: &[u8]) -> Option<CFile> {
        use nix::fcntl::OFlag;
        let mut flags = match mode.first() {
            Some(b'r') => OFlag::O_RDONLY,
            Some(b'w') => OFlag::O_WRONLY.union(OFlag::O_CREAT).union(OFlag::O_TRUNC),
            Some(b'a') => OFlag::O_WRONLY.union(OFlag::O_CREAT).union(OFlag::O_APPEND),
            _ => panic!("fopen: unsupported mode \"{}\"", mode.escape_ascii()),
        };
        for c in &mode[1..] {
            match c {
                b'b' => {}
                b'+' => {
                    flags.remove(OFlag::O_WRONLY);
                    flags.insert(OFlag::O_RDWR);
                }
                b'x' => flags.insert(OFlag::O_EXCL),
                b'e' => flags.insert(OFlag::O_CLOEXEC),
                _ => panic!("fopen: unsupported mode \"{}\"", mode.escape_ascii()),
            }
        }
        match nix::fcntl::open(path, flags, nix::sys::stat::Mode::from_bits_truncate(0o666)) {
            Ok(ofd) => Some(CFile::new(FdRegistry::register(ofd))),
            Err(e) => {
                crate::cpp2rust_errno().write(e as i32);
                None
            }
        }
    }

    pub fn read(&mut self, buf: &mut [u8]) -> usize {
        let mut n = 0;
        while !self.try_read(buf, &mut n) {
            wait_for_fd(self.fd, libc::POLLIN);
        }
        n
    }

    // Returns false if it would block, so that other threads should run. n is
    // the number of bytes that are read.
    fn try_read(&mut self, buf: &mut [u8], n: &mut usize) -> bool {
        while *n < buf.len()
            && let Some(c) = self.unread.pop()
        {
            buf[*n] = c;
            *n += 1;
        }
        while *n < buf.len() && !self.eof {
            if would_block(self.fd, libc::POLLIN) {
                return false;
            }
            match FdRegistry::with_fd(self.fd, |b| nix::unistd::read(b, &mut buf[*n..])) {
                Ok(0) => {
                    self.eof = true;
                    break;
                }
                Ok(k) => *n += k,
                Err(nix::errno::Errno::EINTR) => {}
                Err(e) => {
                    self.err = true;
                    crate::cpp2rust_errno().write(e as i32);
                    break;
                }
            }
        }
        true
    }

    pub fn write(&mut self, buf: &[u8]) -> usize {
        let mut n = 0;
        while !self.try_write(buf, &mut n) {
            wait_for_fd(self.fd, libc::POLLOUT);
        }
        n
    }

    // Like try_read.
    fn try_write(&mut self, mut buf: &[u8], n: &mut usize) -> bool {
        if let Some(Memory::Buffer {
            size, is_written, ..
        }) = &mut self.memory
        {
            *is_written = true;
            let size = *size;
            let room = size.saturating_sub(self.tell().max(0) as usize);
            if buf.len() > room {
                self.err = true;
                cpp2rust_errno().write(libc::ENOSPC);
                buf = &buf[..room];
            }
        }
        while *n < buf.len() {
            if would_block(self.fd, libc::POLLOUT) {
                return false;
            }
            let size = size_of_write(self.fd).min(buf.len() - *n);
            let part = &buf[*n..*n + size];
            match FdRegistry::with_fd(self.fd, |b| nix::unistd::write(b, part)) {
                Ok(0) => {
                    self.err = true;
                    break;
                }
                Ok(k) => *n += k,
                Err(nix::errno::Errno::EINTR) => {}
                Err(e) => {
                    self.err = true;
                    crate::cpp2rust_errno().write(e as i32);
                    break;
                }
            }
        }
        true
    }

    pub fn seek(&mut self, offset: i64, whence: i32) -> i64 {
        let w = match whence {
            0 => nix::unistd::Whence::SeekSet,
            1 => nix::unistd::Whence::SeekCur,
            2 => nix::unistd::Whence::SeekEnd,
            other => panic!("fseek: unsupported whence {}", other),
        };
        let unread = std::mem::take(&mut self.unread).len() as i64;
        let offset = if whence == 1 { offset - unread } else { offset };
        match FdRegistry::with_fd(self.fd, |b| nix::unistd::lseek(b, offset, w)) {
            Ok(off) => {
                self.eof = false;
                off
            }
            Err(e) => {
                crate::cpp2rust_errno().write(e as i32);
                -1
            }
        }
    }

    pub fn tell(&self) -> i64 {
        match FdRegistry::with_fd(self.fd, |b| {
            nix::unistd::lseek(b, 0, nix::unistd::Whence::SeekCur)
        }) {
            Ok(off) => off - self.unread.len() as i64,
            Err(e) => {
                crate::cpp2rust_errno().write(e as i32);
                -1
            }
        }
    }

    pub fn ungetc(&mut self, c: i32) -> i32 {
        if c == -1 {
            return -1;
        }
        self.unread.push(c as u8);
        self.eof = false;
        c as u8 as i32
    }

    pub fn rewind(&mut self) {
        self.seek(0, libc::SEEK_SET);
        self.err = false;
    }

    fn contents(&self) -> Vec<u8> {
        let mut contents = Vec::new();
        let mut part = [0; 4096];
        FdRegistry::with_fd(self.fd, |fd| {
            while let Ok(n @ 1..) = nix::sys::uio::pread(fd, &mut part, contents.len() as i64) {
                contents.extend_from_slice(&part[..n]);
            }
        });
        contents
    }

    /// Only the streams in memory have a buffer.
    pub fn flush(&self) -> i32 {
        match &self.memory {
            Some(Memory::Buffer {
                buffer: Some(buffer),
                size,
                was_full,
                is_written: true,
            }) => {
                let mut contents = self.contents();
                if contents.len() < *size {
                    contents.push(0);
                } else if let Some(last) = contents.last_mut()
                    && !was_full
                {
                    // The end of the string takes the place of a character.
                    *last = 0;
                }
                buffer.with_slice_mut(contents.len(), |to| to.copy_from_slice(&contents));
                if self.err {
                    return libc::EOF;
                }
            }
            None | Some(Memory::Buffer { .. }) => {}
            Some(Memory::Growing(buffer, size)) => {
                let contents = self.contents();
                let old = buffer.read();
                if !old.is_null() {
                    old.delete();
                }
                size.write(contents.len().min(self.tell().max(0) as usize));
                buffer.write(Ptr::alloc_c_str(&contents));
            }
            Some(Memory::GrowingWide(buffer, size)) => {
                let mut bytes = self.contents();
                let end = self.tell().max(0) as usize;
                let rest = bytes.split_off(end.min(bytes.len()));
                let mut characters = crate::decode_characters(&bytes);
                size.write(characters.len());
                characters.extend(crate::decode_characters(&rest));
                characters.push(0);
                crate::c_free(buffer.read().to_any());
                let memory = crate::c_malloc(characters.len() * size_of::<i32>());
                let memory = memory.reinterpret_cast::<i32>();
                for (i, c) in characters.into_iter().enumerate() {
                    memory.offset(i).write(c);
                }
                buffer.write(memory);
            }
        }
        0
    }

    pub fn close(&self) -> i32 {
        self.flush();
        if let Some(Memory::Growing(buffer, size)) = &self.memory {
            // The rest of the buffer is dropped.
            buffer.read().offset(size.read()).write(0);
        } else if let Some(Memory::GrowingWide(buffer, size)) = &self.memory {
            buffer.read().offset(size.read()).write(0);
        }
        FdRegistry::close(self.fd)
    }
}

impl crate::ByteRepr for CFile {
    const IS_OBJECT: bool = true;

    // sizeof(FILE).
    fn byte_size() -> usize {
        std::mem::size_of::<libc::FILE>().max(216)
    }
}

// The stream isn't borrowed while other threads run.
impl Ptr<CFile> {
    pub fn read_stream(&self, buf: &mut [u8]) -> usize {
        let mut n = 0;
        while !self.with_mut(|file| file.try_read(buf, &mut n)) {
            wait_for_fd(self.with(|file| file.fd), libc::POLLIN);
        }
        n
    }

    pub fn write_stream(&self, buf: &[u8]) -> usize {
        let mut n = 0;
        while !self.with_mut(|file| file.try_write(buf, &mut n)) {
            wait_for_fd(self.with(|file| file.fd), libc::POLLOUT);
        }
        n
    }

    pub fn getc(&self) -> i32 {
        let mut b = [0u8; 1];
        match self.read_stream(&mut b) {
            1 => b[0] as i32,
            _ => -1,
        }
    }
}

// Like getdelim: reads a line to `*line`, which has `*capacity` bytes.
pub fn c_getdelim(
    line: Ptr<Ptr<i8>>,
    capacity: Ptr<usize>,
    delimiter: i32,
    file: Ptr<CFile>,
) -> isize {
    let mut bytes = Vec::new();
    while let Ok(c) = u8::try_from(file.getc()) {
        bytes.push(c);
        if c as i32 == delimiter {
            break;
        }
    }
    if bytes.is_empty() {
        return -1;
    }
    let len = bytes.len();
    bytes.push(0);
    if line.read().is_null() || capacity.read() < bytes.len() {
        let size = bytes.len().next_power_of_two().max(120);
        crate::c_free(line.read().to_any());
        line.write(Ptr::alloc_array(vec![0i8; size].into_boxed_slice()));
        capacity.write(size);
    }
    line.read().write_c_bytes(&bytes);
    len as isize
}

pub fn c_perror(prefix: Ptr<i8>) {
    let message = nix::errno::Errno::from_raw(cpp2rust_errno().read()).desc();
    let mut line = Vec::new();
    if !prefix.is_null() && prefix.read() != 0 {
        line.extend(prefix.to_c_u8_bytes());
        line.extend(b": ");
    }
    line.extend(message.bytes());
    line.push(b'\n');
    crate::c_stderr().write_stream(&line);
}

pub fn c_tmpfile() -> Ptr<CFile> {
    let path = std::env::temp_dir().join("tmpfXXXXXX");
    match nix::unistd::mkstemp(&path) {
        Ok((fd, path)) => {
            let _ = std::fs::remove_file(path);
            Ptr::alloc(CFile::new(FdRegistry::register(fd)))
        }
        Err(error) => {
            cpp2rust_errno().write(error as i32);
            Ptr::null()
        }
    }
}

pub fn c_fflush(file: Ptr<CFile>) -> i32 {
    if file.is_null() {
        return 0;
    }
    file.with(CFile::flush)
}

pub fn c_fmemopen(buffer: AnyPtr, size: usize, mode: Ptr<i8>) -> Ptr<CFile> {
    let stream = c_tmpfile();
    if stream.is_null() {
        return stream;
    }
    let mode = mode.to_c_u8_bytes();
    let (kind, updates) = (mode[0], mode.contains(&b'+'));
    let buffer = (!buffer.is_null()).then(|| buffer.reinterpret_cast::<u8>());
    let mut contents = Vec::new();
    match &buffer {
        Some(buffer) if kind == b'w' && updates => buffer.write(0),
        Some(buffer) if kind != b'w' => {
            buffer.with_slice(size, |bytes| contents.extend_from_slice(bytes));
            if kind == b'a' {
                contents.truncate(contents.iter().position(|&c| c == 0).unwrap_or(size));
            }
        }
        _ => {}
    }
    stream.with_mut(|file| {
        file.write(&contents);
        if kind != b'a' {
            file.rewind();
        }
        file.memory = Some(Memory::Buffer {
            buffer,
            size,
            was_full: contents.len() == size,
            is_written: false,
        });
    });
    stream
}

pub fn c_open_memstream(buffer: Ptr<Ptr<i8>>, size: Ptr<usize>) -> Ptr<CFile> {
    let stream = c_tmpfile();
    if !stream.is_null() {
        buffer.write(Ptr::null());
        size.write(0);
        stream.with_mut(|file| file.memory = Some(Memory::Growing(buffer, size)));
    }
    stream
}

pub fn c_open_wmemstream(buffer: Ptr<Ptr<i32>>, size: Ptr<usize>) -> Ptr<CFile> {
    let stream = c_tmpfile();
    if !stream.is_null() {
        buffer.write(Ptr::null());
        size.write(0);
        stream.with_mut(|file| file.memory = Some(Memory::GrowingWide(buffer, size)));
    }
    stream
}

crate::thread::runtime_static! {
    // The commands of popen, by the file descriptor of the stream.
    static COMMANDS: RefCell<HashMap<i32, Child>> = RefCell::new(HashMap::new());
}

pub fn c_popen(command: Ptr<i8>, mode: Ptr<i8>) -> Ptr<CFile> {
    let reads = mode.read() as u8 == b'r';
    let child = command.with_c_os_str(|command| {
        let mut shell = Command::new("/bin/sh");
        shell.arg("-c").arg(command);
        if reads {
            shell.stdout(Stdio::piped()).spawn()
        } else {
            shell.stdin(Stdio::piped()).spawn()
        }
    });
    let mut child = match child {
        Ok(child) => child,
        Err(error) => {
            cpp2rust_errno().write(error.raw_os_error().unwrap_or(libc::EIO));
            return Ptr::null();
        }
    };
    let fd = if reads {
        child.stdout.take().unwrap().into()
    } else {
        child.stdin.take().unwrap().into()
    };
    let fd = FdRegistry::register(fd);
    COMMANDS.with(|commands| commands.borrow_mut().insert(fd, child));
    Ptr::alloc(CFile::new(fd))
}

pub fn c_pclose(file: Ptr<CFile>) -> i32 {
    let fd = file.with(|file| file.fd);
    let Some(mut child) = COMMANDS.with(|commands| commands.borrow_mut().remove(&fd)) else {
        cpp2rust_errno().write(libc::ECHILD);
        return -1;
    };
    file.with(CFile::close);
    file.delete();
    crate::without_turn(|| child.wait()).map_or(-1, ExitStatusExt::into_raw)
}

pub fn c_dprintf(fd: i32, format: Ptr<i8>, va: &[VaArg]) -> i32 {
    let text = format.with_c_bytes(|format| crate::format_c(format, va));
    CFile::new(fd).write(&text) as i32
}

// The input of a function like scanf.
struct Input<'a> {
    get: &'a mut dyn FnMut() -> Option<u8>,
    next: Option<u8>,
    // The number of characters used.
    used: usize,
}

impl Input<'_> {
    fn peek(&mut self) -> Option<u8> {
        if self.next.is_none() {
            self.next = (self.get)();
        }
        self.next
    }

    fn take_if(&mut self, accepts: impl FnOnce(u8) -> bool) -> Option<u8> {
        let c = self.peek().filter(|&c| accepts(c))?;
        self.next = None;
        self.used += 1;
        Some(c)
    }

    fn skip_spaces(&mut self) {
        while self.take_if(is_space).is_some() {}
    }
}

fn is_space(c: u8) -> bool {
    matches!(c, b' ' | b'\t'..=b'\r')
}

// The text of an integer, without a prefix like 0x, and its base.
fn scan_integer(input: &mut Input, mut base: u32, mut width: usize) -> Option<(Vec<u8>, u32)> {
    let mut text = Vec::new();
    let mut take = |text: &mut Vec<u8>, accepts: &dyn Fn(u8) -> bool| {
        let c = if width == 0 {
            None
        } else {
            input.take_if(accepts)
        };
        text.extend(c);
        width -= c.is_some() as usize;
        c.is_some()
    };
    take(&mut text, &|c| matches!(c, b'+' | b'-'));
    let mut has_digits = take(&mut text, &|c| c == b'0');
    if has_digits && matches!(base, 0 | 16) && take(&mut text, &|c| matches!(c, b'x' | b'X')) {
        text.pop();
        base = 16;
        has_digits = false;
    } else if base == 0 {
        base = if has_digits { 8 } else { 10 };
    }
    while take(&mut text, &|c| (c as char).is_digit(base)) {
        has_digits = true;
    }
    has_digits.then_some((text, base))
}

fn scan_float(input: &mut Input, mut width: usize) -> Option<f64> {
    let mut text = Vec::new();
    // Whether `text` with `c` can start a number.
    fn is_prefix(text: &[u8]) -> bool {
        let text = text.to_ascii_lowercase();
        let digits = match text.first() {
            Some(b'+' | b'-') => &text[1..],
            _ => &text[..],
        };
        if b"infinity".starts_with(digits) || b"nan".starts_with(digits) {
            return true;
        }
        let (digits, is_digit, exponent): (_, fn(&u8) -> bool, _) = match digits.strip_prefix(b"0x")
        {
            Some(digits) => (digits, u8::is_ascii_hexdigit, b'p'),
            None => (digits, u8::is_ascii_digit, b'e'),
        };
        let mantissa = digits.iter().position(|&c| c == exponent);
        let (mantissa, exponent) = match mantissa {
            Some(at) => (&digits[..at], &digits[at + 1..]),
            None => (digits, &[][..]),
        };
        let exponent = match exponent.first() {
            Some(b'+' | b'-') => &exponent[1..],
            _ => exponent,
        };
        mantissa.iter().filter(|&&c| c == b'.').count() <= 1
            && mantissa.iter().all(|c| *c == b'.' || is_digit(c))
            && exponent.iter().all(u8::is_ascii_digit)
    }
    while width > 0
        && let Some(c) = input.peek()
    {
        text.push(c);
        if !is_prefix(&text) {
            text.pop();
            break;
        }
        input.take_if(|_| true);
        width -= 1;
    }
    let string = Ptr::<i8>::alloc_c_str(&text);
    let end = crate::Value::new(RefCell::new(Ptr::<i8>::null()));
    let value = crate::c_strtod(string.clone(), crate::AsPointer::as_pointer(&end));
    let matched = !text.is_empty() && end.borrow().read() == 0;
    string.delete();
    matched.then_some(value)
}

// The characters of a set like [a-z], and the length of the set in the format.
fn scan_set(format: &[u8]) -> ([bool; 256], usize) {
    let negated = format.first() == Some(&b'^');
    let mut at = negated as usize;
    let mut set = [negated; 256];
    let start = at;
    while at < format.len() && (format[at] != b']' || at == start) {
        let first = format[at];
        let last = match format.get(at + 1..at + 3) {
            Some(&[b'-', last]) if last != b']' => {
                at += 2;
                last
            }
            _ => first,
        };
        for c in first..=last {
            set[c as usize] = !negated;
        }
        at += 1;
    }
    (set, at + 1)
}

fn scan(input: &mut Input, format: &[u8], mut va: impl crate::VaArgs) -> i32 {
    let mut count = 0;
    let mut converted = false;
    let mut rest = format;
    while let Some((&c, tail)) = rest.split_first() {
        rest = tail;
        if is_space(c) {
            input.skip_spaces();
            continue;
        }
        if c != b'%' || rest.first() == Some(&b'%') {
            if c == b'%' {
                rest = &rest[1..];
                input.skip_spaces();
            }
            if input.take_if(|next| next == c).is_none() {
                let at_end = input.peek().is_none() && !converted;
                return if at_end { -1 } else { count };
            }
            continue;
        }
        let suppressed = rest.first() == Some(&b'*');
        rest = &rest[suppressed as usize..];
        let digits = rest.iter().take_while(|c| c.is_ascii_digit()).count();
        let width = std::str::from_utf8(&rest[..digits])
            .unwrap()
            .parse::<usize>()
            .ok();
        rest = &rest[digits..];
        let length = rest.iter().take_while(|c| b"hlLqjzt".contains(c)).count();
        let (length, tail) = rest.split_at(length);
        let (&conversion, tail) = tail.split_first().expect("scanf: incomplete conversion");
        rest = tail;
        if !matches!(conversion, b'c' | b'[' | b'n') {
            input.skip_spaces();
        }
        if conversion != b'n' && input.peek().is_none() {
            return if converted { count } else { -1 };
        }
        let mut arg = || va.next_arg();
        match conversion {
            b'd' | b'i' | b'u' | b'o' | b'x' | b'X' | b'p' | b'n' => {
                let value = if conversion == b'n' {
                    input.used as u64
                } else {
                    let base = match conversion {
                        b'd' | b'u' => 10,
                        b'i' => 0,
                        b'o' => 8,
                        _ => 16,
                    };
                    let width = width.unwrap_or(usize::MAX);
                    let Some((text, base)) = scan_integer(input, base, width) else {
                        return count;
                    };
                    let digits = text.iter().filter_map(|&c| (c as char).to_digit(base));
                    let value = digits.fold(0u64, |value, digit| {
                        value.wrapping_mul(base as u64).wrapping_add(digit as u64)
                    });
                    if text.starts_with(b"-") {
                        value.wrapping_neg()
                    } else {
                        value
                    }
                };
                if !suppressed {
                    match length {
                        b"hh" => arg().store(value as i8),
                        b"h" => arg().store(value as i16),
                        b"" => arg().store(value as i32),
                        _ => arg().store(value as i64),
                    }
                }
            }
            b'f' | b'F' | b'e' | b'E' | b'g' | b'G' | b'a' | b'A' => {
                let Some(value) = scan_float(input, width.unwrap_or(usize::MAX)) else {
                    return count;
                };
                if !suppressed {
                    match length {
                        b"" => arg().store(value as f32),
                        _ => arg().store(value),
                    }
                }
            }
            b's' | b'c' | b'[' => {
                let default_width = if conversion == b'c' { 1 } else { usize::MAX };
                let width = width.unwrap_or(default_width);
                let set = if conversion == b'[' {
                    let (set, len) = scan_set(rest);
                    rest = &rest[len..];
                    set
                } else {
                    std::array::from_fn(|c| conversion == b'c' || !is_space(c as u8))
                };
                let mut text = Vec::new();
                while text.len() < width
                    && let Some(c) = input.take_if(|c| set[c as usize])
                {
                    text.push(c);
                }
                if text.is_empty() || (conversion == b'c' && text.len() < width) {
                    return count;
                }
                if !suppressed {
                    if length == b"l" {
                        let Some(mut characters) = crate::wide_characters(text) else {
                            return count;
                        };
                        if conversion != b'c' {
                            characters.push(0);
                        }
                        arg().store_wide(&characters);
                    } else {
                        if conversion != b'c' {
                            text.push(0);
                        }
                        arg().store_bytes(&text);
                    }
                }
            }
            other => panic!("scanf: unsupported conversion %{}", other as char),
        }
        converted = true;
        count += (!suppressed && conversion != b'n') as i32;
    }
    count
}

pub fn c_fclose(file: Ptr<CFile>) -> i32 {
    let result = file.with(|file| file.close());
    // The standard streams aren't allocated.
    if ![crate::c_stdin(), crate::c_stdout(), crate::c_stderr()].contains(&file) {
        file.delete();
    }
    result
}

pub fn c_vfscanf(file: Ptr<CFile>, format: Ptr<i8>, va: impl crate::VaArgs) -> i32 {
    let mut get = || u8::try_from(file.getc()).ok();
    let mut input = Input {
        get: &mut get,
        next: None,
        used: 0,
    };
    let result = scan(&mut input, &format.to_c_u8_bytes(), va);
    if let Some(c) = input.next {
        file.with_mut(|file| file.ungetc(c as i32));
    }
    result
}

pub fn c_fscanf(file: Ptr<CFile>, format: Ptr<i8>, va: &[VaArg]) -> i32 {
    c_vfscanf(file, format, va.iter())
}

fn scan_bytes(string: &[u8], format: &[u8], va: impl crate::VaArgs) -> i32 {
    let mut bytes = string.iter().copied();
    let mut input = Input {
        get: &mut || bytes.next(),
        next: None,
        used: 0,
    };
    scan(&mut input, format, va)
}

pub fn c_vsscanf(string: Ptr<i8>, format: Ptr<i8>, va: impl crate::VaArgs) -> i32 {
    scan_bytes(&string.to_c_u8_bytes(), &format.to_c_u8_bytes(), va)
}

pub fn c_sscanf(string: Ptr<i8>, format: Ptr<i8>, va: &[VaArg]) -> i32 {
    c_vsscanf(string, format, va.iter())
}

pub fn c_vfprintf(file: Ptr<CFile>, format: Ptr<i8>, va: impl crate::VaArgs) -> i32 {
    let text = format.with_c_bytes(|format| crate::format_va(format, va));
    file.write_stream(&text) as i32
}

pub fn c_vdprintf(fd: i32, format: Ptr<i8>, va: impl crate::VaArgs) -> i32 {
    let text = format.with_c_bytes(|format| crate::format_va(format, va));
    CFile::new(fd).write(&text) as i32
}

pub fn c_vsnprintf(buffer: Ptr<i8>, size: usize, format: Ptr<i8>, va: impl crate::VaArgs) -> i32 {
    let mut text = format.with_c_bytes(|format| crate::format_va(format, va));
    let len = text.len() as i32;
    if size > 0 {
        text.truncate(size - 1);
        text.push(0);
        buffer.write_c_bytes(&text);
    }
    len
}

/// The functions with a `va_list` of the unsafe model.
pub mod unsafe_va {
    use super::{Input, scan, scan_bytes};
    use crate::{VaArg, format_va};
    use std::ffi::CStr;

    unsafe fn format(format: *const libc::c_char, va: *const VaArg) -> Vec<u8> {
        format_va(unsafe { CStr::from_ptr(format) }.to_bytes(), va)
    }

    /// # Safety
    /// The same as for the C function.
    pub unsafe fn vfprintf(
        file: *mut libc::FILE,
        fmt: *const libc::c_char,
        va: *const VaArg,
    ) -> i32 {
        unsafe {
            let text = format(fmt, va);
            if libc::fwrite(text.as_ptr().cast(), 1, text.len(), file) < text.len() {
                return -1;
            }
            text.len() as i32
        }
    }

    /// # Safety
    /// The same as for the C function.
    pub unsafe fn vprintf(fmt: *const libc::c_char, va: *const VaArg) -> i32 {
        unsafe { vfprintf(crate::c_stdout_unsafe(), fmt, va) }
    }

    /// # Safety
    /// The same as for the C function.
    pub unsafe fn vsprintf(
        buffer: *mut libc::c_char,
        fmt: *const libc::c_char,
        va: *const VaArg,
    ) -> i32 {
        unsafe { vsnprintf(buffer, usize::MAX, fmt, va) }
    }

    /// # Safety
    /// The same as for the C function.
    pub unsafe fn vscanf(format: *const libc::c_char, va: *const VaArg) -> i32 {
        unsafe { vfscanf(crate::c_stdin_unsafe(), format, va) }
    }

    /// # Safety
    /// The same as for the C function.
    pub unsafe fn vdprintf(fd: i32, fmt: *const libc::c_char, va: *const VaArg) -> i32 {
        unsafe {
            let text = format(fmt, va);
            libc::write(fd, text.as_ptr().cast(), text.len()) as i32
        }
    }

    /// # Safety
    /// The same as for the C function.
    pub unsafe fn vsnprintf(
        buffer: *mut libc::c_char,
        size: usize,
        fmt: *const libc::c_char,
        va: *const VaArg,
    ) -> i32 {
        unsafe {
            let mut text = format(fmt, va);
            let len = text.len() as i32;
            if size > 0 {
                text.truncate(size - 1);
                text.push(0);
                std::ptr::copy_nonoverlapping(text.as_ptr().cast(), buffer, text.len());
            }
            len
        }
    }

    /// # Safety
    /// The same as for the C function.
    pub unsafe fn vasprintf(
        to: *mut *mut libc::c_char,
        fmt: *const libc::c_char,
        va: *const VaArg,
    ) -> i32 {
        unsafe {
            let mut text = format(fmt, va);
            text.push(0);
            *to = libc::malloc(text.len()).cast();
            std::ptr::copy_nonoverlapping(text.as_ptr().cast(), *to, text.len());
            text.len() as i32 - 1
        }
    }

    /// # Safety
    /// The same as for the C function.
    pub unsafe fn vsscanf(
        string: *const libc::c_char,
        format: *const libc::c_char,
        va: *const VaArg,
    ) -> i32 {
        unsafe {
            let string = CStr::from_ptr(string).to_bytes();
            scan_bytes(string, CStr::from_ptr(format).to_bytes(), va)
        }
    }

    /// # Safety
    /// The same as for the C function.
    pub unsafe fn vfscanf(
        file: *mut libc::FILE,
        format: *const libc::c_char,
        va: *const VaArg,
    ) -> i32 {
        unsafe {
            // A stream that wide characters are read from has no other reads.
            let is_wide = crate::c_api::fwide(file, 0) > 0;
            let mut pending = 0i64;
            let mut get = || {
                if !is_wide {
                    return u8::try_from(libc::fgetc(file)).ok();
                }
                if pending >> 32 <= 0 {
                    let c = crate::c_api::fgetwc(file);
                    pending = crate::encode_character(c as i32);
                    if c == u32::MAX || pending < 0 {
                        pending = 0;
                        return None;
                    }
                }
                let byte = pending as u8;
                let rest = (pending & 0xffff_ffff) >> 8;
                pending = ((pending >> 32) - 1) << 32 | rest;
                Some(byte)
            };
            let mut input = Input {
                get: &mut get,
                next: None,
                used: 0,
            };
            let result = scan(&mut input, CStr::from_ptr(format).to_bytes(), va);
            if let Some(c) = input.next {
                if is_wide {
                    let rest = (pending & 0xffff_ffff) << 8 | c as i64;
                    let c = crate::decode_character(rest as u32, (pending >> 32) as i32 + 1);
                    crate::c_api::ungetwc(c as u32, file);
                } else {
                    libc::ungetc(c as i32, file);
                }
            }
            result
        }
    }
}

pub fn c_fputc(c: i32, file: Ptr<CFile>) -> i32 {
    let byte = c as u8;
    let written = crate::c_fwrite(Ptr::alloc(byte).to_any(), 1, 1, file);
    if written == 1 {
        i32::from(byte)
    } else {
        libc::EOF
    }
}

// The streams have no locks, and the size of their buffers is fixed.
pub fn c_use_file(file: Ptr<CFile>) {
    file.with(|_| ());
}

pub fn c_getw(file: Ptr<CFile>) -> i32 {
    let mut bytes = [0; 4];
    for byte in &mut bytes {
        match file.getc() {
            libc::EOF => return libc::EOF,
            c => *byte = c as u8,
        }
    }
    i32::from_ne_bytes(bytes)
}

pub fn c_putw(value: i32, file: Ptr<CFile>) -> i32 {
    let is_written = |&byte: &u8| c_fputc(byte.into(), file.clone()) != libc::EOF;
    if value.to_ne_bytes().iter().all(is_written) {
        0
    } else {
        libc::EOF
    }
}
