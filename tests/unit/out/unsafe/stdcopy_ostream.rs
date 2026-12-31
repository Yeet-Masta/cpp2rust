#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct itimerspec {
    pub it_interval: ::libc::timespec,
    pub it_value: ::libc::timespec,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union sigval {
    pub sival_int: i32,
    pub sival_ptr: *mut ::libc::c_void,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ostream_iterator_char__char__std_char_traits_char__ {
    stream_: *mut Stream,
    delimiter_: *const libc::c_char,
}
impl std_ostream_iterator_char__char__std_char_traits_char__ {
    pub unsafe fn constructor_1(this: *mut Self, stream: LvalueRef<Stream>) {
        let stream = (stream.as_ptr() as *mut Stream);
        (&raw mut (*this).stream_).write((stream));
        (&raw mut (*this).delimiter_).write(std::ptr::null());
    }
    pub unsafe fn operator_assign_3(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<libc::c_char>>,
    ) -> LvalueRef<std_ostream_iterator_char__char__std_char_traits_char__> {
        let this = (this.as_ptr() as *mut std_ostream_iterator_char__char__std_char_traits_char__);
        let value = (value.as_ptr() as *const libc::c_char);
        {
            (*(*this).stream_).put((*value));
        };
        if !(((*this).delimiter_).is_null()) {
            {
                (*(*this).stream_).put_str(
                    ::std::ffi::CStr::from_ptr(((*this).delimiter_) as *const libc::c_char)
                        .to_bytes(),
                );
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ostream_iterator_char__char__std_char_traits_char__> {
        let this = (this.as_ptr() as *mut std_ostream_iterator_char__char__std_char_traits_char__);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ostream_iterator_char__char__std_char_traits_char__> {
        let this = (this.as_ptr() as *mut std_ostream_iterator_char__char__std_char_traits_char__);
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std_ostream_iterator_char__char__std_char_traits_char__ {
    type DifferenceType = ();
    type ValueType = ();
    type Pointer = ();
    type Reference = ();
    type IteratorCategory = OutputIteratorTag;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut str: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"Hello, world!\n".as_ptr()),
        (0..)
            .take_while(|&i| *(c"Hello, world!\n".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_str = DestroyGuard::new(&raw mut str);
    let file: [libc::c_char; 27] = std::mem::transmute(*b"test_stdcopy_ostream\xc3\xa9.txt\0");
    {
        let mut ofs: Stream = Stream::from_file(
            ::std::ffi::CStr::from_ptr((file.as_ptr())).to_bytes(),
            (Stream::BINARY) | Stream::OUT,
        );
        let _dtor_ofs = DestroyGuard::new(&raw mut ofs);
        {
            temporary!(__tmp_0: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_1: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_0 = RandomAccessIterator::Vec((str).as_mut_ptr()));
                temporary!(
                    __tmp_1 = RandomAccessIterator::Vec((str).as_mut_ptr().add((str).len() - 1))
                );
                copy_0(
                    ParameterObject::bind(&mut __tmp_0),
                    ParameterObject::bind(&mut __tmp_1),
                    {
                        let mut __v: std_ostream_iterator_char__char__std_char_traits_char__ =
                            ZeroInitialization::zero_init();
                        std_ostream_iterator_char__char__std_char_traits_char__::constructor_1(
                            &raw mut __v,
                            LvalueRef::bind(&mut ofs),
                        );
                        __v
                    },
                )
            })
        };
        {
            (ofs).put((42));
        };
    }
    let mut f: *mut ::libc::FILE = libc::fopen((file.as_ptr()), (c"rb".as_ptr()));
    let mut buf: [libc::c_char; 32] = [(0 as libc::c_char); 32];
    let mut n: usize = c_fread(
        (buf.as_mut_ptr() as *mut ::libc::c_void),
        (1_usize),
        (::std::mem::size_of::<[libc::c_char; 32]>()),
        (f),
    );
    libc::fclose((f));
    assert!(((n) == (16_usize)));
    assert!(
        (((buf[(14) as usize] as i32) == (('4' as libc::c_char) as i32))
            && ((buf[(15) as usize] as i32) == (('2' as libc::c_char) as i32)))
    );
    libc::unlink((file.as_ptr()));
    return 0;
}
pub unsafe fn copy_0(
    first: ParameterObject<RandomAccessIterator<libc::c_char>>,
    last: ParameterObject<RandomAccessIterator<libc::c_char>>,
    mut out: std_ostream_iterator_char__char__std_char_traits_char__,
) -> std_ostream_iterator_char__char__std_char_traits_char__ {
    let first = (first.as_ptr() as *mut RandomAccessIterator<libc::c_char>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<libc::c_char>);
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            std_ostream_iterator_char__char__std_char_traits_char__ :: operator_assign_3 ( LvalueRef::bind(&raw mut ( * ((std_ostream_iterator_char__char__std_char_traits_char__ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_ostream_iterator_char__char__std_char_traits_char__ ) ) ) , LvalueRef ::bind ( & ( * ((Indirection::indirection((first ).bind_lvalue_const())).as_ptr() as *mut libc::c_char ) ) ) , ) ;
            std_ostream_iterator_char__char__std_char_traits_char__::operator_inc_5(
                LvalueRef::bind(&raw mut out),
            );
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return out;
}
pub unsafe fn __cpp2rust_init_globals() {}
