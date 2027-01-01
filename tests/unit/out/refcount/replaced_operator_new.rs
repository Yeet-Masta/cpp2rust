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
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std_exception {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std_exception_VTable>,
}
pub struct std_exception_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<std_exception>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std_exception>),
    pub __destroy: fn(Ptr<std_exception>),
    pub what: fn(LvalueRef<Const<std_exception>>) -> Ptr<i8>,
}
impl std_exception {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_exception>(c"St9exception"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.offset(0)));
            {
                operator_delete_0(__p.to_any())
            };
        },
        __destroy: |__this| {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| std_exception::what(LvalueRef::bind(__this.const_cast())),
    };
    pub fn what_virtual(this: LvalueRef<Const<std_exception>>) -> Ptr<i8> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().what;
        __f(this)
    }
}
impl std_exception {
    fn delete_virtual(__p: Ptr<std_exception>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_exception {
    fn destroy_virtual(this: LvalueRef<std_exception>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_exception {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_exception>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"std::exception");
    }
}
impl Destructible for std_exception {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&std_exception::__VTABLE_0));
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
#[byte_size(8)]
pub struct std_bad_alloc {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
}
impl std_bad_alloc {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_alloc>(c"St9bad_alloc"),
        __cast: |__this, __type| {
            let __p =
                (__this).derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_alloc>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p =
                (__this).derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.offset(0)));
            {
                operator_delete_0(__p.to_any())
            };
        },
        __destroy: |__this| {
            let __p =
                (__this).derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_bad_alloc::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base)),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_bad_alloc>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std_bad_alloc {
    fn delete_virtual(__p: Ptr<std_bad_alloc>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_alloc {
    fn destroy_virtual(this: LvalueRef<std_bad_alloc>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_bad_alloc {
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"std::bad_alloc");
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_bad_alloc>>) {
        let _a0 = _a0.const_cast();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_alloc>) {
        let _a0 = _a0.as_pointer();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
}
libcc2rs::shared_static!(
    pub static news_1: Value<i32> = Rc::new(RefCell::new(0));
);
libcc2rs::shared_static!(
    pub static deletes_2: Value<i32> = Rc::new(RefCell::new(0));
);
libcc2rs::shared_static!(
    pub static bytes_3: Value<usize> = Rc::new(RefCell::new(0_usize));
);
pub fn operator_new_4(mut n: usize) -> AnyPtr {
    (*news_1.with(Value::clone).borrow_mut()).prefix_inc();
    bytes_3.with(|rc| *rc.borrow_mut() = { (bytes_3.with(|rc| *rc.borrow())).wrapping_add(n) });
    {
        let mut p: AnyPtr = libcc2rs::c_malloc(n);
        if !(p).is_null() {
            return p;
        }
    }
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_bad_alloc as ZeroInitialization>::zero_init());
            std_bad_alloc::constructor_1(__p.clone());
            __p
        },
        "std::bad_alloc",
        [
            ("St9bad_alloc", |__p| Box::new(__p)),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
        ],
    );
    panic!("ub: non-void function does not return a value")
}
pub fn operator_delete_0(mut p: AnyPtr) {
    (*deletes_2.with(Value::clone).borrow_mut()).prefix_inc();
    libcc2rs::c_free((p).clone());
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(24)]
pub struct N {
    #[offset(0)]
    pub v: i32,
    #[offset(8)]
    #[byte_size(8)]
    pub l: Ptr<N>,
    #[offset(16)]
    #[byte_size(8)]
    pub r: Ptr<N>,
}
impl N {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
        field!(this, l).write(Ptr::<N>::null());
        field!(this, r).write(Ptr::<N>::null());
    }
}
impl Destructible for N {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = field!(this, l).cloned();
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.offset(0)));
                {
                    operator_delete_0(__p.to_any())
                };
            }
        };
        {
            let __p = field!(this, r).cloned();
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.offset(0)));
                {
                    operator_delete_0(__p.to_any())
                };
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct B {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<B_VTable>,
}
pub struct B_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<B>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<B>),
    pub __destroy: fn(Ptr<B>),
    pub f: fn(LvalueRef<B>) -> i32,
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
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.offset(0)));
            {
                operator_delete_0(__p.to_any())
            };
        },
        __destroy: |__this| {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        f: |__this| B::f(LvalueRef::bind(__this.as_pointer())),
    };
    pub fn f_virtual(this: LvalueRef<B>) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().f;
        __f(this)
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
    pub fn f(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return 1;
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<B>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&B::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&B::__VTABLE_0));
    }
}
impl Destructible for B {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&B::__VTABLE_0));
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
#[byte_size(24)]
pub struct D {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: B,
    #[offset(8)]
    #[byte_size(16)]
    #[array_len(4)]
    pub q: Box<[i32]>,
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
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.offset(0)));
            {
                operator_delete_0(__p.to_any())
            };
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<D>(offset_of_field!(D, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        f: |__this| {
            D::f(LvalueRef::bind(
                (__this.as_pointer()).derived_ptr::<D>(offset_of_field!(D, __base)),
            ))
        },
    };
    pub fn f_virtual(this: LvalueRef<D>) -> i32 {
        B::f_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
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
    pub fn f(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return array_elem!(this, q, 3).read();
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<D>>) {
        let _a0 = _a0.const_cast();
        B::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&D::__VTABLE_0));
        field!(this, q).write(Box::<[_]>::from(std::array::from_fn::<_, 4, _>(
            |__i: usize| (*_a0.upgrade().deref()).q[(__i) as usize],
        )));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<D>) {
        let _a0 = _a0.as_pointer();
        B::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&D::__VTABLE_0));
        field!(this, q).write(Box::<[_]>::from(std::array::from_fn::<_, 4, _>(
            |__i: usize| (*_a0.upgrade().deref()).q[(__i) as usize],
        )));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        B::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&D::__VTABLE_0));
        field!(this, q).write(Box::<[_]>::from([1, 2, 3, 4]));
    }
}
pub fn insert_5(n: LvalueRef<Ptr<N>>, mut v: i32) {
    let n = n.as_pointer();
    if !(!(n.read()).is_null()) {
        let __rhs = {
            let __m = { operator_new_4(24_usize) };
            let __p = __m.offset(0).reinterpret_cast::<N>();
            N::constructor_1(__p.clone(), v);
            __p
        };
        n.write(__rhs);
    } else {
        {
            insert_5(
                LvalueRef::bind(if { v } < { field!(n.read(), v).read() } {
                    field_ptr!(n.read(), l)
                } else {
                    field_ptr!(n.read(), r)
                }),
                v,
            )
        };
    }
}
pub fn depth_6(mut n: Ptr<N>) -> i32 {
    return if !(n).is_null() {
        1 + (if ({ { depth_6(field!(n, l).cloned()) } } > { { depth_6(field!(n, r).cloned()) } }) {
            { depth_6(field!(n, l).cloned()) }
        } else {
            { depth_6(field!(n, r).cloned()) }
        })
    } else {
        0
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let root: Value<Ptr<N>> = Rc::new(RefCell::new(Ptr::<N>::null()));
    {
        let mut i: i32 = 0;
        'loop_: while i < 50 {
            'for_body: {
                {
                    insert_5(LvalueRef::bind(root.as_pointer()), (i * 37) % 50)
                };
            }
            i.prefix_inc();
        }
    }
    printf!(
        b"%d %d %d\n",
        { depth_6({ (*root.borrow()).clone() },) },
        news_1.with(|rc| *rc.borrow()),
        deletes_2.with(|rc| *rc.borrow())
    );
    {
        let __p = (*root.borrow()).clone();
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.offset(0)));
            {
                operator_delete_0(__p.to_any())
            };
        }
    };
    printf!(
        b"%d %d %zu\n",
        news_1.with(|rc| *rc.borrow()),
        deletes_2.with(|rc| *rc.borrow()),
        bytes_3.with(|rc| *rc.borrow())
    );
    let mut a: Ptr<i32> = {
        let __n = (10_usize) as usize;
        let __m = { operator_new_4(__n * 4) };
        __m.offset(0).reinterpret_cast::<i32>()
    };
    {
        let mut i: i32 = 0;
        'loop_: while i < 10 {
            'for_body: {
                elem!(a, i).write(i);
            }
            i.prefix_inc();
        }
    }
    printf!(
        b"%d %d\n",
        elem!(a, 9).read(),
        news_1.with(|rc| *rc.borrow())
    );
    {
        let __p = (a).clone();
        if !__p.is_null() {
            let __m = __p.to_any();
            {
                operator_delete_0(__m)
            };
        }
    };
    printf!(b"%d\n", deletes_2.with(|rc| *rc.borrow()));
    let mut b: Ptr<B> = ({
        let __m = { operator_new_4(24_usize) };
        let __p = __m.offset(0).reinterpret_cast::<D>();
        D::constructor_1(__p.clone());
        __p
    })
    .map_non_null(|__p| field_ptr!(__p, __base));
    printf!(b"%d\n", { B::f_virtual(LvalueRef::bind((b).clone()),) });
    {
        let __p = (b).clone();
        if !__p.is_null() {
            let __p = __p.clone();
            let __f = __p.with(|__s| __s.__vptr).get().__delete;
            __f(__p);
        }
    };
    printf!(
        b"%d %d\n",
        news_1.with(|rc| *rc.borrow()),
        deletes_2.with(|rc| *rc.borrow())
    );
    let mut p: AnyPtr = { operator_new_4(40_usize) };
    {
        operator_delete_0((p).clone())
    };
    printf!(
        b"%d %d %zu\n",
        news_1.with(|rc| *rc.borrow()),
        deletes_2.with(|rc| *rc.borrow()),
        bytes_3.with(|rc| *rc.borrow())
    );
    let mut d: Ptr<f64> = {
        let __m = { operator_new_4(8_usize) };
        if __m.is_null() {
            __m.reinterpret_cast::<f64>()
        } else {
            let __p = __m.offset(0).reinterpret_cast::<f64>();
            (__p.clone()).write(2.5_f64);
            __p
        }
    };
    printf!(b"%g %d\n", d.read(), news_1.with(|rc| *rc.borrow()));
    {
        let __p = (d).clone();
        if !__p.is_null() {
            {
                operator_delete_0(__p.to_any())
            };
        }
    };
    printf!(b"%d\n", deletes_2.with(|rc| *rc.borrow()));
    let mut pp: Ptr<Ptr<i32>> = {
        let __m = { operator_new_4(8_usize) };
        let __p = __m.offset(0).reinterpret_cast::<Ptr<i32>>();
        (__p.clone()).write({
            let __m = { operator_new_4(4_usize) };
            let __p = __m.offset(0).reinterpret_cast::<i32>();
            (__p.clone()).write(6);
            __p
        });
        __p
    };
    printf!(b"%d\n", (pp.read()).read());
    {
        let __p = pp.read();
        if !__p.is_null() {
            {
                operator_delete_0(__p.to_any())
            };
        }
    };
    {
        let __p = (pp).clone();
        if !__p.is_null() {
            {
                operator_delete_0(__p.to_any())
            };
        }
    };
    printf!(
        b"%d %d\n",
        news_1.with(|rc| *rc.borrow()),
        deletes_2.with(|rc| *rc.borrow())
    );
    0
}
pub fn __cpp2rust_init_globals() {
    let _ = news_1.with(|_| ());
    let _ = deletes_2.with(|_| ());
    let _ = bytes_3.with(|_| ());
}
