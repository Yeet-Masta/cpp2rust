#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type Color = u32;
pub const Color_RED: Color = 0;
pub const Color_GREEN: Color = 1;
pub const Color_BLUE: Color = 2;
pub type Kind = u8;
pub const Kind_A: Kind = 0;
pub const Kind_B: Kind = 1;
pub const Kind_C: Kind = 2;
#[repr(C, align(4))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Flags {
    __bits0: [u8; 3],
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Header {
    __bits0: [u8; 1],
    pub tos: u8,
    pub len: u16,
    __bits1: [u8; 2],
}
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Mixed {
    pub c: libc::c_char,
    __bits0: [u8; 1],
    pub s: i16,
    __bits1: [u8; 13],
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Pad {
    pub c: libc::c_char,
    __bits0: [u8; 3],
    pub d: libc::c_char,
}
#[repr(C, align(4))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct anon_0 {
    __bits0: [u8; 4],
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union View {
    pub f: anon_0,
    pub raw_: u32,
}
#[repr(C, align(4))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Reg {
    __bits0: [u8; 1],
}
impl Reg {
    pub unsafe fn constructor_1(this: *mut Self, mut v: u32) {
        (&raw mut (*this).__bits0).write([0; 1]);
        (*this).__bits0.set_bits::<u32>(0, 4, 3_u32);
        (*this).__bits0.set_bits::<u32>(4, 4, v);
    }
    pub unsafe fn sum(this: LvalueRef<Const<Self>>) -> u32 {
        let this = (this.as_ptr() as *const Reg);
        return ((((*this).__bits0.bits::<u32>(0, 4) as i32)
            + ((*this).__bits0.bits::<u32>(4, 4) as i32)) as u32);
    }
    pub unsafe fn bump(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Reg);
        match ({}, &mut ((*this).__bits0)) {
            (_, __tmp_0) => {
                (*__tmp_0).set_bits::<u32>(0, 4, (*__tmp_0).bits::<u32>(0, 4).wrapping_add(1));
            }
        };
        match (
            { ((*this).__bits0.bits::<u32>(0, 4) as i32) },
            &mut ((*this).__bits0),
        ) {
            (__tmp_1, __tmp_2) => {
                (*__tmp_2).set_bits::<u32>(
                    4,
                    4,
                    (((*__tmp_2).bits::<u32>(4, 4) as i32) + __tmp_1) as u32,
                );
            }
        };
    }
    pub unsafe fn set(this: LvalueRef<Self>, mut v: u32) -> LvalueRef<Reg> {
        let this = (this.as_ptr() as *mut Reg);
        match ({ v }, &mut ((*this).__bits0)) {
            (__tmp_3, __tmp_4) => {
                (*__tmp_4).set_bits::<u32>(0, 4, __tmp_3);
            }
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_eq(this: LvalueRef<Const<Self>>, _a0: LvalueRef<Const<Reg>>) -> bool {
        let this = (this.as_ptr() as *const Reg);
        let _a0 = (_a0.as_ptr() as *const Reg);
        return (((*this).__bits0.bits::<u32>(0, 4) as i32)
            == ((*_a0).__bits0.bits::<u32>(0, 4) as i32))
            && (((*this).__bits0.bits::<u32>(4, 4) as i32)
                == ((*_a0).__bits0.bits::<u32>(4, 4) as i32));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
pub struct Base {
    pub __vptr: VPtr<Base_VTable>,
    __bits0: [u8; 1],
}
pub struct Base_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Base, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Base),
    pub __destroy: unsafe fn(*mut Base),
    pub get: unsafe fn(LvalueRef<Const<Base>>) -> i32,
}
impl Base {
    const __VTABLE_0: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<Base>(c"4Base"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Base>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = __this;
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        get: |__this| unsafe { Base::get(LvalueRef::bind((__this.as_ptr() as *const Base))) },
    };
    pub unsafe fn get_virtual(this: LvalueRef<Const<Base>>) -> i32 {
        let __f = (*(this.as_ptr() as *const Base)).__vptr.get().get;
        __f(this)
    }
}
impl Polymorphic for Base {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Base) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut Base);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Base {
    unsafe fn delete_virtual(__p: *mut Base) {
        let __p = (__p as *mut Base);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Base {
    unsafe fn destroy_virtual(this: LvalueRef<Base>) {
        let __p = (this.as_ptr() as *mut Base);
        let __p = (__p as *mut Base);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Base {
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const Base);
        return (*this).__bits0.bits::<i32>(0, 3);
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Base>>) {
        let _a0 = (_a0.as_ptr() as *const Base);
        (&raw mut (*this).__vptr).write(VPtr::new(&Base::__VTABLE_0));
        (&raw mut (*this).__bits0).write([0; 1]);
        (*this)
            .__bits0
            .set_bits::<i32>(0, 3, (*_a0).__bits0.bits::<i32>(0, 3));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Base::__VTABLE_0));
        (&raw mut (*this).__bits0).write([0; 1]);
        (*this).__bits0.set_bits::<i32>(0, 3, 0_i32);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct Der {
    pub __base: Base,
    __bits0: [u8; 1],
}
impl Der {
    const __VTABLE_0: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<Der>(c"3Der"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, Der, __base) as *mut Der);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Der>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Base>() {
                return (base_ptr!(__p, __base) as *mut Base).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, Der, __base) as *mut Der);
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, Der, __base) as *mut Der);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        get: |__this| unsafe {
            Der::get(LvalueRef::bind(
                (derived_ptr!((__this.as_ptr() as *const Base), Der, __base) as *const Der),
            ))
        },
    };
    pub unsafe fn get_virtual(this: LvalueRef<Const<Der>>) -> i32 {
        Base::get_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const Der), __base) as *const Base),
        ))
    }
}
impl Upcast<Base> for Der {
    unsafe fn upcast(__p: *mut Der) -> *mut Base {
        (base_ptr!(__p, __base) as *mut Base)
    }
}
impl Downcast<Der> for Base {
    unsafe fn downcast(__p: *mut Base) -> *mut Der {
        (derived_ptr!(__p, Der, __base) as *mut Der)
    }
}
impl Polymorphic for Der {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Der) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut Base);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Der {
    unsafe fn delete_virtual(__p: *mut Der) {
        let __p = (base_ptr!(__p, __base) as *mut Base);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Der {
    unsafe fn destroy_virtual(this: LvalueRef<Der>) {
        let __p = (this.as_ptr() as *mut Der);
        let __p = (base_ptr!(__p, __base) as *mut Base);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Der {
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const Der);
        return (((*this).__base.__bits0.bits::<i32>(0, 3))
            + ((*this).__bits0.bits::<u32>(0, 6) as i32));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Der>>) {
        let _a0 = (_a0.as_ptr() as *const Der);
        Base::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Der::__VTABLE_0));
        (&raw mut (*this).__bits0).write([0; 1]);
        (*this)
            .__bits0
            .set_bits::<u32>(0, 6, (*_a0).__bits0.bits::<u32>(0, 6));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Der>) {
        let _a0 = (_a0.as_ptr() as *mut Der);
        Base::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Der::__VTABLE_0));
        (&raw mut (*this).__bits0).write([0; 1]);
        (*this)
            .__bits0
            .set_bits::<u32>(0, 6, (*_a0).__bits0.bits::<u32>(0, 6));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Base::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Der::__VTABLE_0));
        (&raw mut (*this).__bits0).write([0; 1]);
        (*this).__bits0.set_bits::<u32>(0, 6, 0_u32);
    }
}
pub unsafe fn dump_1(t: LvalueRef<Const<Flags>>) {
    let t = (t.as_ptr() as *const Flags);
    let mut raw_: [u8; 4] = [0_u8; 4];
    {
        let mut __tmp_5 = { (raw_.as_mut_ptr() as *mut ::libc::c_void) };
        let mut __tmp_6 = { ((t) as *const ::libc::c_void) };
        if (::std::mem::size_of::<Flags>()) != 0 {
            ::std::ptr::copy_nonoverlapping((__tmp_6), (__tmp_5), (::std::mem::size_of::<Flags>()))
        }
        (__tmp_5)
    };
    {
        let mut __begin0: *mut u8 = raw_.as_mut_ptr();
        let mut __end0: *mut u8 = raw_.as_mut_ptr().offset((4_i64) as isize);
        'loop_: for _ in Iterator::new(
            (&mut __begin0).bind_lvalue(),
            (&mut __end0).bind_lvalue_const(),
        ) {
            let mut c: u8 = (*__begin0);
            libc::printf(c"%02x".as_ptr() as *const libc::c_char, (c as i32));
        }
    }
    libc::printf(
        c" %zu\n".as_ptr() as *const libc::c_char,
        (::std::mem::size_of::<Flags>()),
    );
}
pub unsafe fn dump_2(t: LvalueRef<Const<Header>>) {
    let t = (t.as_ptr() as *const Header);
    let mut raw_: [u8; 6] = [0_u8; 6];
    {
        let mut __tmp_7 = { (raw_.as_mut_ptr() as *mut ::libc::c_void) };
        let mut __tmp_8 = { ((t) as *const ::libc::c_void) };
        if (::std::mem::size_of::<Header>()) != 0 {
            ::std::ptr::copy_nonoverlapping((__tmp_8), (__tmp_7), (::std::mem::size_of::<Header>()))
        }
        (__tmp_7)
    };
    {
        let mut __begin0: *mut u8 = raw_.as_mut_ptr();
        let mut __end0: *mut u8 = raw_.as_mut_ptr().offset((6_i64) as isize);
        'loop_: for _ in Iterator::new(
            (&mut __begin0).bind_lvalue(),
            (&mut __end0).bind_lvalue_const(),
        ) {
            let mut c: u8 = (*__begin0);
            libc::printf(c"%02x".as_ptr() as *const libc::c_char, (c as i32));
        }
    }
    libc::printf(
        c" %zu\n".as_ptr() as *const libc::c_char,
        (::std::mem::size_of::<Header>()),
    );
}
pub unsafe fn dump_3(t: LvalueRef<Const<Mixed>>) {
    let t = (t.as_ptr() as *const Mixed);
    let mut raw_: [u8; 24] = [0_u8; 24];
    {
        let mut __tmp_9 = { (raw_.as_mut_ptr() as *mut ::libc::c_void) };
        let mut __tmp_10 = { ((t) as *const ::libc::c_void) };
        if (::std::mem::size_of::<Mixed>()) != 0 {
            ::std::ptr::copy_nonoverlapping((__tmp_10), (__tmp_9), (::std::mem::size_of::<Mixed>()))
        }
        (__tmp_9)
    };
    {
        let mut __begin0: *mut u8 = raw_.as_mut_ptr();
        let mut __end0: *mut u8 = raw_.as_mut_ptr().offset((24_i64) as isize);
        'loop_: for _ in Iterator::new(
            (&mut __begin0).bind_lvalue(),
            (&mut __end0).bind_lvalue_const(),
        ) {
            let mut c: u8 = (*__begin0);
            libc::printf(c"%02x".as_ptr() as *const libc::c_char, (c as i32));
        }
    }
    libc::printf(
        c" %zu\n".as_ptr() as *const libc::c_char,
        (::std::mem::size_of::<Mixed>()),
    );
}
pub unsafe fn take_4(mut n: i32) -> i32 {
    return ((n) * (2));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut f: Flags = <Flags>::default();
    match ({ true }, &mut (f.__bits0)) {
        (__tmp_11, __tmp_12) => {
            (*__tmp_12).set_bits::<bool>(0, 1, __tmp_11);
        }
    };
    match ({ Color_BLUE }, &mut (f.__bits0)) {
        (__tmp_13, __tmp_14) => {
            (*__tmp_14).set_bits::<Color>(1, 3, __tmp_13);
        }
    };
    match ({ Kind_C }, &mut (f.__bits0)) {
        (__tmp_15, __tmp_16) => {
            (*__tmp_16).set_bits::<Kind>(4, 2, __tmp_15);
        }
    };
    match ({ -5_i32 }, &mut (f.__bits0)) {
        (__tmp_17, __tmp_18) => {
            (*__tmp_18).set_bits::<i32>(6, 5, __tmp_17);
        }
    };
    match ({ 300_u32 }, &mut (f.__bits0)) {
        (__tmp_19, __tmp_20) => {
            (*__tmp_20).set_bits::<u32>(14, 9, __tmp_19);
        }
    };
    dump_1(LvalueRef::bind(&f));
    if (f.__bits0.bits::<bool>(0, 1))
        && ((f.__bits0.bits::<Color>(1, 3) as i32) == (Color_BLUE as i32))
        && ((f.__bits0.bits::<Kind>(4, 2)) == (Kind_C))
    {
        libc::printf(
            c"%d %d\n".as_ptr() as *const libc::c_char,
            (f.__bits0.bits::<i32>(6, 5)),
            (f.__bits0.bits::<u32>(14, 9) as i32),
        );
    }
    match ({}, &mut (f.__bits0)) {
        (_, __tmp_21) => {
            (*__tmp_21).set_bits::<i32>(6, 5, (*__tmp_21).bits::<i32>(6, 5).wrapping_sub(1));
        }
    };
    match ({ 1000 }, &mut (f.__bits0)) {
        (__tmp_22, __tmp_23) => {
            (*__tmp_23).set_bits::<u32>(
                14,
                9,
                (((*__tmp_23).bits::<u32>(14, 9) as i32) + __tmp_22) as u32,
            );
        }
    };
    match ({ !(f.__bits0.bits::<bool>(0, 1)) }, &mut (f.__bits0)) {
        (__tmp_24, __tmp_25) => {
            (*__tmp_25).set_bits::<bool>(0, 1, __tmp_24);
        }
    };
    match (
        { (((f.__bits0.bits::<Color>(1, 3) as i32) - (1)) as Color) },
        &mut (f.__bits0),
    ) {
        (__tmp_26, __tmp_27) => {
            (*__tmp_27).set_bits::<Color>(1, 3, __tmp_26);
        }
    };
    libc::printf(
        c"%d %d %d %d\n".as_ptr() as *const libc::c_char,
        (f.__bits0.bits::<bool>(0, 1) as i32),
        (f.__bits0.bits::<Color>(1, 3) as i32),
        (f.__bits0.bits::<i32>(6, 5)),
        (f.__bits0.bits::<u32>(14, 9) as i32),
    );
    let mut h: Header = Header {
        __bits0: [0u8; 1]
            .with_bits::<u8>(0, 4, 5_u8)
            .with_bits::<u8>(4, 4, 4_u8),
        tos: 0_u8,
        len: 1500_u16,
        __bits1: [0u8; 2]
            .with_bits::<u16>(0, 13, 185_u16)
            .with_bits::<u16>(13, 3, 2_u16),
    };
    dump_2(LvalueRef::bind(&h));
    h.len = (((h.__bits0.bits::<u8>(0, 4) as i32) * (4)) as u16);
    match ({ 1 }, &mut (h.__bits1)) {
        (__tmp_28, __tmp_29) => {
            (*__tmp_29).set_bits::<u16>(
                13,
                3,
                (((*__tmp_29).bits::<u16>(13, 3) as i32) | __tmp_28) as u16,
            );
        }
    };
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        (h.len as i32),
        (h.__bits1.bits::<u16>(13, 3) as i32),
        (take_4((h.__bits1.bits::<u16>(0, 13) as i32))),
    );
    let mut wire: [u8; 8] = [69_u8, 1_u8, 2_u8, 3_u8, 4_u8, 5_u8, 6_u8, 7_u8];
    {
        let mut __tmp_30 = { ((&mut h as *mut Header) as *mut ::libc::c_void) };
        let mut __tmp_31 = { (wire.as_mut_ptr() as *const ::libc::c_void) };
        if (::std::mem::size_of::<Header>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_31),
                (__tmp_30),
                (::std::mem::size_of::<Header>()),
            )
        }
        (__tmp_30)
    };
    libc::printf(
        c"%d %d %d %d %d\n".as_ptr() as *const libc::c_char,
        (h.__bits0.bits::<u8>(0, 4) as i32),
        (h.__bits0.bits::<u8>(4, 4) as i32),
        (h.len as i32),
        (h.__bits1.bits::<u16>(0, 13) as i32),
        (h.__bits1.bits::<u16>(13, 3) as i32),
    );
    let mut p: *mut Header = (&mut h as *mut Header);
    match (
        {
            match ({ 9_u8 }, &mut ((*p).__bits0)) {
                (__tmp_32, __tmp_33) => {
                    (*__tmp_33).set_bits::<u8>(0, 4, __tmp_32);
                    (*__tmp_33).bits::<u8>(0, 4)
                }
            }
        },
        &mut ((*p).__bits0),
    ) {
        (__tmp_34, __tmp_35) => {
            (*__tmp_35).set_bits::<u8>(4, 4, __tmp_34);
        }
    };
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        ((*p).__bits0.bits::<u8>(4, 4) as i32),
        ((*p).__bits0.bits::<u8>(0, 4) as i32),
        (match ({}, &mut ((*p).__bits0)) {
            (_, __tmp_36) => {
                (*__tmp_36).set_bits::<u8>(4, 4, (*__tmp_36).bits::<u8>(4, 4).wrapping_add(1));
                (*__tmp_36).bits::<u8>(4, 4)
            }
        } as i32),
    );
    let mut m: Mixed = <Mixed>::default();
    {
        let mut __tmp_37 = { ((&mut m as *mut Mixed) as *mut ::libc::c_void) };
        let byte_0 = (__tmp_37) as *mut u8;
        for offset in 0..(::std::mem::size_of::<Mixed>()) {
            *byte_0.offset(offset as isize) = (0) as u8;
        }
        (__tmp_37)
    };
    m.c = (1 as libc::c_char);
    match ({ 5_u32 }, &mut (m.__bits0)) {
        (__tmp_38, __tmp_39) => {
            (*__tmp_39).set_bits::<u32>(0, 3, __tmp_38);
        }
    };
    m.s = (-2_i32 as i16);
    match ({ -((1_i64) << (38)) }, &mut (m.__bits1)) {
        (__tmp_40, __tmp_41) => {
            (*__tmp_41).set_bits::<i64>(32, 40, __tmp_40);
        }
    };
    match ({ -64_i32 }, &mut (m.__bits1)) {
        (__tmp_42, __tmp_43) => {
            (*__tmp_43).set_bits::<i32>(96, 7, __tmp_42);
        }
    };
    dump_3(LvalueRef::bind(&m));
    libc::printf(
        c"%lld %d\n".as_ptr() as *const libc::c_char,
        (m.__bits1.bits::<i64>(32, 40)),
        (m.__bits1.bits::<i32>(96, 7)),
    );
    let mut pad: Pad = Pad {
        c: (1 as libc::c_char),
        __bits0: [0u8; 3],
        d: (2 as libc::c_char),
    };
    libc::printf(
        c"%zu %d %d\n".as_ptr() as *const libc::c_char,
        (::std::mem::size_of::<Pad>()),
        (pad.c as i32),
        (pad.d as i32),
    );
    let mut v: View = <View>::default();
    v.raw_ = 305419896_u32;
    libc::printf(
        c"%x %x %x\n".as_ptr() as *const libc::c_char,
        (v.f.__bits0.bits::<u32>(0, 12) as i32),
        (v.f.__bits0.bits::<u32>(12, 8) as i32),
        (v.f.__bits0.bits::<u32>(20, 12) as i32),
    );
    match ({ 255_u32 }, &mut (v.f.__bits0)) {
        (__tmp_44, __tmp_45) => {
            (*__tmp_45).set_bits::<u32>(12, 8, __tmp_44);
        }
    };
    libc::printf(c"%x\n".as_ptr() as *const libc::c_char, (v.raw_));
    object!(r, Reg::constructor_1(7_u32));
    Reg::bump(LvalueRef::bind(&raw mut r));
    Reg::bump(LvalueRef::bind(
        &raw mut (*((Reg::set(LvalueRef::bind(&raw mut r), 12_u32)).as_ptr() as *mut Reg)),
    ));
    let mut r2: Reg = r;
    libc::printf(
        c"%u %d %zu\n".as_ptr() as *const libc::c_char,
        (Reg::sum(LvalueRef::bind(&raw const r))),
        (Reg::operator_eq(LvalueRef::bind(&raw const r), LvalueRef::bind(&r2)) as i32),
        (::std::mem::size_of::<Reg>()),
    );
    object!(d, Der::constructor_1());
    match ({ 3 }, &mut (d.__base.__bits0)) {
        (__tmp_46, __tmp_47) => {
            (*__tmp_47).set_bits::<i32>(0, 3, __tmp_46);
        }
    };
    match ({ 60_u32 }, &mut (d.__bits0)) {
        (__tmp_48, __tmp_49) => {
            (*__tmp_49).set_bits::<u32>(0, 6, __tmp_48);
        }
    };
    let b: *mut Base = &mut d.__base;
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (Base::get_virtual(LvalueRef::bind(&raw const (*b)))),
    );
    let mut arr: [Flags; 3] = [
        Flags {
            __bits0: [0u8; 3]
                .with_bits::<bool>(0, 1, true)
                .with_bits::<Color>(1, 3, Color_RED)
                .with_bits::<Kind>(4, 2, Kind_A)
                .with_bits::<i32>(6, 5, 1)
                .with_bits::<u32>(14, 9, 2_u32),
        },
        Flags {
            __bits0: [0u8; 3]
                .with_bits::<bool>(0, 1, false)
                .with_bits::<Color>(1, 3, Color_GREEN)
                .with_bits::<Kind>(4, 2, 0_u8)
                .with_bits::<i32>(6, 5, 0_i32)
                .with_bits::<u32>(14, 9, 0_u32),
        },
        <Flags>::default(),
    ];
    let mut total: i32 = 0;
    {
        let mut __begin1: *mut Flags = arr.as_mut_ptr();
        let mut __end1: *mut Flags = arr.as_mut_ptr().offset((3_i64) as isize);
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let x: *mut Flags = &mut (*__begin1);
            match ({ 5 }, &mut ((*x).__bits0)) {
                (__tmp_50, __tmp_51) => {
                    (*__tmp_51).set_bits::<u32>(
                        14,
                        9,
                        (((*__tmp_51).bits::<u32>(14, 9) as i32) + __tmp_50) as u32,
                    );
                }
            };
            total += (((*x).__bits0.bits::<u32>(14, 9) as i32) + ((*x).__bits0.bits::<i32>(6, 5)));
        }
    }
    let mut __decomp_5: Flags = arr[(0) as usize];
    libc::printf(
        c"%d %d %d %d\n".as_ptr() as *const libc::c_char,
        (total),
        (__decomp_5.__bits0.bits::<bool>(0, 1) as i32),
        (__decomp_5.__bits0.bits::<i32>(6, 5)),
        (__decomp_5.__bits0.bits::<u32>(14, 9) as i32),
    );
    temporary!(__tmp_52: i32 = ZeroInitialization::zero_init());
    let ref_: *const i32 = temporary!(__tmp_52 = f.__bits0.bits::<i32>(6, 5));
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (*ref_),
        ({
            match ({ 40 }, &mut (f.__bits0)) {
                (__tmp_53, __tmp_54) => {
                    (*__tmp_54).set_bits::<i32>(6, 5, __tmp_53);
                }
            };
            f.__bits0.bits::<i32>(6, 5)
        }),
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
