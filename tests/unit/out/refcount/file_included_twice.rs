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
#[byte_size(8)]
pub struct anon_0 {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    pub str4: Box<[i8]>,
    #[offset(4)]
    #[byte_size(4)]
    #[array_len(4)]
    pub str5: Box<[i8]>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct pool_a_t {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl pool_a_t {
    pub fn st(this: Ptr<Self>) -> Ptr<anon_0> {
        this.reinterpret_cast()
    }
    pub fn str(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
}
impl pool_a_t {
    pub fn total(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        let mut l: Local_1 = <Local_1>::default();
        return l.n;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Local_1 {
    #[offset(0)]
    pub n: i32,
}
impl Local_1 {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Local_1 {
    fn default() -> Self {
        { Local_1 { n: (8usize as i32) } }
    }
}
thread_local!(
    pub static pool_a_2: Value<pool_a_t> = Rc::new(RefCell::new({
        let __u: Value<pool_a_t> =
            Rc::new(RefCell::new(<pool_a_t as ZeroInitialization>::zero_init()));
        pool_a_t::st(__u.as_pointer()).write(anon_0 {
            str4: i8::array_from_literal(b"one\0"),
            str5: i8::array_from_literal(b"two\0"),
        });
        Rc::try_unwrap(__u).ok().unwrap().into_inner()
    }));
);
pub fn pool_a_first_3() -> i32 {
    return (array_elem!(pool_a_t::st(pool_a_2.with(|v| v.as_pointer())), str4, 0).read()) as i32;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(17)]
pub struct anon_4 {
    #[offset(0)]
    #[byte_size(6)]
    #[array_len(6)]
    pub str4: Box<[i8]>,
    #[offset(6)]
    #[byte_size(5)]
    #[array_len(5)]
    pub str5: Box<[i8]>,
    #[offset(11)]
    #[byte_size(6)]
    #[array_len(6)]
    pub str6: Box<[i8]>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(17)]
pub struct pool_b_t {
    #[offset(0)]
    #[byte_size(17)]
    #[array_len(17)]
    __bytes: Box<[u8]>,
}
impl pool_b_t {
    pub fn st(this: Ptr<Self>) -> Ptr<anon_4> {
        this.reinterpret_cast()
    }
    pub fn str(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
}
impl pool_b_t {
    pub fn total(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        let mut l: Local_5 = <Local_5>::default();
        return l.n;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Local_5 {
    #[offset(0)]
    pub n: i32,
}
impl Local_5 {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Local_5 {
    fn default() -> Self {
        {
            Local_5 {
                n: (17usize as i32),
            }
        }
    }
}
thread_local!(
    pub static pool_b_6: Value<pool_b_t> = Rc::new(RefCell::new({
        let __u: Value<pool_b_t> =
            Rc::new(RefCell::new(<pool_b_t as ZeroInitialization>::zero_init()));
        pool_b_t::st(__u.as_pointer()).write(anon_4 {
            str4: i8::array_from_literal(b"alpha\0"),
            str5: i8::array_from_literal(b"beta\0"),
            str6: i8::array_from_literal(b"gamma\0"),
        });
        Rc::try_unwrap(__u).ok().unwrap().into_inner()
    }));
);
pub fn pool_b_first_7() -> i32 {
    return (array_elem!(pool_b_t::st(pool_b_6.with(|v| v.as_pointer())), str4, 0).read()) as i32;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    printf!(
        b"%s %s %s\n",
        pool_a_t::str(pool_a_2.with(|v| v.as_pointer())),
        array_field_ptr!(pool_b_t::st(pool_b_6.with(|v| v.as_pointer())), str5),
        array_field_ptr!(pool_b_t::st(pool_b_6.with(|v| v.as_pointer())), str6)
    );
    printf!(
        b"%d %d %c %c\n",
        { pool_a_t::total(LvalueRef::bind(pool_a_2.with(|v| v.as_pointer())),) },
        { pool_b_t::total(LvalueRef::bind(pool_b_6.with(|v| v.as_pointer())),) },
        { pool_a_first_3() },
        { pool_b_first_7() }
    );
    0
}
pub fn __cpp2rust_init_globals() {
    let _ = pool_a_2.with(|_| ());
    let _ = pool_b_6.with(|_| ());
}
