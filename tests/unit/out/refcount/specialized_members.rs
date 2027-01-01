extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct Arr_const_char_ {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Ptr<i8>,
    #[offset(8)]
    pub n: u32,
}
impl Arr_const_char_ {
    pub fn cmp(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Arr_const_char_>>) -> i32 {
        let this = this.const_cast();
        let o = o.const_cast();
        return { field!(this, n).read() as i32 } - { field!(o, n).read() as i32 };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct Arr_int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Ptr<i32>,
    #[offset(8)]
    pub n: u32,
}
impl Arr_int_ {
    pub fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Arr_int_>>) -> bool {
        let this = this.const_cast();
        let o = o.const_cast();
        if { field!(this, n).read() } != { field!(o, n).read() } {
            return false;
        }
        {
            let mut i: u32 = 0_u32;
            'loop_: while i < field!(this, n).read() {
                'for_body: {
                    if !({ elem!(field!(this, p).cloned(), i).read() } == {
                        elem!(field!(o, p).cloned(), i).read()
                    }) {
                        return false;
                    }
                }
                i.postfix_inc();
            }
        }
        return true;
    }
    pub fn kind(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return 0;
    }
}
impl Arr_const_char_ {
    pub fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Arr_const_char_>>) -> bool {
        let this = this.const_cast();
        let o = o.const_cast();
        return ({ field!(this, n).read() } == { field!(o, n).read() })
            && (!(((field!(this, p).cloned()).to_any()).memcmp(
                &((field!(o, p).cloned()).to_any()),
                field!(this, n).read() as usize,
            ) != 0));
    }
}
impl Arr_const_char_ {
    pub fn kind(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return 1;
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<Arr_const_char_> = Rc::new(RefCell::new(Arr_const_char_ {
        p: Ptr::<i8>::from_string_literal(b"abc"),
        n: 3_u32,
    }));
    let b: Value<Arr_const_char_> = Rc::new(RefCell::new(Arr_const_char_ {
        p: Ptr::<i8>::from_string_literal(b"abd"),
        n: 3_u32,
    }));
    let x: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2])));
    let y: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2])));
    let c: Value<Arr_int_> = Rc::new(RefCell::new(Arr_int_ {
        p: x.decay(),
        n: 2_u32,
    }));
    let d: Value<Arr_int_> = Rc::new(RefCell::new(Arr_int_ {
        p: y.decay(),
        n: 2_u32,
    }));
    printf!(
        b"%d %d %d %d %d %d\n",
        ({
            Arr_const_char_::operator_eq(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(a.as_pointer()),
            )
        }) as i32,
        ({
            Arr_const_char_::operator_eq(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(b.as_pointer()),
            )
        }) as i32,
        ({
            Arr_int_::operator_eq(
                LvalueRef::bind(c.as_pointer()),
                LvalueRef::bind(d.as_pointer()),
            )
        }) as i32,
        { Arr_const_char_::kind(LvalueRef::bind(a.as_pointer()),) },
        { Arr_int_::kind(LvalueRef::bind(c.as_pointer()),) },
        {
            Arr_const_char_::cmp(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(b.as_pointer()),
            )
        }
    );
    0
}
pub fn __cpp2rust_init_globals() {}
