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
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_type_info {
    #[offset(0)]
    #[byte_size(8)]
    name_: Ptr<i8>,
}
impl std_type_info {
    pub fn constructor_1(this: Ptr<Self>, mut name: Ptr<i8>) {
        field!(this, name_).write((name).clone());
    }
    pub fn name(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, name_).cloned();
    }
    pub fn before(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_type_info>>) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) < 0;
    }
    pub fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        let mut hash: usize = 14695981039346656037_u64 as usize;
        {
            let mut c: Ptr<i8> = field!(this, name_).cloned();
            'loop_: while ((c.read()) as i32) != 0 {
                'for_body: {
                    hash = (({ hash } ^ { ((c.read()) as u8) as usize }) as u64)
                        .wrapping_mul(1099511628211_u64 as u64) as usize;
                }
                c.prefix_inc();
            }
        }
        return hash;
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) == 0;
    }
    pub fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) != 0;
    }
    fn __compare(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_type_info>>) -> i32 {
        let this = this.const_cast();
        let other = other.const_cast();
        let mut a: Ptr<i8> = field!(this, name_).cloned();
        let mut b: Ptr<i8> = field!(other, name_).cloned();
        'loop_: while (((a.read()) as i32) != 0) && ({ (a.read()) as i32 } == { (b.read()) as i32 })
        {
            a.prefix_inc();
            b.prefix_inc();
        }
        return { ((a.read()) as u8) as i32 } - { ((b.read()) as u8) as i32 };
    }
}
impl std_function_int__int__ {
    pub fn constructor_5_1(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = f.as_pointer();
        field!(this, callable_).write({
            std_function_int__int__::make_17_class__lambda_at_order_of_callees_cpp_40_31_(
                RvalueRef::bind((f).clone()),
            )
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_function_int__int__ {
    #[offset(0)]
    #[byte_size(8)]
    callable_: Ptr<std___cpp2rust_callable_base_int__int_>,
}
impl std_function_int__int__ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut args: i32) -> i32 {
        let this = this.const_cast();
        if (field!(this, callable_).cloned()).is_null() {
            std::process::abort();
        }
        return {
            std___cpp2rust_callable_base_int__int_::call_virtual(
                LvalueRef::bind(field!(this, callable_).cloned()),
                args,
            )
        };
    }
    fn make_17_class__lambda_at_order_of_callees_cpp_40_31_(
        f: RvalueRef<FnPtr<fn(i32) -> i32>>,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        let f = f.as_pointer();
        {}
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_::constructor_2(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
}
impl Destructible for std_function_int__int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = field!(this, callable_).cloned();
            if !__p.is_null() {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
    }
}
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std___cpp2rust_callable_base_int__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___cpp2rust_callable_base_int__int__VTable>,
}
pub struct std___cpp2rust_callable_base_int__int__VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<std___cpp2rust_callable_base_int__int_>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___cpp2rust_callable_base_int__int_>),
    pub __destroy: fn(Ptr<std___cpp2rust_callable_base_int__int_>),
    pub call: fn(LvalueRef<std___cpp2rust_callable_base_int__int_>, i32) -> i32,
    pub clone: fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_>,
    pub type_: fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_int__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__int__VTable =
        std___cpp2rust_callable_base_int__int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_int__int_>(
                c"St24__cpp2rust_callable_baseIiJiEE",
            ),
            __cast: |__this, __type| {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                None
            },
            __delete: |_| pure_virtual_call(),
            __destroy: |_| pure_virtual_call(),
            call: |__this, __a0| pure_virtual_call(),
            clone: |__this| pure_virtual_call(),
            type_: |__this| pure_virtual_call(),
        };
    pub fn call_virtual(this: LvalueRef<std___cpp2rust_callable_base_int__int_>, __a0: i32) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().call;
        __f(this, __a0)
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().clone;
        __f(this)
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().type_;
        __f(this)
    }
}
impl std___cpp2rust_callable_base_int__int_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_callable_base_int__int_>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int__int_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_int__int_>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int__int_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__int_::__VTABLE_0,
        ));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__int_::__VTABLE_0,
        ));
    }
}
impl Destructible for std___cpp2rust_callable_base_int__int_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__int_::__VTABLE_0,
        ));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(16)]
pub struct std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_callable_base_int__int_,
    #[offset(8)]
    #[byte_size(1)]
    f_: FnPtr<fn(i32) -> i32>,
}
impl std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__int__VTable =
        std___cpp2rust_callable_base_int__int__VTable {
            __type: TypeInfo::of::<
                std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_,
            >(c"St19__cpp2rust_callableIZ4mainE3$_0iJiEE"),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_, __base));
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<
                        std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_,
                    >()
                {
                    return Some(Box::new(__p.clone()));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_, __base));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_, __base));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this, __a0| {
                std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_::call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_, __base))), __a0,)
            },
            clone: |__this| {
                std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_, __base))), )
            },
            type_: |__this| {
                std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_, __base))), )
            },
        };
    pub fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_>,
        __a0: i32,
    ) -> i32 {
        std___cpp2rust_callable_base_int__int_::call_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn clone_virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_>,
        >,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        std___cpp2rust_callable_base_int__int_::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_>,
        >,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int__int_::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_ {
    fn delete_virtual(
        __p: Ptr<std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_>,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_ {
    fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_ {
    pub fn constructor_1(this: Ptr<Self>, f: LvalueRef<Const<FnPtr<fn(i32) -> i32>>>) {
        let f = f.const_cast();
        std___cpp2rust_callable_base_int__int_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_::__VTABLE_0,
        ));
        field!(this, f_).write((*f.upgrade().deref()).copy_from());
    }
    pub fn constructor_2(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = f.as_pointer();
        std___cpp2rust_callable_base_int__int_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_::__VTABLE_0,
        ));
        field!(this, f_).write((*f.upgrade().deref()).move_from());
    }
    pub fn call(this: LvalueRef<Self>, mut args: i32) -> i32 {
        let this = this.as_pointer();
        {
            return { ({ ((*this.upgrade().deref()).f_).clone() }).call(args) };
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        let this = this.const_cast();
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({ type_info_of_0(Ptr::<i8>::from_string_literal(b"Z4mainE3$_0")) }).const_cast(),
        );
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_callable_base_int__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_::__VTABLE_0,
        ));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.copy_from());
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_callable_base_int__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_order_of_callees_cpp_40_31___int__int_::__VTABLE_0,
        ));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.move_from());
    }
}
thread_local!(
    pub static in_place_index_1: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
pub fn f_2(mut i: i32) -> i32 {
    printf!(b"f%d ", i);
    return i;
}
pub fn add_3(mut a: i32, mut b: i32) -> i32 {
    return a + b;
}
pub fn addr_4(a: LvalueRef<Const<i32>>, b: RvalueRef<i32>) -> i32 {
    let a = a.const_cast();
    let b = b.as_pointer();
    return { a.read() } - { b.read() };
}
pub fn get_5(mut i: i32) -> FnPtr<fn(i32, i32) -> i32> {
    {
        f_2(i)
    };
    return FnPtr::<fn(i32, i32) -> i32>::new(add_3);
}
pub fn getr_6(mut i: i32) -> FnPtr<fn(LvalueRef<Const<i32>>, RvalueRef<i32>) -> i32> {
    {
        f_2(i)
    };
    return FnPtr::<fn(LvalueRef<Const<i32>>, RvalueRef<i32>) -> i32>::new(addr_4);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct Fn_ {}
impl Fn_ {
    pub fn constructor_1(this: Ptr<Self>, mut i: i32) {
        {
            f_2(i)
        };
    }
    pub fn operator_call(this: LvalueRef<Self>, mut a: i32, mut b: i32) -> i32 {
        let this = this.as_pointer();
        return a * b;
    }
}
thread_local!(
    pub static table_7: Value<Box<[FnPtr<fn(i32, i32) -> i32>]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([
            FnPtr::<fn(i32, i32) -> i32>::new(add_3),
            FnPtr::<fn(i32, i32) -> i32>::new(add_3),
        ])));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    printf!(b"%d\n", {
        let __callee = { get_5(1) };
        __callee.call({ f_2(2) }, { f_2(3) })
    });
    {
        temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(b"%d\n", {
            let __callee = { getr_6(1) };
            temporary!(__tmp_0 = Rc::new(RefCell::new({ f_2(2,) })));
            temporary!(__tmp_1 = Rc::new(RefCell::new({ f_2(3,) })));
            __callee.call(
                LvalueRef::bind(__tmp_0.as_pointer()),
                RvalueRef::bind(__tmp_1.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_2: Value<Fn_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(b"%d\n", {
            Fn_::operator_call(
                LvalueRef::bind(temporary!(
                    __tmp_2,
                    Fn_::constructor_1(__tmp_2.as_pointer(), 1)
                )),
                { f_2(2) },
                { f_2(3) },
            )
        })
    };
    let mut i: i32 = 0;
    printf!(b"%d\n", {
        let __callee = {
            let __idx0 = (i.postfix_inc()) as usize;
            table_7.with(|rc| rc.borrow()[__idx0].clone())
        };
        __callee.call(i, i.postfix_inc())
    });
    printf!(b"%d\n", {
        let __callee = { get_5(4) };
        __callee.call({ f_2(5) }, { f_2(6) })
    });
    let l: Value<FnPtr<fn(i32) -> FnPtr<fn(i32) -> i32>>> =
        Rc::new(RefCell::new(
            FnPtr::<fn(i32) -> FnPtr<fn(i32) -> i32>>::new(|x: i32| -> FnPtr<fn(i32) -> i32> {
                {
                    let x: Value<i32> = Rc::new(RefCell::new(x));
                    {
                        f_2({ *x.borrow() })
                    };
                    return lambda!(
                        {
                            let x: Value<i32> = Rc::new(RefCell::new(*x.borrow()));
                        },
                        |mut y: i32| -> i32 {
                            return (*x.borrow()) + y;
                        }
                    );
                }
            }),
        ));
    printf!(b"%d\n", {
        ({ ({ (*l.borrow()).call(7) }).clone() }).call({ f_2(8) })
    });
    object!(g, std_function_int__int__, |g| {
        temporary!(__tmp_3: Value<FnPtr<fn(i32 ,) -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_function_int__int__::constructor_5_1(
            g.clone(),
            RvalueRef::bind(temporary!(
                __tmp_3 = Rc::new(RefCell::new(FnPtr::<fn(i32) -> i32>::new(
                    |mut x: i32| -> i32 {
                        {
                            return x;
                        }
                    }
                )))
            )),
        )
    });
    let gg: Value<FnPtr<fn(i32) -> LvalueRef<std_function_int__int__>>> =
        Rc::new(RefCell::new(lambda!(
            {
                let g: Ptr<std_function_int__int__> = g.as_pointer();
            },
            |mut x: i32| -> LvalueRef<std_function_int__int__> {
                {
                    f_2(x)
                };
                return LvalueRef::bind((g).clone());
            }
        )));
    printf!(b"%d\n", {
        std_function_int__int__::operator_call(
            LvalueRef::bind({ ({ (*gg.borrow()).call(9) }).as_pointer() }),
            { f_2(10) },
        )
    });
    0
}
pub fn type_info_of_0(mut name: Ptr<i8>) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: Ptr<Node_8> = (*first_9.with(Value::clone).borrow()).clone();
        'loop_: while !((node).is_null()) {
            'for_body: {
                if {
                    let mut __it1 =
                        ({ std_type_info::name(LvalueRef::bind(field_ptr!(node, info))) })
                            .to_c_string_iterator();
                    let mut __it2 = (name).to_c_string_iterator();
                    loop {
                        let __c1 = __it1.next();
                        let __c2 = __it2.next();
                        if __c1 != __c2 {
                            break (__c1.unwrap_or(0) as u8 as i32)
                                - (__c2.unwrap_or(0) as u8 as i32);
                        }
                        if __c1.is_none() {
                            break 0;
                        }
                    }
                } == 0
                {
                    return LvalueRef::bind(field_ptr!(node, info));
                }
            }
            node = field!(node, next).cloned();
        }
    }
    let __rhs = {
        let __p = Ptr::alloc(<Node_8 as ZeroInitialization>::zero_init());
        {
            std_type_info::constructor_1(field_ptr!(__p.clone(), info), (name).clone());
            (field_ptr!(__p.clone(), next)).write((*first_9.with(Value::clone).borrow()).clone());
        };
        __p
    };
    first_9.with(|rc| *rc.borrow_mut() = __rhs);
    return LvalueRef::bind(field_ptr!(*first_9.with(Value::clone).borrow(), info));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Node_8 {
    #[offset(0)]
    #[byte_size(8)]
    pub info: std_type_info,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<Node_8>,
}
thread_local!(
    static first_9: Value<Ptr<Node_8>> = Rc::new(RefCell::new(Ptr::<Node_8>::null()));
);
#[derive(
    Clone,
    Copy,
    Default,
    ByteRepr,
    VaArg,
    FnPtrArg,
    ZeroInitialization,
    Destructible,
    TriviallyDestructible,
)]
#[byte_size(1)]
pub struct std_in_place_index_t_0_;
impl CopyAssignable for std_function_int__int__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_function_int__int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_function_int__int__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_function_int__int__::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_1.with(|_| ());
    let _ = table_7.with(|_| ());
}
