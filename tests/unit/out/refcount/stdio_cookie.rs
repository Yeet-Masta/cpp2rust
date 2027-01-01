extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct __cpp2rust_cookie_functions_struct {
    #[offset(0)]
    #[byte_size(8)]
    pub read: FnPtr<fn(AnyPtr, Ptr<i8>, usize) -> isize>,
    #[offset(8)]
    #[byte_size(8)]
    pub write: FnPtr<fn(AnyPtr, Ptr<i8>, usize) -> isize>,
    #[offset(16)]
    #[byte_size(8)]
    pub seek: FnPtr<fn(AnyPtr, Ptr<::libc::off_t>, i32) -> i32>,
    #[offset(24)]
    #[byte_size(8)]
    pub close: FnPtr<fn(AnyPtr) -> i32>,
}
pub fn __cpp2rust_fopencookie_of_0(
    mut cookie: AnyPtr,
    mut mode: Ptr<i8>,
    mut functions: __cpp2rust_cookie_functions_struct,
) -> Ptr<CFile> {
    return libcc2rs::c_fopencookie(
        (mode).clone(),
        libcc2rs::Cookie {
            cookie: ((cookie).clone()),
            read: ((functions.read).clone()),
            write: ((functions.write).clone()),
            seek: ((functions.seek).clone()),
            close: ((functions.close).clone()),
            output: Default::default(),
        },
    );
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(10024)]
pub struct text {
    #[offset(0)]
    #[byte_size(10000)]
    #[array_len(10000)]
    pub bytes: Box<[i8]>,
    #[offset(10000)]
    pub size: usize,
    #[offset(10008)]
    pub position: usize,
    #[offset(10016)]
    pub is_closed: i32,
}
pub fn read_text_1(mut cookie: AnyPtr, mut to: Ptr<i8>, mut size: usize) -> isize {
    let mut text: Ptr<text> = cookie.reinterpret_cast::<text>();
    let mut rest: usize = (field!(text, size).read()).wrapping_sub(field!(text, position).read());
    if size > rest {
        size = rest;
    }
    if size > 100_usize {
        size = 100_usize;
    }
    {
        let mut __tmp_0 = { (to).to_any() };
        (__tmp_0).memcpy(
            &((array_field_ptr!(text, bytes).offset((field!(text, position).read()) as isize))
                .to_any()),
            size,
        );
        (__tmp_0).clone()
    };
    field!(text, position).write({ (field!(text, position).read()).wrapping_add(size) });
    return size as isize;
}
pub fn write_text_2(mut cookie: AnyPtr, mut from: Ptr<i8>, mut size: usize) -> isize {
    let mut text: Ptr<text> = cookie.reinterpret_cast::<text>();
    if { (field!(text, position).read()).wrapping_add(size) } > {
        ::std::mem::size_of::<[i8; 10000]>()
    } {
        return 0_isize;
    }
    {
        let mut __tmp_1 = {
            (array_field_ptr!(text, bytes).offset((field!(text, position).read()) as isize))
                .to_any()
        };
        (__tmp_1).memcpy(&((from).to_any()), size);
        (__tmp_1).clone()
    };
    field!(text, position).write({ (field!(text, position).read()).wrapping_add(size) });
    if { field!(text, position).read() } > { field!(text, size).read() } {
        field!(text, size).write(field!(text, position).read());
    }
    return size as isize;
}
pub fn seek_text_3(mut cookie: AnyPtr, mut offset: Ptr<::libc::off_t>, mut whence: i32) -> i32 {
    let mut text: Ptr<text> = cookie.reinterpret_cast::<text>();
    let mut position: ::libc::off_t = offset.read();
    if whence == ::libc::SEEK_CUR {
        position =
            { ((position as usize).wrapping_add(field!(text, position).read())) as ::libc::off_t };
    }
    if whence == ::libc::SEEK_END {
        position =
            { ((position as usize).wrapping_add(field!(text, size).read())) as ::libc::off_t };
    }
    if (position < (0 as ::libc::off_t))
        || ({ position } > { field!(text, size).read() as ::libc::off_t })
    {
        return -1_i32;
    }
    let __rhs = ({
        field!(text, position).write(position as usize);
        field!(text, position).read()
    }) as ::libc::off_t;
    offset.write(__rhs);
    return 0;
}
pub fn close_text_4(mut cookie: AnyPtr) -> i32 {
    field!(cookie.reinterpret_cast::<text>(), is_closed).write(1);
    return 0;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut text: Ptr<text> = libcc2rs::c_calloc(1_usize, 10024usize).reinterpret_cast::<text>();
    let mut functions: __cpp2rust_cookie_functions_struct = __cpp2rust_cookie_functions_struct {
        read: FnPtr::<fn(AnyPtr, Ptr<i8>, usize) -> isize>::new(read_text_1),
        write: FnPtr::<fn(AnyPtr, Ptr<i8>, usize) -> isize>::new(write_text_2),
        seek: FnPtr::<fn(AnyPtr, Ptr<::libc::off_t>, i32) -> i32>::new(seek_text_3),
        close: FnPtr::<fn(AnyPtr) -> i32>::new(close_text_4),
    };
    let mut f: Ptr<CFile> = {
        __cpp2rust_fopencookie_of_0(
            (text).to_any(),
            Ptr::<i8>::from_string_literal(b"w+"),
            (functions).clone(),
        )
    };
    {
        let mut i: i32 = 0;
        'loop_: while i < 100 {
            'for_body: {
                fprintf!((f).clone(), b"line %d\n", i);
            }
            i.prefix_inc();
        }
    }
    printf!(b"%zu\n", field!(text, size).read());
    libcc2rs::c_fflush((f).clone());
    printf!(
        b"%zu %ld\n",
        field!(text, size).read(),
        (f).with(|__f| __f.tell())
    );
    (f).with_mut(|__f| __f.rewind());
    let line: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..100).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let mut count: i32 = 0;
    'loop_: while !({
        let mut __tmp_2 = { line.decay() };
        if (::std::mem::size_of::<[i8; 100]>() as i32) <= 0 {
            Ptr::null()
        } else {
            let __max = ((::std::mem::size_of::<[i8; 100]>() as i32) - 1) as usize;
            let mut __dst = (__tmp_2).clone();
            let mut __count: usize = 0;
            let __prev_err = (f).with_mut(|__f| ::std::mem::take(&mut __f.err));
            while __count < __max {
                let __c = (f).getc();
                if __c < 0 {
                    break;
                }
                __dst.write(__c as i8);
                __dst += 1;
                __count += 1;
                if __c as u8 == b'\n' {
                    break;
                }
            }
            let __failed = (f).with_mut(|__f| {
                let __read_err = __f.err;
                __f.err |= __prev_err;
                __read_err
            });
            if __failed || (__max > 0 && __count == 0) {
                Ptr::null()
            } else {
                __dst.write(0);
                (__tmp_2).clone()
            }
        }
    })
    .is_null()
    {
        count.prefix_inc();
    }
    printf!(
        b"%d %s%d %d\n",
        count,
        line.decay(),
        ((f).with(|__f| __f.eof) as i32 != 0) as i32,
        (f).with(|__f| __f.err) as i32
    );
    printf!(
        b"%d\n",
        match (f).with_mut(|__f| __f.seek(5_i64, ::libc::SEEK_SET)) {
            -1 => -1,
            _ => 0,
        }
    );
    printf!(b"%c %ld\n", (f).getc(), (f).with(|__f| __f.tell()));
    printf!(
        b"%d\n",
        match (f).with_mut(|__f| __f.seek(-3_i32 as i64, ::libc::SEEK_END)) {
            -1 => -1,
            _ => 0,
        }
    );
    printf!(b"%s", {
        let mut __tmp_3 = { line.decay() };
        if (::std::mem::size_of::<[i8; 100]>() as i32) <= 0 {
            Ptr::null()
        } else {
            let __max = ((::std::mem::size_of::<[i8; 100]>() as i32) - 1) as usize;
            let mut __dst = (__tmp_3).clone();
            let mut __count: usize = 0;
            let __prev_err = (f).with_mut(|__f| ::std::mem::take(&mut __f.err));
            while __count < __max {
                let __c = (f).getc();
                if __c < 0 {
                    break;
                }
                __dst.write(__c as i8);
                __dst += 1;
                __count += 1;
                if __c as u8 == b'\n' {
                    break;
                }
            }
            let __failed = (f).with_mut(|__f| {
                let __read_err = __f.err;
                __f.err |= __prev_err;
                __read_err
            });
            if __failed || (__max > 0 && __count == 0) {
                Ptr::null()
            } else {
                __dst.write(0);
                (__tmp_3).clone()
            }
        }
    });
    printf!(
        b"%d\n",
        (match (f).with_mut(|__f| __f.seek(-1_i32 as i64, ::libc::SEEK_SET)) {
            -1 => -1,
            _ => 0,
        } == -1_i32) as i32
    );
    printf!(
        b"%d %d\n",
        libcc2rs::c_fclose((f).clone()),
        field!(text, is_closed).read()
    );
    f = {
        __cpp2rust_fopencookie_of_0(
            (text).to_any(),
            Ptr::<i8>::from_string_literal(b"r"),
            __cpp2rust_cookie_functions_struct {
                read: FnPtr::<fn(AnyPtr, Ptr<i8>, usize) -> isize>::new(read_text_1),
                write: FnPtr::<fn(AnyPtr, Ptr<i8>, usize) -> isize>::null(),
                seek: FnPtr::<fn(AnyPtr, Ptr<::libc::off_t>, i32) -> i32>::null(),
                close: FnPtr::<fn(AnyPtr) -> i32>::null(),
            },
        )
    };
    printf!(
        b"%d\n",
        match (f).with_mut(|__f| __f.seek(0_i64, ::libc::SEEK_SET)) {
            -1 => -1,
            _ => 0,
        }
    );
    printf!(b"%d\n", (f).getc());
    printf!(b"%d\n", libcc2rs::c_fclose((f).clone()));
    f = {
        __cpp2rust_fopencookie_of_0(
            (text).to_any(),
            Ptr::<i8>::from_string_literal(b"w"),
            __cpp2rust_cookie_functions_struct {
                read: FnPtr::<fn(AnyPtr, Ptr<i8>, usize) -> isize>::null(),
                write: FnPtr::<fn(AnyPtr, Ptr<i8>, usize) -> isize>::new(write_text_2),
                seek: FnPtr::<fn(AnyPtr, Ptr<::libc::off_t>, i32) -> i32>::null(),
                close: FnPtr::<fn(AnyPtr) -> i32>::null(),
            },
        )
    };
    {
        let mut i: i32 = 0;
        'loop_: while i < 20000 {
            'for_body: {
                {
                    let __c = ('a' as i32) as u8;
                    match (f).write_stream(&[__c]) {
                        1 => __c as i32,
                        _ => -1,
                    }
                };
            }
            i.prefix_inc();
        }
    }
    printf!(
        b"%d %d\n",
        ((f).with(|__f| __f.err) as i32 != 0) as i32,
        libcc2rs::c_fclose((f).clone())
    );
    libcc2rs::c_free((text).to_any());
    return 0;
}
pub fn __cpp2rust_init_globals() {}
