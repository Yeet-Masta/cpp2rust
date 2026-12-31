// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{
    AsPointer, ByteRepr, CopyConstructible, DefaultConstructible, MoveConstructible, Ptr, Record,
    Swappable, TriviallyCopyable, TriviallyDefaultConstructible, Value, ZeroInitialization,
};
use std::cell::{Cell, RefCell};
use std::mem::{offset_of, size_of};
use std::rc::Rc;

#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    DefaultConstructible,
    TriviallyDefaultConstructible,
    CopyConstructible,
    MoveConstructible,
    Swappable,
    TriviallyCopyable,
)]
#[byte_size(size_of::<::libc::option>())]
pub struct GetoptOption {
    #[offset(offset_of!(::libc::option, name))]
    pub name: Ptr<i8>,
    #[offset(offset_of!(::libc::option, has_arg))]
    pub has_arg: i32,
    #[offset(offset_of!(::libc::option, flag))]
    pub flag: Ptr<i32>,
    #[offset(offset_of!(::libc::option, val))]
    pub val: i32,
}

impl ByteRepr for ::libc::option {}

crate::constructor::impl_trivial_copy_move!(::libc::option,);

crate::constructor::impl_default_by_zeroed!(::libc::option,);

unsafe extern "C" {
    static mut optarg: *mut libc::c_char;
    static mut optind: i32;
    static mut opterr: i32;
    static mut optopt: i32;
    pub fn getopt_long_only(
        argc: i32,
        argv: *const *mut libc::c_char,
        shorts: *const libc::c_char,
        longs: *const libc::option,
        index: *mut i32,
    ) -> i32;
}

pub fn optarg_unsafe() -> *mut *mut libc::c_char {
    &raw mut optarg
}

pub fn optind_unsafe() -> *mut i32 {
    &raw mut optind
}

pub fn opterr_unsafe() -> *mut i32 {
    &raw mut opterr
}

pub fn optopt_unsafe() -> *mut i32 {
    &raw mut optopt
}

crate::thread_static! {
    static OPTARG: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::null()));
    static OPTIND: Value<i32> = Rc::new(RefCell::new(1));
    static OPTERR: Value<i32> = Rc::new(RefCell::new(1));
    static OPTOPT: Value<i32> = Rc::new(RefCell::new('?' as i32));
    // The place in the argument of several short options, and the range of the
    // arguments that aren't options, which are moved to the end.
    static STATE: Cell<(usize, i32, i32)> = const { Cell::new((0, 1, 1)) };
}

pub fn c_optarg() -> Ptr<Ptr<i8>> {
    OPTARG.with(AsPointer::as_pointer)
}

pub fn c_optind() -> Ptr<i32> {
    OPTIND.with(AsPointer::as_pointer)
}

pub fn c_opterr() -> Ptr<i32> {
    OPTERR.with(AsPointer::as_pointer)
}

pub fn c_optopt() -> Ptr<i32> {
    OPTOPT.with(AsPointer::as_pointer)
}

fn bytes(ptr: &Ptr<i8>) -> Vec<u8> {
    ptr.with_c_bytes(|bytes| bytes.to_vec())
}

// Moves the arguments [first, last) after those of [last, end).
fn exchange(argv: &Ptr<Ptr<i8>>, first: i32, last: i32, end: i32) {
    let mut args: Vec<Ptr<i8>> = (first..end)
        .map(|i| argv.offset(i as usize).read())
        .collect();
    args.rotate_left((last - first) as usize);
    for (i, arg) in (first..end).zip(args) {
        argv.offset(i as usize).write(arg);
    }
}

struct Parser {
    argc: i32,
    argv: Ptr<Ptr<i8>>,
    shorts: Vec<u8>,
    longs: Ptr<GetoptOption>,
    index: Ptr<i32>,
    // Whether it reports errors, and a missing argument by a colon.
    print: bool,
    colon: bool,
}

impl Parser {
    fn arg(&self, i: i32) -> Ptr<i8> {
        self.argv.offset(i as usize).read()
    }

    fn error(&self, message: &[u8]) {
        if self.print {
            let mut line = bytes(&self.arg(0));
            line.extend_from_slice(b": ");
            line.extend_from_slice(message);
            line.push(b'\n');
            let _ = std::io::Write::write_all(&mut std::io::stderr(), &line);
        }
    }

    // The long option in arg, which starts at start and has the prefix.
    fn long(&self, arg: &Ptr<i8>, start: usize, prefix: &str, or_short: bool) -> Option<i32> {
        let text = bytes(&arg.offset(start));
        let equals = text.iter().position(|&c| c == b'=');
        let name = &text[..equals.unwrap_or(text.len())];
        let mut found: Option<(usize, GetoptOption)> = None;
        let mut candidates = Vec::new();
        let mut ambiguous = false;
        for i in 0.. {
            let option = self.longs.offset(i).read();
            if option.name.is_null() {
                break;
            }
            let long = bytes(&option.name);
            if long == name {
                found = Some((i, option));
                ambiguous = false;
                break;
            }
            if long.starts_with(name) {
                candidates.push(long);
                match &found {
                    Some((_, first)) => {
                        ambiguous |= or_short
                            || first.has_arg != option.has_arg
                            || first.flag != option.flag
                            || first.val != option.val;
                    }
                    None => found = Some((i, option)),
                }
            }
        }
        let option_name = [prefix.as_bytes(), name].concat();
        if ambiguous {
            let mut message = b"option '".to_vec();
            message.extend_from_slice(prefix.as_bytes());
            message.extend_from_slice(&text);
            message.extend_from_slice(b"' is ambiguous; possibilities:");
            for candidate in candidates {
                message.extend_from_slice(b" '");
                message.extend_from_slice(prefix.as_bytes());
                message.extend_from_slice(&candidate);
                message.push(b'\'');
            }
            self.error(&message);
            c_optind().write(c_optind().read() + 1);
            c_optopt().write(0);
            return Some('?' as i32);
        }
        let Some((i, option)) = found else {
            if or_short && prefix == "-" && self.shorts.contains(&text[0]) {
                return None;
            }
            self.error(&[b"unrecognized option '", prefix.as_bytes(), &text, b"'"].concat());
            c_optind().write(c_optind().read() + 1);
            c_optopt().write(0);
            return Some('?' as i32);
        };
        c_optind().write(c_optind().read() + 1);
        if let Some(equals) = equals {
            if option.has_arg == 0 {
                self.error(
                    &[
                        b"option '",
                        &option_name[..],
                        b"' doesn't allow an argument",
                    ]
                    .concat(),
                );
                c_optopt().write(option.val);
                return Some('?' as i32);
            }
            c_optarg().write(arg.offset(start + equals + 1));
        } else if option.has_arg == 1 {
            let next = c_optind().read();
            if next >= self.argc {
                self.error(&[b"option '", &option_name[..], b"' requires an argument"].concat());
                c_optopt().write(option.val);
                return Some(if self.colon { ':' } else { '?' } as i32);
            }
            c_optarg().write(self.arg(next));
            c_optind().write(next + 1);
        }
        if !self.index.is_null() {
            self.index.write(i as i32);
        }
        if option.flag.is_null() {
            return Some(option.val);
        }
        option.flag.write(option.val);
        Some(0)
    }

    // The short option at place in the current argument.
    fn short(&self, arg: &Ptr<i8>, place: &mut usize) -> i32 {
        let c = arg.offset(*place).read() as u8;
        *place += 1;
        let last = arg.offset(*place).read() == 0;
        let at = self.shorts.iter().position(|&s| s == c);
        let index = c_optind().read();
        let kind = at.map(|at| {
            let rest = &self.shorts[at + 1..];
            rest.iter().take(2).take_while(|&&s| s == b':').count()
        });
        let place_now = *place;
        if last {
            *place = 0;
            c_optind().write(index + 1);
        }
        let Some(kind) = kind.filter(|_| c != b':' && c != b';') else {
            self.error(&[b"invalid option -- '", &[c][..], b"'"].concat());
            c_optopt().write(c as i32);
            return '?' as i32;
        };
        if kind == 0 {
            return c as i32;
        }
        *place = 0;
        c_optind().write(index + 1);
        if !last {
            c_optarg().write(arg.offset(place_now));
        } else if kind == 2 {
            c_optarg().write(Ptr::null());
        } else if index + 1 < self.argc {
            c_optarg().write(self.arg(index + 1));
            c_optind().write(index + 2);
        } else {
            self.error(&[b"option requires an argument -- '", &[c][..], b"'"].concat());
            c_optopt().write(c as i32);
            return if self.colon { ':' } else { '?' } as i32;
        }
        c as i32
    }
}

/// getopt, or getopt_long if there are long options, which start with one dash
/// too if `only`.
pub fn c_getopt(
    argc: i32,
    argv: Ptr<Ptr<i8>>,
    shorts: Ptr<i8>,
    longs: Ptr<GetoptOption>,
    index: Ptr<i32>,
    only: bool,
) -> i32 {
    if argc < 1 {
        return -1;
    }
    c_optarg().write(Ptr::null());
    let (mut place, mut first, mut last) = STATE.with(Cell::get);
    if c_optind().read() == 0 {
        c_optind().write(1);
        (place, first, last) = (0, 1, 1);
    }
    let mut shorts = bytes(&shorts);
    let order = shorts.first().copied().filter(|c| b"-+".contains(c));
    if order.is_some() {
        shorts.remove(0);
    }
    let colon = shorts.first() == Some(&b':');
    let parser = Parser {
        argc,
        argv,
        print: c_opterr().read() != 0 && !colon,
        colon,
        shorts,
        longs,
        index,
    };
    let is_option = |i: i32| {
        let arg = parser.arg(i);
        arg.read() == b'-' as i8 && arg.offset(1).read() != 0
    };
    let result = 'result: {
        if place == 0 {
            let next = c_optind().read();
            last = last.min(next);
            first = first.min(next);
            let permute = order.is_none() && std::env::var_os("POSIXLY_CORRECT").is_none();
            if permute {
                if first != last && last != next {
                    exchange(&parser.argv, first, last, next);
                    first += next - last;
                } else if last != next {
                    first = next;
                }
                let mut next = next;
                while next < argc && !is_option(next) {
                    next += 1;
                }
                c_optind().write(next);
                last = next;
            }
            let next = c_optind().read();
            if next < argc && bytes(&parser.arg(next)) == b"--" {
                let next = next + 1;
                if first != last && last != next {
                    exchange(&parser.argv, first, last, next);
                    first += next - last;
                } else if first == last {
                    first = next;
                }
                last = argc;
                c_optind().write(argc);
            }
            let next = c_optind().read();
            if next >= argc {
                if first != last {
                    c_optind().write(first);
                }
                break 'result -1;
            }
            let arg = parser.arg(next);
            if !is_option(next) {
                if order != Some(b'-') {
                    break 'result -1;
                }
                c_optarg().write(arg);
                c_optind().write(next + 1);
                break 'result 1;
            }
            if !parser.longs.is_null() {
                if arg.offset(1).read() == b'-' as i8 {
                    break 'result parser.long(&arg, 2, "--", false).unwrap();
                }
                if only
                    && (arg.offset(2).read() != 0
                        || !parser.shorts.contains(&(arg.offset(1).read() as u8)))
                    && let Some(result) = parser.long(&arg, 1, "-", true)
                {
                    break 'result result;
                }
            }
            place = 1;
        }
        let arg = parser.arg(c_optind().read());
        parser.short(&arg, &mut place)
    };
    STATE.with(|state| state.set((place, first, last)));
    result
}
