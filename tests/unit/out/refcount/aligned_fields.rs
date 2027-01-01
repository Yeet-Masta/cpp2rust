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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct Line {
    #[offset(0)]
    pub c: i8,
    #[offset(16)]
    pub v: i32,
    #[offset(20)]
    pub d: i8,
    #[offset(24)]
    pub e: i8,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
#[byte_align(32)]
pub struct Big {
    #[offset(0)]
    pub a: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(96)]
#[byte_align(32)]
pub struct Holder {
    #[offset(0)]
    pub c: i8,
    #[offset(32)]
    #[byte_size(32)]
    pub b: Big,
    #[offset(64)]
    #[byte_size(8)]
    pub r: Ptr<i32>,
}
impl Holder {
    pub fn constructor_1(this: Ptr<Self>, x: LvalueRef<i32>) {
        let x = x.as_pointer();
        field!(this, c).write(('h' as i8));
        field!(this, b).write(Big { a: 4 });
        field!(this, r).write((x).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct Base {
    #[offset(0)]
    pub c: i8,
}
impl Base {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Base {
    fn default() -> Self {
        { Base { c: ('b' as i8) } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Der {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: Base,
    #[offset(8)]
    pub k: i32,
}
impl Upcast<Base> for Der {
    fn upcast(__p: Ptr<Der>) -> Ptr<Base> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Der> for Base {
    fn downcast(__p: Ptr<Base>) -> Ptr<Der> {
        (__p).map_non_null(|__p| __p.derived_ptr::<Der>(offset_of_field!(Der, __base)))
    }
}
impl Der {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Der {
    fn default() -> Self {
        {
            Der {
                __base: <Base>::default(),
                k: 5,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct Mix {
    #[offset(0)]
    pub s: i16,
    #[offset(4)]
    #[bits(32, 3)]
    pub f: u32,
    #[offset(8)]
    pub t: i16,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let l: Value<Line> = Rc::new(RefCell::new(Line {
        c: ('a' as i8),
        v: 1,
        d: ('b' as i8),
        e: ('c' as i8),
    }));
    printf!(
        b"%zu %zu %zu %zu %zu %zu\n",
        32usize,
        16usize,
        16_usize,
        20_usize,
        24_usize,
        32usize
    );
    printf!(
        b"%d %d\n",
        ((((field_ptr!(l.as_pointer(), v)).to_int()).wrapping_rem(16_usize)) as i32),
        ((((field_ptr!(l.as_pointer(), e)).to_int())
            .wrapping_sub((field_ptr!(l.as_pointer(), d)).to_int())) as i32)
    );
    let x: Value<i32> = Rc::new(RefCell::new(3));
    object!(h, Holder::constructor_1(LvalueRef::bind(x.as_pointer())));
    printf!(
        b"%zu %d %d %d\n",
        96usize,
        { (*h.borrow()).b.a },
        ({ (*h.borrow()).r.clone() }.read()),
        ((((field_ptr!(h.as_pointer(), b)).to_int()).wrapping_rem(32_usize)) as i32)
    );
    let d: Value<Der> = Rc::new(RefCell::new(<Der>::default()));
    printf!(
        b"%zu %d %c\n",
        16usize,
        { (*d.borrow()).k },
        ({ { (*d.borrow()).__base }.c } as i32)
    );
    let mut m: Mix = Mix {
        s: 1_i16,
        f: 2_u32,
        t: 3_i16,
    };
    m.f = 5_u32;
    printf!(
        b"%zu %d %d %d\n",
        16usize,
        (m.s as i32),
        (m.f as i32),
        (m.t as i32)
    );
    let mut n: Ptr<Line> = Ptr::alloc(Line {
        c: ('x' as i8),
        v: 2,
        d: ('y' as i8),
        e: ('z' as i8),
    });
    printf!(
        b"%c%d%c%c\n",
        (field!(n, c).read() as i32),
        field!(n, v).read(),
        (field!(n, d).read() as i32),
        (field!(n, e).read() as i32)
    );
    n.delete();
    0
}
pub fn __cpp2rust_init_globals() {}
