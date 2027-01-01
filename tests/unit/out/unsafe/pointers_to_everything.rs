#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut count_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct foo {
    pub x: i32,
}
impl foo {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).x).write(0_i32);
        (*this).x = (*std::cell::LazyCell::force_mut(&mut *&raw mut count_0)).postfix_inc();
    }
}
impl Destructible for foo {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut foo;
        libc::printf(c"%d ".as_ptr() as *const libc::c_char, (*this).x);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut count_0)).prefix_dec();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct B {
    pub __vptr: VPtr<B_VTable>,
    pub k: i32,
}
pub struct B_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut B, ::std::any::TypeId) -> *mut (),
    pub print: unsafe fn(LvalueRef<Const<B>>),
}
impl B {
    const __VTABLE_0: B_VTable = B_VTable {
        __type: TypeInfo::of::<B>(c"1B"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        print: |__this| unsafe { B::print(LvalueRef::bind(__this.as_ptr() as *const B)) },
    };
    pub unsafe fn print_virtual(this: LvalueRef<Const<B>>) {
        let __f = (*(this.as_ptr() as *const B)).__vptr.get().print;
        __f(this)
    }
}
impl B {
    pub unsafe fn print(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const B;
        libc::printf(c"B%d\n".as_ptr() as *const libc::c_char, (*this).k);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&B::__VTABLE_0));
        (&raw mut (*this).k).write(3);
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<B>>) {
        let _a0 = _a0.as_ptr() as *const B;
        (&raw mut (*this).__vptr).write(VPtr::new(&B::__VTABLE_0));
        (&raw mut (*this).k).write((*_a0).k);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<B>) {
        let _a0 = _a0.as_ptr() as *mut B;
        (&raw mut (*this).__vptr).write(VPtr::new(&B::__VTABLE_0));
        (&raw mut (*this).k).write((*_a0).k);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct D {
    pub __base: B,
}
impl D {
    const __VTABLE_0: B_VTable = B_VTable {
        __type: TypeInfo::of::<D>(c"1D"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, D, __base) as *mut D;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<D>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        print: |__this| unsafe {
            D::print(LvalueRef::bind(
                derived_ptr!(__this.as_ptr() as *const B, D, __base) as *const D,
            ))
        },
    };
    pub unsafe fn print_virtual(this: LvalueRef<Const<D>>) {
        B::print_virtual(LvalueRef::bind(
            base_ptr!(this.as_ptr() as *const D, __base) as *const B,
        ))
    }
}
impl D {
    pub unsafe fn print(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const D;
        libc::printf(c"D\n".as_ptr() as *const libc::c_char);
    }
    pub unsafe fn same(this: LvalueRef<Const<Self>>, __return: *mut B) {
        let this = this.as_ptr() as *const D;
        let s: *mut B = __return as *mut B;
        B::constructor_2(__return, LvalueRef::bind(&(*(this).cast_mut()).__base));
        return;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        B::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&D::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<D>>) {
        let _a0 = _a0.as_ptr() as *const D;
        B::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&D::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<D>) {
        let _a0 = _a0.as_ptr() as *mut D;
        B::constructor_3(&raw mut (*this).__base, RvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&D::__VTABLE_0));
    }
}
impl D {
    pub unsafe fn compute(this: LvalueRef<Const<Self>>, __return: *mut B) {
        let this = this.as_ptr() as *const D;
        let sub: *mut B = __return as *mut B;
        B::constructor_2(
            __return,
            LvalueRef::bind(&(*(&raw const (*this).__base as *const B).cast_mut())),
        );
        return;
    }
}
pub static mut cp_1: std::cell::LazyCell<*mut libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { c"abc".as_ptr() as *mut libc::c_char });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Base {
    pub b: i32,
}
impl Base {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Base {
    fn default() -> Self {
        unsafe { Base { b: 1 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Mid {
    pub __base: Base,
    pub m: i32,
}
impl Mid {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Mid {
    fn default() -> Self {
        unsafe {
            Mid {
                __base: <Base>::default(),
                m: 2,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Der {
    pub __base: Mid,
    pub d: i32,
}
impl Der {
    pub unsafe fn paint(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut Der;
        return (*this).d;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Der {
    fn default() -> Self {
        unsafe {
            Der {
                __base: <Mid>::default(),
                d: 3,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Ent {
    pub id: i32,
    pub p: MemberFunctionPointer<Option<unsafe fn(LvalueRef<Base>) -> i32>>,
}
pub static mut ents_2: std::cell::LazyCell<[Ent; 3]> = std::cell::LazyCell::new(|| unsafe {
    [
        Ent {
            id: 1,
            p: ((MemberFunctionPointer::new(Some(Der::paint as unsafe fn(LvalueRef<Der>) -> i32)))
                .convert::<unsafe fn(LvalueRef<Mid>) -> i32>(
                    -((::std::mem::offset_of!(Der, __base)) as isize),
                ))
            .convert::<unsafe fn(LvalueRef<Base>) -> i32>(
                -((::std::mem::offset_of!(Mid, __base)) as isize),
            ),
        },
        Ent {
            id: 2,
            p: MemberFunctionPointer::null(),
        },
        Ent {
            id: 3,
            p: ((MemberFunctionPointer::new(Some(Der::paint as unsafe fn(LvalueRef<Der>) -> i32)))
                .convert::<unsafe fn(LvalueRef<Mid>) -> i32>(
                    -((::std::mem::offset_of!(Der, __base)) as isize),
                ))
            .convert::<unsafe fn(LvalueRef<Base>) -> i32>(
                -((::std::mem::offset_of!(Mid, __base)) as isize),
            ),
        },
    ]
});
pub unsafe fn f_3() -> i32 {
    return *(*std::cell::LazyCell::force_mut(&mut *&raw mut n_4)).prefix_inc();
}
static mut n_4: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut rf_5: std::cell::LazyCell<Option<unsafe fn() -> i32>> =
    std::cell::LazyCell::new(|| unsafe { Some(f_3 as unsafe fn() -> i32) });
pub unsafe fn bar_6(mut i: i32) -> i32 {
    return i;
}
pub static mut gp_7: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        let mut a: [[foo; 2]; 2] = ZeroInitialization::zero_init();
        for __tmp_0 in 0..2 {
            for __tmp_1 in 0..2 {
                foo::constructor_1(&raw mut (*&raw mut (*&raw mut a)[__tmp_0])[__tmp_1]);
            }
        }
        let _dtor_a = DestroyGuard::new(&raw mut a);
    }
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        *std::cell::LazyCell::force_mut(&mut *&raw mut count_0),
    );
    object!(d, D::constructor_1());
    {
        temporary!(__tmp_2: B = ZeroInitialization::zero_init());
        B::print_virtual(LvalueRef::bind(
            &(*(temporary!(
                __tmp_2,
                D::compute(LvalueRef::bind(&raw const d), &raw mut __tmp_2,)
            ))),
        ))
    };
    {
        temporary!(__tmp_3: B = ZeroInitialization::zero_init());
        B::print_virtual(LvalueRef::bind(
            &(*(temporary!(
                __tmp_3,
                D::same(LvalueRef::bind(&raw const d), &raw mut __tmp_3,)
            ))),
        ))
    };
    let mut cpp0: *mut *mut libc::c_char = Box::leak(Box::new(*std::cell::LazyCell::force_mut(
        &mut *&raw mut cp_1,
    ))) as *mut *mut libc::c_char;
    Box::leak(Box::new(*std::cell::LazyCell::force_mut(
        &mut *&raw mut cp_1,
    ))) as *mut *mut libc::c_char;
    libc::puts((*cpp0).cast_const());
    let mut r: Der = <Der>::default();
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ents_2))[(0) as usize]
            .p
            .call(LvalueRef::bind(&mut r.__base.__base)),
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut ents_2))[(1) as usize].p)
            == (MemberFunctionPointer::null())) as i32,
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ents_2))[(2) as usize]
            .p
            .call(LvalueRef::bind(&mut r.__base.__base)),
    );
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        bar_6((*std::cell::LazyCell::force_mut(&mut *&raw mut rf_5)).unwrap()()),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut rf_5)).unwrap()(),
        bar_6((*std::cell::LazyCell::force_mut(&mut *&raw mut rf_5)).unwrap()()),
    );
    let mut np: MemberFunctionPointer<Option<unsafe fn(LvalueRef<Der>) -> i32>> =
        MemberFunctionPointer::null();
    let mut b: bool = !(np).is_null();
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        b as i32,
        !(false) as i32,
    );
    (*std::cell::LazyCell::force_mut(&mut *&raw mut gp_7)) =
        (&mut r as *mut Der) as *mut ::libc::c_void;
    let mut q: *mut ::libc::c_void = *std::cell::LazyCell::force_mut(&mut *&raw mut gp_7);
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((q) == (*std::cell::LazyCell::force_mut(&mut *&raw mut gp_7))) as i32,
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const count_0);
    std::cell::LazyCell::force(&*&raw const cp_1);
    std::cell::LazyCell::force(&*&raw const ents_2);
    std::cell::LazyCell::force(&*&raw const rf_5);
    std::cell::LazyCell::force(&*&raw const gp_7);
}
