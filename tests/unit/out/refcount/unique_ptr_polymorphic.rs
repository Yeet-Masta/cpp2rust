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
#[byte_size(32)]
pub struct itimerspec {
    #[offset(0)]
    #[byte_size(16)]
    pub it_interval: libcc2rs::Timespec,
    #[offset(16)]
    #[byte_size(16)]
    pub it_value: libcc2rs::Timespec,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct sigval {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl sigval {
    pub fn sival_int(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn sival_ptr(this: Ptr<Self>) -> Ptr<AnyPtr> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_A_ {}
impl std_default_delete_A_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<A>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((16usize > 0_usize), "sizeof(T) > 0");;
        {
            let __p = (p).clone();
            if !__p.is_null() {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_B_ {}
impl std_default_delete_B_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<B>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((48usize > 0_usize), "sizeof(T) > 0");;
        {
            let __p = (p).clone();
            if !__p.is_null() {
                let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_C_ {}
impl std_default_delete_C_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<C>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((16usize > 0_usize), "sizeof(T) > 0");;
        {
            let __p = (p).clone();
            if !__p.is_null() {
                let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
    }
}
impl std___unique_ptr_data_A_ptr__std_default_delete_A___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<A>,
        _a1: LvalueRef<std___unique_ptr_data_B_ptr__std_default_delete_B___true_>,
        _a2: TrueType,
    ) {
        let _a1 = _a1.as_pointer();
        let _a2: Value<TrueType> = Rc::new(RefCell::new(_a2));
        field!(this, pointer_).write((p).clone());
    }
}
impl std___unique_ptr_data_A_ptr__std_default_delete_A___true_ {
    pub fn constructor_4_2(
        this: Ptr<Self>,
        mut p: Ptr<A>,
        _a1: LvalueRef<std___unique_ptr_data_C_ptr__std_default_delete_C___true_>,
        _a2: TrueType,
    ) {
        let _a1 = _a1.as_pointer();
        let _a2: Value<TrueType> = Rc::new(RefCell::new(_a2));
        field!(this, pointer_).write((p).clone());
    }
}
impl std___unique_ptr_data_A_ptr__std_default_delete_A___true_ {
    pub fn constructor_4_3(
        this: Ptr<Self>,
        mut p: Ptr<A>,
        _a1: LvalueRef<std___unique_ptr_data_A_ptr__std_default_delete_A___true_>,
        _a2: TrueType,
    ) {
        let _a1 = _a1.as_pointer();
        let _a2: Value<TrueType> = Rc::new(RefCell::new(_a2));
        field!(this, pointer_).write((p).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_A_ptr__std_default_delete_A___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<A>,
}
impl std___unique_ptr_data_A_ptr__std_default_delete_A___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<A>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<A>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_A_> =
            Rc::new(RefCell::new(<std_default_delete_A_>::default()));
        std_default_delete_A_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
    pub fn __reset(this: LvalueRef<Self>, mut p: Ptr<A>) {
        let this = this.as_pointer();
        let mut old: Ptr<A> = this.with(|__s| __s.pointer_.clone());
        field!(this, pointer_).write((p).clone());
        if !((old).is_null()) {
            ({
                std___unique_ptr_data_A_ptr__std_default_delete_A___true_::__destroy(
                    LvalueRef::bind(this.clone()),
                    (old).clone(),
                )
            });
        }
    }
    pub fn __assign_8_struct_C_ptr_struct_std_default_delete_struct_C__1(
        this: LvalueRef<Self>,
        mut p: Ptr<A>,
        _a1: LvalueRef<std___unique_ptr_data_C_ptr__std_default_delete_C___true_>,
    ) {
        let this = this.as_pointer();
        let _a1 = _a1.as_pointer();
        ({
            std___unique_ptr_data_A_ptr__std_default_delete_A___true_::__reset(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_B_ptr__std_default_delete_B___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<B>,
}
impl std___unique_ptr_data_B_ptr__std_default_delete_B___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<B>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<B>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_B_> =
            Rc::new(RefCell::new(<std_default_delete_B_>::default()));
        std_default_delete_B_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_C_ptr__std_default_delete_C___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<C>,
}
impl std___unique_ptr_data_C_ptr__std_default_delete_C___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<C>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<C>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_C_> =
            Rc::new(RefCell::new(<std_default_delete_C_>::default()));
        std_default_delete_C_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
}
impl std_unique_ptr_A__std_default_delete_A__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<A>) {
        std___unique_ptr_data_A_ptr__std_default_delete_A___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
impl std_unique_ptr_A__std_default_delete_A__ {
    pub fn constructor_7_2(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_B__std_default_delete_B__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_A_ptr__std_default_delete_A___true_::constructor_4_1(
            field_ptr!(this, data_),
            ({
                std_unique_ptr_B__std_default_delete_B__::release(LvalueRef::bind((other).clone()))
            })
            .map_non_null(|__p| field_ptr!(__p, __base)),
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
}
impl std_unique_ptr_A__std_default_delete_A__ {
    pub fn constructor_7_3(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_C__std_default_delete_C__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_A_ptr__std_default_delete_A___true_::constructor_4_2(
            field_ptr!(this, data_),
            ({
                std_unique_ptr_C__std_default_delete_C__::release(LvalueRef::bind((other).clone()))
            })
            .map_non_null(|__p| field_ptr!(__p, __base)),
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_A__std_default_delete_A__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_A_ptr__std_default_delete_A___true_,
}
impl std_unique_ptr_A__std_default_delete_A__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_A__std_default_delete_A__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_A_ptr__std_default_delete_A___true_::constructor_4_3(
            field_ptr!(this, data_),
            ({
                std_unique_ptr_A__std_default_delete_A__::release(LvalueRef::bind((other).clone()))
            }),
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<A> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.data_.pointer_.clone()));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<A> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.pointer_.clone());
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((this.with(|__s| __s.data_.pointer_.clone())).is_null());
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<A> {
        let this = this.as_pointer();
        let mut p: Ptr<A> = this.with(|__s| __s.data_.pointer_.clone());
        field!(field!(this, data_), pointer_).write(Ptr::<A>::null());
        return p;
    }
    pub fn reset(this: LvalueRef<Self>, mut p: Ptr<A>) {
        let this = this.as_pointer();
        ({
            std___unique_ptr_data_A_ptr__std_default_delete_A___true_::__reset(
                LvalueRef::bind(field_ptr!(this, data_)),
                (p).clone(),
            )
        });
    }
    pub fn operator_assign_11_struct_C_struct_std_default_delete_struct_C_(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_C__std_default_delete_C__>,
    ) -> LvalueRef<std_unique_ptr_A__std_default_delete_A__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        ({
            std___unique_ptr_data_A_ptr__std_default_delete_A___true_::__assign_8_struct_C_ptr_struct_std_default_delete_struct_C__1 ( LvalueRef::bind(field_ptr!(this , data_) ) , (( { std_unique_ptr_C__std_default_delete_C__::release ( LvalueRef::bind((other ).clone()) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) , LvalueRef ::bind ( field_ptr!(other , data_) ) , )
        });
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible for std_unique_ptr_A__std_default_delete_A__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_A_ptr__std_default_delete_A___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<A>::null());
    }
}
impl std_unique_ptr_B__std_default_delete_B__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<B>) {
        std___unique_ptr_data_B_ptr__std_default_delete_B___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_B__std_default_delete_B__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_B_ptr__std_default_delete_B___true_,
}
impl std_unique_ptr_B__std_default_delete_B__ {
    pub fn get(this: LvalueRef<Const<Self>>) -> Ptr<B> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.pointer_.clone());
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<B> {
        let this = this.as_pointer();
        let mut p: Ptr<B> = this.with(|__s| __s.data_.pointer_.clone());
        field!(field!(this, data_), pointer_).write(Ptr::<B>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_B__std_default_delete_B__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_B_ptr__std_default_delete_B___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<B>::null());
    }
}
impl std_unique_ptr_C__std_default_delete_C__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<C>) {
        std___unique_ptr_data_C_ptr__std_default_delete_C___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_C__std_default_delete_C__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_C_ptr__std_default_delete_C___true_,
}
impl std_unique_ptr_C__std_default_delete_C__ {
    pub fn release(this: LvalueRef<Self>) -> Ptr<C> {
        let this = this.as_pointer();
        let mut p: Ptr<C> = this.with(|__s| __s.data_.pointer_.clone());
        field!(field!(this, data_), pointer_).write(Ptr::<C>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_C__std_default_delete_C__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_C_ptr__std_default_delete_C___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<C>::null());
    }
}
pub fn operator_eq_0(
    p: LvalueRef<Const<std_unique_ptr_A__std_default_delete_A__>>,
    mut _a1: AnyPtr,
) -> bool {
    let p = p.const_cast();
    return !({ std_unique_ptr_A__std_default_delete_A__::to_bool(LvalueRef::bind((p).clone())) });
}
pub fn make_unique_1(
    __return: Ptr<std_unique_ptr_B__std_default_delete_B__>,
    args: RvalueRef<Vec<i8>>,
) {
    let args = args.as_pointer();
    std_unique_ptr_B__std_default_delete_B__::constructor_3_1(__return.clone(), {
        let __p = Ptr::alloc(<B as ZeroInitialization>::zero_init());
        {
            temporary!(__tmp_0: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            B::constructor_1(
                __p.clone(),
                ParameterObject::bind(temporary!(
                    __tmp_0 = Rc::new(RefCell::new(
                        args.with_mut(|__v: &mut Vec<i8>| __v.take_chars())
                    ))
                )),
            )
        };
        __p
    });
    return;
}
pub fn make_unique_2(
    __return: Ptr<std_unique_ptr_C__std_default_delete_C__>,
    args: LvalueRef<i32>,
) {
    let args = args.as_pointer();
    std_unique_ptr_C__std_default_delete_C__::constructor_3_1(__return.clone(), {
        let __p = Ptr::alloc(<C as ZeroInitialization>::zero_init());
        C::constructor_1(__p.clone(), (args.read()));
        __p
    });
    return;
}
pub fn make_unique_3(
    __return: Ptr<std_unique_ptr_C__std_default_delete_C__>,
    args: RvalueRef<i32>,
) {
    let args = args.as_pointer();
    std_unique_ptr_C__std_default_delete_C__::constructor_3_1(__return.clone(), {
        let __p = Ptr::alloc(<C as ZeroInitialization>::zero_init());
        C::constructor_1(__p.clone(), (args.read()));
        __p
    });
    return;
}
pub fn make_unique_4(__return: Ptr<std_unique_ptr_B__std_default_delete_B__>, args: Ptr<i8>) {
    std_unique_ptr_B__std_default_delete_B__::constructor_3_1(__return.clone(), {
        let __p = Ptr::alloc(<B as ZeroInitialization>::zero_init());
        {
            temporary!(__tmp_1: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            B::constructor_1(
                __p.clone(),
                ParameterObject::bind(temporary!(
                    __tmp_1 = Rc::new(RefCell::new({
                        let mut __bytes = (args).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
            )
        };
        __p
    });
    return;
}
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct A {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<A_VTable>,
    #[offset(8)]
    pub k: i32,
}
pub struct A_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<A>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<A>),
    pub __destroy: fn(Ptr<A>),
    pub who: fn(LvalueRef<Const<A>>, Ptr<Vec<i8>>),
}
impl A {
    const __VTABLE_0: A_VTable = A_VTable {
        __type: TypeInfo::of::<A>(c"1A"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<A>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        who: |__this, __a0| pure_virtual_call(),
    };
    pub fn who_virtual(this: LvalueRef<Const<A>>, __a0: Ptr<Vec<i8>>) {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().who;
        __f(this, __a0)
    }
}
impl Polymorphic for A {
    fn dynamic_cast<__D: 'static>(__p: Ptr<A>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl A {
    fn delete_virtual(__p: Ptr<A>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl A {
    fn destroy_virtual(this: LvalueRef<A>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl A {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<A>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&A::__VTABLE_0));
        field!(this, k).write(_a0.with(|__s| __s.k));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&A::__VTABLE_0));
        field!(this, k).write(1);
    }
}
impl Destructible for A {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&A::__VTABLE_0));
        printf!(b"~A ");
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(48)]
pub struct B {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: A,
    #[offset(16)]
    #[byte_size(32)]
    pub s: Vec<i8>,
}
impl B {
    const __VTABLE_0: A_VTable = A_VTable {
        __type: TypeInfo::of::<B>(c"1B"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<B>(offset_of_field!(B, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<B>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<A>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<B>(offset_of_field!(B, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<B>(offset_of_field!(B, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        who: |__this, __a0| {
            B::who(
                LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<B>(offset_of_field!(B, __base)),
                ),
                __a0,
            )
        },
    };
    pub fn who_virtual(this: LvalueRef<Const<B>>, __a0: Ptr<Vec<i8>>) {
        A::who_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl Upcast<A> for B {
    fn upcast(__p: Ptr<B>) -> Ptr<A> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<B> for A {
    fn downcast(__p: Ptr<A>) -> Ptr<B> {
        (__p).map_non_null(|__p| __p.derived_ptr::<B>(offset_of_field!(B, __base)))
    }
}
impl Polymorphic for B {
    fn dynamic_cast<__D: 'static>(__p: Ptr<B>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl B {
    fn delete_virtual(__p: Ptr<B>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl B {
    fn destroy_virtual(this: LvalueRef<B>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl B {
    pub fn constructor_1(this: Ptr<Self>, s: ParameterObject<Vec<i8>>) {
        let s = s.as_pointer();
        A::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&B::__VTABLE_0));
        field!(this, s).write((*s.upgrade().deref()).clone());
    }
    pub fn who(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        __return.write({
            let mut __s = (Ptr::<i8>::from_string_literal(b"B")).to_c_bytes();
            __s.extend_from_slice((&(*this.upgrade().deref()).s));
            __s
        });
        return;
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<B>>) {
        let _a0 = _a0.const_cast();
        A::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&B::__VTABLE_0));
        field!(this, s).write(((*_a0.upgrade().deref()).s).clone());
    }
}
impl Destructible for B {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(&B::__VTABLE_0));
        printf!(b"~B(%s) ", (field_ref!(this, s).decay()));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, s)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct C {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: A,
    #[offset(12)]
    pub n: i32,
}
impl C {
    const __VTABLE_0: A_VTable = A_VTable {
        __type: TypeInfo::of::<C>(c"1C"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<C>(offset_of_field!(C, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<C>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<A>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<C>(offset_of_field!(C, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<C>(offset_of_field!(C, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        who: |__this, __a0| {
            C::who(
                LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<C>(offset_of_field!(C, __base)),
                ),
                __a0,
            )
        },
    };
    pub fn who_virtual(this: LvalueRef<Const<C>>, __a0: Ptr<Vec<i8>>) {
        A::who_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl Upcast<A> for C {
    fn upcast(__p: Ptr<C>) -> Ptr<A> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<C> for A {
    fn downcast(__p: Ptr<A>) -> Ptr<C> {
        (__p).map_non_null(|__p| __p.derived_ptr::<C>(offset_of_field!(C, __base)))
    }
}
impl Polymorphic for C {
    fn dynamic_cast<__D: 'static>(__p: Ptr<C>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl C {
    fn delete_virtual(__p: Ptr<C>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl C {
    fn destroy_virtual(this: LvalueRef<C>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl C {
    pub fn constructor_1(this: Ptr<Self>, mut n: i32) {
        A::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&C::__VTABLE_0));
        field!(this, n).write(n);
    }
    pub fn who(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        __return .write ( { temporary!(__tmp_2: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{let mut __s = (Ptr::<i8 >::from_string_literal(b"C" ) ).to_c_bytes(); __s.extend_from_slice((&(*temporary!(__tmp_2 = Rc::new(RefCell::new((this .with(|__s| __s . n ) ).format_into(&mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as i8).chain([0]).collect::<Vec<_>>() ))) .upgrade().deref()) )); __s} } ) ;
        return;
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<C>>) {
        let _a0 = _a0.const_cast();
        A::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&C::__VTABLE_0));
        field!(this, n).write(_a0.with(|__s| __s.n));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<C>) {
        let _a0 = _a0.as_pointer();
        A::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&C::__VTABLE_0));
        field!(this, n).write({ (*_a0.upgrade().deref()).n });
    }
}
pub fn make_5(__return: Ptr<std_unique_ptr_A__std_default_delete_A__>, i: i32) {
    let i: Value<i32> = Rc::new(RefCell::new(i));
    if (((*i.borrow()) % 2) != 0) {
        {
            temporary!(__tmp_4: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_3: Value<std_unique_ptr_B__std_default_delete_B__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_unique_ptr_A__std_default_delete_A__::constructor_7_2(
                __return.clone(),
                RvalueRef::bind(temporary!(
                    __tmp_3,
                    ({
                        temporary!(
                            __tmp_4 = Rc::new(RefCell::new(
                                ({ (*i.borrow()) })
                                    .format_into(&mut std::fmt::NumBuffer::new())
                                    .bytes()
                                    .map(|__b| __b as i8)
                                    .chain([0])
                                    .collect::<Vec<_>>()
                            ))
                        );
                        make_unique_1(__tmp_3.as_pointer(), RvalueRef::bind(__tmp_4.as_pointer()))
                    })
                )),
            )
        };
        return;
    }
    {
        temporary!(__tmp_5: Value<std_unique_ptr_C__std_default_delete_C__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_unique_ptr_A__std_default_delete_A__::constructor_7_3(
            __return.clone(),
            RvalueRef::bind(temporary!(
                __tmp_5,
                ({ make_unique_2(__tmp_5.as_pointer(), LvalueRef::bind(i.as_pointer()),) })
            )),
        )
    };
    return;
}
pub fn use_6(a: LvalueRef<Const<A>>) {
    let a = a.const_cast();
    {
        temporary!(__tmp_6: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%s ",
            (temporary!(
                __tmp_6,
                ({ A::who_virtual(LvalueRef::bind((a).clone()), __tmp_6.as_pointer(),) })
            )
            .decay())
        )
    };
}
pub fn take_7(a: ParameterObject<std_unique_ptr_A__std_default_delete_A__>) {
    let a = a.as_pointer();
    {
        temporary!(__tmp_7: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"t:%s ",
            (temporary!(
                __tmp_7,
                ({
                    A::who_virtual(
                        LvalueRef::bind(
                            ({
                                std_unique_ptr_A__std_default_delete_A__::operator_arrow(
                                    LvalueRef::bind((a).clone()),
                                )
                            }),
                        ),
                        __tmp_7.as_pointer(),
                    )
                })
            )
            .decay())
        )
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(
        mut v,
        (CxxVector<std_unique_ptr_A__std_default_delete_A__>),
        |v| CxxVector::construct((v), ())
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i < 4) {
            'for_body: {
                {
                    temporary!(__tmp_8: Value<std_unique_ptr_A__std_default_delete_A__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    CxxVector::push_back(
                        (&mut v),
                        (temporary!(__tmp_8, ({ make_5(__tmp_8.as_pointer(), i,) }))).bind_rvalue(),
                    )
                };
            }
            i.postfix_inc();
        }
    }
    {
        let __begin1: Value<RandomAccessIterator<std_unique_ptr_A__std_default_delete_A__>> =
            Rc::new(RefCell::new((v).begin()));
        let __end1: Value<RandomAccessIterator<std_unique_ptr_A__std_default_delete_A__>> =
            Rc::new(RefCell::new((v).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let p: Ptr<std_unique_ptr_A__std_default_delete_A__> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            ({
                use_6(LvalueRef::bind(
                    ({
                        std_unique_ptr_A__std_default_delete_A__::operator_deref(LvalueRef::bind(
                            (p).clone(),
                        ))
                    })
                    .as_pointer(),
                ))
            });
            field!(
                ({
                    std_unique_ptr_A__std_default_delete_A__::operator_arrow(LvalueRef::bind(
                        (p).clone(),
                    ))
                }),
                k
            )
            .with_mut(|__v| __v.postfix_inc());
        }
    }
    printf!(
        b"%d\n",
        ({
            std_unique_ptr_A__std_default_delete_A__::operator_arrow(LvalueRef::bind(
                (v).element((0_usize)),
            ))
        })
        .with(|__s| __s.k)
    );
    object!(p, std_unique_ptr_A__std_default_delete_A__::constructor_3_1(({ let __p = Ptr::alloc(<B  as ZeroInitialization>::zero_init()); { temporary!(__tmp_9: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));B::constructor_1(__p.clone(), ParameterObject::bind(temporary!(__tmp_9 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"x" ) ).to_c_bytes(); __bytes.push(0); __bytes} )))) ) } ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ));
    {
        temporary!(__tmp_11: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_10: Value<std_unique_ptr_C__std_default_delete_C__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_10,
                ({
                    temporary!(__tmp_11 = Rc::new(RefCell::new(7)));
                    make_unique_3(
                        __tmp_10.as_pointer(),
                        RvalueRef::bind(__tmp_11.as_pointer()),
                    )
                })
            );
            std_unique_ptr_A__std_default_delete_A__ :: operator_assign_11_struct_C_struct_std_default_delete_struct_C_ ( LvalueRef::bind(p .as_pointer() ) , RvalueRef ::bind ( __tmp_10.as_pointer() ) , )
        })
    };
    ({
        use_6(LvalueRef::bind(
            ({
                std_unique_ptr_A__std_default_delete_A__::operator_deref(LvalueRef::bind(
                    p.as_pointer(),
                ))
            })
            .as_pointer(),
        ))
    });
    ({
        std_unique_ptr_A__std_default_delete_A__::reset ( LvalueRef::bind(p .as_pointer() ) , ({ let __p = Ptr::alloc(<B  as ZeroInitialization>::zero_init()); { temporary!(__tmp_12: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));B::constructor_1(__p.clone(), ParameterObject::bind(temporary!(__tmp_12 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"y" ) ).to_c_bytes(); __bytes.push(0); __bytes} )))) ) } ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) , )
    });
    ({
        use_6(LvalueRef::bind(
            ({
                std_unique_ptr_A__std_default_delete_A__::operator_deref(LvalueRef::bind(
                    p.as_pointer(),
                ))
            })
            .as_pointer(),
        ))
    });
    {
        temporary!(__tmp_13: Value<std_unique_ptr_A__std_default_delete_A__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_13,
                std_unique_ptr_A__std_default_delete_A__::constructor_6(
                    __tmp_13.as_pointer(),
                    RvalueRef::bind(p.as_pointer())
                )
            );
            take_7(ParameterObject::bind(__tmp_13.as_pointer()))
        })
    };
    printf!(
        b"%d\n",
        (({ operator_eq_0(LvalueRef::bind(p.as_pointer()), Ptr::<()>::null().to_any(),) }) as i32)
    );
    object!(b, (std_unique_ptr_B__std_default_delete_B__), |b| ({
        make_unique_4(b.clone(), Ptr::<i8>::from_string_literal(b"z"))
    }));
    let mut raw_: Ptr<A> =
        ({ std_unique_ptr_B__std_default_delete_B__::get(LvalueRef::bind(b.as_pointer())) })
            .map_non_null(|__p| field_ptr!(__p, __base));
    ({ use_6(LvalueRef::bind((raw_).clone())) });
    object!(
        up,
        std_unique_ptr_A__std_default_delete_A__::constructor_7_2(RvalueRef::bind(b.as_pointer()))
    );
    ({
        use_6(LvalueRef::bind(
            ({
                std_unique_ptr_A__std_default_delete_A__::operator_deref(LvalueRef::bind(
                    up.as_pointer(),
                ))
            })
            .as_pointer(),
        ))
    });
    let mut rel: Ptr<A> =
        ({ std_unique_ptr_A__std_default_delete_A__::release(LvalueRef::bind(up.as_pointer())) });
    {
        let __p = (rel).clone();
        if !__p.is_null() {
            let __p = __p.clone();
            let __f = __p.with(|__s| __s.__vptr).get().__delete;
            __f(__p);
        }
    };
    printf!(b"\n");
    CxxVector::clear((&mut v));
    printf!(b"\n");
    0
}
impl Constructor<(RvalueRef<Self>,)> for std_unique_ptr_A__std_default_delete_A__ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_unique_ptr_A__std_default_delete_A__::constructor_6(
            __return.clone(),
            RvalueRef::bind((args).clone()),
        );
    }
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl MoveAssignable for std_unique_ptr_A__std_default_delete_A__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_A__std_default_delete_A__::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_B__std_default_delete_B__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_B__std_default_delete_B__::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_C__std_default_delete_C__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_C__std_default_delete_C__::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {}
