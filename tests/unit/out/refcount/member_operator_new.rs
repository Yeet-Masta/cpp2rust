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
pub struct std_default_delete_Shape_ {}
impl std_default_delete_Shape_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<Shape>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(8usize > 0_usize, "sizeof(T) > 0");;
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
pub struct std_default_delete_Item_ {}
impl std_default_delete_Item_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<Item>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(40usize > 0_usize, "sizeof(T) > 0");;
        {
            let __p = (p).clone();
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.offset(0)));
                {
                    Pooled_Item_::operator_delete(__p.to_any(), (40_usize) as usize)
                };
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Shape>,
}
impl std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<Shape>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Shape>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_Shape_> =
            Rc::new(RefCell::new(<std_default_delete_Shape_>::default()));
        std_default_delete_Shape_::operator_call(
            LvalueRef::bind(deleter.as_pointer()),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_Item_ptr__std_default_delete_Item___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Item>,
}
impl std___unique_ptr_data_Item_ptr__std_default_delete_Item___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<Item>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Item>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_Item_> =
            Rc::new(RefCell::new(<std_default_delete_Item_>::default()));
        std_default_delete_Item_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
}
impl std_unique_ptr_Shape__std_default_delete_Shape__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Shape>) {
        std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_Shape__std_default_delete_Shape__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_,
}
impl std_unique_ptr_Shape__std_default_delete_Shape__ {
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Shape> {
        let this = this.const_cast();
        return field!(field!(this, data_), pointer_).cloned();
    }
}
impl Destructible for std_unique_ptr_Shape__std_default_delete_Shape__ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    field!(field!(this, data_), pointer_).cloned(),
                )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Shape>::null());
    }
}
impl std_unique_ptr_Item__std_default_delete_Item__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Item>) {
        std___unique_ptr_data_Item_ptr__std_default_delete_Item___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_Item__std_default_delete_Item__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_Item_ptr__std_default_delete_Item___true_,
}
impl std_unique_ptr_Item__std_default_delete_Item__ {
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Item> {
        let this = this.const_cast();
        return field!(field!(this, data_), pointer_).cloned();
    }
}
impl Destructible for std_unique_ptr_Item__std_default_delete_Item__ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_Item_ptr__std_default_delete_Item___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    field!(field!(this, data_), pointer_).cloned(),
                )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Item>::null());
    }
}
pub fn make_unique_0(
    __return: Ptr<std_unique_ptr_Item__std_default_delete_Item__>,
    args_0: Ptr<i8>,
    args_1: RvalueRef<i32>,
) {
    let args_1 = args_1.as_pointer();
    {
        temporary!(__tmp_0: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_unique_ptr_Item__std_default_delete_Item__::constructor_3_1(__return.clone(), {
            let __m = { Pooled_Item_::operator_new((40_usize) as usize) };
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let __m = __m.clone();
                move || {
                    {
                        Pooled_Item_::operator_delete(__m.clone(), (40_usize) as usize)
                    };
                }
            });
            let __p = __m.offset(0).reinterpret_cast::<Item>();
            Item::constructor_1(
                __p.clone(),
                ParameterObject::bind(temporary!(
                    __tmp_0 = Rc::new(RefCell::new({
                        let mut __bytes = (args_0).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
                args_1.read(),
            );
            __p
        })
    };
    return;
}
thread_local!(
    pub static reused_1: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static list_2: Value<AnyPtr> = Rc::new(RefCell::new(AnyPtr::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Pooled_Item_ {}
impl Pooled_Item_ {
    pub fn operator_new(mut n: usize) -> AnyPtr {
        if !(*list_2.with(Value::clone).borrow()).is_null() {
            let mut p: AnyPtr = (*list_2.with(Value::clone).borrow()).clone();
            list_2.with(|rc| *rc.borrow_mut() = p.reinterpret_cast::<AnyPtr>().read());
            (*reused_1.with(Value::clone).borrow_mut()).prefix_inc();
            return p;
        }
        return libcc2rs::c_malloc(if n < 8usize { 8usize as u64 } else { n as u64 } as usize);
    }
    pub fn operator_delete(mut p: AnyPtr, mut n: usize) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        printf!(b"pool %zu\n", n);
        p.reinterpret_cast::<AnyPtr>()
            .write({ (*list_2.with(Value::clone).borrow()).clone() });
        list_2.with(|rc| *rc.borrow_mut() = (p).clone());
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(40)]
pub struct Item {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: Pooled_Item_,
    #[offset(0)]
    #[byte_size(32)]
    pub name: Vec<i8>,
    #[offset(32)]
    pub k: i32,
}
impl Item {
    pub fn constructor_1(this: Ptr<Self>, n: ParameterObject<Vec<i8>>, mut k: i32) {
        let n = n.as_pointer();
        field!(this, __base).write(<Pooled_Item_>::default());
        field!(this, name).write(n.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, name)));
            }
        });
        field!(this, k).write(k);
    }
}
impl Destructible for Item {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        printf!(b"~Item %s\n", field_ref!(this, name).decay());
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, name)));
    }
}
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct Shape {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Shape_VTable>,
}
pub struct Shape_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Shape>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Shape>),
    pub __destroy: fn(Ptr<Shape>),
    pub area: fn(LvalueRef<Const<Shape>>) -> i32,
}
impl Shape {
    const __VTABLE_0: Shape_VTable = Shape_VTable {
        __type: TypeInfo::of::<Shape>(c"5Shape"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            None
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        area: |__this| pure_virtual_call(),
    };
    pub fn area_virtual(this: LvalueRef<Const<Shape>>) -> i32 {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().area;
        __f(this)
    }
}
impl Shape {
    fn delete_virtual(__p: Ptr<Shape>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Shape {
    fn destroy_virtual(this: LvalueRef<Shape>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Shape {
    pub fn operator_new(mut n: usize) -> AnyPtr {
        printf!(b"shape new %zu\n", n);
        return { throwing_operator_New_4(n) };
    }
    pub fn operator_delete(mut p: AnyPtr, mut n: usize) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        printf!(b"shape delete %zu\n", n);
        libcc2rs::c_free((p).clone());
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Shape>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Shape::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&Shape::__VTABLE_0));
    }
}
impl Destructible for Shape {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&Shape::__VTABLE_0));
        printf!(b"~Shape\n");
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct Sq {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: Shape,
    #[offset(8)]
    pub a: i32,
}
impl Sq {
    const __VTABLE_0: Shape_VTable = Shape_VTable {
        __type: TypeInfo::of::<Sq>(c"2Sq"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Sq>(offset_of_field!(Sq, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Sq>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<Sq>(offset_of_field!(Sq, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.offset(0)));
            {
                Shape::operator_delete(__p.to_any(), (16_usize) as usize)
            };
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<Sq>(offset_of_field!(Sq, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        area: |__this| {
            Sq::area(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<Sq>(offset_of_field!(Sq, __base)),
            ))
        },
    };
    pub fn area_virtual(this: LvalueRef<Const<Sq>>) -> i32 {
        Shape::area_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Sq {
    fn delete_virtual(__p: Ptr<Sq>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Sq {
    fn destroy_virtual(this: LvalueRef<Sq>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Sq {
    pub fn constructor_1(this: Ptr<Self>, mut a: i32) {
        Shape::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&Sq::__VTABLE_0));
        field!(this, a).write(a);
    }
    pub fn area(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, a).read() * field!(this, a).read();
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<Sq>>) {
        let _a0 = _a0.const_cast();
        Shape::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&Sq::__VTABLE_0));
        field!(this, a).write(field!(_a0, a).read());
    }
}
impl Destructible for Sq {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(&Sq::__VTABLE_0));
        printf!(b"~Sq\n");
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
#[byte_size(24)]
pub struct Rect {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: Shape,
    #[offset(8)]
    pub a: i32,
    #[offset(12)]
    pub b: i32,
    #[offset(16)]
    pub c: i32,
}
impl Rect {
    const __VTABLE_0: Shape_VTable = Shape_VTable {
        __type: TypeInfo::of::<Rect>(c"4Rect"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Rect>(offset_of_field!(Rect, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Rect>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<Rect>(offset_of_field!(Rect, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.offset(0)));
            {
                Shape::operator_delete(__p.to_any(), (24_usize) as usize)
            };
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<Rect>(offset_of_field!(Rect, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        area: |__this| {
            Rect::area(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<Rect>(offset_of_field!(Rect, __base)),
            ))
        },
    };
    pub fn area_virtual(this: LvalueRef<Const<Rect>>) -> i32 {
        Shape::area_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Rect {
    fn delete_virtual(__p: Ptr<Rect>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Rect {
    fn destroy_virtual(this: LvalueRef<Rect>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Rect {
    pub fn constructor_1(this: Ptr<Self>, mut a: i32, mut b: i32) {
        Shape::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&Rect::__VTABLE_0));
        field!(this, a).write(a);
        field!(this, b).write(b);
        field!(this, c).write(0);
    }
    pub fn area(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, a).read() * field!(this, b).read();
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<Rect>>) {
        let _a0 = _a0.const_cast();
        Shape::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&Rect::__VTABLE_0));
        field!(this, a).write(field!(_a0, a).read());
        field!(this, b).write(field!(_a0, b).read());
        field!(this, c).write(field!(_a0, c).read());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<Rect>) {
        let _a0 = _a0.as_pointer();
        Shape::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&Rect::__VTABLE_0));
        field!(this, a).write({ (*_a0.upgrade().deref()).a });
        field!(this, b).write({ (*_a0.upgrade().deref()).b });
        field!(this, c).write({ (*_a0.upgrade().deref()).c });
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(40)]
pub struct Arr {
    #[offset(0)]
    pub v: i32,
    #[offset(8)]
    #[byte_size(32)]
    pub s: Vec<i8>,
}
impl Arr {
    pub fn operator_new_arr(mut n: usize) -> AnyPtr {
        printf!(
            b"arr new %d\n",
            (n >= (3_usize).wrapping_mul(40usize as usize)) as i32
        );
        return libcc2rs::c_malloc(n);
    }
    pub fn operator_delete_arr(mut p: AnyPtr) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        printf!(b"arr delete\n");
        libcc2rs::c_free((p).clone());
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, v).write(5);
        field!(this, s).write({
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"x")).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, s)));
            }
        });
    }
}
impl Destructible for Arr {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        printf!(b"~Arr %d\n", field!(this, v).read());
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, s)));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Thrower {
    #[offset(0)]
    pub x: i32,
}
impl Thrower {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, x).write(v);
        if v < 0 {
            ::libcc2rs::throw(Ptr::alloc(v), "int", [("i", |__p| Box::new(__p))]);
        }
    }
    pub fn operator_new(mut n: usize) -> AnyPtr {
        printf!(b"t new\n");
        return libcc2rs::c_malloc(n);
    }
    pub fn operator_delete(mut p: AnyPtr) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        printf!(b"t delete\n");
        libcc2rs::c_free((p).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Maybe {
    #[offset(0)]
    pub x: i32,
}
impl Maybe {
    pub fn operator_new(mut n: usize) -> AnyPtr {
        return if fail_5.with(|rc| *rc.borrow()) {
            AnyPtr::default()
        } else {
            libcc2rs::c_malloc(n)
        };
    }
    pub fn operator_delete(mut p: AnyPtr) {
        libcc2rs::c_free((p).clone());
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Maybe {
    fn default() -> Self {
        { Maybe { x: 3 } }
    }
}
thread_local!(
    pub static fail_5: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct Self_ {
    #[offset(0)]
    pub n: i32,
}
impl Self_ {
    pub fn operator_delete(mut p: Ptr<Self_>, _a1: u8) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let _a1: Value<u8> = Rc::new(RefCell::new(_a1));
        printf!(b"destroying %d\n", field!(p, n).read());
        {
            <Self_ as Destructible>::destroy(LvalueRef::bind((p).clone()))
        };
        libcc2rs::c_free((p).to_any());
    }
}
impl Destructible for Self_ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        printf!(b"~Self\n");
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(128)]
#[byte_align(64)]
pub struct Wide {
    #[offset(0)]
    #[byte_size(80)]
    #[array_len(20)]
    pub w: Box<[i32]>,
}
impl Wide {
    pub fn operator_new(mut n: usize, mut a: usize) -> AnyPtr {
        printf!(b"wide %zu %zu\n", n, a as usize);
        return libcc2rs::c_aligned_alloc(a, n);
    }
    pub fn operator_delete(mut p: AnyPtr, mut a: usize) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        printf!(b"wide del %zu\n", a as usize);
        libcc2rs::c_free((p).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct P {
    #[offset(0)]
    pub a: i32,
    #[offset(4)]
    pub b: i32,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut i: Ptr<Item> = {
        temporary!(__tmp_1: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __m = { Pooled_Item_::operator_new((40_usize) as usize) };
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let __m = __m.clone();
                move || {
                    {
                        Pooled_Item_::operator_delete(__m.clone(), (40_usize) as usize)
                    };
                }
            });
            let __p = __m.offset(0).reinterpret_cast::<Item>();
            Item::constructor_1(
                __p.clone(),
                ParameterObject::bind(temporary!(
                    __tmp_1 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"one")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
                1,
            );
            __p
        }
    };
    let mut j: Ptr<Item> = {
        temporary!(__tmp_2: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __m = { Pooled_Item_::operator_new((40_usize) as usize) };
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let __m = __m.clone();
                move || {
                    {
                        Pooled_Item_::operator_delete(__m.clone(), (40_usize) as usize)
                    };
                }
            });
            let __p = __m.offset(0).reinterpret_cast::<Item>();
            Item::constructor_1(
                __p.clone(),
                ParameterObject::bind(temporary!(
                    __tmp_2 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"two")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
                2,
            );
            __p
        }
    };
    {
        let __p = (i).clone();
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.offset(0)));
            {
                Pooled_Item_::operator_delete(__p.to_any(), (40_usize) as usize)
            };
        }
    };
    let mut k: Ptr<Item> = {
        temporary!(__tmp_3: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __m = { Pooled_Item_::operator_new((40_usize) as usize) };
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let __m = __m.clone();
                move || {
                    {
                        Pooled_Item_::operator_delete(__m.clone(), (40_usize) as usize)
                    };
                }
            });
            let __p = __m.offset(0).reinterpret_cast::<Item>();
            Item::constructor_1(
                __p.clone(),
                ParameterObject::bind(temporary!(
                    __tmp_3 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"three")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
                3,
            );
            __p
        }
    };
    printf!(
        b"%d %s %d\n",
        reused_1.with(|rc| *rc.borrow()),
        field_ref!(k, name).decay(),
        field!(j, k).read()
    );
    {
        let __p = (j).clone();
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.offset(0)));
            {
                Pooled_Item_::operator_delete(__p.to_any(), (40_usize) as usize)
            };
        }
    };
    {
        let __p = (k).clone();
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.offset(0)));
            {
                Pooled_Item_::operator_delete(__p.to_any(), (40_usize) as usize)
            };
        }
    };
    object!(mut v, CxxVector<Ptr<Shape>>, |v| CxxVector::construct(
        v,
        ()
    ));
    CxxVector::push_back(
        &mut v,
        ({
            let __m = { Shape::operator_new((16_usize) as usize) };
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let __m = __m.clone();
                move || {
                    {
                        Shape::operator_delete(__m.clone(), (16_usize) as usize)
                    };
                }
            });
            let __p = __m.offset(0).reinterpret_cast::<Sq>();
            Sq::constructor_1(__p.clone(), 3);
            __p
        })
        .map_non_null(|__p| field_ptr!(__p, __base)),
    );
    CxxVector::push_back(
        &mut v,
        ({
            let __m = { Shape::operator_new((24_usize) as usize) };
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let __m = __m.clone();
                move || {
                    {
                        Shape::operator_delete(__m.clone(), (24_usize) as usize)
                    };
                }
            });
            let __p = __m.offset(0).reinterpret_cast::<Rect>();
            Rect::constructor_1(__p.clone(), 2, 5);
            __p
        })
        .map_non_null(|__p| field_ptr!(__p, __base)),
    );
    {
        let __begin1: Value<RandomAccessIterator<Ptr<Shape>>> = Rc::new(RefCell::new((v).begin()));
        let __end1: Value<RandomAccessIterator<Ptr<Shape>>> = Rc::new(RefCell::new((v).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut s: Ptr<Shape> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .read();
            printf!(b"%d\n", {
                Shape::area_virtual(LvalueRef::bind((s).clone()))
            });
        }
    }
    {
        let __begin1: Value<RandomAccessIterator<Ptr<Shape>>> = Rc::new(RefCell::new((v).begin()));
        let __end1: Value<RandomAccessIterator<Ptr<Shape>>> = Rc::new(RefCell::new((v).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut s: Ptr<Shape> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .read();
            {
                let __p = (s).clone();
                if !__p.is_null() {
                    let __p = __p.clone();
                    let __f = __p.with(|__s| __s.__vptr).get().__delete;
                    __f(__p);
                }
            };
        }
    }
    {
        object!(
            u,
            std_unique_ptr_Shape__std_default_delete_Shape__::constructor_3_1(
                ({
                    let __m = { Shape::operator_new((16_usize) as usize) };
                    let _unwind = ::libcc2rs::UnwindGuard::new({
                        let __m = __m.clone();
                        move || {
                            {
                                Shape::operator_delete(__m.clone(), (16_usize) as usize)
                            };
                        }
                    });
                    let __p = __m.offset(0).reinterpret_cast::<Sq>();
                    Sq::constructor_1(__p.clone(), 4);
                    __p
                })
                .map_non_null(|__p| field_ptr!(__p, __base))
            )
        );
        printf!(b"%d\n", {
            Shape::area_virtual(LvalueRef::bind({
                std_unique_ptr_Shape__std_default_delete_Shape__::operator_arrow(LvalueRef::bind(
                    u.as_pointer(),
                ))
            }))
        });
    }
    {
        object!(u, std_unique_ptr_Item__std_default_delete_Item__, |u| {
            temporary!(__tmp_4: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_4 = Rc::new(RefCell::new(4)));
                make_unique_0(
                    u.clone(),
                    Ptr::<i8>::from_string_literal(b"four"),
                    RvalueRef::bind(__tmp_4.as_pointer()),
                )
            }
        });
        printf!(
            b"%d\n",
            field!(
                {
                    std_unique_ptr_Item__std_default_delete_Item__::operator_arrow(LvalueRef::bind(
                        u.as_pointer(),
                    ))
                },
                k
            )
            .read()
        );
    }
    let mut a: Ptr<Arr> = {
        let __n = (3_usize) as usize;
        let __m = { Arr::operator_new_arr((__n * 40 + 8) as usize) };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let __m = __m.clone();
            move || {
                {
                    Arr::operator_delete_arr(__m.clone())
                };
            }
        });
        (__m.offset(0).reinterpret_cast::<usize>()).write(__n);
        let __first = __m.offset(8).reinterpret_cast::<Arr>();
        let mut _elements = ::libcc2rs::ElementsGuard::new({
            let __first = __first.clone();
            move |__i| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__first.offset(__i)));
            }
        });
        for __i in 0..__n {
            let __p = __first.clone().offset(__i as isize);
            Arr::constructor_1(__p.clone());
            _elements.constructed();
        }
        __m.offset(8).reinterpret_cast::<Arr>()
    };
    field!(elem!(a, 1), v).write(7);
    {
        let __s = (Ptr::<i8>::from_string_literal(b"yz")).to_c_bytes();
        field!(elem!(a, 2), s).with_mut(|__v: &mut Vec<i8>| __v.append_chars(&__s));
    };
    printf!(
        b"%d %s\n",
        field!(elem!(a, 1), v).read(),
        field_ref!(a.offset((2) as isize), s).decay()
    );
    {
        let __p = (a).clone();
        if !__p.is_null() {
            let __m = __p.to_any();
            let __m = __m.offset(-8);
            let __n = (__m.offset(0).reinterpret_cast::<usize>()).read();
            let __first = __m.offset(8).reinterpret_cast::<Arr>();
            for __i in (0..__n * 1).rev() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__first.offset(__i)));
            }
            ({ Arr::operator_delete_arr(__m) });
        }
    };
    match ::libcc2rs::catch::<()>(&["i"], || {
        {
            let __m = { Thrower::operator_new((4_usize) as usize) };
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let __m = __m.clone();
                move || {
                    {
                        Thrower::operator_delete(__m.clone())
                    };
                }
            });
            let __p = __m.offset(0).reinterpret_cast::<Thrower>();
            Thrower::constructor_1(__p.clone(), -4_i32);
            __p
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                let mut e: i32 = __thrown.read();
                printf!(b"caught %d\n", e);
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    let mut t: Ptr<Thrower> = {
        let __m = { Thrower::operator_new((4_usize) as usize) };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let __m = __m.clone();
            move || {
                {
                    Thrower::operator_delete(__m.clone())
                };
            }
        });
        let __p = __m.offset(0).reinterpret_cast::<Thrower>();
        Thrower::constructor_1(__p.clone(), 4);
        __p
    };
    {
        let __p = (t).clone();
        if !__p.is_null() {
            {
                Thrower::operator_delete(__p.to_any())
            };
        }
    };
    let mut m: Ptr<Maybe> = {
        let __m = { Maybe::operator_new((4_usize) as usize) };
        if __m.is_null() {
            __m.reinterpret_cast::<Maybe>()
        } else {
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let __m = __m.clone();
                move || {
                    {
                        Maybe::operator_delete(__m.clone())
                    };
                }
            });
            let __p = __m.offset(0).reinterpret_cast::<Maybe>();
            (__p.clone()).write(<Maybe>::default());
            __p
        }
    };
    printf!(b"%d\n", field!(m, x).read());
    {
        let __p = (m).clone();
        if !__p.is_null() {
            {
                Maybe::operator_delete(__p.to_any())
            };
        }
    };
    fail_5.with(|rc| *rc.borrow_mut() = true);
    m = {
        let __m = { Maybe::operator_new((4_usize) as usize) };
        if __m.is_null() {
            __m.reinterpret_cast::<Maybe>()
        } else {
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let __m = __m.clone();
                move || {
                    {
                        Maybe::operator_delete(__m.clone())
                    };
                }
            });
            let __p = __m.offset(0).reinterpret_cast::<Maybe>();
            (__p.clone()).write(<Maybe>::default());
            __p
        }
    };
    printf!(b"%d\n", ((m).is_null()) as i32);
    {
        let __p = (m).clone();
        if !__p.is_null() {
            {
                Maybe::operator_delete(__p.to_any())
            };
        }
    };
    let mut s: Ptr<Self_> = {
        let __m = libcc2rs::c_malloc((4_usize) as usize);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let __m = __m.clone();
            move || {
                libcc2rs::c_free(__m.clone());
            }
        });
        let __p = __m.offset(0).reinterpret_cast::<Self_>();
        (__p.clone()).write(Self_ { n: 9 });
        __p
    };
    {
        let __p = (s).clone();
        if !__p.is_null() {
            {
                Self_::operator_delete(__p.clone(), 0)
            };
        }
    };
    let mut w: Ptr<Wide> = {
        let __m = { Wide::operator_new((128_usize) as usize, 64_usize) };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let __m = __m.clone();
            move || {
                {
                    Wide::operator_delete(__m.clone(), 64_usize)
                };
            }
        });
        let __p = __m.offset(0).reinterpret_cast::<Wide>();
        (__p.clone()).write(<Wide>::default());
        __p
    };
    array_elem!(w, w, 3).write(4);
    printf!(
        b"%d %d\n",
        array_elem!(w, w, 3).read(),
        array_elem!(w, w, 19).read()
    );
    {
        let __p = (w).clone();
        if !__p.is_null() {
            {
                Wide::operator_delete(__p.to_any(), 64_usize)
            };
        }
    };
    let buf: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..256).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let mut q: Ptr<P> = {
        let __n = (4_usize) as usize;
        let __m = (buf.decay()).to_any();
        let __first = __m.offset(0).reinterpret_cast::<P>();
        {
            let __p = __first.clone().offset(0 as isize);
            (__p.clone()).write(P { a: 1, b: 2 });
        }
        {
            let __p = __first.clone().offset(1 as isize);
            (__p.clone()).write(P { a: 3, b: 0_i32 });
        }
        for __i in 2..__n {
            let __p = __first.clone().offset(__i as isize);
            (__p.clone()).write(<P>::default());
        }
        __m.offset(0).reinterpret_cast::<P>()
    };
    printf!(
        b"%d %d %d\n",
        field!(elem!(q, 0), b).read(),
        field!(elem!(q, 1), a).read(),
        field!(elem!(q, 3), b).read()
    );
    let mut z: Ptr<i32> = {
        let __n = (5_usize) as usize;
        let __m = (buf.decay()).to_any();
        let __first = __m.offset(0).reinterpret_cast::<i32>();
        for __i in 0..__n {
            let __p = __first.clone().offset(__i as isize);
            (__p.clone()).write(0_i32);
        }
        __m.offset(0).reinterpret_cast::<i32>()
    };
    printf!(b"%d\n", elem!(z, 4).read());
    let mut g: Ptr<Box<[i32]>> = {
        let __n = (2_usize) as usize;
        let __m = (buf.decay()).to_any();
        let __first = __m.offset(0).reinterpret_cast::<i32>().to_array(3);
        {
            let __p = __first.clone().offset(0 as isize);
            (__p.clone()).write(Box::<[_]>::from([1, 2, 3]));
        }
        {
            let __p = __first.clone().offset(1 as isize);
            (__p.clone()).write(Box::<[_]>::from([4, 5, 0_i32]));
        }
        for __i in 2..__n {
            let __p = __first.clone().offset(__i as isize);
            (__p.clone()).write(Box::<[_]>::from([0; 3]));
        }
        __m.offset(0).reinterpret_cast::<i32>().to_array(3)
    };
    printf!(
        b"%d %d\n",
        elem!(g.offset((1) as isize).decay(), 1).read(),
        elem!(g.offset((1) as isize).decay(), 2).read()
    );
    let mut c: Ptr<Thrower> = {
        let __m = { Thrower::operator_new((4_usize) as usize) };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let __m = __m.clone();
            move || {
                {
                    Thrower::operator_delete(__m.clone())
                };
            }
        });
        let __p = __m.offset(0).reinterpret_cast::<Thrower>();
        Thrower::constructor_1(__p.clone(), 8);
        __p
    };
    {
        let __p = (c).clone();
        if !__p.is_null() {
            let __p = __p.to_any().reinterpret_cast::<Thrower>();
            {
                Thrower::operator_delete(__p.to_any())
            };
        }
    };
    0
}
pub fn current_new_handler_6() -> LvalueRef<FnPtr<fn()>> {
    return LvalueRef::bind(handler_7.with(|v| v.as_pointer()));
}
pub fn get_new_handler_8() -> FnPtr<fn()> {
    let _noexcept = ::libcc2rs::NoExcept::new();
    return ({ current_new_handler_6() }).as_pointer().read();
}
thread_local!(
    static handler_7: Value<FnPtr<fn()>> = Rc::new(RefCell::new(FnPtr::<fn()>::null()));
);
pub fn throwing_allocator_allocate_9(
    self_: LvalueRef<CxxAllocator<Ptr<Shape>>>,
    mut n: usize,
) -> Ptr<Ptr<Shape>> {
    let self_ = self_.as_pointer();
    if n > ((9223372036854775807_usize as u64).wrapping_div(8usize as u64) as usize) {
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
    if n > (((1_usize << 47) as u64).wrapping_div(8usize as u64) as usize) {
        {
            throwing___throw_bad_alloc_10()
        };
    }
    return <CxxAllocator<Ptr<Shape>> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn throwing___throw_bad_alloc_10() {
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
pub fn throwing_operator_New_4(mut size: usize) -> AnyPtr {
    'loop_: while true {
        let mut p: AnyPtr = if (size >> 47) == 0_usize {
            libcc2rs::c_malloc(if size != 0_usize { size } else { 1_usize })
        } else {
            AnyPtr::default()
        };
        if !((p).is_null()) {
            return p;
        }
        let mut handler: FnPtr<fn()> = { get_new_handler_8() };
        if (handler).is_null() {
            {
                throwing___throw_bad_alloc_10()
            };
        }
        ({ handler.call() });
    }
    panic!("ub: non-void function does not return a value")
}
impl MoveAssignable for std_unique_ptr_Item__std_default_delete_Item__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_Item__std_default_delete_Item__::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_Shape__std_default_delete_Shape__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_Shape__std_default_delete_Shape__::move_assign is never defined"
        )
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = reused_1.with(|_| ());
    let _ = list_2.with(|_| ());
    let _ = fail_5.with(|_| ());
}
