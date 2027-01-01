extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct token {
    #[offset(0)]
    #[byte_size(8)]
    pub text: Ptr<i8>,
    #[offset(8)]
    pub length: i32,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct parser {
    #[offset(0)]
    pub depth: i32,
    #[offset(8)]
    #[byte_size(16)]
    pub last: token,
    #[offset(24)]
    #[byte_size(8)]
    #[array_len(8)]
    pub name: Box<[i8]>,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let p: Value<parser> = Rc::new(RefCell::new(parser {
        depth: 1,
        last: token {
            text: Ptr::<i8>::null(),
            length: 0,
        },
        name: i8::array_from_literal(b"parser\0\0"),
    }));
    let mut text: Ptr<i8> = libcc2rs::c_malloc((8_usize)).reinterpret_cast::<i8>();
    {
        let mut __s = (Ptr::<i8>::from_string_literal(b"create")).to_c_u8_bytes();
        __s.push(0);
        (text).write_c_bytes(&__s);
        ((text).clone())
    };
    (*p.borrow_mut()).last.text = (text).clone();
    (*p.borrow_mut()).last.length = 6;
    libcc2rs::c_free(((text).to_any()));
    let saved: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..16).map(|_| 0_i8).collect::<Box<[i8]>>()));
    {
        let mut __tmp_0 = { (saved.decay()).to_any() };
        (__tmp_0).memcpy(
            &((field_ptr!(p.as_pointer(), last)).to_any()),
            (::std::mem::size_of::<[i8; 16]>()),
        );
        ((__tmp_0).clone())
    };
    {
        let mut __tmp_1 = { (field_ptr!(p.as_pointer(), last)).to_any() };
        (__tmp_1).memset((0) as u8, (16usize));
        ((__tmp_1).clone())
    };
    (*p.borrow_mut()).last.text = Ptr::<i8>::from_string_literal(b"nested");
    printf!(b"%s %d\n", { (*p.borrow()).last.text.clone() }, {
        (*p.borrow()).last.length
    });
    {
        let mut __tmp_2 = { (field_ptr!(p.as_pointer(), last)).to_any() };
        (__tmp_2).memcpy(
            &((saved.decay()).to_any()),
            (::std::mem::size_of::<[i8; 16]>()),
        );
        ((__tmp_2).clone())
    };
    printf!(
        b"%d %s\n",
        { (*p.borrow()).last.length },
        array_field_ptr!(p.as_pointer(), name)
    );
    let copy: Value<parser> = <Value<parser>>::default();
    {
        let mut __tmp_3 = {
            ((copy.as_pointer())
                .reinterpret_cast::<i8>()
                .offset((24_usize) as isize))
            .to_any()
        };
        (__tmp_3).memcpy(
            &(((p.as_pointer())
                .reinterpret_cast::<i8>()
                .offset((24_usize) as isize))
            .to_any()),
            (8_usize),
        );
        ((__tmp_3).clone())
    };
    printf!(b"%s\n", array_field_ptr!(copy.as_pointer(), name));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
