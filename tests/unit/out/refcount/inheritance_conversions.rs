extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, MoveAssignable)]
#[byte_size(8)]
pub struct T {
    #[offset(0)]
    #[byte_size(8)]
    pub n: Ptr<i8>,
}
impl T {
    pub fn constructor_1(this: Ptr<Self>, mut n: Ptr<i8>) {
        field!(this, n).write((n).clone());
        printf!(b"+%s ", (n).clone());
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<T>>) {
        let o = o.const_cast();
        field!(this, n).write(o.with(|__s| __s.n.clone()));
        printf!(b"c%s ", this.with(|__s| __s.n.clone()));
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<T>) {
        let o = o.as_pointer();
        field!(this, n).write(o.with(|__s| __s.n.clone()));
        printf!(b"m%s ", this.with(|__s| __s.n.clone()));
    }
}
impl CopyAssignable for T {
    fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<T>>) -> LvalueRef<T> {
        let this = this.as_pointer();
        let o = o.const_cast();
        printf!(b"=%s ", o.with(|__s| __s.n.clone()));
        field!(this, n).write(o.with(|__s| __s.n.clone()));
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible for T {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        printf!(b"-%s ", this.with(|__s| __s.n.clone()));
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct X {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: T,
    #[offset(8)]
    #[byte_size(8)]
    pub m: T,
}
impl Upcast<T> for X {
    fn upcast(__p: Ptr<X>) -> Ptr<T> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<X> for T {
    fn downcast(__p: Ptr<T>) -> Ptr<X> {
        (__p).map_non_null(|__p| __p.derived_ptr::<X>(offset_of_field!(X, __base)))
    }
}
impl X {
    pub fn constructor_1(this: Ptr<Self>) {
        T::constructor_1(
            field_ptr!(this, __base),
            Ptr::<i8>::from_string_literal(b"X"),
        );
        T::constructor_1(field_ptr!(this, m), Ptr::<i8>::from_string_literal(b"xm"));
        printf!(b"X() ");
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<X>>) {
        let _a0 = _a0.const_cast();
        T::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        T::constructor_2(field_ptr!(this, m), LvalueRef::bind(field_ptr!(_a0, m)));
    }
}
impl Destructible for X {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        printf!(b"~X ");
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, m)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(32)]
pub struct Y {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: X,
    #[offset(16)]
    #[byte_size(8)]
    pub k: T,
    #[offset(24)]
    pub v: i32,
}
impl Upcast<X> for Y {
    fn upcast(__p: Ptr<Y>) -> Ptr<X> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Y> for X {
    fn downcast(__p: Ptr<X>) -> Ptr<Y> {
        (__p).map_non_null(|__p| __p.derived_ptr::<Y>(offset_of_field!(Y, __base)))
    }
}
impl Upcast<T> for Y {
    fn upcast(__p: Ptr<Y>) -> Ptr<T> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<Y> for T {
    fn downcast(__p: Ptr<T>) -> Ptr<Y> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<X>(offset_of_field!(X, __base))
                .derived_ptr::<Y>(offset_of_field!(Y, __base))
        })
    }
}
impl Y {
    pub fn constructor_1(this: Ptr<Self>) {
        X::constructor_1(field_ptr!(this, __base));
        T::constructor_1(field_ptr!(this, k), Ptr::<i8>::from_string_literal(b"yk"));
        field!(this, v).write(1);
        printf!(b"Y() ");
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Y>>) {
        let o = o.const_cast();
        X::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(o, __base)),
        );
        T::constructor_2(field_ptr!(this, k), LvalueRef::bind(field_ptr!(o, k)));
        field!(this, v).write(o.with(|__s| __s.v));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct L {
    #[offset(0)]
    pub l: i32,
}
impl L {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, l).write(0);
        printf!(b"L ");
    }
}
impl Destructible for L {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        printf!(b"~L ");
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct R {
    #[offset(0)]
    pub r: i32,
}
impl R {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, r).write(0);
        printf!(b"R ");
    }
}
impl Destructible for R {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        printf!(b"~R ");
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct LR {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: R,
    #[offset(4)]
    #[byte_size(4)]
    pub __base_1: L,
    #[offset(8)]
    #[byte_size(8)]
    pub t: T,
}
impl Upcast<R> for LR {
    fn upcast(__p: Ptr<LR>) -> Ptr<R> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<LR> for R {
    fn downcast(__p: Ptr<R>) -> Ptr<LR> {
        (__p).map_non_null(|__p| __p.derived_ptr::<LR>(offset_of_field!(LR, __base)))
    }
}
impl Upcast<L> for LR {
    fn upcast(__p: Ptr<LR>) -> Ptr<L> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base_1))
    }
}
impl Downcast<LR> for L {
    fn downcast(__p: Ptr<L>) -> Ptr<LR> {
        (__p).map_non_null(|__p| __p.derived_ptr::<LR>(offset_of_field!(LR, __base_1)))
    }
}
impl LR {
    pub fn constructor_1(this: Ptr<Self>) {
        R::constructor_1(field_ptr!(this, __base));
        L::constructor_1(field_ptr!(this, __base_1));
        T::constructor_1(field_ptr!(this, t), Ptr::<i8>::from_string_literal(b"t"));
        printf!(b"LR ");
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<LR>>) {
        let _a0 = _a0.const_cast();
        field!(this, __base).write(((*_a0.upgrade().deref()).__base).clone());
        field!(this, __base_1).write(((*_a0.upgrade().deref()).__base_1).clone());
        T::constructor_2(field_ptr!(this, t), LvalueRef::bind(field_ptr!(_a0, t)));
    }
}
impl Destructible for LR {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        printf!(b"~LR ");
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, t)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base_1)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
}
pub fn make_0(__return: Ptr<Y>) {
    object!(y, Y::constructor_1());
    (*y.borrow_mut()).v = 4;
    Y::constructor_2(__return.clone(), LvalueRef::bind(y.as_pointer()));
    return;
}
pub fn byval_1(x: ParameterObject<X>) {
    let x = x.as_pointer();
    printf!(b"in ");
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        object!(a, Y::constructor_1());
        printf!(b"\n");
        object!(b, Y::constructor_2(LvalueRef::bind(a.as_pointer())));
        printf!(b"\n");
        assign!(b = a);
        printf!(b"\n");
    }
    printf!(b"\n");
    {
        object!(lr, LR::constructor_1());
        let mut l: Ptr<L> = (field_ptr!(lr.as_pointer(), __base_1));
        field!(l, l).write(3);
        printf!(b"%d ", { (*lr.borrow()).__base_1.l });
    }
    printf!(b"\n");
    {
        object!(y, Y::constructor_1());
        printf!(b"| ");
        {
            temporary!(__tmp_0: Value<X > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_0,
                    X::constructor_3(
                        __tmp_0.as_pointer(),
                        LvalueRef::bind(field_ptr!(y.as_pointer(), __base))
                    )
                );
                byval_1(ParameterObject::bind(__tmp_0.as_pointer()))
            })
        };
    }
    printf!(b"\n");
    let mut p: Ptr<Y> = {
        let __p = Ptr::alloc(<Y as ZeroInitialization>::zero_init());
        Y::constructor_1(__p.clone());
        __p
    };
    {
        let __p = (p).clone();
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        }
    };
    printf!(b"\n");
    {
        let arr: Value<Box<[Y]>> = Rc::new(RefCell::new(
            (0..2).map(|_| ZeroInitialization::zero_init()).collect(),
        ));
        for __tmp_1 in 0..2 {
            Y::constructor_1(arr.as_pointer().decay().offset(__tmp_1));
        }
        let _dtor_arr = DestroyGuard::new(&arr);
    }
    printf!(b"\n");
    0
}
pub fn __cpp2rust_init_globals() {}
