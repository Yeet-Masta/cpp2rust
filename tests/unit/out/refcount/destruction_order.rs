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
#[byte_size(1)]
pub struct A {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct B {
    #[offset(0)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<A>,
    #[offset(8)]
    #[byte_size(1)]
    pub __vbase: VirtualBase<A>,
}
impl B {
    pub fn constructor_1(this: Ptr<Self>) {
        Self::constructor_1_base(this, true)
    }
    pub fn constructor_1_base(this: Ptr<Self>, __complete: bool) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            (this.clone().with(|__s| __s.__vbase_ptr.clone())).write(<A>::default());
        }
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<B>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub fn constructor_2_base(this: Ptr<Self>, __complete: bool, _a0: LvalueRef<Const<B>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            (this.clone().with(|__s| __s.__vbase_ptr.clone()))
                .write(*field!(_a0, __vbase_ptr).cloned().upgrade().deref());
        }
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<B>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub fn constructor_3_base(this: Ptr<Self>, __complete: bool, _a0: RvalueRef<B>) {
        let _a0 = _a0.as_pointer();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            (this.clone().with(|__s| __s.__vbase_ptr.clone())).write(
                *{ (*_a0.upgrade().deref()).__vbase_ptr.clone() }
                    .upgrade()
                    .deref(),
            );
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct C {
    #[offset(0)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<A>,
    #[offset(8)]
    #[byte_size(1)]
    pub __vbase: VirtualBase<A>,
}
impl C {
    pub fn constructor_1(this: Ptr<Self>) {
        Self::constructor_1_base(this, true)
    }
    pub fn constructor_1_base(this: Ptr<Self>, __complete: bool) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            (this.clone().with(|__s| __s.__vbase_ptr.clone())).write(<A>::default());
        }
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<C>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub fn constructor_2_base(this: Ptr<Self>, __complete: bool, _a0: LvalueRef<Const<C>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            (this.clone().with(|__s| __s.__vbase_ptr.clone()))
                .write(*field!(_a0, __vbase_ptr).cloned().upgrade().deref());
        }
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<C>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub fn constructor_3_base(this: Ptr<Self>, __complete: bool, _a0: RvalueRef<C>) {
        let _a0 = _a0.as_pointer();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            (this.clone().with(|__s| __s.__vbase_ptr.clone())).write(
                *{ (*_a0.upgrade().deref()).__vbase_ptr.clone() }
                    .upgrade()
                    .deref(),
            );
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct D {
    #[offset(0)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<A>,
    #[offset(8)]
    #[byte_size(1)]
    pub __vbase: VirtualBase<A>,
}
impl D {
    pub fn constructor_1(this: Ptr<Self>) {
        Self::constructor_1_base(this, true)
    }
    pub fn constructor_1_base(this: Ptr<Self>, __complete: bool) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            (this.clone().with(|__s| __s.__vbase_ptr.clone())).write(<A>::default());
        }
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<D>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub fn constructor_2_base(this: Ptr<Self>, __complete: bool, _a0: LvalueRef<Const<D>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            (this.clone().with(|__s| __s.__vbase_ptr.clone()))
                .write(*field!(_a0, __vbase_ptr).cloned().upgrade().deref());
        }
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<D>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub fn constructor_3_base(this: Ptr<Self>, __complete: bool, _a0: RvalueRef<D>) {
        let _a0 = _a0.as_pointer();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            (this.clone().with(|__s| __s.__vbase_ptr.clone())).write(
                *{ (*_a0.upgrade().deref()).__vbase_ptr.clone() }
                    .upgrade()
                    .deref(),
            );
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(160)]
pub struct E {
    #[offset(0)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<A>,
    #[not_assigned]
    #[offset(8)]
    #[byte_size(1)]
    pub __vbase: VirtualBase<A>,
    #[offset(16)]
    #[byte_size(40)]
    pub __base: B,
    #[offset(56)]
    #[byte_size(40)]
    pub __base_1: C,
    #[offset(96)]
    #[byte_size(40)]
    pub __base_2: D,
}
impl E {
    pub fn constructor_1(this: Ptr<Self>) {
        Self::constructor_1_base(this, true)
    }
    pub fn constructor_1_base(this: Ptr<Self>, __complete: bool) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            (this.clone().with(|__s| __s.__vbase_ptr.clone())).write(<A>::default());
        }
        (field_ptr!(field_ptr!(this, __base), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        B::constructor_1_base(field_ptr!(this, __base), false);
        (field_ptr!(field_ptr!(this, __base_1), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        C::constructor_1_base(field_ptr!(this, __base_1), false);
        (field_ptr!(field_ptr!(this, __base_2), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        D::constructor_1_base(field_ptr!(this, __base_2), false);
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<E>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub fn constructor_2_base(this: Ptr<Self>, __complete: bool, _a0: LvalueRef<Const<E>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            (this.clone().with(|__s| __s.__vbase_ptr.clone()))
                .write(*field!(_a0, __vbase_ptr).cloned().upgrade().deref());
        }
        (field_ptr!(field_ptr!(this, __base), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        B::constructor_2_base(
            field_ptr!(this, __base),
            false,
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        (field_ptr!(field_ptr!(this, __base_1), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        C::constructor_2_base(
            field_ptr!(this, __base_1),
            false,
            LvalueRef::bind(field_ptr!(_a0, __base_1)),
        );
        (field_ptr!(field_ptr!(this, __base_2), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        D::constructor_2_base(
            field_ptr!(this, __base_2),
            false,
            LvalueRef::bind(field_ptr!(_a0, __base_2)),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<E>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub fn constructor_3_base(this: Ptr<Self>, __complete: bool, _a0: RvalueRef<E>) {
        let _a0 = _a0.as_pointer();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            (this.clone().with(|__s| __s.__vbase_ptr.clone())).write(
                *{ (*_a0.upgrade().deref()).__vbase_ptr.clone() }
                    .upgrade()
                    .deref(),
            );
        }
        (field_ptr!(field_ptr!(this, __base), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        B::constructor_3_base(
            field_ptr!(this, __base),
            false,
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        (field_ptr!(field_ptr!(this, __base_1), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        C::constructor_3_base(
            field_ptr!(this, __base_1),
            false,
            RvalueRef::bind(field_ptr!(_a0, __base_1)),
        );
        (field_ptr!(field_ptr!(this, __base_2), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        D::constructor_3_base(
            field_ptr!(this, __base_2),
            false,
            RvalueRef::bind(field_ptr!(_a0, __base_2)),
        );
    }
}
pub fn catches_0(mut e: Ptr<E>) {
    match ::libcc2rs::catch::<()>(&["P1B", "P1A"], || {
        ::libcc2rs::throw(
            Ptr::alloc((e).clone()),
            "E *",
            [
                ("P1E", |__p| Box::new(__p)),
                ("PK1E", |__p| Box::new(Ptr::alloc(__p.read()))),
                ("P1C", |__p| {
                    Box::new(Ptr::alloc(
                        (__p.read()).map_non_null(|__p| field_ptr!(__p, __base_1)),
                    ))
                }),
                ("PK1C", |__p| {
                    Box::new(Ptr::alloc(
                        (__p.read()).map_non_null(|__p| field_ptr!(__p, __base_1)),
                    ))
                }),
                ("P1A", |__p| {
                    Box::new(Ptr::alloc(
                        (__p.read()).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone())),
                    ))
                }),
                ("PK1A", |__p| {
                    Box::new(Ptr::alloc(
                        (__p.read()).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone())),
                    ))
                }),
                ("P1A", |__p| {
                    Box::new(Ptr::alloc(
                        (__p.read()).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone())),
                    ))
                }),
                ("PK1A", |__p| {
                    Box::new(Ptr::alloc(
                        (__p.read()).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone())),
                    ))
                }),
                ("P1A", |__p| {
                    Box::new(Ptr::alloc(
                        (__p.read()).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone())),
                    ))
                }),
                ("PK1A", |__p| {
                    Box::new(Ptr::alloc(
                        (__p.read()).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone())),
                    ))
                }),
                ("Pv", |__p| Box::new(Ptr::alloc(__p.read().to_any()))),
                ("PKv", |__p| Box::new(Ptr::alloc(__p.read().to_any()))),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<Ptr<B>>>("P1B") {
                {
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"B")).to_c_u8_bytes();
                    __bytes.push(b'\n');
                    match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                        true => __bytes.len() as i32,
                        false => -1,
                    }
                };
            } else if let Some(__thrown) = __caught.get::<Ptr<Ptr<A>>>("P1A") {
                let mut p: Ptr<A> = __thrown.read();
                printf!(
                    b"A %d\n",
                    ({ (p).clone() } == {
                        (e).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                    }) as i32
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["P1B", "P1D", "P1C"], || {
        ::libcc2rs::throw(
            Ptr::alloc((e).clone()),
            "E *",
            [
                ("P1E", |__p| Box::new(__p)),
                ("PK1E", |__p| Box::new(Ptr::alloc(__p.read()))),
                ("P1C", |__p| {
                    Box::new(Ptr::alloc(
                        (__p.read()).map_non_null(|__p| field_ptr!(__p, __base_1)),
                    ))
                }),
                ("PK1C", |__p| {
                    Box::new(Ptr::alloc(
                        (__p.read()).map_non_null(|__p| field_ptr!(__p, __base_1)),
                    ))
                }),
                ("P1A", |__p| {
                    Box::new(Ptr::alloc(
                        (__p.read()).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone())),
                    ))
                }),
                ("PK1A", |__p| {
                    Box::new(Ptr::alloc(
                        (__p.read()).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone())),
                    ))
                }),
                ("P1A", |__p| {
                    Box::new(Ptr::alloc(
                        (__p.read()).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone())),
                    ))
                }),
                ("PK1A", |__p| {
                    Box::new(Ptr::alloc(
                        (__p.read()).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone())),
                    ))
                }),
                ("P1A", |__p| {
                    Box::new(Ptr::alloc(
                        (__p.read()).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone())),
                    ))
                }),
                ("PK1A", |__p| {
                    Box::new(Ptr::alloc(
                        (__p.read()).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone())),
                    ))
                }),
                ("Pv", |__p| Box::new(Ptr::alloc(__p.read().to_any()))),
                ("PKv", |__p| Box::new(Ptr::alloc(__p.read().to_any()))),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<Ptr<B>>>("P1B") {
                {
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"B")).to_c_u8_bytes();
                    __bytes.push(b'\n');
                    match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                        true => __bytes.len() as i32,
                        false => -1,
                    }
                };
            } else if let Some(__thrown) = __caught.get::<Ptr<Ptr<D>>>("P1D") {
                {
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"D")).to_c_u8_bytes();
                    __bytes.push(b'\n');
                    match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                        true => __bytes.len() as i32,
                        false => -1,
                    }
                };
            } else if let Some(__thrown) = __caught.get::<Ptr<Ptr<C>>>("P1C") {
                let mut p: Ptr<C> = __thrown.read();
                printf!(
                    b"C %d\n",
                    ({ (p).clone() } == { (e).map_non_null(|__p| field_ptr!(__p, __base_1)) })
                        as i32
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn g_1() {}
pub fn f_2() {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct M {}
impl M {
    pub fn m(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
    pub fn n(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
}
pub fn functions_3() {
    match ::libcc2rs::catch::<()>(&["PFvvE"], || {
        ::libcc2rs::throw(
            Ptr::alloc(FnPtr::<fn()>::new(g_1)),
            "void (*)() noexcept",
            [
                ("PDoFvvE", |__p| Box::new(__p)),
                ("PFvvE", |__p| Box::new(__p)),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<FnPtr<fn()>>>("PFvvE") {
                {
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"g")).to_c_u8_bytes();
                    __bytes.push(b'\n');
                    match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                        true => __bytes.len() as i32,
                        false => -1,
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["PDoFvvE"], || {
        ::libcc2rs::throw(
            Ptr::alloc(FnPtr::<fn()>::new(g_1)),
            "void (*)() noexcept",
            [
                ("PDoFvvE", |__p| Box::new(__p)),
                ("PFvvE", |__p| Box::new(__p)),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<FnPtr<fn()>>>("PDoFvvE") {
                {
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"gn")).to_c_u8_bytes();
                    __bytes.push(b'\n');
                    match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                        true => __bytes.len() as i32,
                        false => -1,
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["PDoFvvE", "PFvvE"], || {
        ::libcc2rs::throw(
            Ptr::alloc(FnPtr::<fn()>::new(f_2)),
            "void (*)()",
            [("PFvvE", |__p| Box::new(__p))],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<FnPtr<fn()>>>("PDoFvvE") {
                {
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"fn")).to_c_u8_bytes();
                    __bytes.push(b'\n');
                    match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                        true => __bytes.len() as i32,
                        false => -1,
                    }
                };
            } else if let Some(__thrown) = __caught.get::<Ptr<FnPtr<fn()>>>("PFvvE") {
                {
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"f")).to_c_u8_bytes();
                    __bytes.push(b'\n');
                    match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                        true => __bytes.len() as i32,
                        false => -1,
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["M1MFvvE", "..."], || {
        ::libcc2rs::throw(
            Ptr::alloc(MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<M>)>::new(
                M::m,
            ))),
            "void (M::*)() noexcept",
            [
                ("M1MDoFvvE", |__p| Box::new(__p)),
                ("M1MFvvE", |__p| Box::new(__p)),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) =
                __caught.get::<Ptr<MemberFunctionPointer<FnPtr<fn(LvalueRef<M>)>>>>("M1MFvvE")
            {
                {
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"m")).to_c_u8_bytes();
                    __bytes.push(b'\n');
                    match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                        true => __bytes.len() as i32,
                        false => -1,
                    }
                };
            } else {
                {
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"...")).to_c_u8_bytes();
                    __bytes.push(b'\n');
                    match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                        true => __bytes.len() as i32,
                        false => -1,
                    }
                };
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["M1MDoFvvE", "M1MFvvE"], || {
        ::libcc2rs::throw(
            Ptr::alloc(MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<M>)>::new(
                M::n,
            ))),
            "void (M::*)()",
            [("M1MFvvE", |__p| Box::new(__p))],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) =
                __caught.get::<Ptr<MemberFunctionPointer<FnPtr<fn(LvalueRef<M>)>>>>("M1MDoFvvE")
            {
                {
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"nn")).to_c_u8_bytes();
                    __bytes.push(b'\n');
                    match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                        true => __bytes.len() as i32,
                        false => -1,
                    }
                };
            } else if let Some(__thrown) =
                __caught.get::<Ptr<MemberFunctionPointer<FnPtr<fn(LvalueRef<M>)>>>>("M1MFvvE")
            {
                {
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"n")).to_c_u8_bytes();
                    __bytes.push(b'\n');
                    match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                        true => __bytes.len() as i32,
                        false => -1,
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct Member {
    #[offset(0)]
    #[byte_size(8)]
    pub b: Ptr<Base>,
}
impl Member {
    pub fn constructor_1(this: Ptr<Self>, mut b: Ptr<Base>) {
        field!(this, b).write((b).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct Base {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Base_VTable>,
    #[offset(8)]
    #[byte_size(8)]
    pub s: Member,
}
pub struct Base_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Base>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub f: fn(LvalueRef<Base>),
}
impl Base {
    const __VTABLE_0: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<Base>(c"4Base"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            None
        },
        f: |__this| Base::f(LvalueRef::bind(__this.as_pointer())),
    };
    pub fn f_virtual(this: LvalueRef<Base>) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().f;
        __f(this)
    }
}
impl Base {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&Base::__VTABLE_0));
        Member::constructor_1(field_ptr!(this, s), (this).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, s)));
            }
        });
    }
    pub fn f(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"Base::f")).to_c_u8_bytes();
            __bytes.push(b'\n');
            match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                true => __bytes.len() as i32,
                false => -1,
            }
        };
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<Base>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Base::__VTABLE_0));
        field!(this, s).write(field!(_a0, s).cloned());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, s)));
            }
        });
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<Base>) {
        let _a0 = _a0.as_pointer();
        field!(this, __vptr).write(VPtr::new(&Base::__VTABLE_0));
        field!(this, s).write(field_ptr!(_a0, s).with(Clone::clone));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, s)));
            }
        });
    }
}
impl Destructible for Base {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&Base::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, s)));
    }
}
impl Destructible for Member {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        {
            Base::f_virtual(LvalueRef::bind(field!(this, b).cloned()))
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct Derived {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: Base,
}
impl Derived {
    const __VTABLE_0: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<Derived>(c"7Derived"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Derived>(offset_of_field!(Derived, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Derived>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        f: |__this| {
            Derived::f(LvalueRef::bind(
                (__this.as_pointer()).derived_ptr::<Derived>(offset_of_field!(Derived, __base)),
            ))
        },
    };
    pub fn f_virtual(this: LvalueRef<Derived>) {
        Base::f_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Derived {
    pub fn f(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"Derived::f")).to_c_u8_bytes();
            __bytes.push(b'\n');
            match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                true => __bytes.len() as i32,
                false => -1,
            }
        };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Base::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&Derived::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Derived>>) {
        let _a0 = _a0.const_cast();
        Base::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&Derived::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Derived>) {
        let _a0 = _a0.as_pointer();
        Base::constructor_4(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&Derived::__VTABLE_0));
    }
}
thread_local!(
    pub static ad_4: Value<i32> = Rc::new(RefCell::new(0_i32));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(1)]
pub struct F1 {}
impl Destructible for F1 {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        (*ad_4.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(1)]
pub struct F2 {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: F1,
}
impl Destructible for F2 {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        match ::libcc2rs::catch::<()>(&["..."], || {
            let _member = ::libcc2rs::ScopeGuard::new({
                let this = this.clone();
                move || {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
                }
            });
            ::libcc2rs::throw(Ptr::alloc(1), "int", [("i", |__p| Box::new(__p))]);
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                printf!(b"ad %d\n", ad_4.with(|rc| *rc.borrow()));
                return;
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
    }
}
thread_local!(
    pub static j_5: Value<i32> = Rc::new(RefCell::new(0_i32));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct TL {
    #[offset(0)]
    pub i: i32,
}
impl TL {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for TL {
    fn default() -> Self {
        {
            TL {
                i: j_5.with(|rc| *rc.borrow()),
            }
        }
    }
}
thread_local!(
    pub static tl_6: Value<TL> = Rc::new(RefCell::new(<TL>::default()));
);
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(1)]
pub struct Copied {}
impl Copied {
    pub fn constructor_1(this: Ptr<Self>) {
        (*s_7.with(Value::clone).borrow_mut())
            [((*j_5.with(Value::clone).borrow_mut()).postfix_inc()) as usize] = (this).clone();
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Copied>>) {
        let _a0 = _a0.const_cast();
        (*s_7.with(Value::clone).borrow_mut())
            [((*j_5.with(Value::clone).borrow_mut()).postfix_inc()) as usize] = (this).clone();
    }
}
impl Destructible for Copied {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        {
            let mut k: i32 = 0;
            'loop_: while k < j_5.with(|rc| *rc.borrow()) {
                'for_body: {
                    if ({
                        let __idx0 = (k) as usize;
                        s_7.with(|rc| rc.borrow()[__idx0].clone())
                    }) == this
                    {
                        {
                            let mut __bytes =
                                (Ptr::<i8>::from_string_literal(b"known")).to_c_u8_bytes();
                            __bytes.push(b'\n');
                            match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                                true => __bytes.len() as i32,
                                false => -1,
                            }
                        };
                        return;
                    }
                }
                k.prefix_inc();
            }
        }
        {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"unknown")).to_c_u8_bytes();
            __bytes.push(b'\n');
            match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                true => __bytes.len() as i32,
                false => -1,
            }
        };
    }
}
thread_local!(
    pub static s_7: Value<Box<[Ptr<Copied>]>> = Rc::new(RefCell::new(
        (0..5)
            .map(|_| Ptr::<Copied>::null())
            .collect::<Box<[Ptr<Copied>]>>(),
    ));
);
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(8)]
pub struct Holder {
    #[offset(0)]
    pub i: i32,
    #[offset(4)]
    #[byte_size(1)]
    pub s: Copied,
}
impl Holder {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Holder>>) {
        let _a0 = _a0.const_cast();
        field!(this, i).write(field!(_a0, i).read());
        Copied::constructor_2(field_ptr!(this, s), LvalueRef::bind(field_ptr!(_a0, s)));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, s)));
            }
        });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Holder>) {
        let _a0 = _a0.as_pointer();
        field!(this, i).write({ (*_a0.upgrade().deref()).i });
        Copied::constructor_2(field_ptr!(this, s), LvalueRef::bind(field_ptr!(_a0, s)));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, s)));
            }
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, i).write(0_i32);
        Copied::constructor_1(field_ptr!(this, s));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, s)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(1)]
pub struct Self_ {}
impl Self_ {
    pub fn constructor_1(this: Ptr<Self>) {
        p_8.with(|rc| *rc.borrow_mut() = (this).clone());
    }
}
impl Destructible for Self_ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        {
            let mut __bytes = (if this == (*p_8.with(Value::clone).borrow()) {
                Ptr::<i8>::from_string_literal(b"same")
            } else {
                Ptr::<i8>::from_string_literal(b"other")
            })
            .to_c_u8_bytes();
            __bytes.push(b'\n');
            match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                true => __bytes.len() as i32,
                false => -1,
            }
        };
    }
}
thread_local!(
    pub static p_8: Value<Ptr<Self_>> = Rc::new(RefCell::new(Ptr::<Self_>::null()));
);
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(1)]
pub struct Agg {
    #[offset(0)]
    #[byte_size(1)]
    pub a: Self_,
}
impl Agg {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Agg>>) {
        let _a0 = _a0.const_cast();
        Self_::constructor_2(field_ptr!(this, a), LvalueRef::bind(field_ptr!(_a0, a)));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, a)));
            }
        });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Agg>) {
        let _a0 = _a0.as_pointer();
        Self_::constructor_2(field_ptr!(this, a), LvalueRef::bind(field_ptr!(_a0, a)));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, a)));
            }
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Self_::constructor_1(field_ptr!(this, a));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, a)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(1)]
pub struct Throws {}
impl Throws {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Throws>>) {
        let _a0 = _a0.const_cast();
        ::libcc2rs::throw(Ptr::alloc(1), "int", [("i", |__p| Box::new(__p))]);
    }
}
impl Default for Throws {
    fn default() -> Self {
        { Throws {} }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(e, E::constructor_1());
    {
        catches_0(e.as_pointer())
    };
    {
        catches_0(Ptr::<E>::null())
    };
    {
        functions_3()
    };
    {
        object!(d, Derived::constructor_1());
        {
            Derived::f(LvalueRef::bind(d.as_pointer()))
        };
    }
    {
        let b: Value<F2> = Rc::new(RefCell::new(<F2>::default()));
        let _dtor_b = DestroyGuard::new(&b);
    }
    j_5.with(|rc| *rc.borrow_mut() = 42);
    printf!(b"%d\n", { tl_6.with(|rc| *rc.borrow()).i });
    j_5.with(|rc| *rc.borrow_mut() = 0);
    {
        object!(a, Agg, |a| {
            Self_::constructor_1(field_ptr!(a.clone(), a));
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let __field = field_ptr!(a.clone(), a);
                move || {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__field.offset(0)));
                }
            });
        });
    }
    {
        object!(h, Holder::constructor_1());
        object!(h2, Holder::constructor_2(LvalueRef::bind(h.as_pointer())));
        printf!(b"%d\n", j_5.with(|rc| *rc.borrow()));
    }
    libcc2rs::set_terminate(FnPtr::<fn()>::new(|| {
        {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"terminate")).to_c_u8_bytes();
            __bytes.push(b'\n');
            match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                true => __bytes.len() as i32,
                false => -1,
            }
        };
        libcc2rs::cpp2rust_exit(0);
    }));
    match ::libcc2rs::catch::<()>(&["6Throws"], || {
        ::libcc2rs::throw(
            Ptr::alloc(<Throws>::default()),
            "Throws",
            [("6Throws", |__p| Box::new(__p))],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<Throws>>("6Throws") {
                let _noexcept = ::libcc2rs::NoExcept::copying();
                object!(
                    _copy,
                    Throws::constructor_2(LvalueRef::bind((__thrown).clone()))
                );
                drop(_noexcept);
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    0
}
impl Self_ {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Self_>>) {
        unreachable!("Self::Self is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = ad_4.with(|_| ());
    let _ = j_5.with(|_| ());
    let _ = s_7.with(|_| ());
    let _ = p_8.with(|_| ());
}
