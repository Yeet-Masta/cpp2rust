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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Vec_ {
    pub x: f32,
    pub y: f32,
}
impl Vec_ {
    pub unsafe fn constructor_1(this: *mut Self, mut a: f32, mut b: f32) {
        (&raw mut (*this).x).write(a);
        (&raw mut (*this).y).write(b);
    }
    pub unsafe fn operator_add(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Vec_>>) -> Vec_ {
        let this = (this.as_ptr() as *const Vec_);
        let o = (o.as_ptr() as *const Vec_);
        return {
            let mut __v: Vec_ = ZeroInitialization::zero_init();
            Vec_::constructor_1(
                &raw mut __v,
                (((*this).x) + ((*o).x)),
                (((*this).y) + ((*o).y)),
            );
            __v
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Box_ {
    pub lo: Vec_,
    pub hi: Vec_,
    pub n: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Option_ {
    pub name: Vec<libc::c_char>,
    pub v: i32,
}
impl Option_ {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Option_>) {
        let _a0 = (_a0.as_ptr() as *mut Option_);
        (&raw mut (*this).name).write(std::mem::replace((&mut (*_a0).name), vec![0]));
        (&raw mut (*this).v).write((*_a0).v);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).name).write(vec![0]);
        (&raw mut (*this).v).write(0_i32);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct String_ {
    s: Vec<libc::c_char>,
}
impl String_ {
    pub unsafe fn constructor_1(this: *mut Self, mut c: *const libc::c_char) {
        (&raw mut (*this).s).write(
            std::slice::from_raw_parts((c), (0..).take_while(|&i| *(c).add(i) != 0).count() + 1)
                .to_vec(),
        );
    }
    pub unsafe fn c(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const String_);
        return ((*this).s).as_ptr();
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<String_>) {
        let _a0 = (_a0.as_ptr() as *mut String_);
        (&raw mut (*this).s).write(std::mem::replace((&mut (*_a0).s), vec![0]));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Ptr_ {
    pub p: *mut i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Value_ {
    pub __vptr: VPtr<Value__VTable>,
    pub v: i32,
}
pub struct Value__VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Value_, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Value_),
    pub get: unsafe fn(LvalueRef<Value_>) -> i32,
}
impl Value_ {
    const __VTABLE_0: Value__VTable = Value__VTable {
        __type: TypeInfo::of::<Value_>(c"5Value"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Value_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        get: |__this| unsafe { Value_::get(LvalueRef::bind((__this.as_ptr() as *mut Value_))) },
    };
    pub unsafe fn get_virtual(this: LvalueRef<Value_>) -> i32 {
        let __f = (*(this.as_ptr() as *mut Value_)).__vptr.get().get;
        __f(this)
    }
}
impl Polymorphic for Value_ {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Value_) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut Value_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Value_ {
    unsafe fn delete_virtual(__p: *mut Value_) {
        let __p = (__p as *mut Value_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Value_ {
    pub unsafe fn get(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr() as *mut Value_);
        return (*this).v;
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Value_>>) {
        let _a0 = (_a0.as_ptr() as *const Value_);
        (&raw mut (*this).__vptr).write(VPtr::new(&Value_::__VTABLE_0));
        (&raw mut (*this).v).write((*_a0).v);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Value_::__VTABLE_0));
        (&raw mut (*this).v).write(0_i32);
    }
}
impl Destructible for Value_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Value_);
        (&raw mut (*this).__vptr).write(VPtr::new(&Value_::__VTABLE_0));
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
pub struct Rc_ {
    pub __base: Value_,
}
impl Rc_ {
    const __VTABLE_0: Value__VTable = Value__VTable {
        __type: TypeInfo::of::<Rc_>(c"2Rc"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, Rc_, __base) as *mut Rc_);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Rc_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Value_>() {
                return (base_ptr!(__p, __base) as *mut Value_).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, Rc_, __base) as *mut Rc_);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        get: |__this| unsafe {
            Rc_::get(LvalueRef::bind(
                (derived_ptr!((__this.as_ptr() as *mut Value_), Rc_, __base) as *mut Rc_),
            ))
        },
    };
    pub unsafe fn get_virtual(this: LvalueRef<Rc_>) -> i32 {
        Value_::get_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *mut Rc_), __base) as *mut Value_),
        ))
    }
}
impl Upcast<Value_> for Rc_ {
    unsafe fn upcast(__p: *mut Rc_) -> *mut Value_ {
        (base_ptr!(__p, __base) as *mut Value_)
    }
}
impl Downcast<Rc_> for Value_ {
    unsafe fn downcast(__p: *mut Value_) -> *mut Rc_ {
        (derived_ptr!(__p, Rc_, __base) as *mut Rc_)
    }
}
impl Polymorphic for Rc_ {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Rc_) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut Value_);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Rc_ {
    unsafe fn delete_virtual(__p: *mut Rc_) {
        let __p = (base_ptr!(__p, __base) as *mut Value_);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Rc_ {
    pub unsafe fn get(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr() as *mut Rc_);
        return 9;
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Rc_>>) {
        let _a0 = (_a0.as_ptr() as *const Rc_);
        Value_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Rc_::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Rc_>) {
        let _a0 = (_a0.as_ptr() as *mut Rc_);
        Value_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Rc_::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Value_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Rc_::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Iterator_ {
    pub i: i32,
}
impl Iterator_ {
    pub unsafe fn next(this: LvalueRef<Self>) -> bool {
        let this = (this.as_ptr() as *mut Iterator_);
        return (((*this).i.postfix_inc()) < (3));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Constructor_ {
    pub k: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Result_ {
    pub ok: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Some_ {
    pub s: i32,
}
pub type Default_ = u32;
pub const Default__None: Default_ = 0;
pub const Default__Ok: Default_ = 1;
pub const Default__Err: Default_ = 2;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Write_ {
    pub w: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Clone_ {
    __empty: u8,
}
impl Clone_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Clone_>>) {
        let _a0 = (_a0.as_ptr() as *const Clone_);
        (&raw mut (*this).__empty).write(0);
        libc::printf(c"cc ".as_ptr() as *const libc::c_char);
    }
}
impl Default for Clone_ {
    fn default() -> Self {
        unsafe { Clone_ { __empty: 0 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Drop_ {
    __empty: u8,
}
impl Destructible for Drop_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Drop_);
        libc::printf(c"~Drop ".as_ptr() as *const libc::c_char);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct UniquePtr_int_ {
    pub t: *mut i32,
}
impl UniquePtr_int_ {
    pub unsafe fn constructor_1(this: *mut Self, mut t: *mut i32) {
        (&raw mut (*this).t).write(t);
    }
}
impl Destructible for UniquePtr_int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut UniquePtr_int_);
        {
            let __p = (*this).t;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, (CxxVector<Vec_>), |v| Constructor::construct((v), ()));
    {
        temporary!(__tmp_0: Vec_ = ZeroInitialization::zero_init());
        temporary!(__tmp_1: Vec_ = ZeroInitialization::zero_init());
        CxxVector::push_back(
            (&mut v).bind_lvalue(),
            ({
                temporary!(__tmp_0, Vec_::constructor_1(&raw mut __tmp_0, 3_f32, 4_f32));
                Vec_::operator_add(
                    LvalueRef::bind(
                        &(*(temporary!(
                            __tmp_1,
                            Vec_::constructor_1(&raw mut __tmp_1, 1_f32, 2_f32)
                        ))),
                    ),
                    LvalueRef::bind(&mut __tmp_0),
                )
            }),
        )
    };
    object!(b, (Box_), |b| {
        Vec_::constructor_1(&raw mut (*b).lo, 0_f32, 0_f32);
        Vec_::constructor_1(&raw mut (*b).hi, 1_f32, 1_f32);
        (&raw mut (*b).n).write(3);
    });
    let mut o: Option_ = Option_ {
        name: std::slice::from_raw_parts(
            (c"n".as_ptr()),
            (0..).take_while(|&i| *(c"n".as_ptr()).add(i) != 0).count() + 1,
        )
        .to_vec(),
        v: 4,
    };
    let _dtor_o = DestroyGuard::new(&raw mut o);
    object!(s, String_::constructor_1(c"str".as_ptr()));
    let mut k: i32 = 5;
    let mut p: Ptr_ = Ptr_ {
        p: (&mut k as *mut i32),
    };
    (*p.p) = 6;
    let mut r: UniquePtr<Value_> = {
        temporary!(__tmp_2: UniquePtr<Rc_> = ZeroInitialization::zero_init());
        (*(temporary!(__tmp_2 = UniquePtr::<Rc_>::make(())))).take_as::<Value_>()
    };
    let _dtor_r = DestroyGuard::new(&raw mut r);
    let mut it: Iterator_ = Iterator_ { i: 0 };
    let mut c: i32 = 0;
    'loop_: while Iterator_::next(LvalueRef::bind(&raw mut it)) {
        c.postfix_inc();
    }
    let mut q: Constructor_ = Constructor_ { k: 1 };
    let mut res: Result_ = Result_ { ok: 2 };
    let mut so: Some_ = Some_ { s: 3 };
    let mut d: Default_ = Default__Err;
    let mut w: Write_ = Write_ { w: 4 };
    let mut c1: Clone_ = <Clone_>::default();
    object!(c2, Clone_::constructor_2(LvalueRef::bind(&c1)));
    let mut dd: Drop_ = <Drop_>::default();
    let _dtor_dd = DestroyGuard::new(&raw mut dd);
    object!(
        u,
        UniquePtr_int_::constructor_1((Box::leak(Box::new(8)) as *mut i32))
    );
    let mut m: Map<Vec<libc::c_char>, (Vec<libc::c_char>, Option_)> = Map::new();
    let _dtor_m = DestroyGuard::new(&raw mut m);
    {
        temporary!(__tmp_3: Vec<libc::c_char> = ZeroInitialization::zero_init());
        assign!(
            (*(m).subscript_move(
                (temporary!(
                    __tmp_3 = std::slice::from_raw_parts(
                        (c"a".as_ptr()),
                        (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1
                    )
                    .to_vec()
                )),
                || <Option_>::default_constructed()
            )) = o
        )
    };
    {
        temporary!(__tmp_4: Vec<libc::c_char> = ZeroInitialization::zero_init());
        libc::printf(
            c"%zu %g %d %s%d %s %d %d %d %d %d %d %d %d %d %d\n".as_ptr() as *const libc::c_char,
            ((v).size()),
            ((*(v).element((0_usize))).y as f64),
            (b.n),
            (((*(m).subscript_move(
                (temporary!(
                    __tmp_4 = std::slice::from_raw_parts(
                        (c"a".as_ptr()),
                        (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1
                    )
                    .to_vec()
                )),
                || <Option_>::default_constructed(),
            ))
            .name)
                .as_ptr()),
            (o.v),
            (String_::c(LvalueRef::bind(&raw const s))),
            (k),
            (Value_::get_virtual(LvalueRef::bind(&raw mut (*(r).get())))),
            (c),
            (q.k),
            (res.ok),
            (so.s),
            (d as i32),
            (w.w),
            (*u.t),
            (Default__None as i32),
        )
    };
    0
}
pub struct OrphanRuleMarker;
impl ConstructibleFrom<(), OrphanRuleMarker> for Rc_ {
    unsafe fn construct_from(p: *mut Self, __args: ()) {
        let () = __args;
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Rc_::constructor_1(__p);
            __p
        });
    }
}
impl Constructor<()> for Option_ {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        Option_::constructor_1(__return);
    }
}
impl Constructor<(RvalueRef<Self>,)> for Vec_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
