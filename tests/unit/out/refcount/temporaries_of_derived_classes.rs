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
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct B {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<B_VTable>,
    #[offset(8)]
    pub b: i32,
}
pub struct B_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<B>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<B>),
    pub __destroy: fn(Ptr<B>),
    pub n: fn(LvalueRef<Const<B>>, Ptr<Vec<i8>>),
}
impl B {
    const __VTABLE_0: B_VTable = B_VTable {
        __type: TypeInfo::of::<B>(c"1B"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<B>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        n: |__this, __a0| B::n(LvalueRef::bind(__this.const_cast()), __a0),
    };
    pub fn n_virtual(this: LvalueRef<Const<B>>, __a0: Ptr<Vec<i8>>) {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().n;
        __f(this, __a0)
    }
}
impl Polymorphic for B {
    fn dynamic_cast<__D: 'static>(__p: Ptr<B>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl B {
    fn delete_virtual(__p: Ptr<B>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl B {
    fn destroy_virtual(this: LvalueRef<B>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl B {
    pub fn n(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        __return.write({
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"B")).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        return;
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<B>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&B::__VTABLE_0));
        field!(this, b).write(_a0.with(|__s| __s.b));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&B::__VTABLE_0));
        field!(this, b).write(1);
    }
}
impl Destructible for B {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&B::__VTABLE_0));
        {
            let __bytes = (Ptr::<i8>::from_string_literal(b"~B ")).to_c_u8_bytes();
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
        };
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
pub struct D {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: B,
    #[offset(16)]
    #[byte_size(32)]
    pub s: Vec<i8>,
}
impl D {
    const __VTABLE_0: B_VTable = B_VTable {
        __type: TypeInfo::of::<D>(c"1D"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<D>(offset_of_field!(D, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<D>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<B>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<D>(offset_of_field!(D, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<D>(offset_of_field!(D, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        n: |__this, __a0| {
            D::n(
                LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<D>(offset_of_field!(D, __base)),
                ),
                __a0,
            )
        },
    };
    pub fn n_virtual(this: LvalueRef<Const<D>>, __a0: Ptr<Vec<i8>>) {
        B::n_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl Upcast<B> for D {
    fn upcast(__p: Ptr<D>) -> Ptr<B> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<D> for B {
    fn downcast(__p: Ptr<B>) -> Ptr<D> {
        (__p).map_non_null(|__p| __p.derived_ptr::<D>(offset_of_field!(D, __base)))
    }
}
impl Polymorphic for D {
    fn dynamic_cast<__D: 'static>(__p: Ptr<D>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl D {
    fn delete_virtual(__p: Ptr<D>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl D {
    fn destroy_virtual(this: LvalueRef<D>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl D {
    pub fn constructor_1(this: Ptr<Self>, s: ParameterObject<Vec<i8>>) {
        let s = s.as_pointer();
        B::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&D::__VTABLE_0));
        field!(this, s).write((*s.upgrade().deref()).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, s)));
            }
        });
        field!(field!(this, __base), b).write(2);
    }
    pub fn n(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        __return.write({
            let mut __s = (Ptr::<i8>::from_string_literal(b"D")).to_c_bytes();
            __s.extend_from_slice((&(*this.upgrade().deref()).s));
            __s
        });
        return;
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<D>>) {
        let _a0 = _a0.const_cast();
        B::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&D::__VTABLE_0));
        field!(this, s).write(((*_a0.upgrade().deref()).s).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, s)));
            }
        });
    }
}
impl Destructible for D {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(&D::__VTABLE_0));
        {
            let __bytes = (Ptr::<i8>::from_string_literal(b"~D ")).to_c_u8_bytes();
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, s)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
pub fn f_0(__return: Ptr<Vec<i8>>, b: LvalueRef<Const<B>>) {
    let b = b.const_cast();
    ({ B::n_virtual(LvalueRef::bind((b).clone()), __return.clone()) });
    return;
}
pub fn g_1(__return: Ptr<Vec<i8>>, b: RvalueRef<B>) {
    let b = b.as_pointer();
    __return.write({
        let mut __tmp2 = ({
            let __v: Value<Vec<i8>> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({ B::n_virtual(LvalueRef::bind((b).clone()), __v.as_pointer()) });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        });
        __tmp2.pop();
        (Ptr::<i8>::from_string_literal(b"&&")).with_c_str(|__s| __tmp2.extend_from_slice(__s));
        __tmp2.push(0);
        __tmp2
    });
    return;
}
pub fn mk_2(__return: Ptr<D>) {
    {
        temporary!(__tmp_0: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        D::constructor_1(
            __return.clone(),
            ParameterObject::bind(temporary!(
                __tmp_0 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"mk")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            )),
        )
    };
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct P {
    #[offset(0)]
    pub p: i32,
}
impl P {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for P {
    fn default() -> Self {
        { P { p: 5 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct M {
    #[offset(0)]
    pub m: i32,
}
impl M {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for M {
    fn default() -> Self {
        { M { m: 6 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(12)]
pub struct Q {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: P,
    #[offset(4)]
    #[byte_size(4)]
    pub __base_1: M,
    #[offset(8)]
    pub q: i32,
}
impl Upcast<P> for Q {
    fn upcast(__p: Ptr<Q>) -> Ptr<P> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Q> for P {
    fn downcast(__p: Ptr<P>) -> Ptr<Q> {
        (__p).map_non_null(|__p| __p.derived_ptr::<Q>(offset_of_field!(Q, __base)))
    }
}
impl Upcast<M> for Q {
    fn upcast(__p: Ptr<Q>) -> Ptr<M> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base_1))
    }
}
impl Downcast<Q> for M {
    fn downcast(__p: Ptr<M>) -> Ptr<Q> {
        (__p).map_non_null(|__p| __p.derived_ptr::<Q>(offset_of_field!(Q, __base_1)))
    }
}
impl Q {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut x: i32) {
        field!(this, __base).write(<P>::default());
        field!(this, __base_1).write(<M>::default());
        field!(this, q).write(x);
    }
}
impl Default for Q {
    fn default() -> Self {
        {
            Q {
                __base: <P>::default(),
                __base_1: <M>::default(),
                q: 7,
            }
        }
    }
}
pub fn h_3(m: LvalueRef<Const<M>>) -> i32 {
    let m = m.const_cast();
    return ({ m.with(|__s| __s.m) } + {
        ((m).clone())
            .derived_ptr::<Q>(offset_of_field!(Q, __base_1))
            .with(|__s| __s.q)
    });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct R {
    #[offset(0)]
    #[byte_size(8)]
    pub r: Ptr<B>,
}
pub fn dflt_4(__return: Ptr<Vec<i8>>, b: LvalueRef<Const<B>>) {
    let b = b.const_cast();
    ({ B::n_virtual(LvalueRef::bind((b).clone()), __return.clone()) });
    return;
}
pub fn pass_5(b: LvalueRef<Const<B>>) -> LvalueRef<Const<B>> {
    let b = b.const_cast();
    return LvalueRef::bind((b).clone());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        temporary!(__tmp_4: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<D > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            {
                let mut __tmp_1 = {
                    {
                        let __v: Value<Vec<i8>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        ({
                            f_0(
                                __v.as_pointer(),
                                LvalueRef::bind(
                                    (match temporary!(
                                        __tmp_3,
                                        D::constructor_1(
                                            __tmp_3.as_pointer(),
                                            ParameterObject::bind(temporary!(
                                                __tmp_4 = Rc::new(RefCell::new({
                                                    let mut __bytes =
                                                        (Ptr::<i8>::from_string_literal(b"x"))
                                                            .to_c_bytes();
                                                    __bytes.push(0);
                                                    __bytes
                                                }))
                                            ))
                                        )
                                    ) {
                                        __tmp_2 => field_ptr!(__tmp_2, __base),
                                    }),
                                ),
                            )
                        });
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    }
                };
                libcc2rs::cout()
                    .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_1))));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
            }
        }
    };
    {
        temporary!(__tmp_9: Value<D > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_12: Value<D > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_16: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_15: Value<D > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                {
                    match (
                        {
                            {
                                let mut __tmp_7 = {
                                    {
                                        let __v: Value<Vec<i8>> =
                                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                        ({
                                            f_0(
                                                __v.as_pointer(),
                                                LvalueRef::bind(
                                                    (match temporary!(
                                                        __tmp_9,
                                                        ({ mk_2(__tmp_9.as_pointer(),) })
                                                    ) {
                                                        __tmp_8 => field_ptr!(__tmp_8, __base),
                                                    }),
                                                ),
                                            )
                                        });
                                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                    }
                                };
                                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                    __v.put_str(&string_bytes((&__tmp_7)))
                                });
                            };
                            {
                                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                                libcc2rs::cout()
                            }
                        },
                        {
                            {
                                let __v: Value<Vec<i8>> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                ({
                                    g_1(
                                        __v.as_pointer(),
                                        RvalueRef::bind(
                                            (match temporary!(
                                                __tmp_12,
                                                ({ mk_2(__tmp_12.as_pointer(),) })
                                            ) {
                                                __tmp_11 => field_ptr!(__tmp_11, __base),
                                            }),
                                        ),
                                    )
                                });
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            }
                        },
                    ) {
                        (__tmp_6, mut __tmp_10) => {
                            __tmp_6.with_mut(|__v: &mut Stream| {
                                __v.put_str(&string_bytes((&__tmp_10)))
                            });
                        }
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                        libcc2rs::cout()
                    }
                },
                {
                    {
                        let __v: Value<Vec<i8>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        ({
                            dflt_4(
                                __v.as_pointer(),
                                LvalueRef::bind(
                                    (match temporary!(
                                        __tmp_15,
                                        D::constructor_1(
                                            __tmp_15.as_pointer(),
                                            ParameterObject::bind(temporary!(
                                                __tmp_16 = Rc::new(RefCell::new({
                                                    let mut __bytes =
                                                        (Ptr::<i8>::from_string_literal(b"def"))
                                                            .to_c_bytes();
                                                    __bytes.push(0);
                                                    __bytes
                                                }))
                                            ))
                                        )
                                    ) {
                                        __tmp_14 => field_ptr!(__tmp_14, __base),
                                    }),
                                ),
                            )
                        });
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    }
                },
            ) {
                (__tmp_5, mut __tmp_13) => {
                    __tmp_5.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_13))));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    temporary!(__tmp_17: Value<D > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
    let b: Ptr<B> = {
        temporary!(__tmp_18: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        field_ptr!(
            temporary!(
                __tmp_17,
                D::constructor_1(
                    __tmp_17.as_pointer(),
                    ParameterObject::bind(temporary!(
                        __tmp_18 = Rc::new(RefCell::new({
                            let mut __bytes =
                                (Ptr::<i8>::from_string_literal(b"life")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    ))
                )
            ),
            __base
        )
    };
    {
        {
            {
                let mut __tmp_19 = {
                    {
                        let __v: Value<Vec<i8>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        ({ B::n_virtual(LvalueRef::bind((b).clone()), __v.as_pointer()) });
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    }
                };
                libcc2rs::cout()
                    .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_19))));
            };
            {
                let mut __tmp_20 = { b.with(|__s| __s.b) };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_20)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    temporary!(__tmp_21: Value<D > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
    let c: Ptr<B> = field_ptr!(
        temporary!(__tmp_21, ({ mk_2(__tmp_21.as_pointer(),) })),
        __base
    );
    {
        {
            let mut __tmp_22 = {
                {
                    let __v: Value<Vec<i8>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    ({ B::n_virtual(LvalueRef::bind((c).clone()), __v.as_pointer()) });
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_22))));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    {
        temporary!(__tmp_27: Value<Q > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_30: Value<Q > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_33: Value<Q > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_25 = {
                            ({
                                h_3(LvalueRef::bind(
                                    (match temporary!(
                                        __tmp_27 = Rc::new(RefCell::new(<Q>::default()))
                                    ) {
                                        __tmp_26 => field_ptr!(__tmp_26, __base_1),
                                    }),
                                ))
                            })
                        };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_25)));
                        libcc2rs::cout()
                    },
                    {
                        ({
                            h_3(LvalueRef::bind(
                                (match temporary!(
                                    __tmp_30,
                                    Q::constructor_2(__tmp_30.as_pointer(), 9)
                                ) {
                                    __tmp_29 => field_ptr!(__tmp_29, __base_1),
                                }),
                            ))
                        })
                    },
                ) {
                    (__tmp_24, mut __tmp_28) => {
                        __tmp_24.with_mut(|__v: &mut Stream| __v.put((__tmp_28)));
                        (__tmp_24).clone()
                    }
                },
                {
                    ({
                        h_3(LvalueRef::bind(
                            (match temporary!(__tmp_33 = Rc::new(RefCell::new(<Q>::default()))) {
                                __tmp_32 => field_ptr!(__tmp_32, __base_1),
                            }),
                        ))
                    })
                },
            ) {
                (__tmp_23, mut __tmp_31) => {
                    __tmp_23.with_mut(|__v: &mut Stream| __v.put((__tmp_31)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    {
        temporary!(__tmp_34: Value<D > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let r: Value<R> = Rc::new(RefCell::new({
            temporary!(__tmp_35: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            R {
                r: field_ptr!(
                    temporary!(
                        __tmp_34,
                        D::constructor_1(
                            __tmp_34.as_pointer(),
                            ParameterObject::bind(temporary!(
                                __tmp_35 = Rc::new(RefCell::new({
                                    let mut __bytes =
                                        (Ptr::<i8>::from_string_literal(b"agg")).to_c_bytes();
                                    __bytes.push(0);
                                    __bytes
                                }))
                            ))
                        )
                    ),
                    __base
                ),
            }
        }));
        {
            {
                let mut __tmp_36 = {
                    {
                        let __v: Value<Vec<i8>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        ({
                            B::n_virtual(
                                LvalueRef::bind(({ (*r.borrow()).r.clone() }).clone()),
                                __v.as_pointer(),
                            )
                        });
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    }
                };
                libcc2rs::cout()
                    .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_36))));
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b"\n")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            }
        };
    }
    {
        temporary!(__tmp_40: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_39: Value<D > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            {
                let mut __tmp_37 = {
                    {
                        let __v: Value<Vec<i8>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        ({
                            B::n_virtual(
                                LvalueRef::bind(
                                    ({
                                        pass_5(LvalueRef::bind(
                                            (match temporary!(
                                                __tmp_39,
                                                D::constructor_1(
                                                    __tmp_39.as_pointer(),
                                                    ParameterObject::bind(temporary!(
                                                        __tmp_40 = Rc::new(RefCell::new({
                                                            let mut __bytes =
                                                                (Ptr::<i8>::from_string_literal(
                                                                    b"p",
                                                                ))
                                                                .to_c_bytes();
                                                            __bytes.push(0);
                                                            __bytes
                                                        }))
                                                    ))
                                                )
                                            ) {
                                                __tmp_38 => field_ptr!(__tmp_38, __base),
                                            }),
                                        ))
                                    })
                                    .const_cast(),
                                ),
                                __v.as_pointer(),
                            )
                        });
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    }
                };
                libcc2rs::cout()
                    .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_37))));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    match ::libcc2rs::catch::<()>(&["1B"], || {
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<D as ZeroInitialization>::zero_init());
                {
                    temporary!(__tmp_41: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    D::constructor_1(
                        __p.clone(),
                        ParameterObject::bind(temporary!(
                            __tmp_41 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"t")).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        )),
                    )
                };
                __p
            },
            "D",
            [
                ("1D", |__p| Box::new(__p)),
                ("1B", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                }),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<B>>("1B") {
                let e: Ptr<B> = (__thrown).clone();
                {
                    {
                        let mut __tmp_42 = {
                            {
                                let __v: Value<Vec<i8>> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                ({ B::n_virtual(LvalueRef::bind((e).clone()), __v.as_pointer()) });
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            }
                        };
                        libcc2rs::cout()
                            .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_42))));
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    temporary!(__tmp_43: Value<Q > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
    let m: Ptr<M> = field_ptr!(
        temporary!(__tmp_43, Q::constructor_2(__tmp_43.as_pointer(), 3)),
        __base_1
    );
    {
        {
            let mut __tmp_44 = { ({ h_3(LvalueRef::bind((m).clone())) }) };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_44)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    st_6_guard.init(||  { let __static: Ptr< B >  = { let __tmp_45 = libcc2rs::StaticTemporary::<Value<D >>::new(); field_ptr!({ __tmp_45.init({ temporary!(__tmp_46: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));Rc::new(RefCell::new({ let __v: Value<D > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); D::constructor_1(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_46 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"st" ) ).to_c_bytes(); __bytes.push(0); __bytes} )))) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } )) } );libcc2rs::register_exit_handler(Box::new(move ||  { Destructible::destroy(ReferenceBinding::bind_lvalue(__tmp_45.as_value().as_pointer())) })); __tmp_45.as_value().as_pointer() } , __base) } ; libcc2rs::put_static_value(__static); let _ = st_6.with(|_| ()); });
    {
        {
            let mut __tmp_47 = {
                {
                    let __v: Value<Vec<i8>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    ({
                        B::n_virtual(
                            LvalueRef::bind((st_6.with(Ptr::clone)).clone()),
                            __v.as_pointer(),
                        )
                    });
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_47))));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    let l: Value<FnPtr<fn(Ptr<Vec<i8>>, LvalueRef<Const<B>>)>> = Rc::new(RefCell::new(FnPtr::<
        fn(Ptr<Vec<i8>>, LvalueRef<Const<B>>),
    >::new(
        |__return: Ptr<Vec<i8>>, b: LvalueRef<Const<B>>| {
            let b = b.const_cast();
            ({ B::n_virtual(LvalueRef::bind((b).clone()), __return.clone()) });
            return;
        },
    )));
    {
        temporary!(__tmp_51: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_50: Value<D > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            {
                let mut __tmp_48 = {
                    {
                        let __v: Value<Vec<i8>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        ({
                            (*l.borrow()).call(
                                __v.as_pointer(),
                                LvalueRef::bind(
                                    (match temporary!(
                                        __tmp_50,
                                        D::constructor_1(
                                            __tmp_50.as_pointer(),
                                            ParameterObject::bind(temporary!(
                                                __tmp_51 = Rc::new(RefCell::new({
                                                    let mut __bytes =
                                                        (Ptr::<i8>::from_string_literal(b"lam"))
                                                            .to_c_bytes();
                                                    __bytes.push(0);
                                                    __bytes
                                                }))
                                            ))
                                        )
                                    ) {
                                        __tmp_49 => field_ptr!(__tmp_49, __base),
                                    }),
                                ),
                            )
                        });
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    }
                };
                libcc2rs::cout()
                    .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_48))));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    0
}
libcc2rs::shared_static!(
    static st_6: Ptr<B> = libcc2rs::take_static_value();
);
static st_6_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
