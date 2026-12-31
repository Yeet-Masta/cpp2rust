// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{AnyPtr, Ptr, cpp2rust_errno, with_foreign_errno};
use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::CString;

// The program has the address of the converter, which it can't access.
thread_local! {
    static CONVERTERS: RefCell<HashMap<usize, libc::iconv_t>> = RefCell::new(HashMap::new());
}

const ERROR: usize = usize::MAX;

fn converter(handle: &AnyPtr) -> libc::iconv_t {
    let converter = CONVERTERS.with_borrow(|open| open.get(&handle.to_int()).copied());
    converter.expect("ub: the converter is not open")
}

pub fn c_iconv_open(to: Ptr<i8>, from: Ptr<i8>) -> AnyPtr {
    let name =
        |name: Ptr<i8>| CString::new(name.to_c_u8_bytes()).expect("no zero is in a C string");
    let (to, from) = (name(to), name(from));
    let converter = with_foreign_errno(|| unsafe { libc::iconv_open(to.as_ptr(), from.as_ptr()) });
    if converter.addr() != ERROR {
        CONVERTERS.with_borrow_mut(|open| open.insert(converter.addr(), converter));
    }
    AnyPtr::from_int(converter.addr())
}

pub fn c_iconv(
    handle: AnyPtr,
    input: Ptr<Ptr<i8>>,
    input_size: Ptr<usize>,
    output: Ptr<Ptr<i8>>,
    output_size: Ptr<usize>,
) -> usize {
    let converter = converter(&handle);
    let mut from = Vec::new();
    let has_input = !input.is_null() && !input.read().is_null();
    if has_input {
        from = input
            .read()
            .with_slice(input_size.read(), |bytes| bytes.to_vec());
    }
    let has_output = !output.is_null() && !output.read().is_null();
    let mut to = vec![0i8; if has_output { output_size.read() } else { 0 }];
    let (mut from_left, mut to_left) = (from.len(), to.len());
    let mut from_address = from.as_mut_ptr();
    let mut to_address = to.as_mut_ptr();
    let result = with_foreign_errno(|| unsafe {
        libc::iconv(
            converter,
            if has_input {
                &mut from_address
            } else {
                std::ptr::null_mut()
            },
            &mut from_left,
            if has_output {
                &mut to_address
            } else {
                std::ptr::null_mut()
            },
            &mut to_left,
        )
    });
    if has_input {
        input.write(input.read().offset(from.len() - from_left));
        input_size.write(from_left);
    }
    if has_output {
        let written = to.len() - to_left;
        let start = output.read();
        start.with_slice_mut(written, |bytes| bytes.copy_from_slice(&to[..written]));
        output.write(start.offset(written));
        output_size.write(to_left);
    }
    result
}

pub fn c_iconv_close(handle: AnyPtr) -> i32 {
    match CONVERTERS.with_borrow_mut(|open| open.remove(&handle.to_int())) {
        Some(converter) => with_foreign_errno(|| unsafe { libc::iconv_close(converter) }),
        None => {
            cpp2rust_errno().write(libc::EBADF);
            -1
        }
    }
}
