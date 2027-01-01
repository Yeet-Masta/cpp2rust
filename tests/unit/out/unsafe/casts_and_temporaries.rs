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
pub struct Tmp {
    pub v: i32,
}
impl Tmp {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
        libc::printf(c"tmp %d\n".as_ptr() as *const libc::c_char, v);
    }
    pub unsafe fn addr(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr() as *mut Tmp;
        return &mut (*this).v as *mut i32;
    }
}
impl Destructible for Tmp {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Tmp;
        libc::printf(c"~tmp %d\n".as_ptr() as *const libc::c_char, (*this).v);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Held {
    pub v: i32,
}
impl Held {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut i32) {
        (&raw mut (*this).v).write(*p);
    }
    pub unsafe fn operator_new(mut n: usize) -> *mut ::libc::c_void {
        libc::printf(c"new\n".as_ptr() as *const libc::c_char);
        return c_malloc(n);
    }
    pub unsafe fn operator_delete(mut p: *mut ::libc::c_void) {
        libc::printf(c"delete\n".as_ptr() as *const libc::c_char);
        c_free(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Plain {
    pub v: i32,
}
impl Plain {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut i32) {
        (&raw mut (*this).v).write(*p);
    }
}
pub unsafe fn use_1(mut p: *mut Held) {
    libc::printf(c"use %d\n".as_ptr() as *const libc::c_char, (*p).v);
    {
        let __p = p;
        if !__p.is_null() {
            Held::operator_delete(__p as *mut ::libc::c_void);
        }
    };
}
pub unsafe fn use_2(mut p: *mut Plain) {
    libc::printf(c"use %d\n".as_ptr() as *const libc::c_char, (*p).v);
    {
        let __p = p;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, MoveAssignable)]
pub struct Over {
    pub v: i32,
}
impl Over {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Over>) {
        let o = o.as_ptr() as *mut Over;
        (&raw mut (*this).v).write(((*o).v) + (1));
    }
    pub unsafe fn constructor_3(this: *mut Self, o: LvalueRef<Const<Over>>) {
        let o = o.as_ptr() as *const Over;
        (&raw mut (*this).v).write(((*o).v) + (2));
    }
    pub unsafe fn operator_assign_4(this: LvalueRef<Self>, o: LvalueRef<Over>) -> LvalueRef<Over> {
        let this = this.as_ptr() as *mut Over;
        let o = o.as_ptr() as *mut Over;
        (*this).v = ((*o).v) + (10);
        return LvalueRef::bind(&mut (*this));
    }
}
impl CopyAssignable for Over {
    unsafe fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<Over>>) -> LvalueRef<Over> {
        let this = this.as_ptr() as *mut Over;
        let o = o.as_ptr() as *const Over;
        (*this).v = ((*o).v) + (20);
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for Over {
    fn default() -> Self {
        unsafe { Over { v: 0 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct HasOver {
    pub o: Over,
}
impl HasOver {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<HasOver>>) {
        let _a0 = _a0.as_ptr() as *const HasOver;
        Over::constructor_3(&raw mut (*this).o, LvalueRef::bind(&(*_a0).o));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<HasOver>) {
        let _a0 = _a0.as_ptr() as *mut HasOver;
        Over::constructor_3(&raw mut (*this).o, LvalueRef::bind(&(*_a0).o));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for HasOver {
    fn default() -> Self {
        unsafe {
            HasOver {
                o: <Over>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct DerOver {
    pub __base: Over,
}
impl DerOver {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<DerOver>>) {
        let _a0 = _a0.as_ptr() as *const DerOver;
        Over::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<DerOver>) {
        let _a0 = _a0.as_ptr() as *mut DerOver;
        Over::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
    }
}
impl Default for DerOver {
    fn default() -> Self {
        unsafe {
            DerOver {
                __base: <Over>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Explicit {
    pub v: i32,
}
impl Explicit {
    pub unsafe fn to_i32(self_: LvalueRef<Const<Explicit>>) -> i32 {
        let self_ = self_.as_ptr() as *const Explicit;
        return 42;
    }
    pub unsafe fn get(self_: LvalueRef<Const<Explicit>>, mut k: i32) -> i32 {
        let self_ = self_.as_ptr() as *const Explicit;
        return ((*self_).v) * (k);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Explicit {
    fn default() -> Self {
        unsafe { Explicit { v: 3 } }
    }
}
pub unsafe fn id_3(__args: Box<[VaArg]>) -> i32 {
    return 1;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Base {
    pub __vptr: VPtr<Base_VTable>,
    pub x: i32,
}
pub struct Base_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Base, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Base),
    pub __destroy: unsafe fn(*mut Base),
}
impl Base {
    const __VTABLE_0: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<Base>(c"4Base"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl Base {
    unsafe fn delete_virtual(__p: *mut Base) {
        let __p = __p as *mut Base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Base {
    unsafe fn destroy_virtual(this: LvalueRef<Base>) {
        let __p = this.as_ptr() as *mut Base;
        let __p = __p as *mut Base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Base {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Base>>) {
        let _a0 = _a0.as_ptr() as *const Base;
        (&raw mut (*this).__vptr).write(VPtr::new(&Base::__VTABLE_0));
        (&raw mut (*this).x).write((*_a0).x);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Base::__VTABLE_0));
        (&raw mut (*this).x).write(1);
    }
}
impl Destructible for Base {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Base;
        (&raw mut (*this).__vptr).write(VPtr::new(&Base::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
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
    #[not_assigned]
    pub __vbase_ptr: *mut Base,
    pub __vbase: VirtualBase<Base>,
}
impl Der {
    const __VTABLE_0: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<Der>(c"3Der"),
        __cast: |__this, __type| unsafe {
            let __p = VirtualBase::<Base>::owner(__this as *mut _) as *mut Der;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Der>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = VirtualBase::<Base>::owner(__this as *mut _) as *mut Der;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = VirtualBase::<Base>::owner(__this as *mut _) as *mut Der;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl Der {
    unsafe fn delete_virtual(__p: *mut Der) {
        let __p = virtual_base_ptr!(__p, __vbase_ptr) as *mut Base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Der {
    unsafe fn destroy_virtual(this: LvalueRef<Der>) {
        let __p = this.as_ptr() as *mut Der;
        let __p = virtual_base_ptr!(__p, __vbase_ptr) as *mut Base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Der {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Der>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub unsafe fn constructor_2_base(
        this: *mut Self,
        __complete: bool,
        _a0: LvalueRef<Const<Der>>,
    ) {
        let _a0 = _a0.as_ptr() as *const Der;
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            Base::constructor_2((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&Der::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Der>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub unsafe fn constructor_3_base(this: *mut Self, __complete: bool, _a0: RvalueRef<Der>) {
        let _a0 = _a0.as_ptr() as *mut Der;
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            Base::constructor_2((*this).__vbase_ptr, LvalueRef::bind((*_a0).__vbase_ptr));
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&Der::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Self::constructor_1_base(this, true)
    }
    pub unsafe fn constructor_1_base(this: *mut Self, __complete: bool) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            Base::constructor_1((*this).__vbase_ptr);
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__vptr).write(VPtr::new(&Der::__VTABLE_0));
    }
}
pub static mut base_ptr_4: std::cell::LazyCell<*mut Base> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Pad {
    pub c: libc::c_char,
    pub i: i32,
    __bits0: [u8; 1],
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_5 {
    pub gi: i32,
    pub gf: f32,
}
pub static mut anon_5: std::cell::LazyCell<anon_5> =
    std::cell::LazyCell::new(|| unsafe { <anon_5>::default() });
pub unsafe fn hash_6(mut d: f64) -> u32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut anon_7)).asdouble = d;
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut anon_7)).asint[(0) as usize])
        ^ ((*std::cell::LazyCell::force_mut(&mut *&raw mut anon_7)).asint[(1) as usize]);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_7 {
    pub asint: [u32; 2],
    pub asdouble: f64,
}
static mut anon_7: std::cell::LazyCell<anon_7> =
    std::cell::LazyCell::new(|| unsafe { <anon_7>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Static {
    __empty: EmptyObject,
}
impl Static {
    pub unsafe fn operator_call(mut x: i32) -> i32 {
        return (x) + (1);
    }
}
pub unsafe fn make_static_8() -> Static {
    libc::printf(c"made\n".as_ptr() as *const libc::c_char);
    return <Static>::default();
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut arr: [i32; 4] = [1, 2, 3, 4];
    let mut n: usize = ((&mut arr[(1) as usize] as *mut i32) as *mut i32 as usize)
        .wrapping_sub((&mut arr[(0) as usize] as *mut i32) as *mut i32 as usize);
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, n as i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut anon_5)).gi = 7;
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*std::cell::LazyCell::force_mut(&mut *&raw mut anon_5)).gi,
    );
    let mut q: *mut i32 = ((&mut arr[(2) as usize] as *mut i32) as *mut i32 as usize) as *mut i32;
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, *q);
    {
        temporary!(__tmp_0: Tmp = ZeroInitialization::zero_init());
        use_1({
            let __m = Held::operator_new((4_usize) as usize);
            let __p = __m as *mut Held;
            Held::constructor_1(
                __p,
                Tmp::addr(LvalueRef::bind(
                    &mut (*(temporary!(__tmp_0, Tmp::constructor_1(&raw mut __tmp_0, 1)))),
                )),
            );
            __p
        })
    };
    {
        temporary!(__tmp_1: Tmp = ZeroInitialization::zero_init());
        use_2({
            let __p: *mut Plain = Box::leak(Box::new(<Plain>::zero_init()));
            Plain::constructor_1(
                __p,
                Tmp::addr(LvalueRef::bind(
                    &mut (*(temporary!(__tmp_1, Tmp::constructor_1(&raw mut __tmp_1, 2)))),
                )),
            );
            __p
        })
    };
    let c: Over = <Over>::default();
    let mut m: Over = <Over>::default();
    object!(r1, Over::constructor_3(LvalueRef::bind(&c)));
    object!(r2, Over::constructor_2(LvalueRef::bind(&mut m)));
    libc::printf(c"%d %d\n".as_ptr() as *const libc::c_char, r1.v, r2.v);
    assign!(r1 = c);
    Over::operator_assign_4(LvalueRef::bind(&raw mut r2), LvalueRef::bind(&mut m));
    libc::printf(c"%d %d\n".as_ptr() as *const libc::c_char, r1.v, r2.v);
    let mut h1: HasOver = <HasOver>::default();
    object!(h2, HasOver::constructor_2(LvalueRef::bind(&h1)));
    let h3: HasOver = <HasOver>::default();
    assign!(h2 = h3);
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, h2.o.v);
    assign!(h2 = h1);
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, h2.o.v);
    let mut d1: DerOver = <DerOver>::default();
    object!(d2, DerOver::constructor_3(LvalueRef::bind(&d1)));
    libc::printf(c"%d ".as_ptr() as *const libc::c_char, d2.__base.v);
    assign!(d2 = d1);
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, d2.__base.v);
    let mut e: Explicit = <Explicit>::default();
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        Explicit::to_i32(LvalueRef::bind(&e)),
        Explicit::get(LvalueRef::bind(&e), 2),
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        id_3(Box::new([
            (::std::ptr::null_mut::<::libc::c_void>()).into(),
            (0_i64).into(),
        ])),
    );
    (*std::cell::LazyCell::force_mut(&mut *&raw mut base_ptr_4)) =
        virtual_base_ptr!(::std::ptr::null_mut::<Der>(), __vbase_ptr) as *mut Base;
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut base_ptr_4)).is_null()) as i32,
    );
    let mut b: bool = false;
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, b as i32);
    let mut pp: *mut *mut i32 = Box::leak(Box::new(std::ptr::null_mut())) as *mut *mut i32;
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((*pp).is_null()) as i32,
    );
    {
        let __p = pp;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    let mut l: *mut i32 = &mut arr[(0) as usize] as *mut i32;
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        *l,
        *&mut arr[(1) as usize],
    );
    let mut p: Pad = <Pad>::default();
    p.c = 1 as libc::c_char;
    p.i = 2;
    match ({ 3_i16 }, &mut (p.__bits0)) {
        (__tmp_2, __tmp_3) => {
            (*__tmp_3).set_bits::<i16>(0, 5, __tmp_2);
        }
    };
    {
        let __p = (&mut p as *mut Pad) as *mut u8;
        __p.add(1).write_bytes(0, 3);
        *__p.add(8) &= 31;
        __p.add(9).write_bytes(0, 3);
    };
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        p.c as i32,
        p.i,
        p.__bits0.bits::<i16>(0, 5) as i32,
    );
    libc::printf(c"%u\n".as_ptr() as *const libc::c_char, hash_6(3.1415_f64));
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, {
        make_static_8();
        Static::operator_call(4)
    });
    0
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const count_0);
    std::cell::LazyCell::force(&*&raw const base_ptr_4);
    std::cell::LazyCell::force(&*&raw const anon_5);
}
