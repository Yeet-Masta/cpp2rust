// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::thread::runtime_static;
use crate::{
    ByteRepr, CopyConstructible, DefaultConstructible, MoveConstructible, Ptr, Record, Swappable,
    TriviallyCopyable, TriviallyDefaultConstructible, ZeroInitialization,
};
use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::CString;
use std::mem::{offset_of, size_of};
use std::rc::Rc;

// The regex_t of C, which the libc crate has no public members of.
#[repr(C)]
pub struct RegexLayout {
    data: [usize; 6],
    pub re_nsub: usize,
    flags: usize,
}

const _: () = assert!(size_of::<RegexLayout>() >= size_of::<libc::regex_t>());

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
#[byte_size(size_of::<::libc::regex_t>())]
pub struct Regex {
    // The number of the compiled expression, or 0.
    #[offset(0)]
    id: u64,
    #[offset(offset_of!(RegexLayout, re_nsub))]
    pub re_nsub: usize,
}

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
#[byte_size(size_of::<::libc::regmatch_t>())]
pub struct Regmatch {
    #[offset(0)]
    pub rm_so: i32,
    #[offset(4)]
    pub rm_eo: i32,
}

struct Compiled(Box<libc::regex_t>);

impl Drop for Compiled {
    fn drop(&mut self) {
        unsafe { libc::regfree(&mut *self.0) };
    }
}

runtime_static! {
    static COMPILED: RefCell<HashMap<u64, Rc<Compiled>>> = RefCell::new(HashMap::new());
}

fn get(regex: &Ptr<Regex>) -> Rc<Compiled> {
    let id = regex.with(|regex| regex.id);
    COMPILED
        .with(|compiled| compiled.borrow().get(&id).cloned())
        .expect("ub: the regular expression isn't compiled")
}

fn to_c(string: &Ptr<i8>) -> CString {
    CString::new(string.to_c_u8_bytes()).expect("no zero is in a C string")
}

pub fn c_regcomp(regex: Ptr<Regex>, pattern: Ptr<i8>, flags: i32) -> i32 {
    let mut compiled: Box<libc::regex_t> = Box::new(unsafe { std::mem::zeroed() });
    let status = unsafe { libc::regcomp(&mut *compiled, to_c(&pattern).as_ptr(), flags) };
    if status != 0 {
        return status;
    }
    let layout: *const libc::regex_t = &*compiled;
    let re_nsub = unsafe { (*layout.cast::<RegexLayout>()).re_nsub };
    let id = COMPILED.with(|all| {
        let mut all = all.borrow_mut();
        let id = (1..).find(|id| !all.contains_key(id)).unwrap();
        all.insert(id, Rc::new(Compiled(compiled)));
        id
    });
    regex.write(Regex { id, re_nsub });
    0
}

pub fn c_regexec(
    regex: Ptr<Regex>,
    string: Ptr<i8>,
    count: usize,
    matches: Ptr<Regmatch>,
    flags: i32,
) -> i32 {
    // The pointer is not used if the expression doesn't report matches.
    let count = if matches.is_null() { 0 } else { count };
    let mut found: Vec<libc::regmatch_t> = Vec::new();
    #[cfg(target_os = "linux")]
    let start_end = libc::REG_STARTEND;
    #[cfg(not(target_os = "linux"))]
    let start_end = 0;
    let bounds = flags & start_end != 0;
    for i in 0..count.max(bounds as usize) {
        let place = matches.offset(i).read();
        found.push(libc::regmatch_t {
            rm_so: place.rm_so,
            rm_eo: place.rm_eo,
        });
    }
    let string = if bounds {
        let end = found[0].rm_eo as usize;
        CString::new(string.with_slice(end, |s| s.iter().map(|&c| c as u8).collect::<Vec<_>>()))
            .expect("no zero is in a C string")
    } else {
        to_c(&string)
    };
    let regex = get(&regex);
    let status =
        unsafe { libc::regexec(&*regex.0, string.as_ptr(), count, found.as_mut_ptr(), flags) };
    for (i, place) in found.iter().take(count).enumerate() {
        matches.offset(i).write(Regmatch {
            rm_so: place.rm_so,
            rm_eo: place.rm_eo,
        });
    }
    status
}

pub fn c_regerror(error: i32, _regex: Ptr<Regex>, buffer: Ptr<i8>, size: usize) -> usize {
    let mut message = vec![0_u8; 256];
    let needed = unsafe {
        libc::regerror(
            error,
            std::ptr::null(),
            message.as_mut_ptr().cast(),
            message.len(),
        )
    };
    if size > 0 {
        message.truncate((needed - 1).min(size - 1));
        message.push(0);
        buffer.write_c_bytes(&message);
    }
    needed
}

pub fn c_regfree(regex: Ptr<Regex>) {
    let id = regex.with_mut(|regex| std::mem::take(&mut regex.id));
    COMPILED.with(|compiled| compiled.borrow_mut().remove(&id));
}
