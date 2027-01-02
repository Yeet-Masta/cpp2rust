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
            None
        },
        __delete: |__this| {
            let __p =
                (__this).derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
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
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_alloc>) {
        let _a0 = _a0.as_pointer();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct std_bad_array_new_length {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_bad_alloc,
}
impl std_bad_array_new_length {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_array_new_length>(c"St20bad_array_new_length"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base))
                .derived_ptr::<std_bad_array_new_length>(offset_of_field!(
                    std_bad_array_new_length,
                    __base
                ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_array_new_length>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_alloc>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base))
                .derived_ptr::<std_bad_array_new_length>(offset_of_field!(
                    std_bad_array_new_length,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base))
                .derived_ptr::<std_bad_array_new_length>(offset_of_field!(
                    std_bad_array_new_length,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_bad_array_new_length::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base))
                    .derived_ptr::<std_bad_array_new_length>(offset_of_field!(
                        std_bad_array_new_length,
                        __base
                    )),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_bad_array_new_length>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
        ))
    }
}
impl std_bad_array_new_length {
    fn delete_virtual(__p: Ptr<std_bad_array_new_length>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_array_new_length {
    fn destroy_virtual(this: LvalueRef<std_bad_array_new_length>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_bad_array_new_length {
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"std::bad_array_new_length");
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_bad_alloc::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_bad_array_new_length::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_bad_array_new_length>>) {
        let _a0 = _a0.const_cast();
        std_bad_alloc::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_bad_array_new_length::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_array_new_length>) {
        let _a0 = _a0.as_pointer();
        std_bad_alloc::constructor_3(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_bad_array_new_length::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_in_place_index_t_0_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_in_place_index_t_1_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_in_place_index_t_3_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_in_place_index_t_2_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_in_place_index_t_4_ {}
thread_local!(
    pub static in_place_index_0: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
thread_local!(
    pub static in_place_index_1: Value<std_in_place_index_t_1_> =
        Rc::new(RefCell::new(<std_in_place_index_t_1_>::default()));
);
thread_local!(
    pub static in_place_index_2: Value<std_in_place_index_t_3_> =
        Rc::new(RefCell::new(<std_in_place_index_t_3_>::default()));
);
thread_local!(
    pub static in_place_index_3: Value<std_in_place_index_t_2_> =
        Rc::new(RefCell::new(<std_in_place_index_t_2_>::default()));
);
thread_local!(
    pub static in_place_index_4: Value<std_in_place_index_t_4_> =
        Rc::new(RefCell::new(<std_in_place_index_t_4_>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_int_ {}
impl std_default_delete_int_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<i32>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(::std::mem::size_of::<i32>() > 0_usize, "sizeof(T) > 0");;
        p.delete();
    }
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<i32>,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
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
pub struct std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<i32>,
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<i32>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_int_> =
            Rc::new(RefCell::new(<std_default_delete_int_>::default()));
        std_default_delete_int_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
    pub fn __reset(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        let mut old: Ptr<i32> = field!(this, pointer_).cloned();
        field!(this, pointer_).write((p).clone());
        if !((old).is_null()) {
            {
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(this.clone()),
                    (old).clone(),
                )
            };
        }
    }
    pub fn __assign_8_int_ptr_struct_std_default_delete_int__1(
        this: LvalueRef<Self>,
        mut p: Ptr<i32>,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
    ) {
        let this = this.as_pointer();
        let _a1 = _a1.as_pointer();
        {
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__reset(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        };
    }
}
impl Default for std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    fn default() -> Self {
        {
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
                pointer_: Ptr::<i32>::null(),
            }
        }
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn construct_1(this: Ptr<Self>) {
        field!(this, data_)
            .write(<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>::default());
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn constructor_3_2(this: Ptr<Self>, mut p: Ptr<i32>) {
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_int__std_default_delete_int__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_int_ptr__std_default_delete_int___true_,
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_4_1(
            field_ptr!(this, data_),
            {
                std_unique_ptr_int__std_default_delete_int__::release(LvalueRef::bind(
                    (other).clone(),
                ))
            },
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(field!(this, data_), pointer_).cloned());
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((field!(field!(this, data_), pointer_).cloned()).is_null());
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        let mut p: Ptr<i32> = field!(field!(this, data_), pointer_).cloned();
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_int__std_default_delete_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    field!(field!(this, data_), pointer_).cloned(),
                )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
    }
}
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__assign_8_int_ptr_struct_std_default_delete_int__1 ( LvalueRef::bind(field_ptr!(this , data_) ) ,   { std_unique_ptr_int__std_default_delete_int__::release ( LvalueRef::bind((other ).clone()) , ) }   , LvalueRef ::bind ( field_ptr!(other , data_) ) , )
        };
        return LvalueRef::bind((this).clone());
    }
}
pub fn operator_eq_5(
    p: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
    mut _a1: AnyPtr,
) -> bool {
    let p = p.const_cast();
    return !({
        std_unique_ptr_int__std_default_delete_int__::to_bool(LvalueRef::bind((p).clone()))
    });
}
pub fn make_unique_6(
    __return: Ptr<std_unique_ptr_int__std_default_delete_int__>,
    args: RvalueRef<i32>,
) {
    let args = args.as_pointer();
    std_unique_ptr_int__std_default_delete_int__::constructor_3_2(
        __return.clone(),
        Ptr::alloc(args.read()),
    );
    return;
}
pub fn __invoke_7(f: RvalueRef<FnPtr<Generic>>, args: LvalueRef<Const<i32>>) {
    let f = f.as_pointer();
    let args = args.const_cast();
    {
        {
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(LvalueRef<Const<i32>>)>(0)
                .call(LvalueRef::bind((args).clone()))
        };
        return;
    }
}
pub fn __invoke_8(f: RvalueRef<FnPtr<Generic>>, args: LvalueRef<Const<f64>>) {
    let f = f.as_pointer();
    let args = args.const_cast();
    {
        {
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(LvalueRef<Const<f64>>)>(1)
                .call(LvalueRef::bind((args).clone()))
        };
        return;
    }
}
pub fn __invoke_9(f: RvalueRef<FnPtr<Generic>>, args: LvalueRef<Const<Vec<i8>>>) {
    let f = f.as_pointer();
    let args = args.const_cast();
    {
        {
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(LvalueRef<Const<Vec<i8>>>)>(2)
                .call(LvalueRef::bind((args).clone()))
        };
        return;
    }
}
pub fn __invoke_10(f: RvalueRef<FnPtr<Generic>>, args: LvalueRef<Const<B>>) {
    let f = f.as_pointer();
    let args = args.const_cast();
    {
        {
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(LvalueRef<Const<B>>)>(3)
                .call(LvalueRef::bind((args).clone()))
        };
        return;
    }
}
pub fn __invoke_11(f: RvalueRef<FnPtr<Generic>>, args: LvalueRef<Const<A>>) {
    let f = f.as_pointer();
    let args = args.const_cast();
    {
        {
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(LvalueRef<Const<A>>)>(4)
                .call(LvalueRef::bind((args).clone()))
        };
        return;
    }
}
pub fn __cpp2rust_construct_12(object: LvalueRef<A>, args: RvalueRef<A>) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        let __p = (((object).clone()).to_any()).reinterpret_cast::<A>();
        A::constructor_3(__p.clone(), RvalueRef::bind((args).clone()));
        __p
    };
}
pub fn __cpp2rust_construct_13(object: LvalueRef<i32>, args: LvalueRef<Const<i32>>) {
    let object = object.as_pointer();
    let args = args.const_cast();
    {
        let __p = (((object).clone()).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn __cpp2rust_construct_14(object: LvalueRef<A>, args: LvalueRef<Const<A>>) {
    let object = object.as_pointer();
    let args = args.const_cast();
    {
        let __p = (((object).clone()).to_any()).reinterpret_cast::<A>();
        (__p.clone()).write({ (*args.upgrade().deref()).clone() });
        __p
    };
}
pub fn __cpp2rust_construct_15(object: LvalueRef<B>, args: LvalueRef<Const<B>>) {
    let object = object.as_pointer();
    let args = args.const_cast();
    {
        let __p = (((object).clone()).to_any()).reinterpret_cast::<B>();
        (__p.clone()).write({ (*args.upgrade().deref()).clone() });
        __p
    };
}
pub fn __cpp2rust_construct_16(object: LvalueRef<Vec<i8>>, args: LvalueRef<Const<Vec<i8>>>) {
    let object = object.as_pointer();
    let args = args.const_cast();
    {
        let __p = (((object).clone()).to_any()).reinterpret_cast::<Vec<i8>>();
        (__p.clone()).write({ (*args.upgrade().deref()).clone() });
        __p
    };
}
pub fn __cpp2rust_construct_17(object: LvalueRef<f64>, args: LvalueRef<Const<f64>>) {
    let object = object.as_pointer();
    let args = args.const_cast();
    {
        let __p = (((object).clone()).to_any()).reinterpret_cast::<f64>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn __cpp2rust_construct_18(object: LvalueRef<B>, args: RvalueRef<B>) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        let __p = (((object).clone()).to_any()).reinterpret_cast::<B>();
        B::constructor_3(__p.clone(), RvalueRef::bind((args).clone()));
        __p
    };
}
pub fn __cpp2rust_construct_19(object: LvalueRef<Vec<i8>>, args: RvalueRef<Vec<i8>>) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        let __p = (((object).clone()).to_any()).reinterpret_cast::<Vec<i8>>();
        (__p.clone()).write(args.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        __p
    };
}
pub fn __cpp2rust_construct_20(object: LvalueRef<f64>, args: RvalueRef<f64>) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        let __p = (((object).clone()).to_any()).reinterpret_cast::<f64>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn __cpp2rust_construct_21(object: LvalueRef<i32>, args: RvalueRef<i32>) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        let __p = (((object).clone()).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn __cpp2rust_construct_22(object: LvalueRef<T>, args: RvalueRef<i32>) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        let __p = (((object).clone()).to_any()).reinterpret_cast::<T>();
        T::constructor_1(__p.clone(), args.read());
        __p
    };
}
pub fn __cpp2rust_construct_23(
    object: LvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    args: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        let __p = (((object).clone()).to_any())
            .reinterpret_cast::<std_unique_ptr_int__std_default_delete_int__>();
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            __p.clone(),
            RvalueRef::bind((args).clone()),
        );
        __p
    };
}
pub fn __cpp2rust_construct_24(object: LvalueRef<std_monostate>, args: RvalueRef<std_monostate>) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        let __p = (((object).clone()).to_any()).reinterpret_cast::<std_monostate>();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn __cpp2rust_construct_25(object: LvalueRef<T>, args: RvalueRef<T>) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        let __p = (((object).clone()).to_any()).reinterpret_cast::<T>();
        T::constructor_2(__p.clone(), LvalueRef::bind((args).clone()));
        __p
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct std_bad_variant_access {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
}
impl std_bad_variant_access {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_variant_access>(c"St18bad_variant_access"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std_bad_variant_access>(offset_of_field!(
                std_bad_variant_access,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_variant_access>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std_bad_variant_access>(offset_of_field!(
                std_bad_variant_access,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std_bad_variant_access>(offset_of_field!(
                std_bad_variant_access,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_bad_variant_access::what(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<std_bad_variant_access>(offset_of_field!(
                    std_bad_variant_access,
                    __base
                )),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_bad_variant_access>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std_bad_variant_access {
    fn delete_virtual(__p: Ptr<std_bad_variant_access>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_variant_access {
    fn destroy_virtual(this: LvalueRef<std_bad_variant_access>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_bad_variant_access {
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"std::get: wrong index for variant");
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_bad_variant_access>>) {
        let _a0 = _a0.const_cast();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_variant_access::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_variant_access>) {
        let _a0 = _a0.as_pointer();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_variant_access::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_variant_access::__VTABLE_0));
    }
}
thread_local!(
    pub static variant_npos_26: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_monostate {}
impl std_variant_int__A__B__std_basic_string_char___double_ {
    pub fn construct_1(this: Ptr<Self>) {
        std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_::constructor_2_1(field_ptr!(this, __base), in_place_index_0 .with(|rc| *rc.borrow()) ) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
impl std_variant_int__A__B__std_basic_string_char___double_ {
    pub fn constructor_4_2(this: Ptr<Self>, value: RvalueRef<A>) {
        let value = value.as_pointer();
        std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_::constructor_2_2(field_ptr!(this, __base), in_place_index_1 .with(|rc| *rc.borrow()) , RvalueRef::bind((value ).clone() )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
impl std_variant_int__A__B__std_basic_string_char___double_ {
    pub fn constructor_4_3(this: Ptr<Self>, value: RvalueRef<B>) {
        let value = value.as_pointer();
        std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_::constructor_2_3(field_ptr!(this, __base), in_place_index_3 .with(|rc| *rc.borrow()) , RvalueRef::bind((value ).clone() )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
impl std_variant_int__A__B__std_basic_string_char___double_ {
    pub fn constructor_4_4(this: Ptr<Self>, value: RvalueRef<f64>) {
        let value = value.as_pointer();
        std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_::constructor_2_4(field_ptr!(this, __base), in_place_index_4 .with(|rc| *rc.borrow()) , RvalueRef::bind((value ).clone() )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
impl std_variant_int__A__B__std_basic_string_char___double_ {
    pub fn constructor_4_5(this: Ptr<Self>, value: RvalueRef<i32>) {
        let value = value.as_pointer();
        std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_::constructor_2_5(field_ptr!(this, __base), in_place_index_0 .with(|rc| *rc.borrow()) , RvalueRef::bind((value ).clone() )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
impl std_variant_int__A__B__std_basic_string_char___double_ {
    pub fn constructor_4_6(this: Ptr<Self>, value: RvalueRef<Vec<i8>>) {
        let value = value.as_pointer();
        std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_::constructor_2_6(field_ptr!(this, __base), in_place_index_2 .with(|rc| *rc.borrow()) , RvalueRef::bind((value ).clone() )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
thread_local!(
    static __trivial_28: Value<bool> = Rc::new(RefCell::new(
        (true) && ((false) && ((false) && ((false) && (true)))),
    ));
);
thread_local!(
    static __copies_34: Value<bool> = Rc::new(RefCell::new(
        (true) && ((true) && ((true) && ((true) && (true)))),
    ));
);
thread_local!(
    static __moves_40: Value<bool> = Rc::new(RefCell::new(
        (true) && ((true) && ((true) && ((true) && (true)))),
    ));
);
thread_local!(
    static __copy_assigns_46: Value<bool> = Rc::new(RefCell::new(
        (true) && ((true) && ((true) && ((true) && ((true) && (true))))),
    ));
);
thread_local!(
    static __move_assigns_52: Value<bool> = Rc::new(RefCell::new(
        (true) && ((true) && ((true) && ((true) && ((true) && (true))))),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(64)]
pub struct std_variant_int__A__B__std_basic_string_char___double_ {
    #[offset(0)]
    #[byte_size(64)]
    pub __base: std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_,
}
impl std_variant_int__A__B__std_basic_string_char___double_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) {
        let other = other.const_cast();
        std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_::constructor_1(field_ptr!(this, __base)) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        {
            std_variant_int__A__B__std_basic_string_char___double_::__copy_20_0(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        other: RvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let other = other.as_pointer();
        std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_::constructor_1(field_ptr!(this, __base)) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        {
            std_variant_int__A__B__std_basic_string_char___double_::__move_21_0(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        };
    }
    pub fn valueless_by_exception(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(field!(this, __base), __index).read() as i32)
            == (((18446744073709551615 as usize) as u8) as i32);
    }
    pub fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if {
            std_variant_int__A__B__std_basic_string_char___double_::valueless_by_exception(
                LvalueRef::bind(this.clone()),
            )
        } {
            18446744073709551615 as usize
        } else {
            field!(field!(this, __base), __index).read() as usize
        };
    }
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let other = other.as_pointer();
        if { field!(field!(this, __base), __index).read() as i32 } == {
            ({ (*other.upgrade().deref()).__base.__index } as i32)
        } {
            {
                std_variant_int__A__B__std_basic_string_char___double_::__swap_25_0(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((other).clone()),
                )
            };
        } else {
            object!(
                moved,
                std_variant_int__A__B__std_basic_string_char___double_::constructor_3(
                    RvalueRef::bind((other).clone())
                )
            );
            {
                std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_::__reset ( LvalueRef::bind(field_ptr!(other , __base) ) , )
            };
            {
                std_variant_int__A__B__std_basic_string_char___double_::__move_21_0(
                    LvalueRef::bind((other).clone()),
                    LvalueRef::bind((this).clone()),
                )
            };
            {
                std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_::__reset ( LvalueRef::bind(field_ptr!(this , __base) ) , )
            };
            {
                std_variant_int__A__B__std_basic_string_char___double_::__move_21_0(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(moved.as_pointer()),
                )
            };
        }
    }
    pub fn operator_assign_11_struct_A_0_1_0(
        this: LvalueRef<Self>,
        value: RvalueRef<A>,
    ) -> LvalueRef<std_variant_int__A__B__std_basic_string_char___double_> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let value = value.as_pointer();
        if (field!(field!(this, __base), __index).read() as u64) == 1_u64 {
            assign!(
                *({
                    __cpp2rust_alternative_58(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __base),
                        __all
                    )))
                })
                .as_pointer() = RvalueRef(value)
            );
        } else {
            {
                std_variant_int__A__B__std_basic_string_char___double_::emplace_12_1_struct_A_0(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind((value).clone()),
                )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_assign_11_struct_B_0_2_0(
        this: LvalueRef<Self>,
        value: RvalueRef<B>,
    ) -> LvalueRef<std_variant_int__A__B__std_basic_string_char___double_> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let value = value.as_pointer();
        if (field!(field!(this, __base), __index).read() as u64) == 2_u64 {
            assign!(
                *({
                    __cpp2rust_alternative_59(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __base),
                        __all
                    )))
                })
                .as_pointer() = RvalueRef(value)
            );
        } else {
            {
                std_variant_int__A__B__std_basic_string_char___double_::emplace_12_2_struct_B_0(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind((value).clone()),
                )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_assign_11_const_char__ref_arr4arr_0_3_0(
        this: LvalueRef<Self>,
        value: Ptr<i8>,
    ) -> LvalueRef<std_variant_int__A__B__std_basic_string_char___double_> {
        let this = this.as_pointer();
        if (field!(field!(this, __base), __index).read() as u64) == 3_u64 {
            match (
                { (value).clone() },
                ({
                    __cpp2rust_alternative_60(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __base),
                        __all
                    )))
                })
                .as_pointer(),
            ) {
                (mut __tmp_0, __tmp_1) => {
                    let __s = (__tmp_0).to_c_bytes();
                    __tmp_1.with_mut(|__v: &mut Vec<i8>| __v.replace_chars(0, usize::MAX, &__s));
                }
            };
        } else {
            {
                temporary!(__tmp_2: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_2 = Rc::new(RefCell::new({
                            let mut __bytes = (value).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    );
                    std_variant_int__A__B__std_basic_string_char___double_::emplace_12_3_class_std_basic_string_char__0 ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( __tmp_2.as_pointer() ) , )
                }
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_assign_11_double_0_4_0(
        this: LvalueRef<Self>,
        value: RvalueRef<f64>,
    ) -> LvalueRef<std_variant_int__A__B__std_basic_string_char___double_> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let value = value.as_pointer();
        if (field!(field!(this, __base), __index).read() as u64) == 4_u64 {
            let __rhs = value.read();
            ({
                __cpp2rust_alternative_61(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __all
                )))
            })
            .as_pointer()
            .write(__rhs);
        } else {
            {
                std_variant_int__A__B__std_basic_string_char___double_::emplace_12_4_double_0(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind((value).clone()),
                )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn emplace_12_1_struct_A_0(this: LvalueRef<Self>, args: RvalueRef<A>) -> LvalueRef<A> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            {
                std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_::__reset ( LvalueRef::bind(field_ptr!(this , __base) ) , )
            };
            {
                std_variant_int__A__B__std_basic_string_char___double_::__construct_19_1_struct_A(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind((args).clone()),
                )
            };
        }
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_58(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __all
                )))
            })
            .as_pointer(),
        );
    }
    pub fn emplace_12_2_struct_B_0(this: LvalueRef<Self>, args: RvalueRef<B>) -> LvalueRef<B> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            {
                std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_::__reset ( LvalueRef::bind(field_ptr!(this , __base) ) , )
            };
            {
                std_variant_int__A__B__std_basic_string_char___double_::__construct_19_2_struct_B(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind((args).clone()),
                )
            };
        }
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_59(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __all
                )))
            })
            .as_pointer(),
        );
    }
    pub fn emplace_12_3_class_std_basic_string_char__0(
        this: LvalueRef<Self>,
        args: RvalueRef<Vec<i8>>,
    ) -> LvalueRef<Vec<i8>> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            {
                std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_::__reset ( LvalueRef::bind(field_ptr!(this , __base) ) , )
            };
            {
                std_variant_int__A__B__std_basic_string_char___double_::__construct_19_3_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (args ).clone() ) , )
            };
        }
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_60(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __all
                )))
            })
            .as_pointer(),
        );
    }
    pub fn emplace_12_0_const_int_ref_0(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<i32>>,
    ) -> LvalueRef<i32> {
        let this = this.as_pointer();
        let args = args.const_cast();
        {
            {
                std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_::__reset ( LvalueRef::bind(field_ptr!(this , __base) ) , )
            };
            {
                std_variant_int__A__B__std_basic_string_char___double_::__construct_19_0_const_int_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (args ).clone() ) , )
            };
        }
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_62(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __all
                )))
            })
            .as_pointer(),
        );
    }
    pub fn emplace_12_4_const_double_ref_0(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<f64>>,
    ) -> LvalueRef<f64> {
        let this = this.as_pointer();
        let args = args.const_cast();
        {
            {
                std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_::__reset ( LvalueRef::bind(field_ptr!(this , __base) ) , )
            };
            {
                std_variant_int__A__B__std_basic_string_char___double_::__construct_19_4_const_double_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (args ).clone() ) , )
            };
        }
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_61(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __all
                )))
            })
            .as_pointer(),
        );
    }
    pub fn emplace_12_4_double_0(this: LvalueRef<Self>, args: RvalueRef<f64>) -> LvalueRef<f64> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            {
                std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_::__reset ( LvalueRef::bind(field_ptr!(this , __base) ) , )
            };
            {
                std_variant_int__A__B__std_basic_string_char___double_::__construct_19_4_double(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind((args).clone()),
                )
            };
        }
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_61(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __all
                )))
            })
            .as_pointer(),
        );
    }
    fn __construct_19_1_struct_A(this: LvalueRef<Self>, args: RvalueRef<A>) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_12(
                LvalueRef::bind(
                    ({
                        __cpp2rust_alternative_58(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), __index).write(1_u64 as u8);
    }
    fn __construct_19_0_const_int_ref(this: LvalueRef<Self>, args: LvalueRef<Const<i32>>) {
        let this = this.as_pointer();
        let args = args.const_cast();
        {
            __cpp2rust_construct_13(
                LvalueRef::bind(
                    ({
                        __cpp2rust_alternative_62(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ),
                LvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), __index).write(0_u64 as u8);
    }
    fn __construct_19_1_const_struct_A_ref(this: LvalueRef<Self>, args: LvalueRef<Const<A>>) {
        let this = this.as_pointer();
        let args = args.const_cast();
        {
            __cpp2rust_construct_14(
                LvalueRef::bind(
                    ({
                        __cpp2rust_alternative_58(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ),
                LvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), __index).write(1_u64 as u8);
    }
    fn __construct_19_2_const_struct_B_ref(this: LvalueRef<Self>, args: LvalueRef<Const<B>>) {
        let this = this.as_pointer();
        let args = args.const_cast();
        {
            __cpp2rust_construct_15(
                LvalueRef::bind(
                    ({
                        __cpp2rust_alternative_59(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ),
                LvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), __index).write(2_u64 as u8);
    }
    fn __construct_19_3_const_class_std_basic_string_char__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<Vec<i8>>>,
    ) {
        let this = this.as_pointer();
        let args = args.const_cast();
        {
            __cpp2rust_construct_16(
                LvalueRef::bind(
                    ({
                        __cpp2rust_alternative_60(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ),
                LvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), __index).write(3_u64 as u8);
    }
    fn __construct_19_4_const_double_ref(this: LvalueRef<Self>, args: LvalueRef<Const<f64>>) {
        let this = this.as_pointer();
        let args = args.const_cast();
        {
            __cpp2rust_construct_17(
                LvalueRef::bind(
                    ({
                        __cpp2rust_alternative_61(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ),
                LvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), __index).write(4_u64 as u8);
    }
    fn __construct_19_2_struct_B(this: LvalueRef<Self>, args: RvalueRef<B>) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_18(
                LvalueRef::bind(
                    ({
                        __cpp2rust_alternative_59(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), __index).write(2_u64 as u8);
    }
    fn __construct_19_3_class_std_basic_string_char_(
        this: LvalueRef<Self>,
        args: RvalueRef<Vec<i8>>,
    ) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_19(
                LvalueRef::bind(
                    ({
                        __cpp2rust_alternative_60(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), __index).write(3_u64 as u8);
    }
    fn __construct_19_4_double(this: LvalueRef<Self>, args: RvalueRef<f64>) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_20(
                LvalueRef::bind(
                    ({
                        __cpp2rust_alternative_61(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), __index).write(4_u64 as u8);
    }
    fn __construct_19_0_int(this: LvalueRef<Self>, args: RvalueRef<i32>) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_21(
                LvalueRef::bind(
                    ({
                        __cpp2rust_alternative_62(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), __index).write(0_u64 as u8);
    }
    fn __copy_20_0(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) == 0_u64 {
                {
                    std_variant_int__A__B__std_basic_string_char___double_::__construct_19_0_const_int_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { __cpp2rust_alternative_63 ( LvalueRef ::bind ( field_ptr!(field_ptr!(other , __base) , __all) ) , ) }   ).const_cast() ) , )
                };
            } else {
                {
                    std_variant_int__A__B__std_basic_string_char___double_::__copy_20_1(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __copy_20_1(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) == 1_u64 {
                {
                    std_variant_int__A__B__std_basic_string_char___double_::__construct_19_1_const_struct_A_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { __cpp2rust_alternative_64 ( LvalueRef ::bind ( field_ptr!(field_ptr!(other , __base) , __all) ) , ) }   ).const_cast() ) , )
                };
            } else {
                {
                    std_variant_int__A__B__std_basic_string_char___double_::__copy_20_2(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __copy_20_2(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) == 2_u64 {
                {
                    std_variant_int__A__B__std_basic_string_char___double_::__construct_19_2_const_struct_B_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { __cpp2rust_alternative_65 ( LvalueRef ::bind ( field_ptr!(field_ptr!(other , __base) , __all) ) , ) }   ).const_cast() ) , )
                };
            } else {
                {
                    std_variant_int__A__B__std_basic_string_char___double_::__copy_20_3(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __copy_20_3(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) == 3_u64 {
                {
                    std_variant_int__A__B__std_basic_string_char___double_::__construct_19_3_const_class_std_basic_string_char__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { __cpp2rust_alternative_66 ( LvalueRef ::bind ( field_ptr!(field_ptr!(other , __base) , __all) ) , ) }   ).const_cast() ) , )
                };
            } else {
                {
                    std_variant_int__A__B__std_basic_string_char___double_::__copy_20_4(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __copy_20_4(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) == 4_u64 {
                {
                    std_variant_int__A__B__std_basic_string_char___double_::__construct_19_4_const_double_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { __cpp2rust_alternative_67 ( LvalueRef ::bind ( field_ptr!(field_ptr!(other , __base) , __all) ) , ) }   ).const_cast() ) , )
                };
            } else {
                {
                    std_variant_int__A__B__std_basic_string_char___double_::__copy_20_5(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __copy_20_5(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {}
    }
    fn __move_21_0(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) == 0_u64 {
                {
                    std_variant_int__A__B__std_basic_string_char___double_::__construct_19_0_int(
                        LvalueRef::bind(this.clone()),
                        RvalueRef::bind(
                            ({
                                __cpp2rust_alternative_62(LvalueRef::bind(field_ptr!(
                                    field_ptr!(other, __base),
                                    __all
                                )))
                            })
                            .as_pointer(),
                        ),
                    )
                };
            } else {
                {
                    std_variant_int__A__B__std_basic_string_char___double_::__move_21_1(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __move_21_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) == 1_u64 {
                {
                    std_variant_int__A__B__std_basic_string_char___double_::__construct_19_1_struct_A ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { __cpp2rust_alternative_58 ( LvalueRef ::bind ( field_ptr!(field_ptr!(other , __base) , __all) ) , ) }   ).as_pointer() ) , )
                };
            } else {
                {
                    std_variant_int__A__B__std_basic_string_char___double_::__move_21_2(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __move_21_2(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) == 2_u64 {
                {
                    std_variant_int__A__B__std_basic_string_char___double_::__construct_19_2_struct_B ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { __cpp2rust_alternative_59 ( LvalueRef ::bind ( field_ptr!(field_ptr!(other , __base) , __all) ) , ) }   ).as_pointer() ) , )
                };
            } else {
                {
                    std_variant_int__A__B__std_basic_string_char___double_::__move_21_3(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __move_21_3(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) == 3_u64 {
                {
                    std_variant_int__A__B__std_basic_string_char___double_::__construct_19_3_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { __cpp2rust_alternative_60 ( LvalueRef ::bind ( field_ptr!(field_ptr!(other , __base) , __all) ) , ) }   ).as_pointer() ) , )
                };
            } else {
                {
                    std_variant_int__A__B__std_basic_string_char___double_::__move_21_4(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __move_21_4(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) == 4_u64 {
                {
                    std_variant_int__A__B__std_basic_string_char___double_::__construct_19_4_double(
                        LvalueRef::bind(this.clone()),
                        RvalueRef::bind(
                            ({
                                __cpp2rust_alternative_61(LvalueRef::bind(field_ptr!(
                                    field_ptr!(other, __base),
                                    __all
                                )))
                            })
                            .as_pointer(),
                        ),
                    )
                };
            } else {
                {
                    std_variant_int__A__B__std_basic_string_char___double_::__move_21_5(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __move_21_5(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {}
    }
    fn __emplace_copy_22_0(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) != 0_u64 {
                {
                    std_variant_int__A__B__std_basic_string_char___double_::__emplace_copy_22_1(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            } else {
                {
                    std_variant_int__A__B__std_basic_string_char___double_::emplace_12_0_const_int_ref_0 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { __cpp2rust_alternative_63 ( LvalueRef ::bind ( field_ptr!(field_ptr!(other , __base) , __all) ) , ) }   ).const_cast() ) , )
                };
            }
        }
    }
    fn __emplace_copy_22_1(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) != 1_u64 {
                {
                    std_variant_int__A__B__std_basic_string_char___double_::__emplace_copy_22_2(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            } else {
                {
                    temporary!(__tmp_3: Value<A > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __object = this.clone();
                        temporary!(
                            __tmp_3 = Rc::new(RefCell::new(
                                (*({
                                    __cpp2rust_alternative_64(LvalueRef::bind(field_ptr!(
                                        field_ptr!(other, __base),
                                        __all
                                    )))
                                })
                                .const_cast()
                                .upgrade()
                                .deref())
                                .clone()
                            ))
                        );
                        std_variant_int__A__B__std_basic_string_char___double_::emplace_12_1_struct_A_0 ( LvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_3.as_pointer() ) , )
                    }
                };
            }
        }
    }
    fn __emplace_copy_22_2(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) != 2_u64 {
                {
                    std_variant_int__A__B__std_basic_string_char___double_::__emplace_copy_22_3(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            } else {
                {
                    temporary!(__tmp_4: Value<B > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __object = this.clone();
                        temporary!(
                            __tmp_4 = Rc::new(RefCell::new(
                                (*({
                                    __cpp2rust_alternative_65(LvalueRef::bind(field_ptr!(
                                        field_ptr!(other, __base),
                                        __all
                                    )))
                                })
                                .const_cast()
                                .upgrade()
                                .deref())
                                .clone()
                            ))
                        );
                        std_variant_int__A__B__std_basic_string_char___double_::emplace_12_2_struct_B_0 ( LvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_4.as_pointer() ) , )
                    }
                };
            }
        }
    }
    fn __emplace_copy_22_3(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) != 3_u64 {
                {
                    std_variant_int__A__B__std_basic_string_char___double_::__emplace_copy_22_4(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            } else {
                {
                    temporary!(__tmp_5: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __object = this.clone();
                        temporary!(
                            __tmp_5 = Rc::new(RefCell::new(
                                (*({
                                    __cpp2rust_alternative_66(LvalueRef::bind(field_ptr!(
                                        field_ptr!(other, __base),
                                        __all
                                    )))
                                })
                                .const_cast()
                                .upgrade()
                                .deref())
                                .clone()
                            ))
                        );
                        std_variant_int__A__B__std_basic_string_char___double_::emplace_12_3_class_std_basic_string_char__0 ( LvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_5.as_pointer() ) , )
                    }
                };
            }
        }
    }
    fn __emplace_copy_22_4(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) != 4_u64 {
                {
                    std_variant_int__A__B__std_basic_string_char___double_::__emplace_copy_22_5(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            } else {
                {
                    std_variant_int__A__B__std_basic_string_char___double_::emplace_12_4_const_double_ref_0 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { __cpp2rust_alternative_67 ( LvalueRef ::bind ( field_ptr!(field_ptr!(other , __base) , __all) ) , ) }   ).const_cast() ) , )
                };
            }
        }
    }
    fn __emplace_copy_22_5(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            {
                std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_::__reset ( LvalueRef::bind(field_ptr!(this , __base) ) , )
            };
        }
    }
    fn __assign_23_0(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if (field!(field!(this, __base), __index).read() as u64) == 0_u64 {
                let __rhs = ({
                    __cpp2rust_alternative_63(LvalueRef::bind(field_ptr!(
                        field_ptr!(other, __base),
                        __all
                    )))
                })
                .const_cast()
                .read();
                ({
                    __cpp2rust_alternative_62(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __base),
                        __all
                    )))
                })
                .as_pointer()
                .write(__rhs);
            } else {
                {
                    std_variant_int__A__B__std_basic_string_char___double_::__assign_23_1(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __assign_23_1(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if (field!(field!(this, __base), __index).read() as u64) == 1_u64 {
                {
                    let _arg0: Ptr<A> = ({
                        __cpp2rust_alternative_64(LvalueRef::bind(field_ptr!(
                            field_ptr!(other, __base),
                            __all
                        )))
                    })
                    .const_cast();
                    assign!(
                        *({
                            __cpp2rust_alternative_58(LvalueRef::bind(field_ptr!(
                                field_ptr!(this, __base),
                                __all
                            )))
                        })
                        .as_pointer() = *_arg0
                    )
                };
            } else {
                {
                    std_variant_int__A__B__std_basic_string_char___double_::__assign_23_2(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __assign_23_2(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if (field!(field!(this, __base), __index).read() as u64) == 2_u64 {
                {
                    let _arg0: Ptr<B> = ({
                        __cpp2rust_alternative_65(LvalueRef::bind(field_ptr!(
                            field_ptr!(other, __base),
                            __all
                        )))
                    })
                    .const_cast();
                    assign!(
                        *({
                            __cpp2rust_alternative_59(LvalueRef::bind(field_ptr!(
                                field_ptr!(this, __base),
                                __all
                            )))
                        })
                        .as_pointer() = *_arg0
                    )
                };
            } else {
                {
                    std_variant_int__A__B__std_basic_string_char___double_::__assign_23_3(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __assign_23_3(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if (field!(field!(this, __base), __index).read() as u64) == 3_u64 {
                match (
                    ({
                        __cpp2rust_alternative_66(LvalueRef::bind(field_ptr!(
                            field_ptr!(other, __base),
                            __all
                        )))
                    })
                    .const_cast(),
                    ({
                        __cpp2rust_alternative_60(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ) {
                    (__tmp_6, __tmp_7) => {
                        __tmp_7.write({ (*__tmp_6.upgrade().deref()).clone() });
                    }
                };
            } else {
                {
                    std_variant_int__A__B__std_basic_string_char___double_::__assign_23_4(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __assign_23_4(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if (field!(field!(this, __base), __index).read() as u64) == 4_u64 {
                let __rhs = ({
                    __cpp2rust_alternative_67(LvalueRef::bind(field_ptr!(
                        field_ptr!(other, __base),
                        __all
                    )))
                })
                .const_cast()
                .read();
                ({
                    __cpp2rust_alternative_61(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __base),
                        __all
                    )))
                })
                .as_pointer()
                .write(__rhs);
            } else {
                {
                    std_variant_int__A__B__std_basic_string_char___double_::__assign_23_5(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __assign_23_5(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {}
    }
    fn __assign_moved_24_0(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if (field!(field!(this, __base), __index).read() as u64) == 0_u64 {
                let __rhs = ({
                    __cpp2rust_alternative_62(LvalueRef::bind(field_ptr!(
                        field_ptr!(other, __base),
                        __all
                    )))
                })
                .as_pointer()
                .read();
                ({
                    __cpp2rust_alternative_62(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __base),
                        __all
                    )))
                })
                .as_pointer()
                .write(__rhs);
            } else {
                {
                    std_variant_int__A__B__std_basic_string_char___double_::__assign_moved_24_1(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __assign_moved_24_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if (field!(field!(this, __base), __index).read() as u64) == 1_u64 {
                {
                    let _arg0: Ptr<A> = ({
                        __cpp2rust_alternative_58(LvalueRef::bind(field_ptr!(
                            field_ptr!(other, __base),
                            __all
                        )))
                    })
                    .as_pointer();
                    assign!(
                        *({
                            __cpp2rust_alternative_58(LvalueRef::bind(field_ptr!(
                                field_ptr!(this, __base),
                                __all
                            )))
                        })
                        .as_pointer() = RvalueRef(*_arg0)
                    )
                };
            } else {
                {
                    std_variant_int__A__B__std_basic_string_char___double_::__assign_moved_24_2(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __assign_moved_24_2(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if (field!(field!(this, __base), __index).read() as u64) == 2_u64 {
                {
                    let _arg0: Ptr<B> = ({
                        __cpp2rust_alternative_59(LvalueRef::bind(field_ptr!(
                            field_ptr!(other, __base),
                            __all
                        )))
                    })
                    .as_pointer();
                    assign!(
                        *({
                            __cpp2rust_alternative_59(LvalueRef::bind(field_ptr!(
                                field_ptr!(this, __base),
                                __all
                            )))
                        })
                        .as_pointer() = RvalueRef(*_arg0)
                    )
                };
            } else {
                {
                    std_variant_int__A__B__std_basic_string_char___double_::__assign_moved_24_3(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __assign_moved_24_3(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if (field!(field!(this, __base), __index).read() as u64) == 3_u64 {
                match (
                    ({
                        __cpp2rust_alternative_60(LvalueRef::bind(field_ptr!(
                            field_ptr!(other, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                    ({
                        __cpp2rust_alternative_60(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ) {
                    (__tmp_8, __tmp_9) => {
                        __tmp_9.write(__tmp_8.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
                    }
                };
            } else {
                {
                    std_variant_int__A__B__std_basic_string_char___double_::__assign_moved_24_4(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __assign_moved_24_4(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if (field!(field!(this, __base), __index).read() as u64) == 4_u64 {
                let __rhs = ({
                    __cpp2rust_alternative_61(LvalueRef::bind(field_ptr!(
                        field_ptr!(other, __base),
                        __all
                    )))
                })
                .as_pointer()
                .read();
                ({
                    __cpp2rust_alternative_61(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __base),
                        __all
                    )))
                })
                .as_pointer()
                .write(__rhs);
            } else {
                {
                    std_variant_int__A__B__std_basic_string_char___double_::__assign_moved_24_5(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __assign_moved_24_5(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {}
    }
    fn __swap_25_0(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if (field!(field!(this, __base), __index).read() as u64) == 0_u64 {
                swap(
                    (({
                        __cpp2rust_alternative_62(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer())
                    .bind_lvalue(),
                    (({
                        __cpp2rust_alternative_62(LvalueRef::bind(field_ptr!(
                            field_ptr!(other, __base),
                            __all
                        )))
                    })
                    .as_pointer())
                    .bind_lvalue(),
                );
            } else {
                {
                    std_variant_int__A__B__std_basic_string_char___double_::__swap_25_1(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __swap_25_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if (field!(field!(this, __base), __index).read() as u64) == 1_u64 {
                swap(
                    (({
                        __cpp2rust_alternative_58(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer())
                    .bind_lvalue(),
                    (({
                        __cpp2rust_alternative_58(LvalueRef::bind(field_ptr!(
                            field_ptr!(other, __base),
                            __all
                        )))
                    })
                    .as_pointer())
                    .bind_lvalue(),
                );
            } else {
                {
                    std_variant_int__A__B__std_basic_string_char___double_::__swap_25_2(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __swap_25_2(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if (field!(field!(this, __base), __index).read() as u64) == 2_u64 {
                swap(
                    (({
                        __cpp2rust_alternative_59(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer())
                    .bind_lvalue(),
                    (({
                        __cpp2rust_alternative_59(LvalueRef::bind(field_ptr!(
                            field_ptr!(other, __base),
                            __all
                        )))
                    })
                    .as_pointer())
                    .bind_lvalue(),
                );
            } else {
                {
                    std_variant_int__A__B__std_basic_string_char___double_::__swap_25_3(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __swap_25_3(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if (field!(field!(this, __base), __index).read() as u64) == 3_u64 {
                swap(
                    (({
                        __cpp2rust_alternative_60(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer())
                    .bind_lvalue(),
                    (({
                        __cpp2rust_alternative_60(LvalueRef::bind(field_ptr!(
                            field_ptr!(other, __base),
                            __all
                        )))
                    })
                    .as_pointer())
                    .bind_lvalue(),
                );
            } else {
                {
                    std_variant_int__A__B__std_basic_string_char___double_::__swap_25_4(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __swap_25_4(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if (field!(field!(this, __base), __index).read() as u64) == 4_u64 {
                swap(
                    (({
                        __cpp2rust_alternative_61(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer())
                    .bind_lvalue(),
                    (({
                        __cpp2rust_alternative_61(LvalueRef::bind(field_ptr!(
                            field_ptr!(other, __base),
                            __all
                        )))
                    })
                    .as_pointer())
                    .bind_lvalue(),
                );
            } else {
                {
                    std_variant_int__A__B__std_basic_string_char___double_::__swap_25_5(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __swap_25_5(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {}
    }
}
impl CopyAssignable for std_variant_int__A__B__std_basic_string_char___double_ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) -> LvalueRef<std_variant_int__A__B__std_basic_string_char___double_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        if { field!(field!(this, __base), __index).read() as i32 } == {
            ({ (*other.upgrade().deref()).__base.__index } as i32)
        } {
            {
                std_variant_int__A__B__std_basic_string_char___double_::__assign_23_0(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((other).clone()),
                )
            };
        } else {
            {
                std_variant_int__A__B__std_basic_string_char___double_::__emplace_copy_22_0(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((other).clone()),
                )
            };
        }
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_variant_int__A__B__std_basic_string_char___double_ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
    ) -> LvalueRef<std_variant_int__A__B__std_basic_string_char___double_> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let other = other.as_pointer();
        if { field!(field!(this, __base), __index).read() as i32 } == {
            ({ (*other.upgrade().deref()).__base.__index } as i32)
        } {
            {
                std_variant_int__A__B__std_basic_string_char___double_::__assign_moved_24_0(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((other).clone()),
                )
            };
        } else {
            {
                std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_::__reset ( LvalueRef::bind(field_ptr!(this , __base) ) , )
            };
            {
                std_variant_int__A__B__std_basic_string_char___double_::__move_21_0(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((other).clone()),
                )
            };
        }
        return LvalueRef::bind((this).clone());
    }
}
impl std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___ {
    pub fn construct_1(this: Ptr<Self>) {
        std___cpp2rust_variant_storage_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___::constructor_2_1(field_ptr!(this, __base), in_place_index_0 .with(|rc| *rc.borrow()) ) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
thread_local!(
    static __trivial_68: Value<bool> = Rc::new(RefCell::new((true) && ((false) && (false))));
);
thread_local!(
    static __copies_72: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (false))));
);
thread_local!(
    static __moves_76: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
thread_local!(
    static __copy_assigns_80: Value<bool> =
        Rc::new(RefCell::new((false) && ((true) && ((true) && (false)))));
);
thread_local!(
    static __move_assigns_84: Value<bool> =
        Rc::new(RefCell::new((true) && ((true) && ((true) && (true)))));
);
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(16)]
pub struct std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___ { #[offset(0)] #[byte_size(16)] pub __base : std___cpp2rust_variant_storage_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___ , }
impl std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___ {
    pub fn constructor_3(
        this: Ptr<Self>,
        other: RvalueRef<
            std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___,
        >,
    ) {
        let other = other.as_pointer();
        std___cpp2rust_variant_storage_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___::constructor_1(field_ptr!(this, __base)) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        {
            std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___::__move_21_0(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        };
    }
    pub fn valueless_by_exception(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(field!(this, __base), __index).read() as i32)
            == (((18446744073709551615 as usize) as u8) as i32);
    }
    pub fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if {
            std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___::valueless_by_exception ( LvalueRef::bind(this.clone()) , )
        } {
            18446744073709551615 as usize
        } else {
            field!(field!(this, __base), __index).read() as usize
        };
    }
    pub fn operator_assign_11_class_std_unique_ptr_int__0_2_0(
        this: LvalueRef<Self>,
        value: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) -> LvalueRef<std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___>
    {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let value = value.as_pointer();
        if (field!(field!(this, __base), __index).read() as u64) == 2_u64 {
            assign!(
                *({
                    __cpp2rust_alternative_88(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __base),
                        __all
                    )))
                })
                .as_pointer() = RvalueRef(value)
            );
        } else {
            {
                std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___::emplace_12_2_class_std_unique_ptr_int__0 ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn emplace_12_1_int_0(this: LvalueRef<Self>, args: RvalueRef<i32>) -> LvalueRef<T> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            {
                std___cpp2rust_variant_storage_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___::__reset ( LvalueRef::bind(field_ptr!(this , __base) ) , )
            };
            {
                std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___::__construct_19_1_int ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (args ).clone() ) , )
            };
        }
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_89(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __all
                )))
            })
            .as_pointer(),
        );
    }
    pub fn emplace_12_2_class_std_unique_ptr_int__0(
        this: LvalueRef<Self>,
        args: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            {
                std___cpp2rust_variant_storage_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___::__reset ( LvalueRef::bind(field_ptr!(this , __base) ) , )
            };
            {
                std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___::__construct_19_2_class_std_unique_ptr_int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (args ).clone() ) , )
            };
        }
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_88(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __all
                )))
            })
            .as_pointer(),
        );
    }
    fn __construct_19_1_int(this: LvalueRef<Self>, args: RvalueRef<i32>) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_22(
                LvalueRef::bind(
                    ({
                        __cpp2rust_alternative_89(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), __index).write(1_u64 as u8);
    }
    fn __construct_19_2_class_std_unique_ptr_int_(
        this: LvalueRef<Self>,
        args: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_23(
                LvalueRef::bind(
                    ({
                        __cpp2rust_alternative_88(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), __index).write(2_u64 as u8);
    }
    fn __construct_19_0_struct_std_monostate(
        this: LvalueRef<Self>,
        args: RvalueRef<std_monostate>,
    ) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_24(
                LvalueRef::bind(
                    ({
                        __cpp2rust_alternative_90(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), __index).write(0_u64 as u8);
    }
    fn __construct_19_1_struct_T(this: LvalueRef<Self>, args: RvalueRef<T>) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_25(
                LvalueRef::bind(
                    ({
                        __cpp2rust_alternative_89(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), __index).write(1_u64 as u8);
    }
    fn __move_21_0(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) == 0_u64 {
                {
                    std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___::__construct_19_0_struct_std_monostate ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { __cpp2rust_alternative_90 ( LvalueRef ::bind ( field_ptr!(field_ptr!(other , __base) , __all) ) , ) }   ).as_pointer() ) , )
                };
            } else {
                {
                    std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___::__move_21_1 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , )
                };
            }
        }
    }
    fn __move_21_1(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) == 1_u64 {
                {
                    std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___::__construct_19_1_struct_T ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { __cpp2rust_alternative_89 ( LvalueRef ::bind ( field_ptr!(field_ptr!(other , __base) , __all) ) , ) }   ).as_pointer() ) , )
                };
            } else {
                {
                    std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___::__move_21_2 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , )
                };
            }
        }
    }
    fn __move_21_2(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) == 2_u64 {
                {
                    std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___::__construct_19_2_class_std_unique_ptr_int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { __cpp2rust_alternative_88 ( LvalueRef ::bind ( field_ptr!(field_ptr!(other , __base) , __all) ) , ) }   ).as_pointer() ) , )
                };
            } else {
                {
                    std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___::__move_21_3 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , )
                };
            }
        }
    }
    fn __move_21_3(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {}
    }
}
thread_local!(
    static __trivial_91: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __copies_93: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __moves_95: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __copy_assigns_97: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
thread_local!(
    static __move_assigns_99: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_variant_int__char_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_variant_storage_true__int__char_,
}
impl std_variant_int__char_ {}
thread_local!(
    pub static variant_size_v_101: Value<usize> = Rc::new(RefCell::new((5 as u64) as usize));
);
pub fn __cpp2rust_index_among_103() -> usize {
    {
        return (1_usize).wrapping_add(({ __cpp2rust_index_among_104() }) as usize);
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_index_among_104() -> usize {
    {
        return 0_usize;
    }
    panic!("ub: non-void function does not return a value")
}
thread_local!(
    pub static __cpp2rust_moves_into_variant_105: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static __cpp2rust_moves_into_variant_107: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static __cpp2rust_moves_into_variant_108: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __cpp2rust_moves_into_variant_110: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static __cpp2rust_moves_into_variant_111: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static __cpp2rust_moves_into_variant_112: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static __cpp2rust_moves_into_variant_113: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __cpp2rust_is_made_first_115: Value<bool> = Rc::new(RefCell::new(
        (false)
            || ((((false) && (40usize <= 256_usize)) || (false))
                && (true)
                && (((true) && (true))
                    && (((true) && (true))
                        && (((true) && (true)) && (((true) && (true)) && ((true) && (true))))))),
    ));
);
thread_local!(
    pub static __cpp2rust_is_made_first_119: Value<bool> = Rc::new(RefCell::new(
        (false)
            || ((((false) && (56usize <= 256_usize)) || (false))
                && (true)
                && (((true) && (true))
                    && (((true) && (true))
                        && (((true) && (true)) && (((true) && (true)) && ((true) && (true))))))),
    ));
);
thread_local!(
    pub static __cpp2rust_is_made_first_123: Value<bool> = Rc::new(RefCell::new(
        (false)
            || ((((false) && (32usize <= 256_usize)) || (true))
                && (true)
                && (((true) && (true))
                    && (((true) && (true))
                        && (((true) && (true)) && (((true) && (true)) && ((true) && (true))))))),
    ));
);
thread_local!(
    pub static __cpp2rust_is_made_first_127: Value<bool> = Rc::new(RefCell::new(
        (true)
            || ((((true) && (::std::mem::size_of::<f64>() <= 256_usize)) || (false))
                && (true)
                && (((true) && (true))
                    && (((true) && (true))
                        && (((true) && (true)) && (((true) && (true)) && ((true) && (true))))))),
    ));
);
thread_local!(
    pub static __cpp2rust_is_made_first_131: Value<bool> = Rc::new(RefCell::new(
        (true)
            || ((((true) && (::std::mem::size_of::<i32>() <= 256_usize)) || (false))
                && (true)
                && (((true) && (true))
                    && (((true) && (true))
                        && (((true) && (true)) && (((true) && (true)) && ((true) && (true))))))),
    ));
);
thread_local!(
    pub static __cpp2rust_is_made_first_135: Value<bool> = Rc::new(RefCell::new(
        (false)
            || ((((false) && (1usize <= 256_usize)) || (false))
                && (false)
                && (((true) && (true)) && (((true) && (true)) && ((true) && (true))))),
    ));
);
thread_local!(
    pub static __cpp2rust_is_made_first_139: Value<bool> = Rc::new(RefCell::new(
        (false)
            || ((((false) && (8usize <= 256_usize)) || (true))
                && (true)
                && (((true) && (true)) && (((true) && (true)) && ((true) && (true))))),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_unusable {}
impl std___cpp2rust_unusable {}
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_33: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_32: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (false) && (false) && (false),
    ));
);
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_31: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (false) && (false) && (false),
    ));
);
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_30: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (false) && (false) && (false),
    ));
);
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_29: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_71: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (false) && (false) && (false),
    ));
);
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_70: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (true) && (true) && (true),
    ));
);
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_69: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_92: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
impl std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_ {
    pub fn construct_1(this: Ptr<Self>, mut _a0: std_in_place_index_t_0_) {
        this.write({ let __u: Value<std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_> = Rc::new(RefCell::new(<std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_ as ZeroInitialization>::zero_init())); std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_::first(__u.as_pointer()).write( 0_i32 ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } );
    }
}
impl std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_ {
    pub fn construct_2(this: Ptr<Self>, mut _a0: std_in_place_index_t_0_, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        this.write({ let __u: Value<std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_> = Rc::new(RefCell::new(<std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_ as ZeroInitialization>::zero_init())); std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_::first(__u.as_pointer()).write(  args.read()  ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } );
    }
}
impl std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_ {
    pub fn construct_3(this: Ptr<Self>, mut _a0: std_in_place_index_t_1_, args: RvalueRef<A>) {
        let args = args.as_pointer();
        this.write(<std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_ as ZeroInitialization>::zero_init());
        std___cpp2rust_union_false__A__B__std_basic_string_char___double_::construct_1(
            std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_::rest(
                this.clone(),
            ),
            in_place_index_0.with(|rc| *rc.borrow()),
            RvalueRef::bind((args).clone()),
        );
    }
}
impl std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_ {
    pub fn construct_4(
        this: Ptr<Self>,
        mut _a0: std_in_place_index_t_3_,
        args: RvalueRef<Vec<i8>>,
    ) {
        let args = args.as_pointer();
        this.write(<std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_ as ZeroInitialization>::zero_init());
        std___cpp2rust_union_false__A__B__std_basic_string_char___double_::construct_2(
            std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_::rest(
                this.clone(),
            ),
            in_place_index_3.with(|rc| *rc.borrow()),
            RvalueRef::bind((args).clone()),
        );
    }
}
impl std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_ {
    pub fn construct_5(this: Ptr<Self>, mut _a0: std_in_place_index_t_2_, args: RvalueRef<B>) {
        let args = args.as_pointer();
        this.write(<std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_ as ZeroInitialization>::zero_init());
        std___cpp2rust_union_false__A__B__std_basic_string_char___double_::construct_3(
            std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_::rest(
                this.clone(),
            ),
            in_place_index_1.with(|rc| *rc.borrow()),
            RvalueRef::bind((args).clone()),
        );
    }
}
impl std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_ {
    pub fn construct_6(this: Ptr<Self>, mut _a0: std_in_place_index_t_4_, args: RvalueRef<f64>) {
        let args = args.as_pointer();
        this.write(<std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_ as ZeroInitialization>::zero_init());
        std___cpp2rust_union_false__A__B__std_basic_string_char___double_::construct_4(
            std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_::rest(
                this.clone(),
            ),
            in_place_index_2.with(|rc| *rc.borrow()),
            RvalueRef::bind((args).clone()),
        );
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_ {
    #[offset(0)]
    #[byte_size(56)]
    #[array_len(56)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(56)]
    pub rest: std___cpp2rust_union_false__A__B__std_basic_string_char___double_,
}
impl std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn rest(
        this: Ptr<Self>,
    ) -> Ptr<std___cpp2rust_union_false__A__B__std_basic_string_char___double_> {
        field_ptr!(this, rest)
    }
}
impl std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write({ let __u: Value<std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_> = Rc::new(RefCell::new(<std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_ as ZeroInitialization>::zero_init())); std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_::none(__u.as_pointer()).write( 0_i8 ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } );
    }
}
impl Destructible for std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
}
impl std___cpp2rust_union_false__A__B__std_basic_string_char___double_ {
    pub fn construct_1(this: Ptr<Self>, mut _a0: std_in_place_index_t_0_, args: RvalueRef<A>) {
        let args = args.as_pointer();
        this.write(<std___cpp2rust_union_false__A__B__std_basic_string_char___double_ as ZeroInitialization>::zero_init());
        A::constructor_3(
            std___cpp2rust_union_false__A__B__std_basic_string_char___double_::first(this.clone()),
            RvalueRef::bind((args).clone()),
        );
    }
}
impl std___cpp2rust_union_false__A__B__std_basic_string_char___double_ {
    pub fn construct_2(
        this: Ptr<Self>,
        mut _a0: std_in_place_index_t_2_,
        args: RvalueRef<Vec<i8>>,
    ) {
        let args = args.as_pointer();
        this.write(<std___cpp2rust_union_false__A__B__std_basic_string_char___double_ as ZeroInitialization>::zero_init());
        std___cpp2rust_union_false__B__std_basic_string_char___double_::construct_1(
            std___cpp2rust_union_false__A__B__std_basic_string_char___double_::rest(this.clone()),
            in_place_index_1.with(|rc| *rc.borrow()),
            RvalueRef::bind((args).clone()),
        );
    }
}
impl std___cpp2rust_union_false__A__B__std_basic_string_char___double_ {
    pub fn construct_3(this: Ptr<Self>, mut _a0: std_in_place_index_t_1_, args: RvalueRef<B>) {
        let args = args.as_pointer();
        this.write(<std___cpp2rust_union_false__A__B__std_basic_string_char___double_ as ZeroInitialization>::zero_init());
        std___cpp2rust_union_false__B__std_basic_string_char___double_::construct_2(
            std___cpp2rust_union_false__A__B__std_basic_string_char___double_::rest(this.clone()),
            in_place_index_0.with(|rc| *rc.borrow()),
            RvalueRef::bind((args).clone()),
        );
    }
}
impl std___cpp2rust_union_false__A__B__std_basic_string_char___double_ {
    pub fn construct_4(this: Ptr<Self>, mut _a0: std_in_place_index_t_3_, args: RvalueRef<f64>) {
        let args = args.as_pointer();
        this.write(<std___cpp2rust_union_false__A__B__std_basic_string_char___double_ as ZeroInitialization>::zero_init());
        std___cpp2rust_union_false__B__std_basic_string_char___double_::construct_3(
            std___cpp2rust_union_false__A__B__std_basic_string_char___double_::rest(this.clone()),
            in_place_index_3.with(|rc| *rc.borrow()),
            RvalueRef::bind((args).clone()),
        );
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_union_false__A__B__std_basic_string_char___double_ {
    #[offset(0)]
    #[byte_size(56)]
    #[array_len(56)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(40)]
    pub first: A,
    #[object]
    #[offset(0)]
    #[byte_size(56)]
    pub rest: std___cpp2rust_union_false__B__std_basic_string_char___double_,
    #[object]
    __active: ::libcc2rs::ActiveMember,
}
impl std___cpp2rust_union_false__A__B__std_basic_string_char___double_ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<A> {
        this.set_active_member(|u| &u.__active, 1);
        field_ptr!(this, first)
    }
    pub fn rest(
        this: Ptr<Self>,
    ) -> Ptr<std___cpp2rust_union_false__B__std_basic_string_char___double_> {
        this.set_active_member(|u| &u.__active, 2);
        field_ptr!(this, rest)
    }
}
impl std___cpp2rust_union_false__A__B__std_basic_string_char___double_ {}
impl Destructible for std___cpp2rust_union_false__A__B__std_basic_string_char___double_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
}
impl std___cpp2rust_union_false__B__std_basic_string_char___double_ {
    pub fn construct_2(this: Ptr<Self>, mut _a0: std_in_place_index_t_0_, args: RvalueRef<B>) {
        let args = args.as_pointer();
        this.write(<std___cpp2rust_union_false__B__std_basic_string_char___double_ as ZeroInitialization>::zero_init());
        B::constructor_3(
            std___cpp2rust_union_false__B__std_basic_string_char___double_::first(this.clone()),
            RvalueRef::bind((args).clone()),
        );
    }
}
impl std___cpp2rust_union_false__B__std_basic_string_char___double_ {
    pub fn construct_1(
        this: Ptr<Self>,
        mut _a0: std_in_place_index_t_1_,
        args: RvalueRef<Vec<i8>>,
    ) {
        let args = args.as_pointer();
        this.write(<std___cpp2rust_union_false__B__std_basic_string_char___double_ as ZeroInitialization>::zero_init());
        std___cpp2rust_union_false__std_basic_string_char___double_::construct_1(
            std___cpp2rust_union_false__B__std_basic_string_char___double_::rest(this.clone()),
            in_place_index_0.with(|rc| *rc.borrow()),
            RvalueRef::bind((args).clone()),
        );
    }
}
impl std___cpp2rust_union_false__B__std_basic_string_char___double_ {
    pub fn construct_3(this: Ptr<Self>, mut _a0: std_in_place_index_t_2_, args: RvalueRef<f64>) {
        let args = args.as_pointer();
        this.write(<std___cpp2rust_union_false__B__std_basic_string_char___double_ as ZeroInitialization>::zero_init());
        std___cpp2rust_union_false__std_basic_string_char___double_::construct_2(
            std___cpp2rust_union_false__B__std_basic_string_char___double_::rest(this.clone()),
            in_place_index_1.with(|rc| *rc.borrow()),
            RvalueRef::bind((args).clone()),
        );
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_union_false__B__std_basic_string_char___double_ {
    #[offset(0)]
    #[byte_size(56)]
    #[array_len(56)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(56)]
    pub first: B,
    #[object]
    #[offset(0)]
    #[byte_size(32)]
    pub rest: std___cpp2rust_union_false__std_basic_string_char___double_,
    #[object]
    __active: ::libcc2rs::ActiveMember,
}
impl std___cpp2rust_union_false__B__std_basic_string_char___double_ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<B> {
        this.set_active_member(|u| &u.__active, 1);
        field_ptr!(this, first)
    }
    pub fn rest(
        this: Ptr<Self>,
    ) -> Ptr<std___cpp2rust_union_false__std_basic_string_char___double_> {
        this.set_active_member(|u| &u.__active, 2);
        field_ptr!(this, rest)
    }
}
impl std___cpp2rust_union_false__B__std_basic_string_char___double_ {}
impl Destructible for std___cpp2rust_union_false__B__std_basic_string_char___double_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
}
impl std___cpp2rust_union_false__std_basic_string_char___double_ {
    pub fn construct_1(
        this: Ptr<Self>,
        mut _a0: std_in_place_index_t_0_,
        args: RvalueRef<Vec<i8>>,
    ) {
        let args = args.as_pointer();
        this.write({ let __u: Value<std___cpp2rust_union_false__std_basic_string_char___double_> = Rc::new(RefCell::new(<std___cpp2rust_union_false__std_basic_string_char___double_ as ZeroInitialization>::zero_init())); std___cpp2rust_union_false__std_basic_string_char___double_::first(__u.as_pointer()).write( args.with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } );
    }
}
impl std___cpp2rust_union_false__std_basic_string_char___double_ {
    pub fn construct_2(this: Ptr<Self>, mut _a0: std_in_place_index_t_1_, args: RvalueRef<f64>) {
        let args = args.as_pointer();
        this.write(<std___cpp2rust_union_false__std_basic_string_char___double_ as ZeroInitialization>::zero_init());
        std___cpp2rust_union_false__double_::construct_1(
            std___cpp2rust_union_false__std_basic_string_char___double_::rest(this.clone()),
            in_place_index_0.with(|rc| *rc.borrow()),
            RvalueRef::bind((args).clone()),
        );
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(32)]
pub struct std___cpp2rust_union_false__std_basic_string_char___double_ {
    #[offset(0)]
    #[byte_size(32)]
    #[array_len(32)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(32)]
    pub first: Vec<i8>,
    #[object]
    #[offset(0)]
    #[byte_size(8)]
    pub rest: std___cpp2rust_union_false__double_,
    #[object]
    __active: ::libcc2rs::ActiveMember,
}
impl std___cpp2rust_union_false__std_basic_string_char___double_ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<Vec<i8>> {
        this.set_active_member(|u| &u.__active, 1);
        field_ptr!(this, first)
    }
    pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_false__double_> {
        this.set_active_member(|u| &u.__active, 2);
        field_ptr!(this, rest)
    }
}
impl std___cpp2rust_union_false__std_basic_string_char___double_ {}
impl Destructible for std___cpp2rust_union_false__std_basic_string_char___double_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
}
impl std___cpp2rust_union_false__double_ {
    pub fn construct_1(this: Ptr<Self>, mut _a0: std_in_place_index_t_0_, args: RvalueRef<f64>) {
        let args = args.as_pointer();
        this.write({
            let __u: Value<std___cpp2rust_union_false__double_> = Rc::new(RefCell::new(
                <std___cpp2rust_union_false__double_ as ZeroInitialization>::zero_init(),
            ));
            std___cpp2rust_union_false__double_::first(__u.as_pointer()).write(args.read());
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[derive(Record, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct std___cpp2rust_union_false__double_ {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl std___cpp2rust_union_false__double_ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<f64> {
        this.reinterpret_cast()
    }
    pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_false_> {
        this.reinterpret_cast()
    }
}
impl std___cpp2rust_union_false__double_ {}
impl Destructible for std___cpp2rust_union_false__double_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(1)]
pub struct std___cpp2rust_union_false_ {
    #[offset(0)]
    #[byte_size(1)]
    #[array_len(1)]
    __bytes: Box<[u8]>,
}
impl std___cpp2rust_union_false_ {}
impl std___cpp2rust_union_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___ {
    pub fn construct_1(this: Ptr<Self>, mut _a0: std_in_place_index_t_0_) {
        this.write({ let __u: Value<std___cpp2rust_union_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___> = Rc::new(RefCell::new(<std___cpp2rust_union_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___ as ZeroInitialization>::zero_init())); std___cpp2rust_union_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___::first(__u.as_pointer()).write( <std_monostate >::default() ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } );
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(8)]
pub struct std___cpp2rust_union_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___
{
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(8)]
    pub rest: std___cpp2rust_union_false__T__std_unique_ptr_int__std_default_delete_int___,
}
impl std___cpp2rust_union_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<std_monostate> {
        this.reinterpret_cast()
    }
    pub fn rest(
        this: Ptr<Self>,
    ) -> Ptr<std___cpp2rust_union_false__T__std_unique_ptr_int__std_default_delete_int___> {
        field_ptr!(this, rest)
    }
}
impl std___cpp2rust_union_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write({ let __u: Value<std___cpp2rust_union_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___> = Rc::new(RefCell::new(<std___cpp2rust_union_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___ as ZeroInitialization>::zero_init())); std___cpp2rust_union_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___::none(__u.as_pointer()).write( 0_i8 ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } );
    }
}
impl Destructible
    for std___cpp2rust_union_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(8)]
pub struct std___cpp2rust_union_false__T__std_unique_ptr_int__std_default_delete_int___ {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(8)]
    pub rest: std___cpp2rust_union_false__std_unique_ptr_int__std_default_delete_int___,
}
impl std___cpp2rust_union_false__T__std_unique_ptr_int__std_default_delete_int___ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<T> {
        this.reinterpret_cast()
    }
    pub fn rest(
        this: Ptr<Self>,
    ) -> Ptr<std___cpp2rust_union_false__std_unique_ptr_int__std_default_delete_int___> {
        field_ptr!(this, rest)
    }
}
impl std___cpp2rust_union_false__T__std_unique_ptr_int__std_default_delete_int___ {}
#[derive(TypeTraits, CppRecord)]
#[byte_size(8)]
pub struct std___cpp2rust_union_false__std_unique_ptr_int__std_default_delete_int___ {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(8)]
    pub first: std_unique_ptr_int__std_default_delete_int__,
}
impl std___cpp2rust_union_false__std_unique_ptr_int__std_default_delete_int___ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<std_unique_ptr_int__std_default_delete_int__> {
        field_ptr!(this, first)
    }
    pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_false_> {
        this.reinterpret_cast()
    }
}
impl std___cpp2rust_union_false__std_unique_ptr_int__std_default_delete_int___ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, TriviallyCopyable, Record, Clone, ZeroInitialization)]
#[byte_size(4)]
pub struct std___cpp2rust_union_true__int__char_ {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
}
impl std___cpp2rust_union_true__int__char_ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_true__char_> {
        this.reinterpret_cast()
    }
}
impl std___cpp2rust_union_true__int__char_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, TriviallyCopyable, Record, Clone, ZeroInitialization)]
#[byte_size(1)]
pub struct std___cpp2rust_union_true__char_ {
    #[offset(0)]
    #[byte_size(1)]
    #[array_len(1)]
    __bytes: Box<[u8]>,
}
impl std___cpp2rust_union_true__char_ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_true_> {
        this.reinterpret_cast()
    }
}
impl std___cpp2rust_union_true__char_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(1)]
pub struct std___cpp2rust_union_true_ {
    #[offset(0)]
    #[byte_size(1)]
    #[array_len(1)]
    __bytes: Box<[u8]>,
}
impl std___cpp2rust_union_true_ {}
pub fn __cpp2rust_alternative_67(
    all: LvalueRef<Const<std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_>>,
) -> LvalueRef<Const<f64>> {
    let all = all.const_cast();
    {
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_188(LvalueRef::bind(
                    (std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_::rest(
                        all.clone(),
                    ))
                    .clone(),
                ))
            })
            .const_cast(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_188(
    all: LvalueRef<Const<std___cpp2rust_union_false__A__B__std_basic_string_char___double_>>,
) -> LvalueRef<Const<f64>> {
    let all = all.const_cast();
    {
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_189(LvalueRef::bind(
                    (std___cpp2rust_union_false__A__B__std_basic_string_char___double_::rest(
                        all.clone(),
                    ))
                    .clone(),
                ))
            })
            .const_cast(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_189(
    all: LvalueRef<Const<std___cpp2rust_union_false__B__std_basic_string_char___double_>>,
) -> LvalueRef<Const<f64>> {
    let all = all.const_cast();
    {
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_190(LvalueRef::bind(
                    (std___cpp2rust_union_false__B__std_basic_string_char___double_::rest(
                        all.clone(),
                    ))
                    .clone(),
                ))
            })
            .const_cast(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_190(
    all: LvalueRef<Const<std___cpp2rust_union_false__std_basic_string_char___double_>>,
) -> LvalueRef<Const<f64>> {
    let all = all.const_cast();
    {
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_191(LvalueRef::bind(
                    (std___cpp2rust_union_false__std_basic_string_char___double_::rest(
                        all.clone(),
                    ))
                    .clone(),
                ))
            })
            .const_cast(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_191(
    all: LvalueRef<Const<std___cpp2rust_union_false__double_>>,
) -> LvalueRef<Const<f64>> {
    let all = all.const_cast();
    {
        return LvalueRef::bind((std___cpp2rust_union_false__double_::first(all.clone())).clone());
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_66(
    all: LvalueRef<Const<std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_>>,
) -> LvalueRef<Const<Vec<i8>>> {
    let all = all.const_cast();
    {
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_192(LvalueRef::bind(
                    (std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_::rest(
                        all.clone(),
                    ))
                    .clone(),
                ))
            })
            .const_cast(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_192(
    all: LvalueRef<Const<std___cpp2rust_union_false__A__B__std_basic_string_char___double_>>,
) -> LvalueRef<Const<Vec<i8>>> {
    let all = all.const_cast();
    {
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_193(LvalueRef::bind(
                    (std___cpp2rust_union_false__A__B__std_basic_string_char___double_::rest(
                        all.clone(),
                    ))
                    .clone(),
                ))
            })
            .const_cast(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_193(
    all: LvalueRef<Const<std___cpp2rust_union_false__B__std_basic_string_char___double_>>,
) -> LvalueRef<Const<Vec<i8>>> {
    let all = all.const_cast();
    {
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_194(LvalueRef::bind(
                    (std___cpp2rust_union_false__B__std_basic_string_char___double_::rest(
                        all.clone(),
                    ))
                    .clone(),
                ))
            })
            .const_cast(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_194(
    all: LvalueRef<Const<std___cpp2rust_union_false__std_basic_string_char___double_>>,
) -> LvalueRef<Const<Vec<i8>>> {
    let all = all.const_cast();
    {
        return LvalueRef::bind(
            (std___cpp2rust_union_false__std_basic_string_char___double_::first(all.clone()))
                .clone(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_65(
    all: LvalueRef<Const<std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_>>,
) -> LvalueRef<Const<B>> {
    let all = all.const_cast();
    {
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_195(LvalueRef::bind(
                    (std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_::rest(
                        all.clone(),
                    ))
                    .clone(),
                ))
            })
            .const_cast(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_195(
    all: LvalueRef<Const<std___cpp2rust_union_false__A__B__std_basic_string_char___double_>>,
) -> LvalueRef<Const<B>> {
    let all = all.const_cast();
    {
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_196(LvalueRef::bind(
                    (std___cpp2rust_union_false__A__B__std_basic_string_char___double_::rest(
                        all.clone(),
                    ))
                    .clone(),
                ))
            })
            .const_cast(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_196(
    all: LvalueRef<Const<std___cpp2rust_union_false__B__std_basic_string_char___double_>>,
) -> LvalueRef<Const<B>> {
    let all = all.const_cast();
    {
        return LvalueRef::bind(
            (std___cpp2rust_union_false__B__std_basic_string_char___double_::first(all.clone()))
                .clone(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_64(
    all: LvalueRef<Const<std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_>>,
) -> LvalueRef<Const<A>> {
    let all = all.const_cast();
    {
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_197(LvalueRef::bind(
                    (std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_::rest(
                        all.clone(),
                    ))
                    .clone(),
                ))
            })
            .const_cast(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_197(
    all: LvalueRef<Const<std___cpp2rust_union_false__A__B__std_basic_string_char___double_>>,
) -> LvalueRef<Const<A>> {
    let all = all.const_cast();
    {
        return LvalueRef::bind(
            (std___cpp2rust_union_false__A__B__std_basic_string_char___double_::first(all.clone()))
                .clone(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_63(
    all: LvalueRef<Const<std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_>>,
) -> LvalueRef<Const<i32>> {
    let all = all.const_cast();
    {
        return LvalueRef::bind(
            (std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_::first(
                all.clone(),
            ))
            .clone(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_58(
    all: LvalueRef<std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_>,
) -> LvalueRef<A> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_198(LvalueRef::bind(
                    (std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_::rest(
                        all.clone(),
                    ))
                    .clone(),
                ))
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_198(
    all: LvalueRef<std___cpp2rust_union_false__A__B__std_basic_string_char___double_>,
) -> LvalueRef<A> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            (std___cpp2rust_union_false__A__B__std_basic_string_char___double_::first(all.clone()))
                .clone(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_88(
    all: LvalueRef<
        std___cpp2rust_union_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___,
    >,
) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
    let all = all.as_pointer();
    {
        return LvalueRef ::bind ( (  { __cpp2rust_alternative_199 ( LvalueRef ::bind ( (std___cpp2rust_union_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___::rest(all .clone()) ).clone() ) , ) }   ).as_pointer() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_199(
    all: LvalueRef<std___cpp2rust_union_false__T__std_unique_ptr_int__std_default_delete_int___>,
) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
    let all = all.as_pointer();
    {
        return LvalueRef ::bind ( (  { __cpp2rust_alternative_200 ( LvalueRef ::bind ( (std___cpp2rust_union_false__T__std_unique_ptr_int__std_default_delete_int___::rest(all .clone()) ).clone() ) , ) }   ).as_pointer() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_200(
    all: LvalueRef<std___cpp2rust_union_false__std_unique_ptr_int__std_default_delete_int___>,
) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            (std___cpp2rust_union_false__std_unique_ptr_int__std_default_delete_int___::first(
                all.clone(),
            ))
            .clone(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_62(
    all: LvalueRef<std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_>,
) -> LvalueRef<i32> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            (std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_::first(
                all.clone(),
            ))
            .clone(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_59(
    all: LvalueRef<std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_>,
) -> LvalueRef<B> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_201(LvalueRef::bind(
                    (std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_::rest(
                        all.clone(),
                    ))
                    .clone(),
                ))
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_201(
    all: LvalueRef<std___cpp2rust_union_false__A__B__std_basic_string_char___double_>,
) -> LvalueRef<B> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_202(LvalueRef::bind(
                    (std___cpp2rust_union_false__A__B__std_basic_string_char___double_::rest(
                        all.clone(),
                    ))
                    .clone(),
                ))
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_202(
    all: LvalueRef<std___cpp2rust_union_false__B__std_basic_string_char___double_>,
) -> LvalueRef<B> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            (std___cpp2rust_union_false__B__std_basic_string_char___double_::first(all.clone()))
                .clone(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_60(
    all: LvalueRef<std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_>,
) -> LvalueRef<Vec<i8>> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_203(LvalueRef::bind(
                    (std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_::rest(
                        all.clone(),
                    ))
                    .clone(),
                ))
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_203(
    all: LvalueRef<std___cpp2rust_union_false__A__B__std_basic_string_char___double_>,
) -> LvalueRef<Vec<i8>> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_204(LvalueRef::bind(
                    (std___cpp2rust_union_false__A__B__std_basic_string_char___double_::rest(
                        all.clone(),
                    ))
                    .clone(),
                ))
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_204(
    all: LvalueRef<std___cpp2rust_union_false__B__std_basic_string_char___double_>,
) -> LvalueRef<Vec<i8>> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_205(LvalueRef::bind(
                    (std___cpp2rust_union_false__B__std_basic_string_char___double_::rest(
                        all.clone(),
                    ))
                    .clone(),
                ))
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_205(
    all: LvalueRef<std___cpp2rust_union_false__std_basic_string_char___double_>,
) -> LvalueRef<Vec<i8>> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            (std___cpp2rust_union_false__std_basic_string_char___double_::first(all.clone()))
                .clone(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_61(
    all: LvalueRef<std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_>,
) -> LvalueRef<f64> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_206(LvalueRef::bind(
                    (std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_::rest(
                        all.clone(),
                    ))
                    .clone(),
                ))
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_206(
    all: LvalueRef<std___cpp2rust_union_false__A__B__std_basic_string_char___double_>,
) -> LvalueRef<f64> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_207(LvalueRef::bind(
                    (std___cpp2rust_union_false__A__B__std_basic_string_char___double_::rest(
                        all.clone(),
                    ))
                    .clone(),
                ))
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_207(
    all: LvalueRef<std___cpp2rust_union_false__B__std_basic_string_char___double_>,
) -> LvalueRef<f64> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_208(LvalueRef::bind(
                    (std___cpp2rust_union_false__B__std_basic_string_char___double_::rest(
                        all.clone(),
                    ))
                    .clone(),
                ))
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_208(
    all: LvalueRef<std___cpp2rust_union_false__std_basic_string_char___double_>,
) -> LvalueRef<f64> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_209(LvalueRef::bind(
                    (std___cpp2rust_union_false__std_basic_string_char___double_::rest(
                        all.clone(),
                    ))
                    .clone(),
                ))
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_209(
    all: LvalueRef<std___cpp2rust_union_false__double_>,
) -> LvalueRef<f64> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind((std___cpp2rust_union_false__double_::first(all.clone())).clone());
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_90(
    all: LvalueRef<
        std___cpp2rust_union_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___,
    >,
) -> LvalueRef<std_monostate> {
    let all = all.as_pointer();
    {
        return LvalueRef ::bind ( (std___cpp2rust_union_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___::first(all .clone()) ).clone() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_89(
    all: LvalueRef<
        std___cpp2rust_union_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___,
    >,
) -> LvalueRef<T> {
    let all = all.as_pointer();
    {
        return LvalueRef ::bind ( (  { __cpp2rust_alternative_210 ( LvalueRef ::bind ( (std___cpp2rust_union_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___::rest(all .clone()) ).clone() ) , ) }   ).as_pointer() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_210(
    all: LvalueRef<std___cpp2rust_union_false__T__std_unique_ptr_int__std_default_delete_int___>,
) -> LvalueRef<T> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            (std___cpp2rust_union_false__T__std_unique_ptr_int__std_default_delete_int___::first(
                all.clone(),
            ))
            .clone(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
impl std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_ {
    pub fn constructor_2_1(this: Ptr<Self>, mut index: std_in_place_index_t_0_) {
        std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_::construct_1(
            field_ptr!(this, __all),
            index,
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __all)));
            }
        });
        field!(this, __index).write(0_u64 as u8);
    }
}
impl std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_ {
    pub fn constructor_2_5(
        this: Ptr<Self>,
        mut index: std_in_place_index_t_0_,
        args: RvalueRef<i32>,
    ) {
        let args = args.as_pointer();
        std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_::construct_2(
            field_ptr!(this, __all),
            index,
            RvalueRef::bind((args).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __all)));
            }
        });
        field!(this, __index).write(0_u64 as u8);
    }
}
impl std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_ {
    pub fn constructor_2_2(
        this: Ptr<Self>,
        mut index: std_in_place_index_t_1_,
        args: RvalueRef<A>,
    ) {
        let args = args.as_pointer();
        std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_::construct_3(
            field_ptr!(this, __all),
            index,
            RvalueRef::bind((args).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __all)));
            }
        });
        field!(this, __index).write(1_u64 as u8);
    }
}
impl std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_ {
    pub fn constructor_2_6(
        this: Ptr<Self>,
        mut index: std_in_place_index_t_3_,
        args: RvalueRef<Vec<i8>>,
    ) {
        let args = args.as_pointer();
        std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_::construct_4(
            field_ptr!(this, __all),
            index,
            RvalueRef::bind((args).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __all)));
            }
        });
        field!(this, __index).write(3_u64 as u8);
    }
}
impl std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_ {
    pub fn constructor_2_3(
        this: Ptr<Self>,
        mut index: std_in_place_index_t_2_,
        args: RvalueRef<B>,
    ) {
        let args = args.as_pointer();
        std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_::construct_5(
            field_ptr!(this, __all),
            index,
            RvalueRef::bind((args).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __all)));
            }
        });
        field!(this, __index).write(2_u64 as u8);
    }
}
impl std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_ {
    pub fn constructor_2_4(
        this: Ptr<Self>,
        mut index: std_in_place_index_t_4_,
        args: RvalueRef<f64>,
    ) {
        let args = args.as_pointer();
        std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_::construct_6(
            field_ptr!(this, __all),
            index,
            RvalueRef::bind((args).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __all)));
            }
        });
        field!(this, __index).write(4_u64 as u8);
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(64)]
pub struct std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_ {
    #[offset(0)]
    #[byte_size(56)]
    pub __all: std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_,
    #[offset(56)]
    pub __index: u8,
}
impl std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_union_false__int__A__B__std_basic_string_char___double_::constructor_1(
            field_ptr!(this, __all),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __all)));
            }
        });
        field!(this, __index).write((18446744073709551615 as usize) as u8);
    }
    pub fn __reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_::__destroy_7_0 ( LvalueRef::bind(this.clone()) , )
        };
    }
    pub fn __destroy_7_0(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            if (field!(this, __index).read() as u64) == 0_u64 {
                field!(this, __index).write((18446744073709551615 as usize) as u8);
                _ = ({ __cpp2rust_alternative_62(LvalueRef::bind(field_ptr!(this, __all))) })
                    .as_pointer();
            } else {
                {
                    std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_::__destroy_7_1 ( LvalueRef::bind(this.clone()) , )
                };
            }
        }
    }
    pub fn __destroy_7_1(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            if (field!(this, __index).read() as u64) == 1_u64 {
                field!(this, __index).write((18446744073709551615 as usize) as u8);
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    ({ __cpp2rust_alternative_58(LvalueRef::bind(field_ptr!(this, __all))) })
                        .as_pointer(),
                ));
            } else {
                {
                    std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_::__destroy_7_2 ( LvalueRef::bind(this.clone()) , )
                };
            }
        }
    }
    pub fn __destroy_7_2(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            if (field!(this, __index).read() as u64) == 2_u64 {
                field!(this, __index).write((18446744073709551615 as usize) as u8);
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    ({ __cpp2rust_alternative_59(LvalueRef::bind(field_ptr!(this, __all))) })
                        .as_pointer(),
                ));
            } else {
                {
                    std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_::__destroy_7_3 ( LvalueRef::bind(this.clone()) , )
                };
            }
        }
    }
    pub fn __destroy_7_3(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            if (field!(this, __index).read() as u64) == 3_u64 {
                field!(this, __index).write((18446744073709551615 as usize) as u8);
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    ({ __cpp2rust_alternative_60(LvalueRef::bind(field_ptr!(this, __all))) })
                        .as_pointer(),
                ));
            } else {
                {
                    std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_::__destroy_7_4 ( LvalueRef::bind(this.clone()) , )
                };
            }
        }
    }
    pub fn __destroy_7_4(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            if (field!(this, __index).read() as u64) == 4_u64 {
                field!(this, __index).write((18446744073709551615 as usize) as u8);
                _ = ({ __cpp2rust_alternative_61(LvalueRef::bind(field_ptr!(this, __all))) })
                    .as_pointer();
            } else {
                {
                    std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_::__destroy_7_5 ( LvalueRef::bind(this.clone()) , )
                };
            }
        }
    }
    pub fn __destroy_7_5(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {}
    }
}
impl Destructible
    for std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_
{
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        {
            std___cpp2rust_variant_storage_false__int__A__B__std_basic_string_char___double_::__reset ( LvalueRef::bind(this.clone()) , )
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __all)));
    }
}
impl std___cpp2rust_variant_storage_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___ { pub  fn constructor_2_1(this: Ptr<Self>, mut index: std_in_place_index_t_0_ , ) { std___cpp2rust_union_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___::construct_1(field_ptr!(this, __all), index ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __all)));
 } }); field!(this, __index).write(  0_u64 as u8   ); } }
#[derive(TypeTraits, CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_variant_storage_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __all:
        std___cpp2rust_union_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___,
    #[offset(8)]
    pub __index: u8,
}
impl std___cpp2rust_variant_storage_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_union_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___::constructor_1(field_ptr!(this, __all)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __all)));
 } }); field!(this, __index).write(  (18446744073709551615 as usize ) as u8   ); } pub fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_variant_storage_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___::__destroy_7_0 ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn __destroy_7_0 ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); { if   ( field!(this , __index).read() as u64 ) == 0_u64   { ;
;
field!(this , __index) .write(   (18446744073709551615 as usize ) as u8   ) ;
_ = (  { __cpp2rust_alternative_90 ( LvalueRef ::bind ( field_ptr!(this , __all) ) , ) }   ).as_pointer() ;
} else {   { std___cpp2rust_variant_storage_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___::__destroy_7_1 ( LvalueRef::bind(this.clone()) , ) }   ;
} } } pub fn __destroy_7_1 ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); { if   ( field!(this , __index).read() as u64 ) == 1_u64   { ;
;
field!(this , __index) .write(   (18446744073709551615 as usize ) as u8   ) ;
_ = (  { __cpp2rust_alternative_89 ( LvalueRef ::bind ( field_ptr!(this , __all) ) , ) }   ).as_pointer() ;
} else {   { std___cpp2rust_variant_storage_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___::__destroy_7_2 ( LvalueRef::bind(this.clone()) , ) }   ;
} } } pub fn __destroy_7_2 ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); { if   ( field!(this , __index).read() as u64 ) == 2_u64   { ;
;
field!(this , __index) .write(   (18446744073709551615 as usize ) as u8   ) ;
  { <std_unique_ptr_int__std_default_delete_int__ as Destructible>::destroy ( LvalueRef::bind((  { __cpp2rust_alternative_88 ( LvalueRef ::bind ( field_ptr!(this , __all) ) , ) }   ).as_pointer() ) , ) }   ;
} else {   { std___cpp2rust_variant_storage_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___::__destroy_7_3 ( LvalueRef::bind(this.clone()) , ) }   ;
} } } pub fn __destroy_7_3 ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); { } } }
impl Destructible for std___cpp2rust_variant_storage_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer();   { std___cpp2rust_variant_storage_false__std_monostate__T__std_unique_ptr_int__std_default_delete_int___::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __all)));
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_variant_storage_true__int__char_ {
    #[offset(0)]
    #[byte_size(4)]
    pub __all: std___cpp2rust_union_true__int__char_,
    #[offset(4)]
    pub __index: u8,
}
impl std___cpp2rust_variant_storage_true__int__char_ {}
impl std_variant_int__A__B__std_basic_string_char___double_ {}
impl std_variant_int__A__B__std_basic_string_char___double_ {}
impl std_variant_int__A__B__std_basic_string_char___double_ {}
impl std_variant_int__A__B__std_basic_string_char___double_ {}
impl std_variant_int__A__B__std_basic_string_char___double_ {}
impl std_variant_int__A__B__std_basic_string_char___double_ {}
impl std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___ {}
pub fn get_211(
    v: LvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
) -> LvalueRef<A> {
    let v = v.as_pointer();
    if ({
        std_variant_int__A__B__std_basic_string_char___double_::index(LvalueRef::bind((v).clone()))
    }) != (1_u64 as usize)
    {
        {
            throwing___throw_bad_variant_access_212()
        };
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_58(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .as_pointer(),
    );
}
pub fn get_213(
    v: LvalueRef<std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___>,
) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
    let v = v.as_pointer();
    if ({
        std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___::index(
            LvalueRef::bind((v).clone()),
        )
    }) != (2_u64 as usize)
    {
        {
            throwing___throw_bad_variant_access_212()
        };
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_88(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .as_pointer(),
    );
}
pub fn get_214(
    v: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
) -> LvalueRef<Const<i32>> {
    let v = v.const_cast();
    if ({
        std_variant_int__A__B__std_basic_string_char___double_::index(LvalueRef::bind((v).clone()))
    }) != (0_u64 as usize)
    {
        {
            throwing___throw_bad_variant_access_212()
        };
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_63(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .const_cast(),
    );
}
pub fn get_215(
    v: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
) -> LvalueRef<Const<f64>> {
    let v = v.const_cast();
    if ({
        std_variant_int__A__B__std_basic_string_char___double_::index(LvalueRef::bind((v).clone()))
    }) != (4_u64 as usize)
    {
        {
            throwing___throw_bad_variant_access_212()
        };
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_67(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .const_cast(),
    );
}
pub fn get_216(
    v: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
) -> LvalueRef<Const<Vec<i8>>> {
    let v = v.const_cast();
    if ({
        std_variant_int__A__B__std_basic_string_char___double_::index(LvalueRef::bind((v).clone()))
    }) != (3_u64 as usize)
    {
        {
            throwing___throw_bad_variant_access_212()
        };
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_66(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .const_cast(),
    );
}
pub fn get_217(
    v: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
) -> LvalueRef<Const<B>> {
    let v = v.const_cast();
    if ({
        std_variant_int__A__B__std_basic_string_char___double_::index(LvalueRef::bind((v).clone()))
    }) != (2_u64 as usize)
    {
        {
            throwing___throw_bad_variant_access_212()
        };
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_65(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .const_cast(),
    );
}
pub fn get_218(
    v: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
) -> LvalueRef<Const<A>> {
    let v = v.const_cast();
    if ({
        std_variant_int__A__B__std_basic_string_char___double_::index(LvalueRef::bind((v).clone()))
    }) != (1_u64 as usize)
    {
        {
            throwing___throw_bad_variant_access_212()
        };
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_64(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .const_cast(),
    );
}
pub fn get_219(
    v: LvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
) -> LvalueRef<A> {
    let v = v.as_pointer();
    return LvalueRef::bind(({ get_211(LvalueRef::bind((v).clone())) }).as_pointer());
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_visitor_void__1_ {}
impl std___cpp2rust_visitor_void__1_ {
    pub fn visit_1_class__lambda_at_variant_of_objects_cpp_29_7__const_class_std_variant_int__struct_A__struct_B__class_std_basic_string_char___double__ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) {
        let f = f.as_pointer();
        let v = v.const_cast();
        {
            std___cpp2rust_visitor_void__1_::visit_from_2_0_class__lambda_at_variant_of_objects_cpp_29_7__const_class_std_variant_int__struct_A__struct_B__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , )
        };
        return;
    }
    pub fn visit_from_2_0_class__lambda_at_variant_of_objects_cpp_29_7__const_class_std_variant_int__struct_A__struct_B__class_std_basic_string_char___double__ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) {
        let f = f.as_pointer();
        let v = v.const_cast();
        {
            if ({
                std_variant_int__A__B__std_basic_string_char___double_::index(LvalueRef::bind(
                    (v).clone(),
                ))
            }) != (0_u64 as usize)
            {
                {
                    std___cpp2rust_visitor_void__1_::visit_from_2_1_class__lambda_at_variant_of_objects_cpp_29_7__const_class_std_variant_int__struct_A__struct_B__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , )
                };
                return;
            }
        }
        ({
            std___cpp2rust_visitor_void__0_::visit_1_class__lambda_at_variant_of_objects_cpp_29_7__const_int_ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (  { get_214 ( LvalueRef ::bind ( (v ).clone() ) , ) }   ).const_cast() ) , )
        });
        return;
    }
    pub fn visit_from_2_1_class__lambda_at_variant_of_objects_cpp_29_7__const_class_std_variant_int__struct_A__struct_B__class_std_basic_string_char___double__ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) {
        let f = f.as_pointer();
        let v = v.const_cast();
        {
            if ({
                std_variant_int__A__B__std_basic_string_char___double_::index(LvalueRef::bind(
                    (v).clone(),
                ))
            }) != (1_u64 as usize)
            {
                {
                    std___cpp2rust_visitor_void__1_::visit_from_2_2_class__lambda_at_variant_of_objects_cpp_29_7__const_class_std_variant_int__struct_A__struct_B__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , )
                };
                return;
            }
        }
        ({
            std___cpp2rust_visitor_void__0_::visit_1_class__lambda_at_variant_of_objects_cpp_29_7__const_struct_A_ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (  { get_218 ( LvalueRef ::bind ( (v ).clone() ) , ) }   ).const_cast() ) , )
        });
        return;
    }
    pub fn visit_from_2_2_class__lambda_at_variant_of_objects_cpp_29_7__const_class_std_variant_int__struct_A__struct_B__class_std_basic_string_char___double__ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) {
        let f = f.as_pointer();
        let v = v.const_cast();
        {
            if ({
                std_variant_int__A__B__std_basic_string_char___double_::index(LvalueRef::bind(
                    (v).clone(),
                ))
            }) != (2_u64 as usize)
            {
                {
                    std___cpp2rust_visitor_void__1_::visit_from_2_3_class__lambda_at_variant_of_objects_cpp_29_7__const_class_std_variant_int__struct_A__struct_B__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , )
                };
                return;
            }
        }
        ({
            std___cpp2rust_visitor_void__0_::visit_1_class__lambda_at_variant_of_objects_cpp_29_7__const_struct_B_ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (  { get_217 ( LvalueRef ::bind ( (v ).clone() ) , ) }   ).const_cast() ) , )
        });
        return;
    }
    pub fn visit_from_2_3_class__lambda_at_variant_of_objects_cpp_29_7__const_class_std_variant_int__struct_A__struct_B__class_std_basic_string_char___double__ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) {
        let f = f.as_pointer();
        let v = v.const_cast();
        {
            if ({
                std_variant_int__A__B__std_basic_string_char___double_::index(LvalueRef::bind(
                    (v).clone(),
                ))
            }) != (3_u64 as usize)
            {
                {
                    std___cpp2rust_visitor_void__1_::visit_from_2_4_class__lambda_at_variant_of_objects_cpp_29_7__const_class_std_variant_int__struct_A__struct_B__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , )
                };
                return;
            }
        }
        ({
            std___cpp2rust_visitor_void__0_::visit_1_class__lambda_at_variant_of_objects_cpp_29_7__const_class_std_basic_string_char__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (  { get_216 ( LvalueRef ::bind ( (v ).clone() ) , ) }   ).const_cast() ) , )
        });
        return;
    }
    pub fn visit_from_2_4_class__lambda_at_variant_of_objects_cpp_29_7__const_class_std_variant_int__struct_A__struct_B__class_std_basic_string_char___double__ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
    ) {
        let f = f.as_pointer();
        let v = v.const_cast();
        {}
        ({
            std___cpp2rust_visitor_void__0_::visit_1_class__lambda_at_variant_of_objects_cpp_29_7__const_double_ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (  { get_215 ( LvalueRef ::bind ( (v ).clone() ) , ) }   ).const_cast() ) , )
        });
        return;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_visitor_void__0_ {}
impl std___cpp2rust_visitor_void__0_ {
    pub fn visit_1_class__lambda_at_variant_of_objects_cpp_29_7__const_double_ref(
        f: RvalueRef<FnPtr<Generic>>,
        args: LvalueRef<Const<f64>>,
    ) {
        let f = f.as_pointer();
        let args = args.const_cast();
        {
            {
                __invoke_8(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            };
        }
    }
    pub fn visit_1_class__lambda_at_variant_of_objects_cpp_29_7__const_class_std_basic_string_char__ref(
        f: RvalueRef<FnPtr<Generic>>,
        args: LvalueRef<Const<Vec<i8>>>,
    ) {
        let f = f.as_pointer();
        let args = args.const_cast();
        {
            {
                __invoke_9(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            };
        }
    }
    pub fn visit_1_class__lambda_at_variant_of_objects_cpp_29_7__const_struct_B_ref(
        f: RvalueRef<FnPtr<Generic>>,
        args: LvalueRef<Const<B>>,
    ) {
        let f = f.as_pointer();
        let args = args.const_cast();
        {
            {
                __invoke_10(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            };
        }
    }
    pub fn visit_1_class__lambda_at_variant_of_objects_cpp_29_7__const_struct_A_ref(
        f: RvalueRef<FnPtr<Generic>>,
        args: LvalueRef<Const<A>>,
    ) {
        let f = f.as_pointer();
        let args = args.const_cast();
        {
            {
                __invoke_11(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            };
        }
    }
    pub fn visit_1_class__lambda_at_variant_of_objects_cpp_29_7__const_int_ref(
        f: RvalueRef<FnPtr<Generic>>,
        args: LvalueRef<Const<i32>>,
    ) {
        let f = f.as_pointer();
        let args = args.const_cast();
        {
            {
                __invoke_7(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            };
        }
    }
}
pub fn visit_220(
    f: RvalueRef<FnPtr<Generic>>,
    variants: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
) {
    let f = f.as_pointer();
    let variants = variants.const_cast();
    if ({
        std_variant_int__A__B__std_basic_string_char___double_::valueless_by_exception(
            LvalueRef::bind((variants).clone()),
        )
    }) || (false)
    {
        {
            throwing___throw_bad_variant_access_212()
        };
    }
    ({
        std___cpp2rust_visitor_void__1_::visit_1_class__lambda_at_variant_of_objects_cpp_29_7__const_class_std_variant_int__struct_A__struct_B__class_std_basic_string_char___double__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (variants ).clone() ) , )
    });
    return;
}
pub fn swap_221(
    a: LvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
    b: LvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    {
        std_variant_int__A__B__std_basic_string_char___double_::swap(
            LvalueRef::bind((a).clone()),
            LvalueRef::bind((b).clone()),
        )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct A {
    #[offset(0)]
    #[byte_size(32)]
    pub s: Vec<i8>,
    #[offset(32)]
    pub k: i32,
}
impl A {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<A>) {
        let _a0 = _a0.as_pointer();
        field!(this, s).write(field!(_a0, s).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, s)));
            }
        });
        field!(this, k).write({ (*_a0.upgrade().deref()).k });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, s).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, s)));
            }
        });
        field!(this, k).write(0_i32);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct B {
    #[offset(0)]
    #[byte_size(32)]
    pub s: Vec<i8>,
    #[offset(32)]
    #[byte_size(24)]
    pub v: CxxVector<i32>,
}
impl B {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<B>) {
        let _a0 = _a0.as_pointer();
        field!(this, s).write(field!(_a0, s).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, s)));
            }
        });
        CxxVector::construct(field_ptr!(this, v), ((field_ptr!(_a0, v)).bind_rvalue(),));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, v)));
            }
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, s).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, s)));
            }
        });
        CxxVector::construct(field_ptr!(this, v), ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, v)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(1)]
pub struct T {}
impl T {
    pub fn constructor_1(this: Ptr<Self>, mut i: i32) {
        if i != 0 {
            ::libcc2rs::throw(Ptr::alloc(i), "int", [("i", |__p| Box::new(__p))]);
        }
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<T>>) {
        let _a0 = _a0.const_cast();
        ::libcc2rs::throw(Ptr::alloc(2), "int", [("i", |__p| Box::new(__p))]);
    }
}
pub fn show_222(v: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>) {
    let v = v.const_cast();
    {
        temporary!(__tmp_10: Value<FnPtr<Generic> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_10 = Rc::new(RefCell::new(lambda!(
                    Generic,
                    {},
                    |x: LvalueRef<Const<i32>>| {
                        let x = x.const_cast();
                        {
                            {
                                {
                                    printf!(b"n %g\n", (x.read()) as f64);
                                }
                            }
                        }
                    },
                    |x: LvalueRef<Const<f64>>| {
                        let x = x.const_cast();
                        {
                            {
                                {
                                    printf!(b"n %g\n", x.read());
                                }
                            }
                        }
                    },
                    |x: LvalueRef<Const<Vec<i8>>>| {
                        let x = x.const_cast();
                        {
                            {
                                {
                                    printf!(b"s %s\n", x.decay());
                                }
                            }
                        }
                    },
                    |x: LvalueRef<Const<B>>| {
                        let x = x.const_cast();
                        {
                            {
                                printf!(
                                    b"B %s %zu\n",
                                    field_ref!(x, s).decay(),
                                    ((*x.upgrade().deref()).v).size()
                                );
                            }
                        }
                    },
                    |x: LvalueRef<Const<A>>| {
                        let x = x.const_cast();
                        {
                            printf!(b"A %s %d\n", field_ref!(x, s).decay(), field!(x, k).read());
                        }
                    }
                )))
            );
            visit_220(
                RvalueRef::bind(__tmp_10.as_pointer()),
                LvalueRef::bind((v).clone()),
            )
        }
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(
        v,
        std_variant_int__A__B__std_basic_string_char___double_::construct_1()
    );
    {
        show_222(LvalueRef::bind(v.as_pointer()))
    };
    {
        temporary!(__tmp_11: Value<A > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_11 = Rc::new(RefCell::new(A {
                    s: {
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    },
                    k: 1,
                }))
            );
            std_variant_int__A__B__std_basic_string_char___double_ :: operator_assign_11_struct_A_0_1_0 ( LvalueRef::bind(v .as_pointer() ) , RvalueRef ::bind ( __tmp_11.as_pointer() ) , )
        }
    };
    {
        show_222(LvalueRef::bind(v.as_pointer()))
    };
    object!(
        w,
        std_variant_int__A__B__std_basic_string_char___double_::constructor_2(LvalueRef::bind(
            v.as_pointer()
        ))
    );
    match (field_ref!(
        ({ get_219(LvalueRef::bind(w.as_pointer()),) }).as_pointer(),
        s
    )
    .as_pointer(),)
    {
        (__tmp_12,) => {
            let __s = (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
            __tmp_12.with_mut(|__v: &mut Vec<i8>| __v.append_chars(&__s));
        }
    };
    {
        show_222(LvalueRef::bind(w.as_pointer()))
    };
    {
        show_222(LvalueRef::bind(v.as_pointer()))
    };
    {
        temporary!(__tmp_13: Value<B > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_13, {
                (field_ptr!(__tmp_13.as_pointer(), s)).write({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"bb")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                });
                let _unwind = ::libcc2rs::UnwindGuard::new({
                    let __field = field_ptr!(__tmp_13.as_pointer(), s);
                    move || {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__field.offset(0)));
                    }
                });
                CxxVector::construct(
                    field_ptr!(__tmp_13.as_pointer(), v),
                    (((Rc::new(RefCell::new(CxxInitializerList::new(
                        (Rc::new(RefCell::new(Box::<[_]>::from([1, 2])))).decay(),
                        2,
                    ))))
                    .as_pointer())
                    .bind_parameter_object(),),
                );
                let _unwind = ::libcc2rs::UnwindGuard::new({
                    let __field = field_ptr!(__tmp_13.as_pointer(), v);
                    move || {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__field.offset(0)));
                    }
                });
            });
            std_variant_int__A__B__std_basic_string_char___double_ :: operator_assign_11_struct_B_0_2_0 ( LvalueRef::bind(v .as_pointer() ) , RvalueRef ::bind ( __tmp_13.as_pointer() ) , )
        }
    };
    {
        show_222(LvalueRef::bind(v.as_pointer()))
    };
    {
        swap_221(
            LvalueRef::bind(v.as_pointer()),
            LvalueRef::bind(w.as_pointer()),
        )
    };
    {
        show_222(LvalueRef::bind(v.as_pointer()))
    };
    {
        show_222(LvalueRef::bind(w.as_pointer()))
    };
    std_variant_int__A__B__std_basic_string_char___double_ :: operator_assign_11_const_char__ref_arr4arr_0_3_0 ( LvalueRef::bind(w .as_pointer() ) , Ptr::<i8 >::from_string_literal(b"str" ) , ) ;
    {
        show_222(LvalueRef::bind(w.as_pointer()))
    };
    assign!(w = v);
    {
        show_222(LvalueRef::bind(w.as_pointer()))
    };
    {
        temporary!(__tmp_14: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_14 = Rc::new(RefCell::new(2.5_f64)));
            std_variant_int__A__B__std_basic_string_char___double_::operator_assign_11_double_0_4_0(
                LvalueRef::bind(v.as_pointer()),
                RvalueRef::bind(__tmp_14.as_pointer()),
            )
        }
    };
    {
        show_222(LvalueRef::bind(v.as_pointer()))
    };
    {
        std_variant_int__A__B__std_basic_string_char___double_::swap(
            LvalueRef::bind(v.as_pointer()),
            LvalueRef::bind(w.as_pointer()),
        )
    };
    {
        show_222(LvalueRef::bind(v.as_pointer()))
    };
    {
        show_222(LvalueRef::bind(w.as_pointer()))
    };
    object!(
        all,
        CxxVector<std_variant_int__A__B__std_basic_string_char___double_>,
        |all| {
            temporary!(__tmp_16: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_17: Value<A > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_18: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_19: Value<B > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_20: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_15: Value<Box<[ std_variant_int__A__B__std_basic_string_char___double_ ]> > = Rc::new(RefCell::new((0..5).map(|_| ZeroInitialization::zero_init()).collect())));
            CxxVector::construct(
                all.clone(),
                (((Rc::new(RefCell::new(CxxInitializerList::new(
                    temporary!(__tmp_15, {
                        let mut _elements = ::libcc2rs::ElementsGuard::new({
                            let __first = __tmp_15.as_pointer().decay().offset(0);
                            move |__i| {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(
                                    __first.offset(__i),
                                ));
                            }
                        });
                        std_variant_int__A__B__std_basic_string_char___double_::constructor_4_5(
                            __tmp_15.as_pointer().decay().offset(0),
                            RvalueRef::bind(temporary!(__tmp_16 = Rc::new(RefCell::new(1)))),
                        );
                        _elements.constructed();
                        std_variant_int__A__B__std_basic_string_char___double_::constructor_4_2(
                            __tmp_15.as_pointer().decay().offset(1),
                            RvalueRef::bind(temporary!(
                                __tmp_17 = Rc::new(RefCell::new(A {
                                    s: {
                                        let mut __bytes =
                                            (Ptr::<i8>::from_string_literal(b"x")).to_c_bytes();
                                        __bytes.push(0);
                                        __bytes
                                    },
                                    k: 2,
                                }))
                            )),
                        );
                        _elements.constructed();
                        std_variant_int__A__B__std_basic_string_char___double_::constructor_4_6(
                            __tmp_15.as_pointer().decay().offset(2),
                            RvalueRef::bind(temporary!(
                                __tmp_18 = Rc::new(RefCell::new({
                                    let mut __bytes =
                                        (Ptr::<i8>::from_string_literal(b"y")).to_c_bytes();
                                    __bytes.push(0);
                                    __bytes
                                }))
                            )),
                        );
                        _elements.constructed();
                        std_variant_int__A__B__std_basic_string_char___double_::constructor_4_3(
                            __tmp_15.as_pointer().decay().offset(3),
                            RvalueRef::bind(temporary!(__tmp_19, {
                                (field_ptr!(__tmp_19.as_pointer(), s)).write({
                                    let mut __bytes =
                                        (Ptr::<i8>::from_string_literal(b"z")).to_c_bytes();
                                    __bytes.push(0);
                                    __bytes
                                });
                                let _unwind = ::libcc2rs::UnwindGuard::new({
                                    let __field = field_ptr!(__tmp_19.as_pointer(), s);
                                    move || {
                                        Destructible::destroy(ReferenceBinding::bind_lvalue(
                                            __field.offset(0),
                                        ));
                                    }
                                });
                                CxxVector::construct(field_ptr!(__tmp_19.as_pointer(), v), ());
                                let _unwind = ::libcc2rs::UnwindGuard::new({
                                    let __field = field_ptr!(__tmp_19.as_pointer(), v);
                                    move || {
                                        Destructible::destroy(ReferenceBinding::bind_lvalue(
                                            __field.offset(0),
                                        ));
                                    }
                                });
                            })),
                        );
                        _elements.constructed();
                        std_variant_int__A__B__std_basic_string_char___double_::constructor_4_4(
                            __tmp_15.as_pointer().decay().offset(4),
                            RvalueRef::bind(temporary!(__tmp_20 = Rc::new(RefCell::new(3_f64)))),
                        );
                        _elements.constructed();
                    })
                    .decay(),
                    5,
                ))))
                .as_pointer())
                .bind_parameter_object(),),
            )
        }
    );
    {
        let __begin1: Value<
            RandomAccessIterator<std_variant_int__A__B__std_basic_string_char___double_>,
        > = Rc::new(RefCell::new((*all.borrow()).begin()));
        let __end1: Value<
            RandomAccessIterator<std_variant_int__A__B__std_basic_string_char___double_>,
        > = Rc::new(RefCell::new((*all.borrow()).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let x: Ptr<std_variant_int__A__B__std_basic_string_char___double_> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            {
                show_222(LvalueRef::bind((x).clone()))
            };
        }
    }
    {
        temporary!(__tmp_23: Value<RandomAccessIterator<std_variant_int__A__B__std_basic_string_char___double_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_22: Value<RandomAccessIterator<std_variant_int__A__B__std_basic_string_char___double_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_21: Value<RandomAccessIterator<std_variant_int__A__B__std_basic_string_char___double_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase(
            (all.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_21,
                Constructor::construct(
                    __tmp_21.as_pointer(),
                    ((temporary!(__tmp_22, {
                        let __n: Value<isize> = Rc::new(RefCell::new(1_isize));
                        Addition::addition(
                            __tmp_22.as_pointer(),
                            (temporary!(__tmp_23 = Rc::new(RefCell::new((*all.borrow()).begin()))))
                                .bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        )
    };
    {
        let __begin1: Value<
            RandomAccessIterator<std_variant_int__A__B__std_basic_string_char___double_>,
        > = Rc::new(RefCell::new((*all.borrow()).begin()));
        let __end1: Value<
            RandomAccessIterator<std_variant_int__A__B__std_basic_string_char___double_>,
        > = Rc::new(RefCell::new((*all.borrow()).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let x: Ptr<std_variant_int__A__B__std_basic_string_char___double_> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            {
                show_222(LvalueRef::bind((x).clone()))
            };
        }
    }
    object!(
        t,
        std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___::construct_1()
    );
    match ::libcc2rs::catch::<()>(&["i"], || {
        {
            temporary!(__tmp_24: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_24 = Rc::new(RefCell::new(3)));
                std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___::emplace_12_1_int_0 ( LvalueRef::bind(t .as_pointer() ) , RvalueRef ::bind ( __tmp_24.as_pointer() ) , )
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                let mut i: i32 = __thrown.read();
                printf!(
                    b"%d %d %zu\n",
                    i,
                    ({
                        std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___::valueless_by_exception ( LvalueRef::bind(t .as_pointer() ) , )
                    }) as i32,
                    {
                        std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___::index ( LvalueRef::bind(t .as_pointer() ) , )
                    }
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    {
        temporary!(__tmp_26: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_25: Value<std_unique_ptr_int__std_default_delete_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_25, {
                temporary!(__tmp_26 = Rc::new(RefCell::new(4)));
                make_unique_6(
                    __tmp_25.as_pointer(),
                    RvalueRef::bind(__tmp_26.as_pointer()),
                )
            });
            std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___ :: operator_assign_11_class_std_unique_ptr_int__0_2_0 ( LvalueRef::bind(t .as_pointer() ) , RvalueRef ::bind ( __tmp_25.as_pointer() ) , )
        }
    };
    printf!(
        b"%d\n",
        ({
            std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
                ({ get_213(LvalueRef::bind(t.as_pointer())) }).as_pointer(),
            ))
        })
        .as_pointer()
        .read()
    );
    object!(
        u,
        std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___::constructor_3(
            RvalueRef::bind(t.as_pointer())
        )
    );
    printf!(
        b"%zu %d\n",
        {
            std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___::index(
                LvalueRef::bind(u.as_pointer()),
            )
        },
        ({
            operator_eq_5(
                LvalueRef::bind(({ get_213(LvalueRef::bind(t.as_pointer())) }).as_pointer()),
                Ptr::<()>::null().to_any(),
            )
        }) as i32
    );
    const _: () = assert!(
        true,
        "sizeof(std::variant<int, char>) == 8 &&\n                std::is_trivially_copyable_v<std::variant<int, char>>"
    );;
    0
}
pub fn allocator_max_size_223(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub fn allocator_max_size_224(
    _a0: LvalueRef<Const<CxxAllocator<std_variant_int__A__B__std_basic_string_char___double_>>>,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(64usize as u64)
        as usize;
}
pub fn allocator_construct_225(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: Ptr<i32>,
    args: LvalueRef<Const<i32>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_226(
    _a0: LvalueRef<CxxAllocator<std_variant_int__A__B__std_basic_string_char___double_>>,
    mut object: Ptr<std_variant_int__A__B__std_basic_string_char___double_>,
    args: LvalueRef<Const<std_variant_int__A__B__std_basic_string_char___double_>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any())
            .reinterpret_cast::<std_variant_int__A__B__std_basic_string_char___double_>();
        std_variant_int__A__B__std_basic_string_char___double_::constructor_2(
            __p.clone(),
            LvalueRef::bind((args).clone()),
        );
        __p
    };
}
pub fn allocator_construct_227(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: Ptr<i32>,
    args: RvalueRef<i32>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_228(
    _a0: LvalueRef<CxxAllocator<std_variant_int__A__B__std_basic_string_char___double_>>,
    mut object: Ptr<std_variant_int__A__B__std_basic_string_char___double_>,
    args: RvalueRef<std_variant_int__A__B__std_basic_string_char___double_>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any())
            .reinterpret_cast::<std_variant_int__A__B__std_basic_string_char___double_>();
        std_variant_int__A__B__std_basic_string_char___double_::constructor_3(
            __p.clone(),
            RvalueRef::bind((args).clone()),
        );
        __p
    };
}
pub fn allocator_destroy_229(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_230(
    _a0: LvalueRef<CxxAllocator<std_variant_int__A__B__std_basic_string_char___double_>>,
    mut object: Ptr<std_variant_int__A__B__std_basic_string_char___double_>,
) {
    let _a0 = _a0.as_pointer();
    Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
}
pub fn throwing_allocator_allocate_231(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    if n > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<i32>() as u64)
        as usize)
    {
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<std_bad_array_new_length as ZeroInitialization>::zero_init());
                std_bad_array_new_length::constructor_1(__p.clone());
                __p
            },
            "std::bad_array_new_length",
            [
                ("St20bad_array_new_length", |__p| Box::new(__p)),
                ("St9bad_alloc", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                }),
                ("St9exception", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))
                }),
            ],
        );
    }
    if n > (((1_usize << 47) as u64).wrapping_div(::std::mem::size_of::<i32>() as u64) as usize) {
        {
            throwing___throw_bad_alloc_232()
        };
    }
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn throwing_allocator_allocate_233(
    self_: LvalueRef<CxxAllocator<std_variant_int__A__B__std_basic_string_char___double_>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<std_variant_int__A__B__std_basic_string_char___double_> {
    let self_ = self_.as_pointer();
    if n > ((9223372036854775807_usize as u64).wrapping_div(64usize as u64) as usize) {
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<std_bad_array_new_length as ZeroInitialization>::zero_init());
                std_bad_array_new_length::constructor_1(__p.clone());
                __p
            },
            "std::bad_array_new_length",
            [
                ("St20bad_array_new_length", |__p| Box::new(__p)),
                ("St9bad_alloc", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                }),
                ("St9exception", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))
                }),
            ],
        );
    }
    if n > (((1_usize << 47) as u64).wrapping_div(64usize as u64) as usize) {
        {
            throwing___throw_bad_alloc_232()
        };
    }
    return <CxxAllocator<std_variant_int__A__B__std_basic_string_char___double_ > as Cpp17Allocator>::allocate(((self_ ).clone()).bind_lvalue(),  n  ) ;
}
pub fn throwing___throw_bad_alloc_232() {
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
}
pub fn throwing___throw_bad_variant_access_212() {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_bad_variant_access as ZeroInitialization>::zero_init());
            std_bad_variant_access::constructor_1(__p.clone());
            __p
        },
        "std::bad_variant_access",
        [
            ("St18bad_variant_access", |__p| Box::new(__p)),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
        ],
    );
}
pub fn allocator_operator_EqualEqual_234(
    _a0: LvalueRef<Const<CxxAllocator<i32>>>,
    _a1: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
impl Constructor<(RvalueRef<Self>,)> for A {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        A::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for B {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        B::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_variant_int__A__B__std_basic_string_char___double_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        std_variant_int__A__B__std_basic_string_char___double_::constructor_2(
            __return.clone(),
            LvalueRef::bind((args).clone()),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_variant_int__A__B__std_basic_string_char___double_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_variant_int__A__B__std_basic_string_char___double_::constructor_3(
            __return.clone(),
            RvalueRef::bind((args).clone()),
        );
    }
}
impl Destructible for std___cpp2rust_union_false__T__std_unique_ptr_int__std_default_delete_int___ {
    fn destroy(this: LvalueRef<Self>) {
        unreachable!(
            "std___cpp2rust_union_false__T__std_unique_ptr_int__std_default_delete_int___::destroy is never defined"
        )
    }
}
impl Destructible for std___cpp2rust_union_false__std_unique_ptr_int__std_default_delete_int___ {
    fn destroy(this: LvalueRef<Self>) {
        unreachable!(
            "std___cpp2rust_union_false__std_unique_ptr_int__std_default_delete_int___::destroy is never defined"
        )
    }
}
impl MoveAssignable
    for std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_variant_std_monostate__T__std_unique_ptr_int__std_default_delete_int___::move_assign is never defined"
        )
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_0.with(|_| ());
    let _ = in_place_index_1.with(|_| ());
    let _ = in_place_index_2.with(|_| ());
    let _ = in_place_index_3.with(|_| ());
    let _ = in_place_index_4.with(|_| ());
    let _ = variant_npos_26.with(|_| ());
    let _ = __trivial_28.with(|_| ());
    let _ = __copies_34.with(|_| ());
    let _ = __moves_40.with(|_| ());
    let _ = __copy_assigns_46.with(|_| ());
    let _ = __move_assigns_52.with(|_| ());
    let _ = __trivial_68.with(|_| ());
    let _ = __copies_72.with(|_| ());
    let _ = __moves_76.with(|_| ());
    let _ = __copy_assigns_80.with(|_| ());
    let _ = __move_assigns_84.with(|_| ());
    let _ = __trivial_91.with(|_| ());
    let _ = __copies_93.with(|_| ());
    let _ = __moves_95.with(|_| ());
    let _ = __copy_assigns_97.with(|_| ());
    let _ = __move_assigns_99.with(|_| ());
    let _ = variant_size_v_101.with(|_| ());
    let _ = __cpp2rust_moves_into_variant_105.with(|_| ());
    let _ = __cpp2rust_moves_into_variant_107.with(|_| ());
    let _ = __cpp2rust_moves_into_variant_108.with(|_| ());
    let _ = __cpp2rust_moves_into_variant_110.with(|_| ());
    let _ = __cpp2rust_moves_into_variant_111.with(|_| ());
    let _ = __cpp2rust_moves_into_variant_112.with(|_| ());
    let _ = __cpp2rust_moves_into_variant_113.with(|_| ());
    let _ = __cpp2rust_is_made_first_115.with(|_| ());
    let _ = __cpp2rust_is_made_first_119.with(|_| ());
    let _ = __cpp2rust_is_made_first_123.with(|_| ());
    let _ = __cpp2rust_is_made_first_127.with(|_| ());
    let _ = __cpp2rust_is_made_first_131.with(|_| ());
    let _ = __cpp2rust_is_made_first_135.with(|_| ());
    let _ = __cpp2rust_is_made_first_139.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_33.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_32.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_31.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_30.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_29.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_71.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_70.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_69.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_92.with(|_| ());
}
