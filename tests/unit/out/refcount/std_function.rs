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
pub struct std_plus_int_ {}
impl std_plus_int_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> i32 {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return ({ (a.read()) } + { (b.read()) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_greater_int_ {}
impl std_greater_int_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return ({ (a.read()) } > { (b.read()) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_less_void_ {}
impl std_less_void_ {
    pub fn operator_call_1_int_ref_int_ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<i32>,
        b: LvalueRef<i32>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.as_pointer();
        let b = b.as_pointer();
        return ({ (a.read()) } < { (b.read()) });
    }
    pub fn operator_call_1_int_ref_const_int_ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<i32>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.as_pointer();
        let b = b.const_cast();
        return ({ (a.read()) } < { (b.read()) });
    }
    pub fn operator_call_1_const_int_ref_int_ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<i32>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.as_pointer();
        return ({ (a.read()) } < { (b.read()) });
    }
}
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
        return this.with(|__s| __s.name_.clone());
    }
    pub fn before(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_type_info>>) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return (({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) < 0);
    }
    pub fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        let mut hash: usize = (14695981039346656037_u64 as usize);
        {
            let mut c: Ptr<i8> = this.with(|__s| __s.name_.clone());
            'loop_: while (((c.read()) as i32) != 0) {
                'for_body: {
                    hash = ((({ hash } ^ { (((c.read()) as u8) as usize) }) as u64)
                        .wrapping_mul((1099511628211_u64 as u64))
                        as usize);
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
        return (({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) == 0);
    }
    pub fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return (({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) != 0);
    }
    fn __compare(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_type_info>>) -> i32 {
        let this = this.const_cast();
        let other = other.const_cast();
        let mut a: Ptr<i8> = this.with(|__s| __s.name_.clone());
        let mut b: Ptr<i8> = other.with(|__s| __s.name_.clone());
        'loop_: while (((a.read()) as i32) != 0)
            && ({ ((a.read()) as i32) } == { ((b.read()) as i32) })
        {
            a.prefix_inc();
            b.prefix_inc();
        }
        return ({ (((a.read()) as u8) as i32) } - { (((b.read()) as u8) as i32) });
    }
}
impl std_function_int__int__ {
    pub fn constructor_5_1(this: Ptr<Self>, f: LvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = f.as_pointer();
        field!(this, callable_).write(
            ({
                std_function_int__int__::make_17_class__lambda_at_std_function_cpp_21_14__ref(
                    LvalueRef::bind((f).clone()),
                )
            }),
        );
    }
}
impl std_function_int__int__ {
    pub fn constructor_5_2(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = f.as_pointer();
        field!(this, callable_).write(
            ({
                std_function_int__int__::make_17_class__lambda_at_std_function_cpp_23_34_(
                    RvalueRef::bind((f).clone()),
                )
            }),
        );
    }
}
impl std_function_int__int__ {
    pub fn constructor_5_3(this: Ptr<Self>, f: FnPtr<fn(i32) -> i32>) {
        field!(this, callable_)
            .write(({ std_function_int__int__::make_17_int__ref__int_((f).clone()) }));
    }
}
impl std_function_int__int__ {
    pub fn constructor_5_4(this: Ptr<Self>, f: RvalueRef<Add>) {
        let f = f.as_pointer();
        field!(this, callable_)
            .write(({ std_function_int__int__::make_17_struct_Add(RvalueRef::bind((f).clone())) }));
    }
}
impl std_function_int__int__ {
    pub fn constructor_5_5(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = f.as_pointer();
        field!(this, callable_).write(
            ({
                std_function_int__int__::make_17_class__lambda_at_std_function_cpp_28_42_(
                    RvalueRef::bind((f).clone()),
                )
            }),
        );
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
    pub fn constructor_3(this: Ptr<Self>, other: LvalueRef<Const<std_function_int__int__>>) {
        let other = other.const_cast();
        field!(this, callable_).write(Ptr::<std___cpp2rust_callable_base_int__int_>::null());
        if !((other.with(|__s| __s.callable_.clone())).is_null()) {
            let __rhs = ({
                std___cpp2rust_callable_base_int__int_::clone_virtual(LvalueRef::bind(
                    other.with(|__s| __s.callable_.clone()),
                ))
            });
            field!(this, callable_).write(__rhs);
        }
    }
    pub fn constructor_4(this: Ptr<Self>, other: RvalueRef<std_function_int__int__>) {
        let other = other.as_pointer();
        field!(this, callable_).write(other.with(|__s| __s.callable_.clone()));
        field!(other, callable_).write(Ptr::<std___cpp2rust_callable_base_int__int_>::null());
    }
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut args: i32) -> i32 {
        let this = this.const_cast();
        if (this.with(|__s| __s.callable_.clone())).is_null() {
            std::process::abort();
        }
        return ({
            std___cpp2rust_callable_base_int__int_::call_virtual(
                LvalueRef::bind(this.with(|__s| __s.callable_.clone())),
                args,
            )
        });
    }
    fn make_17_class__lambda_at_std_function_cpp_21_14__ref(
        f: LvalueRef<FnPtr<fn(i32) -> i32>>,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        let f = f.as_pointer();
        {}
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_::constructor_1(__p.clone(), LvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
    fn make_17_class__lambda_at_std_function_cpp_23_34_(
        f: RvalueRef<FnPtr<fn(i32) -> i32>>,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        let f = f.as_pointer();
        {}
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_::constructor_2(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
    fn make_17_int__ref__int_(
        f: FnPtr<fn(i32) -> i32>,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        {}
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable_int__ptr__int___int__int_  as ZeroInitialization>::zero_init()); { temporary!(__tmp_0: Value<FnPtr<fn(i32 ,) -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std___cpp2rust_callable_int__ptr__int___int__int_::constructor_2(__p.clone(), RvalueRef::bind(temporary!(__tmp_0 = Rc::new(RefCell::new((f ).clone()))) )) } ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
    fn make_17_struct_Add(f: RvalueRef<Add>) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        let f = f.as_pointer();
        {}
        return ({
            let __p = Ptr::alloc(
                <std___cpp2rust_callable_Add__int__int_ as ZeroInitialization>::zero_init(),
            );
            std___cpp2rust_callable_Add__int__int_::constructor_2(
                __p.clone(),
                RvalueRef::bind((f).clone()),
            );
            __p
        })
        .map_non_null(|__p| field_ptr!(__p, __base));
    }
    fn make_17_class__lambda_at_std_function_cpp_28_42_(
        f: RvalueRef<FnPtr<fn(i32) -> i32>>,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        let f = f.as_pointer();
        {}
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_::constructor_2(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
}
impl Destructible for std_function_int__int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = this.with(|__s| __s.callable_.clone());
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
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_function_void__const_std_basic_string_char__ref__ {
    #[offset(0)]
    #[byte_size(8)]
    callable_: Ptr<std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_>,
}
impl std_function_void__const_std_basic_string_char__ref__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_function_void__const_std_basic_string_char__ref__>>,
    ) {
        let other = other.const_cast();
        field!(this, callable_).write(Ptr::<
            std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_,
        >::null());
        if !((other.with(|__s| __s.callable_.clone())).is_null()) {
            let __rhs = ({
                std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_::clone_virtual(
                    LvalueRef::bind(other.with(|__s| __s.callable_.clone())),
                )
            });
            field!(this, callable_).write(__rhs);
        }
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        other: RvalueRef<std_function_void__const_std_basic_string_char__ref__>,
    ) {
        let other = other.as_pointer();
        field!(this, callable_).write(other.with(|__s| __s.callable_.clone()));
        field!(other, callable_).write(Ptr::<
            std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_,
        >::null());
    }
    pub fn operator_assign_9(
        this: LvalueRef<Self>,
        mut _a0: AnyPtr,
    ) -> LvalueRef<std_function_void__const_std_basic_string_char__ref__> {
        let this = this.as_pointer();
        {
            let __p = this.with(|__s| __s.callable_.clone());
            if !__p.is_null() {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
        field!(this, callable_).write(Ptr::<
            std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_,
        >::null());
        return LvalueRef::bind((this).clone());
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((this.with(|__s| __s.callable_.clone())).is_null());
    }
    pub fn operator_call(this: LvalueRef<Const<Self>>, args: LvalueRef<Const<Vec<i8>>>) {
        let this = this.const_cast();
        let args = args.const_cast();
        if (this.with(|__s| __s.callable_.clone())).is_null() {
            std::process::abort();
        }
        ({
            std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_::call_virtual(
                LvalueRef::bind(this.with(|__s| __s.callable_.clone())),
                LvalueRef::bind((args).clone()),
            )
        });
        return;
    }
    pub fn operator_assign_10_class__lambda_at_std_function_cpp_35_10__0(
        this: LvalueRef<Self>,
        f: RvalueRef<FnPtr<fn(LvalueRef<Const<Vec<i8>>>)>>,
    ) -> LvalueRef<std_function_void__const_std_basic_string_char__ref__> {
        let this = this.as_pointer();
        let f = f.as_pointer();
        let mut callable: Ptr<
            std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_,
        > = ({
            std_function_void__const_std_basic_string_char__ref__::make_17_class__lambda_at_std_function_cpp_35_10_ ( RvalueRef ::bind ( (f ).clone() ) , )
        });
        {
            let __p = this.with(|__s| __s.callable_.clone());
            if !__p.is_null() {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
        field!(this, callable_).write((callable).clone());
        return LvalueRef::bind((this).clone());
    }
    fn make_17_class__lambda_at_std_function_cpp_35_10_(
        f: RvalueRef<FnPtr<fn(LvalueRef<Const<Vec<i8>>>)>>,
    ) -> Ptr<std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_> {
        let f = f.as_pointer();
        {}
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_::constructor_2(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
}
impl Destructible for std_function_void__const_std_basic_string_char__ref__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = this.with(|__s| __s.callable_.clone());
            if !__p.is_null() {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
    }
}
impl CopyAssignable for std_function_void__const_std_basic_string_char__ref__ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_function_void__const_std_basic_string_char__ref__>>,
    ) -> LvalueRef<std_function_void__const_std_basic_string_char__ref__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        if (this != (other)) {
            {
                let __p = this.with(|__s| __s.callable_.clone());
                if !__p.is_null() {
                    let __p = __p.clone();
                    let __f = __p.with(|__s| __s.__vptr).get().__delete;
                    __f(__p);
                }
            };
            field!(this, callable_).write(Ptr::<
                std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_,
            >::null());
            if !((other.with(|__s| __s.callable_.clone())).is_null()) {
                let __rhs = ({
                    std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_::clone_virtual ( LvalueRef::bind(other.with(|__s| __s . callable_ .clone()) ) , )
                });
                field!(this, callable_).write(__rhs);
            }
        }
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_function_void__const_std_basic_string_char__ref__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_function_void__const_std_basic_string_char__ref__>,
    ) -> LvalueRef<std_function_void__const_std_basic_string_char__ref__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if (this != (other)) {
            {
                let __p = this.with(|__s| __s.callable_.clone());
                if !__p.is_null() {
                    let __p = __p.clone();
                    let __f = __p.with(|__s| __s.__vptr).get().__delete;
                    __f(__p);
                }
            };
            field!(this, callable_).write(other.with(|__s| __s.callable_.clone()));
            field!(other, callable_).write(Ptr::<
                std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_,
            >::null());
        }
        return LvalueRef::bind((this).clone());
    }
}
impl Default for std_function_void__const_std_basic_string_char__ref__ {
    fn default() -> Self {
        {
            std_function_void__const_std_basic_string_char__ref__ {
                callable_: Ptr::<
                    std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_,
                >::null(),
            }
        }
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
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_int__int_>() {
                    return Some(Box::new(__p.clone()));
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
impl Polymorphic for std___cpp2rust_callable_base_int__int_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___cpp2rust_callable_base_int__int_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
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
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___cpp2rust_callable_base_void__const_std_basic_string_char__ref__VTable>,
}
pub struct std___cpp2rust_callable_base_void__const_std_basic_string_char__ref__VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_>),
    pub __destroy: fn(Ptr<std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_>),
    pub call: fn(
        LvalueRef<std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_>,
        LvalueRef<Const<Vec<i8>>>,
    ),
    pub clone: fn(
        LvalueRef<Const<std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_>>,
    ) -> Ptr<std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_>,
    pub type_: fn(
        LvalueRef<Const<std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_>>,
    ) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_ {
    const __VTABLE_0: std___cpp2rust_callable_base_void__const_std_basic_string_char__ref__VTable = std___cpp2rust_callable_base_void__const_std_basic_string_char__ref__VTable {__type: TypeInfo::of::<std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_>(c"St24__cpp2rust_callable_baseIvJRKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEEE"),__cast: |__this, __type|  { let __p = __this; if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_>() { return Some(Box::new(__p.clone())); } None },__delete: |_| pure_virtual_call(),__destroy: |_| pure_virtual_call(),call: |__this, __a0,| pure_virtual_call(),clone: |__this, | pure_virtual_call(),type_: |__this, | pure_virtual_call(),};
    pub fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_>,
        __a0: LvalueRef<Const<Vec<i8>>>,
    ) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().call;
        __f(this, __a0)
    }
    pub fn clone_virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_>,
        >,
    ) -> Ptr<std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().clone;
        __f(this)
    }
    pub fn type__virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_>,
        >,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().type_;
        __f(this)
    }
}
impl Polymorphic for std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_>,
    ) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_ {
    fn delete_virtual(
        __p: Ptr<std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_>,
    ) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_ {
    fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_>,
    ) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_::__VTABLE_0,
        ));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_::__VTABLE_0,
        ));
    }
}
impl Destructible for std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_::__VTABLE_0,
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
pub struct std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_callable_base_int__int_,
    #[offset(8)]
    #[byte_size(4)]
    f_: FnPtr<fn(i32) -> i32>,
}
impl std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__int__VTable =
        std___cpp2rust_callable_base_int__int__VTable {
            __type: TypeInfo::of::<
                std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_,
            >(c"St19__cpp2rust_callableIZ4mainE3$_0iJiEE"),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_, __base));
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<
                        std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_,
                    >()
                {
                    return Some(Box::new(__p.clone()));
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_int__int_>() {
                    return Some(Box::new(
                        (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                    ));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_, __base));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_, __base));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this, __a0| {
                std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_::call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_, __base))), __a0,)
            },
            clone: |__this| {
                std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_, __base))), )
            },
            type_: |__this| {
                std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_, __base))), )
            },
        };
    pub fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_>,
        __a0: i32,
    ) -> i32 {
        std___cpp2rust_callable_base_int__int_::call_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn clone_virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_>,
        >,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        std___cpp2rust_callable_base_int__int_::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_>,
        >,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int__int_::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___cpp2rust_callable_base_int__int_>
    for std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_>,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_>
    for std___cpp2rust_callable_base_int__int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_callable_base_int__int_>,
    ) -> Ptr<std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_, __base)))
    }
}
impl Polymorphic for std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_>,
    ) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_ {
    fn delete_virtual(
        __p: Ptr<std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_>,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_ {
    fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_ {
    pub fn constructor_1(this: Ptr<Self>, f: LvalueRef<Const<FnPtr<fn(i32) -> i32>>>) {
        let f = f.const_cast();
        std___cpp2rust_callable_base_int__int_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_::__VTABLE_0,
        ));
        field!(this, f_).write((*f.upgrade().deref()).copy_from());
    }
    pub fn call(this: LvalueRef<Self>, mut args: i32) -> i32 {
        let this = this.as_pointer();
        {
            return ({ ({ ((*this.upgrade().deref()).f_).clone() }).call(args) });
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        let this = this.const_cast();
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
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
            Const<std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_callable_base_int__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_::__VTABLE_0,
        ));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.copy_from());
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_callable_base_int__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_std_function_cpp_21_14___int__int_::__VTABLE_0,
        ));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.move_from());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(16)]
pub struct std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_callable_base_int__int_,
    #[offset(8)]
    #[byte_size(8)]
    f_: FnPtr<fn(i32) -> i32>,
}
impl std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__int__VTable =
        std___cpp2rust_callable_base_int__int__VTable {
            __type: TypeInfo::of::<
                std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_,
            >(c"St19__cpp2rust_callableIZ4mainE3$_0iJiEE"),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_, __base));
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<
                        std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_,
                    >()
                {
                    return Some(Box::new(__p.clone()));
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_int__int_>() {
                    return Some(Box::new(
                        (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                    ));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_, __base));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_, __base));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this, __a0| {
                std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_::call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_, __base))), __a0,)
            },
            clone: |__this| {
                std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_, __base))), )
            },
            type_: |__this| {
                std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_, __base))), )
            },
        };
    pub fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_>,
        __a0: i32,
    ) -> i32 {
        std___cpp2rust_callable_base_int__int_::call_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn clone_virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_>,
        >,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        std___cpp2rust_callable_base_int__int_::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_>,
        >,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int__int_::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___cpp2rust_callable_base_int__int_>
    for std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_>,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_>
    for std___cpp2rust_callable_base_int__int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_callable_base_int__int_>,
    ) -> Ptr<std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_, __base)))
    }
}
impl Polymorphic for std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_>,
    ) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_ {
    fn delete_virtual(
        __p: Ptr<std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_>,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_ {
    fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_ {
    pub fn constructor_1(this: Ptr<Self>, f: LvalueRef<Const<FnPtr<fn(i32) -> i32>>>) {
        let f = f.const_cast();
        std___cpp2rust_callable_base_int__int_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_::__VTABLE_0,
        ));
        field!(this, f_).write((*f.upgrade().deref()).copy_from());
    }
    pub fn constructor_2(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = f.as_pointer();
        std___cpp2rust_callable_base_int__int_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_::__VTABLE_0,
        ));
        field!(this, f_).write((*f.upgrade().deref()).move_from());
    }
    pub fn call(this: LvalueRef<Self>, mut args: i32) -> i32 {
        let this = this.as_pointer();
        {
            return ({ ({ ((*this.upgrade().deref()).f_).clone() }).call(args) });
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        let this = this.const_cast();
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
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
            Const<std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_callable_base_int__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_::__VTABLE_0,
        ));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.copy_from());
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_callable_base_int__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_std_function_cpp_23_34___int__int_::__VTABLE_0,
        ));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.move_from());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std___cpp2rust_callable_int__ptr__int___int__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_callable_base_int__int_,
    #[offset(8)]
    #[byte_size(8)]
    f_: FnPtr<fn(i32) -> i32>,
}
impl std___cpp2rust_callable_int__ptr__int___int__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__int__VTable =
        std___cpp2rust_callable_base_int__int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_int__ptr__int___int__int_>(
                c"St19__cpp2rust_callableIPFiiEiJiEE",
            ),
            __cast: |__this, __type| {
                let __p = (__this)
                    .derived_ptr::<std___cpp2rust_callable_int__ptr__int___int__int_>(
                        offset_of_field!(std___cpp2rust_callable_int__ptr__int___int__int_, __base),
                    );
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<std___cpp2rust_callable_int__ptr__int___int__int_>()
                {
                    return Some(Box::new(__p.clone()));
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_int__int_>() {
                    return Some(Box::new(
                        (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                    ));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this)
                    .derived_ptr::<std___cpp2rust_callable_int__ptr__int___int__int_>(
                        offset_of_field!(std___cpp2rust_callable_int__ptr__int___int__int_, __base),
                    );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this)
                    .derived_ptr::<std___cpp2rust_callable_int__ptr__int___int__int_>(
                        offset_of_field!(std___cpp2rust_callable_int__ptr__int___int__int_, __base),
                    );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this, __a0| {
                std___cpp2rust_callable_int__ptr__int___int__int_::call(
                    LvalueRef::bind(
                        (__this.as_pointer())
                            .derived_ptr::<std___cpp2rust_callable_int__ptr__int___int__int_>(
                                offset_of_field!(
                                    std___cpp2rust_callable_int__ptr__int___int__int_,
                                    __base
                                ),
                            ),
                    ),
                    __a0,
                )
            },
            clone: |__this| {
                std___cpp2rust_callable_int__ptr__int___int__int_::clone(LvalueRef::bind(
                    (__this.const_cast())
                        .derived_ptr::<std___cpp2rust_callable_int__ptr__int___int__int_>(
                            offset_of_field!(
                                std___cpp2rust_callable_int__ptr__int___int__int_,
                                __base
                            ),
                        ),
                ))
            },
            type_: |__this| {
                std___cpp2rust_callable_int__ptr__int___int__int_::type_(LvalueRef::bind(
                    (__this.const_cast())
                        .derived_ptr::<std___cpp2rust_callable_int__ptr__int___int__int_>(
                            offset_of_field!(
                                std___cpp2rust_callable_int__ptr__int___int__int_,
                                __base
                            ),
                        ),
                ))
            },
        };
    pub fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_int__ptr__int___int__int_>,
        __a0: i32,
    ) -> i32 {
        std___cpp2rust_callable_base_int__int_::call_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_int__ptr__int___int__int_>>,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        std___cpp2rust_callable_base_int__int_::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_int__ptr__int___int__int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int__int_::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___cpp2rust_callable_base_int__int_>
    for std___cpp2rust_callable_int__ptr__int___int__int_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_callable_int__ptr__int___int__int_>,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_callable_int__ptr__int___int__int_>
    for std___cpp2rust_callable_base_int__int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_callable_base_int__int_>,
    ) -> Ptr<std___cpp2rust_callable_int__ptr__int___int__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_callable_int__ptr__int___int__int_>(offset_of_field!(
                std___cpp2rust_callable_int__ptr__int___int__int_,
                __base
            ))
        })
    }
}
impl Polymorphic for std___cpp2rust_callable_int__ptr__int___int__int_ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___cpp2rust_callable_int__ptr__int___int__int_>,
    ) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_callable_int__ptr__int___int__int_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_callable_int__ptr__int___int__int_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_int__ptr__int___int__int_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_int__ptr__int___int__int_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_int__ptr__int___int__int_ {
    pub fn constructor_1(this: Ptr<Self>, f: LvalueRef<Const<FnPtr<fn(i32) -> i32>>>) {
        let f = f.const_cast();
        std___cpp2rust_callable_base_int__int_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__ptr__int___int__int_::__VTABLE_0,
        ));
        field!(this, f_).write((f.read()));
    }
    pub fn constructor_2(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = f.as_pointer();
        std___cpp2rust_callable_base_int__int_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__ptr__int___int__int_::__VTABLE_0,
        ));
        field!(this, f_).write((f.read()));
    }
    pub fn call(this: LvalueRef<Self>, mut args: i32) -> i32 {
        let this = this.as_pointer();
        {
            return ({ this.with(|__s| __s.f_.clone()).call(args) });
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        let this = this.const_cast();
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable_int__ptr__int___int__int_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable_int__ptr__int___int__int_::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({ type_info_of_0(Ptr::<i8>::from_string_literal(b"PFiiE")) }).const_cast(),
        );
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_callable_int__ptr__int___int__int_>>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_callable_base_int__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__ptr__int___int__int_::__VTABLE_0,
        ));
        field!(this, f_).write(_a0.with(|__s| __s.f_.clone()));
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_callable_int__ptr__int___int__int_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_callable_base_int__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__ptr__int___int__int_::__VTABLE_0,
        ));
        field!(this, f_).write({ (*_a0.upgrade().deref()).f_.clone() });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std___cpp2rust_callable_Add__int__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_callable_base_int__int_,
    #[offset(8)]
    #[byte_size(4)]
    f_: Add,
}
impl std___cpp2rust_callable_Add__int__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__int__VTable =
        std___cpp2rust_callable_base_int__int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_Add__int__int_>(
                c"St19__cpp2rust_callableI3AddiJiEE",
            ),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable_Add__int__int_>(
                    offset_of_field!(std___cpp2rust_callable_Add__int__int_, __base),
                );
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_Add__int__int_>() {
                    return Some(Box::new(__p.clone()));
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_int__int_>() {
                    return Some(Box::new(
                        (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                    ));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable_Add__int__int_>(
                    offset_of_field!(std___cpp2rust_callable_Add__int__int_, __base),
                );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable_Add__int__int_>(
                    offset_of_field!(std___cpp2rust_callable_Add__int__int_, __base),
                );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this, __a0| {
                std___cpp2rust_callable_Add__int__int_::call(
                    LvalueRef::bind(
                        (__this.as_pointer())
                            .derived_ptr::<std___cpp2rust_callable_Add__int__int_>(
                                offset_of_field!(std___cpp2rust_callable_Add__int__int_, __base),
                            ),
                    ),
                    __a0,
                )
            },
            clone: |__this| {
                std___cpp2rust_callable_Add__int__int_::clone(LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<std___cpp2rust_callable_Add__int__int_>(
                        offset_of_field!(std___cpp2rust_callable_Add__int__int_, __base),
                    ),
                ))
            },
            type_: |__this| {
                std___cpp2rust_callable_Add__int__int_::type_(LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<std___cpp2rust_callable_Add__int__int_>(
                        offset_of_field!(std___cpp2rust_callable_Add__int__int_, __base),
                    ),
                ))
            },
        };
    pub fn call_virtual(this: LvalueRef<std___cpp2rust_callable_Add__int__int_>, __a0: i32) -> i32 {
        std___cpp2rust_callable_base_int__int_::call_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_Add__int__int_>>,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        std___cpp2rust_callable_base_int__int_::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_Add__int__int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int__int_::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___cpp2rust_callable_base_int__int_> for std___cpp2rust_callable_Add__int__int_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_callable_Add__int__int_>,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_callable_Add__int__int_> for std___cpp2rust_callable_base_int__int_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_callable_base_int__int_>,
    ) -> Ptr<std___cpp2rust_callable_Add__int__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_callable_Add__int__int_>(offset_of_field!(
                std___cpp2rust_callable_Add__int__int_,
                __base
            ))
        })
    }
}
impl Polymorphic for std___cpp2rust_callable_Add__int__int_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___cpp2rust_callable_Add__int__int_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_callable_Add__int__int_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_callable_Add__int__int_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_Add__int__int_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_Add__int__int_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_Add__int__int_ {
    pub fn constructor_1(this: Ptr<Self>, f: LvalueRef<Const<Add>>) {
        let f = f.const_cast();
        std___cpp2rust_callable_base_int__int_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_Add__int__int_::__VTABLE_0,
        ));
        field!(this, f_).write(f.read());
    }
    pub fn constructor_2(this: Ptr<Self>, f: RvalueRef<Add>) {
        let f = f.as_pointer();
        std___cpp2rust_callable_base_int__int_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_Add__int__int_::__VTABLE_0,
        ));
        field!(this, f_).write((*f.upgrade().deref()));
    }
    pub fn call(this: LvalueRef<Self>, mut args: i32) -> i32 {
        let this = this.as_pointer();
        {
            return ({ Add::operator_call(LvalueRef::bind(field_ptr!(this, f_)), args) });
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        let this = this.const_cast();
        return ({
            let __p = Ptr::alloc(
                <std___cpp2rust_callable_Add__int__int_ as ZeroInitialization>::zero_init(),
            );
            std___cpp2rust_callable_Add__int__int_::constructor_1(
                __p.clone(),
                LvalueRef::bind(field_ptr!(this, f_)),
            );
            __p
        })
        .map_non_null(|__p| field_ptr!(__p, __base));
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({ type_info_of_0(Ptr::<i8>::from_string_literal(b"3Add")) }).const_cast(),
        );
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_callable_Add__int__int_>>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_callable_base_int__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_Add__int__int_::__VTABLE_0,
        ));
        field!(this, f_).write(_a0.with(|__s| __s.f_));
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_callable_Add__int__int_>) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_callable_base_int__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_Add__int__int_::__VTABLE_0,
        ));
        field!(this, f_).write({ (*_a0.upgrade().deref()).f_ });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(16)]
pub struct std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_callable_base_int__int_,
    #[offset(8)]
    #[byte_size(1)]
    f_: FnPtr<fn(i32) -> i32>,
}
impl std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__int__VTable =
        std___cpp2rust_callable_base_int__int__VTable {
            __type: TypeInfo::of::<
                std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_,
            >(c"St19__cpp2rust_callableIZ4mainE3$_0iJiEE"),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_, __base));
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<
                        std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_,
                    >()
                {
                    return Some(Box::new(__p.clone()));
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_int__int_>() {
                    return Some(Box::new(
                        (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                    ));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_, __base));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_, __base));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this, __a0| {
                std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_::call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_, __base))), __a0,)
            },
            clone: |__this| {
                std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_, __base))), )
            },
            type_: |__this| {
                std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_, __base))), )
            },
        };
    pub fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_>,
        __a0: i32,
    ) -> i32 {
        std___cpp2rust_callable_base_int__int_::call_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn clone_virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_>,
        >,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        std___cpp2rust_callable_base_int__int_::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_>,
        >,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int__int_::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___cpp2rust_callable_base_int__int_>
    for std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_>,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_>
    for std___cpp2rust_callable_base_int__int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_callable_base_int__int_>,
    ) -> Ptr<std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_, __base)))
    }
}
impl Polymorphic for std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_>,
    ) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_ {
    fn delete_virtual(
        __p: Ptr<std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_>,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_ {
    fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_ {
    pub fn constructor_1(this: Ptr<Self>, f: LvalueRef<Const<FnPtr<fn(i32) -> i32>>>) {
        let f = f.const_cast();
        std___cpp2rust_callable_base_int__int_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_::__VTABLE_0,
        ));
        field!(this, f_).write((*f.upgrade().deref()).copy_from());
    }
    pub fn constructor_2(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = f.as_pointer();
        std___cpp2rust_callable_base_int__int_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_::__VTABLE_0,
        ));
        field!(this, f_).write((*f.upgrade().deref()).move_from());
    }
    pub fn call(this: LvalueRef<Self>, mut args: i32) -> i32 {
        let this = this.as_pointer();
        {
            return ({ ({ ((*this.upgrade().deref()).f_).clone() }).call(args) });
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        let this = this.const_cast();
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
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
            Const<std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_callable_base_int__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_::__VTABLE_0,
        ));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.copy_from());
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_callable_base_int__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_std_function_cpp_28_42___int__int_::__VTABLE_0,
        ));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.move_from());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(16)]
pub struct std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_,
    #[offset(8)]
    #[byte_size(8)]
    f_: FnPtr<fn(LvalueRef<Const<Vec<i8>>>)>,
}
impl std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_ { const __VTABLE_0: std___cpp2rust_callable_base_void__const_std_basic_string_char__ref__VTable = std___cpp2rust_callable_base_void__const_std_basic_string_char__ref__VTable {__type: TypeInfo::of::<std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_>(c"St19__cpp2rust_callableIZ4mainE3$_0vJRKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_>(offset_of_field!(std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_>(offset_of_field!(std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_>(offset_of_field!(std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, __a0,|  { std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_::call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_>(offset_of_field!(std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_, __base))), __a0,) },clone: |__this, |  { std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_>(offset_of_field!(std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_, __base))), ) },type_: |__this, |  { std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_>(offset_of_field!(std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_, __base))), ) },}; pub  fn call_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_>, __a0: LvalueRef<Const<Vec<i8> >>,) { std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_::call_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))), __a0,) } pub  fn clone_virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_>>, )  -> Ptr< std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_ > { std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_::clone_virtual(LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))), ) } pub  fn type__virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_>>, )  -> LvalueRef<Const<std_type_info >> { std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_::type__virtual(LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))), ) } }
impl Upcast<std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_> for std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_ {  fn upcast(__p: Ptr< std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_ > ) -> Ptr< std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_> for std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_ {  fn downcast(__p: Ptr< std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_ > ) -> Ptr< std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_>(offset_of_field!(std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_, __base))) } }
impl Polymorphic for std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_ {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_ > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_ {  fn delete_virtual(__p: Ptr< std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_ {  fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_ { pub  fn constructor_1(this: Ptr<Self>, f: LvalueRef<Const<FnPtr<fn(LvalueRef<Const<Vec<i8> >>,)> >>, ) { let f = f.const_cast(); std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_::constructor_1(field_ptr!(this, __base)) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_::__VTABLE_0)); field!(this, f_).write((*f.upgrade().deref()) .copy_from() ); } pub  fn constructor_2(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(LvalueRef<Const<Vec<i8> >>,)> >, ) { let f = f.as_pointer(); std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_::constructor_1(field_ptr!(this, __base)) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_::__VTABLE_0)); field!(this, f_).write((*f.upgrade().deref()) .move_from() ); } pub fn call ( this: LvalueRef<Self> , args: LvalueRef<Const<Vec<i8> >>, ) { let this = this.as_pointer(); let args = args.const_cast(); { ( { ({ ((*this .upgrade().deref()) . f_ ).clone() }) .call ( LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
return ;
;
} } pub fn clone ( this: LvalueRef<Const<Self>> , ) -> Ptr< std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_ > { let this = this.const_cast(); return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} pub fn type_ ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_type_info >> { let this = this.const_cast(); return LvalueRef ::bind ( (( { type_info_of_0 ( Ptr::<i8 >::from_string_literal(b"Z4mainE3$_0" ) , ) } ) ).const_cast() ) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_::__VTABLE_0)); field!(this, f_).write((*_a0.upgrade().deref()) . f_ .copy_from() ); } pub  fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_callable_base_void__const_std_basic_string_char__ref_::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_std_function_cpp_35_10___void__const_std_basic_string_char__ref_::__VTABLE_0)); field!(this, f_).write((*_a0.upgrade().deref()) . f_ .move_from() ); } }
pub fn operator_eq_1(
    f: LvalueRef<Const<std_function_void__const_std_basic_string_char__ref__>>,
    mut _a1: AnyPtr,
) -> bool {
    let f = f.const_cast();
    return !({
        std_function_void__const_std_basic_string_char__ref__::to_bool(LvalueRef::bind((f).clone()))
    });
}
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
pub fn ap_2(f: LvalueRef<Const<std_function_int__int__>>, mut x: i32) -> i32 {
    let f = f.const_cast();
    return ({ std_function_int__int__::operator_call(LvalueRef::bind((f).clone()), x) });
}
pub fn twice_3(mut x: i32) -> i32 {
    return (2 * x);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Add {
    #[offset(0)]
    pub k: i32,
}
impl Add {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut x: i32) -> i32 {
        let this = this.const_cast();
        return (x + this.with(|__s| __s.k));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct Btn {
    #[offset(0)]
    #[byte_size(8)]
    pub cb: std_function_void__const_std_basic_string_char__ref__,
}
impl Btn {
    pub fn press(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if ({
            std_function_void__const_std_basic_string_char__ref__::to_bool(LvalueRef::bind(
                field_ptr!(this, cb),
            ))
        }) {
            {
                temporary!(__tmp_1: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    temporary!(
                        __tmp_1 = Rc::new(RefCell::new({
                            let mut __bytes =
                                (Ptr::<i8>::from_string_literal(b"pressed")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    );
                    std_function_void__const_std_basic_string_char__ref__::operator_call(
                        LvalueRef::bind(field_ptr!(this, cb)),
                        LvalueRef::bind(__tmp_1.as_pointer()),
                    )
                })
            };
        }
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Btn>>) {
        let _a0 = _a0.const_cast();
        std_function_void__const_std_basic_string_char__ref__::constructor_3(
            field_ptr!(this, cb),
            LvalueRef::bind(field_ptr!(_a0, cb)),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Btn>) {
        let _a0 = _a0.as_pointer();
        std_function_void__const_std_basic_string_char__ref__::constructor_4(
            field_ptr!(this, cb),
            RvalueRef::bind(field_ptr!(_a0, cb)),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Btn {
    fn default() -> Self {
        {
            Btn {
                cb: <std_function_void__const_std_basic_string_char__ref__>::default(),
            }
        }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let k: Value<i32> = Rc::new(RefCell::new(3));
    let add: Value<FnPtr<fn(i32) -> i32>> = Rc::new(RefCell::new(lambda!(
        {
            let k: Value<i32> = Rc::new(RefCell::new((*k.borrow())));
        },
        |mut x: i32| -> i32 {
            return (x + (*k.borrow()));
        }
    )));
    {
        temporary!(__tmp_2: Value<std_function_int__int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            ({
                temporary!(
                    __tmp_2,
                    std_function_int__int__::constructor_5_1(
                        __tmp_2.as_pointer(),
                        LvalueRef::bind(add.as_pointer())
                    )
                );
                ap_2(LvalueRef::bind(__tmp_2.as_pointer()), 9)
            })
        )
    };
    object!(fact, (std_function_int__int__), |__object| {
        temporary!(__tmp_3: Value<FnPtr<fn(i32 ,) -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_function_int__int__::constructor_5_2(
            __object.clone(),
            RvalueRef::bind(temporary!(
                __tmp_3 = Rc::new(RefCell::new(lambda!(
                    {
                        let fact: Ptr<std_function_int__int__> = fact.as_pointer();
                    },
                    |mut n: i32| -> i32 {
                        return if (n < 2) {
                            1
                        } else {
                            (n * ({
                                std_function_int__int__::operator_call(
                                    LvalueRef::bind((fact).clone()),
                                    (n - 1),
                                )
                            }))
                        };
                    }
                )))
            )),
        )
    });
    printf!(
        b"%d\n",
        ({ std_function_int__int__::operator_call(LvalueRef::bind(fact.as_pointer()), 6,) })
    );
    object!(mut v, (CxxVector<std_function_int__int__>), |v| {
        temporary!(__tmp_5: Value<Add > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_6: Value<FnPtr<fn(i32 ,) -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_4: Value<Box<[ std_function_int__int__ ]> > = Rc::new(RefCell::new((0..4).map(|_| ZeroInitialization::zero_init()).collect())));
        CxxVector::construct(
            (v),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (temporary!(__tmp_4, {
                    std_function_int__int__::constructor_5_1(
                        __tmp_4.as_pointer().decay().offset(0),
                        LvalueRef::bind(add.as_pointer()),
                    );
                    std_function_int__int__::constructor_5_3(
                        __tmp_4.as_pointer().decay().offset(1),
                        FnPtr::<fn(i32) -> i32>::new(twice_3),
                    );
                    std_function_int__int__::constructor_5_4(
                        __tmp_4.as_pointer().decay().offset(2),
                        RvalueRef::bind(temporary!(__tmp_5 = Rc::new(RefCell::new(Add { k: 5 })))),
                    );
                    std_function_int__int__::constructor_5_5(
                        __tmp_4.as_pointer().decay().offset(3),
                        RvalueRef::bind(temporary!(
                            __tmp_6 = Rc::new(RefCell::new(FnPtr::<fn(i32) -> i32>::new(
                                |mut x: i32| -> i32 {
                                    {
                                        return -x;
                                    }
                                }
                            )))
                        )),
                    );
                })
                .decay()),
                4,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    {
        let __begin1: Value<RandomAccessIterator<std_function_int__int__>> =
            Rc::new(RefCell::new((v).begin()));
        let __end1: Value<RandomAccessIterator<std_function_int__int__>> =
            Rc::new(RefCell::new((v).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let f: Ptr<std_function_int__int__> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            printf!(
                b"%d ",
                ({ std_function_int__int__::operator_call(LvalueRef::bind((f).clone()), 2,) })
            );
        }
    }
    printf!(b"\n");
    let b: Value<Btn> = Rc::new(RefCell::new(<Btn>::default()));
    let _dtor_b = DestroyGuard::new(&b);
    ({ Btn::press(LvalueRef::bind(b.as_pointer())) });
    let n: Value<i32> = Rc::new(RefCell::new(0));
    {
        temporary!(__tmp_7: Value<FnPtr<fn(LvalueRef<Const<Vec<i8> >>,)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_7 = Rc::new(RefCell::new(lambda!(
                    {
                        let n: Ptr<i32> = n.as_pointer();
                    },
                    |s: LvalueRef<Const<Vec<i8>>>| {
                        let s = s.const_cast();
                        {
                            let __rhs = { (((*s.upgrade().deref()).len() - 1) as i32) };
                            n.with_mut(|__v| *__v = *__v + __rhs)
                        };
                        printf!(b"%s\n", (s.decay()));
                    }
                )))
            );
            std_function_void__const_std_basic_string_char__ref__ :: operator_assign_10_class__lambda_at_std_function_cpp_35_10__0 ( LvalueRef::bind(field_ptr!(b .as_pointer() , cb) ) , RvalueRef ::bind ( __tmp_7.as_pointer() ) , )
        })
    };
    ({ Btn::press(LvalueRef::bind(b.as_pointer())) });
    object!(c, Btn::constructor_2(LvalueRef::bind(b.as_pointer())));
    ({ Btn::press(LvalueRef::bind(c.as_pointer())) });
    std_function_void__const_std_basic_string_char__ref__::operator_assign_9(
        LvalueRef::bind(field_ptr!(b.as_pointer(), cb)),
        Ptr::<()>::null().to_any(),
    );
    ({ Btn::press(LvalueRef::bind(b.as_pointer())) });
    printf!(
        b"%d %d\n",
        { (*n.borrow()) },
        (({
            operator_eq_1(
                LvalueRef::bind(field_ptr!(b.as_pointer(), cb)),
                Ptr::<()>::null().to_any(),
            )
        }) as i32)
    );
    object!(mut a, (CxxVector<i32>), |a| CxxVector::construct(
        (a),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([3, 1, 2,])))).decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_8: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_8 = Rc::new(RefCell::new((a).begin())));
            temporary!(__tmp_9 = Rc::new(RefCell::new((a).end())));
            sort_4(
                ParameterObject::bind(__tmp_8.as_pointer()),
                ParameterObject::bind(__tmp_9.as_pointer()),
                <std_greater_int_>::default(),
            )
        })
    };
    printf!(
        b"%d%d%d\n",
        ((a).element((0_usize)).read()),
        ((a).element((1_usize)).read()),
        ((a).element((2_usize)).read())
    );
    {
        temporary!(__tmp_10: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_10 = Rc::new(RefCell::new((a).begin())));
            temporary!(__tmp_11 = Rc::new(RefCell::new((a).end())));
            sort_5(
                ParameterObject::bind(__tmp_10.as_pointer()),
                ParameterObject::bind(__tmp_11.as_pointer()),
                <std_less_void_>::default(),
            )
        })
    };
    {
        temporary!(__tmp_12: Value<std_plus_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_13: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_14: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d%d%d %d\n",
            ((a).element((0_usize)).read()),
            ((a).element((1_usize)).read()),
            ((a).element((2_usize)).read()),
            ({
                temporary!(__tmp_13 = Rc::new(RefCell::new(2)));
                temporary!(__tmp_14 = Rc::new(RefCell::new(3)));
                std_plus_int_::operator_call(
                    LvalueRef::bind(temporary!(
                        __tmp_12 = Rc::new(RefCell::new(<std_plus_int_>::default()))
                    )),
                    LvalueRef::bind(__tmp_13.as_pointer()),
                    LvalueRef::bind(__tmp_14.as_pointer()),
                )
            })
        )
    };
    return 0;
}
pub fn sort_4(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut comp: std_greater_int_,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_15: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_16: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        stable_sort(
            (temporary!(
                __tmp_15,
                Constructor::construct(
                    (__tmp_15.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_16,
                Constructor::construct(
                    (__tmp_16.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            ((Rc::new(RefCell::new(comp))).as_pointer()).bind_parameter_object(),
        )
    };
}
pub fn sort_5(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut comp: std_less_void_,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_17: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_18: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        stable_sort(
            (temporary!(
                __tmp_17,
                Constructor::construct(
                    (__tmp_17.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_18,
                Constructor::construct(
                    (__tmp_18.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            ((Rc::new(RefCell::new(comp))).as_pointer()).bind_parameter_object(),
        )
    };
}
pub fn type_info_of_0(mut name: Ptr<i8>) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: Ptr<Node_6> = (*first_7.with(Value::clone).borrow()).clone();
        'loop_: while !((node).is_null()) {
            'for_body: {
                if ({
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
                } == 0)
                {
                    return LvalueRef::bind(field_ptr!(node, info));
                }
            }
            node = node.with(|__s| __s.next.clone());
        }
    }
    let __rhs = {
        let __p = Ptr::alloc(<Node_6 as ZeroInitialization>::zero_init());
        {
            std_type_info::constructor_1(field_ptr!(__p.clone(), info), (name).clone());
            (field_ptr!(__p.clone(), next)).write((*first_7.with(Value::clone).borrow()).clone());
        };
        __p
    };
    first_7.with(|rc| *rc.borrow_mut() = __rhs);
    return LvalueRef::bind(field_ptr!((*first_7.with(Value::clone).borrow()), info));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Node_6 {
    #[offset(0)]
    #[byte_size(8)]
    pub info: std_type_info,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<Node_6>,
}
libcc2rs::shared_static!(
    static first_7: Value<Ptr<Node_6>> = Rc::new(RefCell::new(Ptr::<Node_6>::null()));
);
impl Invocable<(LvalueRef<i32>, LvalueRef<i32>)> for std_greater_int_ {
    type InvocableResult = bool;
    fn invoke(f: LvalueRef<Self>, __args: (LvalueRef<i32>, LvalueRef<i32>)) -> bool {
        let (args_1, args_2) = __args;
        let f = f.as_pointer();
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        ({
            Self::operator_call(
                LvalueRef::bind((f).clone()),
                LvalueRef::bind((args_1).clone()),
                LvalueRef::bind((args_2).clone()),
            )
        })
    }
}
impl Invocable<(LvalueRef<i32>, LvalueRef<i32>)> for std_less_void_ {
    type InvocableResult = bool;
    fn invoke(f: LvalueRef<Self>, __args: (LvalueRef<i32>, LvalueRef<i32>)) -> bool {
        let (args_1, args_2) = __args;
        let f = f.as_pointer();
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        ({
            Self::operator_call_1_int_ref_int_ref(
                LvalueRef::bind((f).clone()),
                LvalueRef::bind((args_1).clone()),
                LvalueRef::bind((args_2).clone()),
            )
        })
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_function_int__int__ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        std_function_int__int__::constructor_3(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_function_int__int__ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_function_int__int__::constructor_4(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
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
pub fn __cpp2rust_init_globals() {}
