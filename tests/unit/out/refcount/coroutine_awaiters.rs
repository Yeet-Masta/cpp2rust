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
pub struct std_hash_void_ptr_ {}
impl std_hash_void_ptr_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: AnyPtr) -> usize {
        let this = this.const_cast();
        return p.to_int();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_hash_std_coroutine_handle_void__ {}
impl std_hash_std_coroutine_handle_void__ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        h: LvalueRef<Const<std_coroutine_handle_void_>>,
    ) -> usize {
        let this = this.const_cast();
        let h = h.const_cast();
        return {
            temporary!(__tmp_0: Value<std_hash_void_ptr_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_hash_void_ptr_::operator_call(
                    LvalueRef::bind(temporary!(
                        __tmp_0 = Rc::new(RefCell::new(<std_hash_void_ptr_>::default()))
                    )),
                    { std_coroutine_handle_void_::address(LvalueRef::bind((h).clone())) },
                )
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_equal_to_std_coroutine_handle_void__ {}
impl std_equal_to_std_coroutine_handle_void__ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<std_coroutine_handle_void_>>,
        b: LvalueRef<Const<std_coroutine_handle_void_>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return { operator_eq_0(a.read(), b.read()) };
    }
}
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
pub struct std_allocator_arg_t {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_mapped {}
pub fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_>>>,
    args: LvalueRef<Const<std_coroutine_handle_void_>>,
) -> Ptr<std___cpp2rust_hash_node_std_coroutine_handle_void__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_coroutine_handle_void__  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_coroutine_handle_void__::constructor_1_1(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_>>>,
    args: LvalueRef<std_coroutine_handle_void_>,
) -> Ptr<std___cpp2rust_hash_node_std_coroutine_handle_void__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_coroutine_handle_void__  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_coroutine_handle_void__::constructor_1_2(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_3(
    allocator: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_>>>,
    args: RvalueRef<std_coroutine_handle_void_>,
) -> Ptr<std___cpp2rust_hash_node_std_coroutine_handle_void__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_coroutine_handle_void__  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_coroutine_handle_void__::constructor_1_3(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_4(
    allocator: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_>>>,
    mut object: Ptr<std___cpp2rust_hash_node_std_coroutine_handle_void__>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_copied_5(
    __return: Ptr<CxxAllocator<std_coroutine_handle_void_>>,
    allocator: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_6(
    a: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_>>>,
    b: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_7(
    a: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_>>>,
    b: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_8(
    allocator: LvalueRef<CxxAllocator<std_coroutine_handle_void_>>,
    other: LvalueRef<CxxAllocator<std_coroutine_handle_void_>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_9(
    allocator: LvalueRef<CxxAllocator<std_coroutine_handle_void_>>,
    other: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_set_std_coroutine_handle_void__ {}
impl std___cpp2rust_key_of_set_std_coroutine_handle_void__ {
    pub fn key(
        value: LvalueRef<Const<std_coroutine_handle_void_>>,
    ) -> LvalueRef<Const<std_coroutine_handle_void_>> {
        let value = value.const_cast();
        return LvalueRef::bind((value).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_coroutine_handle_void____std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_hash_node_std_coroutine_handle_void__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<std_coroutine_handle_void_>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_coroutine_handle_void____std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_coroutine_handle_void____std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_hash_node_std_coroutine_handle_void__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<std_coroutine_handle_void_>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_coroutine_handle_void____std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_hash_node_std_coroutine_handle_void__ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<std_coroutine_handle_void_> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_coroutine_handle_void____std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_coroutine_handle_void____std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_coroutine_handle_void____std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_coroutine_handle_void____std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_coroutine_handle_void____std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_coroutine_handle_void____std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_4 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_coroutine_handle_void____std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_coroutine_handle_void____std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___ { __node_ : Ptr::<std___cpp2rust_hash_node_std_coroutine_handle_void__>::null() , __allocator_ : Ptr::<CxxAllocator<std_coroutine_handle_void_>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_coroutine_handle_void___true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_coroutine_handle_void____std_coroutine_handle_void___std_allocator_std_coroutine_handle_void____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_coroutine_handle_void____std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_coroutine_handle_void___true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_coroutine_handle_void____std_coroutine_handle_void___std_allocator_std_coroutine_handle_void____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_coroutine_handle_void___true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_coroutine_handle_void____std_coroutine_handle_void___std_allocator_std_coroutine_handle_void____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_coroutine_handle_void____std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, node)));
 } }); } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_coroutine_handle_void___true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_coroutine_handle_void____std_coroutine_handle_void___std_allocator_std_coroutine_handle_void____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_coroutine_handle_void___true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_coroutine_handle_void____std_coroutine_handle_void___std_allocator_std_coroutine_handle_void____ { position : <std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_coroutine_handle_void____std_coroutine_handle_void___std_allocator_std_coroutine_handle_void___ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_link {
    #[offset(0)]
    #[byte_size(8)]
    pub next: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_link {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_hash_link {
    fn default() -> Self {
        {
            std___cpp2rust_hash_link {
                next: Ptr::<std___cpp2rust_hash_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_hash_node_std_coroutine_handle_void__ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<std_coroutine_handle_void_>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        field!(this, value).write((*args.upgrade().deref()).clone());
    }
}
impl std___cpp2rust_hash_node_std_coroutine_handle_void__ {
    pub fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<std_coroutine_handle_void_>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        field!(this, value).write((*args.upgrade().deref()).clone());
    }
}
impl std___cpp2rust_hash_node_std_coroutine_handle_void__ {
    pub fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<std_coroutine_handle_void_>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        field!(this, value).write((*args.upgrade().deref()).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_hash_node_std_coroutine_handle_void__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_link,
    #[offset(8)]
    pub code: usize,
    #[offset(16)]
    #[byte_size(8)]
    pub value: std_coroutine_handle_void_,
}
pub fn __cpp2rust_next_bucket_count_10(mut n: usize) -> usize {
    if n < 14_usize {
        return ({
            let __idx0 = (n) as usize;
            small_11.with(|rc| rc.borrow()[__idx0])
        }) as usize;
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div(::std::mem::size_of::<u32>() as usize);
    let mut first: usize = 0_usize;
    'loop_: while count > 0_usize {
        let mut half: usize = (count).wrapping_div(2_usize);
        if (({
            let __idx0 = ((first).wrapping_add(half)) as usize;
            primes_12.with(|rc| rc.borrow()[__idx0])
        }) as usize)
            < n
        {
            first = { (first).wrapping_add((half).wrapping_add(1_usize)) };
            count = { (count).wrapping_sub((half).wrapping_add(1_usize)) };
        } else {
            count = half;
        }
    }
    return if first
        < (::std::mem::size_of::<[u32; 239]>() as usize)
            .wrapping_div(::std::mem::size_of::<u32>() as usize)
    {
        ({
            let __idx0 = (first) as usize;
            primes_12.with(|rc| rc.borrow()[__idx0])
        }) as usize
    } else {
        n | 1_usize
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_hash_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_coroutine_handle_void_>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (field!(this, __link_).cloned()).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_hash_node_std_coroutine_handle_void__>(
                    offset_of_field!(std___cpp2rust_hash_node_std_coroutine_handle_void__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_> {
        let this = this.as_pointer();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_ =
            (*this.upgrade().deref()).clone();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_ {
    type DifferenceType = isize;
    type ValueType = std_coroutine_handle_void_;
    type Pointer = Ptr<std_coroutine_handle_void_>;
    type Reference = LvalueRef<Const<std_coroutine_handle_void_>>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_ {
    fn default() -> Self {
        {
            std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_ {
                __link_: Ptr::<std___cpp2rust_hash_link>::null(),
            }
        }
    }
}
pub fn operator_eq_13(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } == { field!(b, __link_).cloned() };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_hash_local_iterator_std_coroutine_handle_void___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_,
    #[offset(8)]
    pub __bucket_: usize,
    #[offset(16)]
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_std_coroutine_handle_void___true_ {}
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_coroutine_handle_void___true_ {
    type DifferenceType = isize;
    type ValueType = std_coroutine_handle_void_;
    type Pointer = Ptr<std_coroutine_handle_void_>;
    type Reference = LvalueRef<Const<std_coroutine_handle_void_>>;
    type IteratorCategory = ForwardIteratorTag;
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_
{
    #[offset(0)]
    #[byte_size(8)]
    head_: Ptr<std___cpp2rust_hash_link>,
    #[offset(8)]
    #[byte_size(8)]
    buckets_: Ptr<Ptr<std___cpp2rust_hash_link>>,
    #[offset(16)]
    bucket_count_: usize,
    #[offset(24)]
    size_: usize,
    #[offset(32)]
    max_load_factor_: f32,
    #[offset(40)]
    next_resize_: usize,
    #[offset(48)]
    #[byte_size(1)]
    hash_: std_hash_std_coroutine_handle_void__,
    #[offset(49)]
    #[byte_size(1)]
    equal_: std_equal_to_std_coroutine_handle_void__,
    #[offset(50)]
    #[byte_size(1)]
    allocator_: CxxAllocator<std_coroutine_handle_void_>,
}
impl std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_ { pub  fn constructor_9(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<std_coroutine_handle_void_> >, mut buckets: usize , hash: LvalueRef<Const<std_hash_std_coroutine_handle_void__ >>, equal: LvalueRef<Const<std_equal_to_std_coroutine_handle_void__ >>, allocator: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_> >>, ) { let values = values.as_pointer(); let hash = hash.const_cast(); let equal = equal.const_cast(); let allocator = allocator.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(hash.read() ); field!(this, equal_).write(equal.read() ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } });   { std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__reset ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
  { std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__insert_all_86_const_struct_std_coroutine_handle_void__ptr ( LvalueRef::bind(this.clone()) ,  { ( *values.upgrade().deref()  ).begin() }  ,  { ( *values.upgrade().deref()  ).end() }  , buckets , ) }   ;
} pub  fn constructor_13(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() );   { __cpp2rust_copied_5 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } });   { std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_15(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_ >, ) { let other = other.as_pointer(); field!(this, head_).write(field!(other, head_).cloned() ); field!(this, buckets_).write(field!(other, buckets_).cloned() ); field!(this, bucket_count_).write(field!(other, bucket_count_).read() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, max_load_factor_).write(field!(other, max_load_factor_).read() ); field!(this, next_resize_).write(field!(other, next_resize_).read() ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} pub fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_::constructor_2(__v.as_pointer(), field!(field!(this , head_).cloned() , next).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return field!(this , size_).read() ;
} pub fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer();   { std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__reset ( LvalueRef::bind(this.clone()) , field!(this , bucket_count_).read() , ) }   ;
} pub fn insert_41 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_>, Value<bool>) > , value: LvalueRef<Const<std_coroutine_handle_void_ >>, ) { let this = this.as_pointer(); let value = value.const_cast(); { let mut code : usize =   { std_hash_std_coroutine_handle_void__ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_coroutine_handle_void__::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }   ;
;
;
{ let mut node : Ptr< std___cpp2rust_hash_node_std_coroutine_handle_void__ > =   { std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__find_97_struct_std_coroutine_handle_void_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_coroutine_handle_void__::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , code , ) }   ;
;
;
if ! ( node ).is_null() { __return .write ( (Rc::new(RefCell::new( { let __v: Value<std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__attach ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__new_83_const_struct_std_coroutine_handle_void__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) }   , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_hash_node_std_coroutine_handle_void__ > , ) { let this = this.const_cast();   { __cpp2rust_delete_4 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_6 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} else { { let position : Value<std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_ > = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::begin_21 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_1: Value<std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! (   { temporary!(__tmp_1 = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::end_24 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_eq_13 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_1.as_pointer() ) , ) }   ) } { 'for_body: { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));   { std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__insert_node ( LvalueRef::bind(this.clone()) , __v.as_pointer() ,   { std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__new_83_struct_std_coroutine_handle_void_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).const_cast() ) , ) }   , ) }   ;
} ;
} std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} } fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<std_coroutine_handle_void_ >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_coroutine_handle_void__::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_coroutine_handle_void__>(offset_of_field!(std___cpp2rust_hash_node_std_coroutine_handle_void__, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_coroutine_handle_void__>(offset_of_field!(std___cpp2rust_hash_node_std_coroutine_handle_void__, __base))) , code).read() ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize =   { __cpp2rust_next_bucket_count_10 ( n , ) }   ;
;
;
if   n != 0_usize   { field!(this , next_resize_) .write(   (   ( count as f64 ) * ( field!(this , max_load_factor_).read() as f64 )   ) as usize   ) ;
} return count ;
} fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = this.as_pointer(); if   ( field!(this , size_).read() ) . wrapping_add ( n ) <= field!(this , next_resize_).read()   { ;
return ;
;
} let mut size : usize = ( field!(this , size_).read() ) . wrapping_add ( n ) ;
;
;
if (   field!(this , next_resize_).read() == 0_usize   ) && (   size < 11_usize   ) { size = 11_usize ;
} let mut needed : f64 =   ( size as f64 ) / ( field!(this , max_load_factor_).read() as f64 )   ;
;
;
if   needed >= ( field!(this , bucket_count_).read() as f64 )   { let mut count : usize = (   needed as usize   ) . wrapping_add ( 1_usize ) ;
;
;
if   count < ( field!(this , bucket_count_).read() ) . wrapping_mul ( 2_usize )   { count = ( field!(this , bucket_count_).read() ) . wrapping_mul ( 2_usize ) ;
} ( { std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__rehash ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) }   , ) } ) ;
} else { field!(this , next_resize_) .write(   (   ( field!(this , bucket_count_).read() as f64 ) * ( field!(this , max_load_factor_).read() as f64 )   ) as usize   ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_std_coroutine_handle_void__ > , mut code : usize , mut hint : Ptr< std___cpp2rust_hash_link > , ) -> std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_ { let this = this.as_pointer(); {   { std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__grow ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
field!(node , code) .write( code ) ;
  { std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) , ) }   ;
} field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() ) { field!(link , next) .write( field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ) ;
field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( field!(field!(this , head_).cloned() , next).cloned() ) ;
field!(field!(this , head_).cloned() , next) .write( (link ).clone() ) ;
if ! ( ( field!(link , next).cloned() ).is_null() ) { let __rhs = (link ).clone() ;
elem!(field!(this , buckets_).cloned() ,   { std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__bucket ( LvalueRef::bind(this.clone()) , field!(link , next).cloned() , ) }   ) .write( __rhs ) ;
} elem!(field!(this , buckets_).cloned() , bucket ) .write( field!(this , head_).cloned() ) ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_hash_node_std_coroutine_handle_void__ > , ) { let this = this.as_pointer(); let mut code : usize =   { std_hash_std_coroutine_handle_void__ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_coroutine_handle_void__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
{ { let mut found : Ptr< std___cpp2rust_hash_node_std_coroutine_handle_void__ > =   { std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__find_97_struct_std_coroutine_handle_void_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_coroutine_handle_void__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , code , ) }   ;
;
;
if ! ( found ).is_null() {   { std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( { let __v: Value<std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_::constructor_2(__v.as_pointer(), (found ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__attach ( LvalueRef::bind(this.clone()) , (node ).clone() , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
  { std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
let mut bucket : usize =   { std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }   ;
;
;
{   { std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) }   ;
} previous = (link ).clone() ;
previous_bucket = bucket ;
link = (next ).clone() ;
} } fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); if (   count != field!(this , bucket_count_).read()   ) || ( ( field!(this , buckets_).cloned() ).is_null() ) { field!(this , buckets_).cloned() .delete() ;
let __rhs = Ptr::alloc_array((0..( { checked_array_size_14 ( count , ) } ) ).map(|_| Ptr::<std___cpp2rust_hash_link>::null()).collect::<Box<[Ptr< std___cpp2rust_hash_link > ]>>()) ;
field!(this , buckets_) .write( __rhs ) ;
field!(this , bucket_count_) .write( count ) ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while   i < count   { 'for_body: { elem!(field!(this , buckets_).cloned() , i ) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} i . prefix_inc () ;
} } } fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
field!(this , size_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
  { std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_coroutine_handle_void__>(offset_of_field!(std___cpp2rust_hash_node_std_coroutine_handle_void__, __base))) , ) }   ;
link = (next ).clone() ;
} field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast();   { std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__reset ( LvalueRef::bind(this.clone()) , field!(other, bucket_count_).read() , ) }   ;
let mut last : Ptr< std___cpp2rust_hash_link > = field!(this , head_).cloned() ;
;
;
{ let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(other, head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : Ptr< std___cpp2rust_hash_node_std_coroutine_handle_void__ > =   { std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__new_83_struct_std_coroutine_handle_void__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_coroutine_handle_void__>(offset_of_field!(std___cpp2rust_hash_node_std_coroutine_handle_void__, __base))) , value) ) , ) }   ;
;
;
field!(node , code) .write( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_coroutine_handle_void__>(offset_of_field!(std___cpp2rust_hash_node_std_coroutine_handle_void__, __base))) , code).read() ) ;
field!(last , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
let mut bucket : usize =   { std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__bucket ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { elem!(field!(this , buckets_).cloned() , bucket ) .write( (last ).clone() ) ;
} last = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} link = field!(link , next).cloned() ;
} } field!(this , size_) .write( field!(other, size_).read() ) ;
field!(this , max_load_factor_) .write( field!(other, max_load_factor_).read() ) ;
field!(this , next_resize_) .write( field!(other, next_resize_).read() ) ;
} fn __new_83_const_struct_std_coroutine_handle_void__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<std_coroutine_handle_void_ >>, ) -> Ptr< std___cpp2rust_hash_node_std_coroutine_handle_void__ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_1 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_83_struct_std_coroutine_handle_void__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<std_coroutine_handle_void_ >, ) -> Ptr< std___cpp2rust_hash_node_std_coroutine_handle_void__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_2 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_83_struct_std_coroutine_handle_void_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<std_coroutine_handle_void_ >, ) -> Ptr< std___cpp2rust_hash_node_std_coroutine_handle_void__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_3 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __insert_all_86_const_struct_std_coroutine_handle_void__ptr ( this: LvalueRef<Self> , mut first : Ptr< std_coroutine_handle_void_ > , mut last : Ptr< std_coroutine_handle_void_ > , mut buckets : usize , ) { let this = this.as_pointer(); { } ( { std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__reset ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) }   , ) } ) ;
'loop_: while  { (first ).clone() } != { (last ).clone() }  { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));   { std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::insert_41 ( LvalueRef::bind(this.clone()) , __v.as_pointer() , LvalueRef ::bind ( (first ).clone() ) , ) }   ;
} ;
first . prefix_inc () ;
} } fn __find_97_struct_std_coroutine_handle_void_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_coroutine_handle_void_ >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_std_coroutine_handle_void__ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { return Ptr::<std___cpp2rust_hash_node_std_coroutine_handle_void__>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (  {   { std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }    } == { bucket  }  ) { let mut node : Ptr< std___cpp2rust_hash_node_std_coroutine_handle_void__ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_coroutine_handle_void__>(offset_of_field!(std___cpp2rust_hash_node_std_coroutine_handle_void__, __base))) ;
;
;
if (  { field!(node , code).read()  } == { code  }  ) && (   { std_equal_to_std_coroutine_handle_void__ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ) { return node ;
} link = field!(link , next).cloned() ;
} return Ptr::<std___cpp2rust_hash_node_std_coroutine_handle_void__>::null() ;
} }
impl Destructible for std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer();   { std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , buckets_).cloned() .delete() ;
field!(this , head_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , hash_) .write( field!(other, hash_).read() ) ;
field!(this , equal_) .write( field!(other, equal_).read() ) ;
  { __cpp2rust_copy_allocator_9 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_7 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_8 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} else {   { std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
thread_local!(
    static small_11: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ])));
);
thread_local!(
    static primes_12: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        17_u32,
        19_u32,
        23_u32,
        29_u32,
        31_u32,
        37_u32,
        41_u32,
        43_u32,
        47_u32,
        53_u32,
        59_u32,
        61_u32,
        67_u32,
        71_u32,
        73_u32,
        79_u32,
        83_u32,
        89_u32,
        97_u32,
        103_u32,
        109_u32,
        113_u32,
        127_u32,
        137_u32,
        139_u32,
        149_u32,
        157_u32,
        167_u32,
        179_u32,
        193_u32,
        199_u32,
        211_u32,
        227_u32,
        241_u32,
        257_u32,
        277_u32,
        293_u32,
        313_u32,
        337_u32,
        359_u32,
        383_u32,
        409_u32,
        439_u32,
        467_u32,
        503_u32,
        541_u32,
        577_u32,
        619_u32,
        661_u32,
        709_u32,
        761_u32,
        823_u32,
        887_u32,
        953_u32,
        1031_u32,
        1109_u32,
        1193_u32,
        1289_u32,
        1381_u32,
        1493_u32,
        1613_u32,
        1741_u32,
        1879_u32,
        2029_u32,
        2179_u32,
        2357_u32,
        2549_u32,
        2753_u32,
        2971_u32,
        3209_u32,
        3469_u32,
        3739_u32,
        4027_u32,
        4349_u32,
        4703_u32,
        5087_u32,
        5503_u32,
        5953_u32,
        6427_u32,
        6949_u32,
        7517_u32,
        8123_u32,
        8783_u32,
        9497_u32,
        10273_u32,
        11113_u32,
        12011_u32,
        12983_u32,
        14033_u32,
        15173_u32,
        16411_u32,
        17749_u32,
        19183_u32,
        20753_u32,
        22447_u32,
        24281_u32,
        26267_u32,
        28411_u32,
        30727_u32,
        33223_u32,
        35933_u32,
        38873_u32,
        42043_u32,
        45481_u32,
        49201_u32,
        53201_u32,
        57557_u32,
        62233_u32,
        67307_u32,
        72817_u32,
        78779_u32,
        85229_u32,
        92203_u32,
        99733_u32,
        107897_u32,
        116731_u32,
        126271_u32,
        136607_u32,
        147793_u32,
        159871_u32,
        172933_u32,
        187091_u32,
        202409_u32,
        218971_u32,
        236897_u32,
        256279_u32,
        277261_u32,
        299951_u32,
        324503_u32,
        351061_u32,
        379787_u32,
        410857_u32,
        444487_u32,
        480881_u32,
        520241_u32,
        562841_u32,
        608903_u32,
        658753_u32,
        712697_u32,
        771049_u32,
        834181_u32,
        902483_u32,
        976369_u32,
        1056323_u32,
        1142821_u32,
        1236397_u32,
        1337629_u32,
        1447153_u32,
        1565659_u32,
        1693859_u32,
        1832561_u32,
        1982627_u32,
        2144977_u32,
        2320627_u32,
        2510653_u32,
        2716249_u32,
        2938679_u32,
        3179303_u32,
        3439651_u32,
        3721303_u32,
        4026031_u32,
        4355707_u32,
        4712381_u32,
        5098259_u32,
        5515729_u32,
        5967347_u32,
        6456007_u32,
        6984629_u32,
        7556579_u32,
        8175383_u32,
        8844859_u32,
        9569143_u32,
        10352717_u32,
        11200489_u32,
        12117689_u32,
        13109983_u32,
        14183539_u32,
        15345007_u32,
        16601593_u32,
        17961079_u32,
        19431899_u32,
        21023161_u32,
        22744717_u32,
        24607243_u32,
        26622317_u32,
        28802401_u32,
        31160981_u32,
        33712729_u32,
        36473443_u32,
        39460231_u32,
        42691603_u32,
        46187573_u32,
        49969847_u32,
        54061849_u32,
        58488943_u32,
        63278561_u32,
        68460391_u32,
        74066549_u32,
        80131819_u32,
        86693767_u32,
        93793069_u32,
        101473717_u32,
        109783337_u32,
        118773397_u32,
        128499677_u32,
        139022417_u32,
        150406843_u32,
        162723577_u32,
        176048909_u32,
        190465427_u32,
        206062531_u32,
        222936881_u32,
        241193053_u32,
        260944219_u32,
        282312799_u32,
        305431229_u32,
        330442829_u32,
        357502601_u32,
        386778277_u32,
        418451333_u32,
        452718089_u32,
        489790921_u32,
        529899637_u32,
        573292817_u32,
        620239453_u32,
        671030513_u32,
        725980837_u32,
        785430967_u32,
        849749479_u32,
        919334987_u32,
        994618837_u32,
        1076067617_u32,
        1164186217_u32,
        1259520799_u32,
        1362662261_u32,
        1474249943_u32,
        1594975441_u32,
        1725587117_u32,
        1866894511_u32,
    ])));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_coroutine_handle_void_ {
    #[offset(0)]
    #[byte_size(8)]
    address_: AnyPtr,
}
impl std_coroutine_handle_void_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut _a0: AnyPtr) {
        field!(this, address_).write(AnyPtr::default());
    }
    pub fn operator_assign_3(
        this: LvalueRef<Self>,
        mut _a0: AnyPtr,
    ) -> LvalueRef<std_coroutine_handle_void_> {
        let this = this.as_pointer();
        field!(this, address_).write(AnyPtr::default());
        return LvalueRef::bind((this).clone());
    }
    pub fn address(this: LvalueRef<Const<Self>>) -> AnyPtr {
        let this = this.const_cast();
        return field!(this, address_).cloned();
    }
    pub fn from_address(mut address: AnyPtr) -> std_coroutine_handle_void_ {
        let mut result: std_coroutine_handle_void_ = <std_coroutine_handle_void_>::default();
        result.address_ = (address).clone();
        return result;
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((field!(this, address_).cloned()).is_null());
    }
    pub fn done(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return libcc2rs::coroutine::done(field!(this, address_).cloned());
    }
    pub fn operator_call(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        libcc2rs::coroutine::resume(field!(this, address_).cloned());
    }
    pub fn resume(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        libcc2rs::coroutine::resume(field!(this, address_).cloned());
    }
    pub fn destroy(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        libcc2rs::coroutine::destroy(field!(this, address_).cloned());
    }
}
impl Default for std_coroutine_handle_void_ {
    fn default() -> Self {
        {
            std_coroutine_handle_void_ {
                address_: AnyPtr::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_coroutine_handle_std_noop_coroutine_promise_ {
    #[offset(0)]
    #[byte_size(8)]
    address_: AnyPtr,
}
impl std_coroutine_handle_std_noop_coroutine_promise_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn to_std_coroutine_handle_void_(
        this: LvalueRef<Const<Self>>,
    ) -> std_coroutine_handle_void_ {
        let this = this.const_cast();
        return { std_coroutine_handle_void_::from_address(field!(this, address_).cloned()) };
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return true;
    }
    pub fn done(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return false;
    }
    pub fn operator_call(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
    }
    pub fn resume(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
    }
    pub fn destroy(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
    }
    pub fn promise(this: LvalueRef<Const<Self>>) -> LvalueRef<std_noop_coroutine_promise> {
        let this = this.const_cast();
        return LvalueRef::bind(__cpp2rust_noop_promise_15.with(|v| v.as_pointer()));
    }
    pub fn address(this: LvalueRef<Const<Self>>) -> AnyPtr {
        let this = this.const_cast();
        return field!(this, address_).cloned();
    }
}
impl Default for std_coroutine_handle_std_noop_coroutine_promise_ {
    fn default() -> Self {
        {
            std_coroutine_handle_std_noop_coroutine_promise_ {
                address_: <AnyPtr as libcc2rs::coroutine::Handle>::noop(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_coroutine_handle_Fire_promise_type_ {
    #[offset(0)]
    #[byte_size(8)]
    address_: AnyPtr,
}
impl std_coroutine_handle_Fire_promise_type_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn from_address(mut address: AnyPtr) -> std_coroutine_handle_Fire_promise_type_ {
        let mut result: std_coroutine_handle_Fire_promise_type_ =
            <std_coroutine_handle_Fire_promise_type_>::default();
        result.address_ = (address).clone();
        return result;
    }
    pub fn to_std_coroutine_handle_void_(
        this: LvalueRef<Const<Self>>,
    ) -> std_coroutine_handle_void_ {
        let this = this.const_cast();
        return { std_coroutine_handle_void_::from_address(field!(this, address_).cloned()) };
    }
}
impl Default for std_coroutine_handle_Fire_promise_type_ {
    fn default() -> Self {
        {
            std_coroutine_handle_Fire_promise_type_ {
                address_: AnyPtr::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_coroutine_handle_Counter_promise_type_ {
    #[offset(0)]
    #[byte_size(8)]
    address_: AnyPtr,
}
impl std_coroutine_handle_Counter_promise_type_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn from_promise(
        promise: LvalueRef<Counter_promise_type>,
    ) -> std_coroutine_handle_Counter_promise_type_ {
        let promise = promise.as_pointer();
        return {
            std_coroutine_handle_Counter_promise_type_::from_address(
                <AnyPtr as libcc2rs::coroutine::Handle>::from_promise(((promise).clone()).to_any()),
            )
        };
    }
    pub fn from_address(mut address: AnyPtr) -> std_coroutine_handle_Counter_promise_type_ {
        let mut result: std_coroutine_handle_Counter_promise_type_ =
            <std_coroutine_handle_Counter_promise_type_>::default();
        result.address_ = (address).clone();
        return result;
    }
    pub fn to_std_coroutine_handle_void_(
        this: LvalueRef<Const<Self>>,
    ) -> std_coroutine_handle_void_ {
        let this = this.const_cast();
        return { std_coroutine_handle_void_::from_address(field!(this, address_).cloned()) };
    }
    pub fn done(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return libcc2rs::coroutine::done(field!(this, address_).cloned());
    }
    pub fn operator_call(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        libcc2rs::coroutine::resume(field!(this, address_).cloned());
    }
    pub fn resume(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        libcc2rs::coroutine::resume(field!(this, address_).cloned());
    }
    pub fn promise(this: LvalueRef<Const<Self>>) -> LvalueRef<Counter_promise_type> {
        let this = this.const_cast();
        return LvalueRef::bind(
            libcc2rs::coroutine::promise(field!(this, address_).cloned())
                .reinterpret_cast::<Counter_promise_type>(),
        );
    }
}
impl Default for std_coroutine_handle_Counter_promise_type_ {
    fn default() -> Self {
        {
            std_coroutine_handle_Counter_promise_type_ {
                address_: AnyPtr::default(),
            }
        }
    }
}
pub fn operator_eq_0(a: std_coroutine_handle_void_, b: std_coroutine_handle_void_) -> bool {
    let a: Value<std_coroutine_handle_void_> = Rc::new(RefCell::new(a));
    let b: Value<std_coroutine_handle_void_> = Rc::new(RefCell::new(b));
    return ({ std_coroutine_handle_void_::address(LvalueRef::bind(a.as_pointer())) })
        == ({ std_coroutine_handle_void_::address(LvalueRef::bind(b.as_pointer())) });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_noop_coroutine_promise {}
thread_local!(
    pub static __cpp2rust_noop_promise_15: Value<std_noop_coroutine_promise> =
        Rc::new(RefCell::new(<std_noop_coroutine_promise>::default()));
);
pub fn noop_coroutine_16() -> std_coroutine_handle_std_noop_coroutine_promise_ {
    return <std_coroutine_handle_std_noop_coroutine_promise_>::default();
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_suspend_always {}
impl std_suspend_always {
    pub fn await_ready(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return false;
    }
    pub fn await_suspend(this: LvalueRef<Const<Self>>, mut _a0: std_coroutine_handle_void_) {
        let this = this.const_cast();
    }
    pub fn await_resume(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_suspend_never {}
impl std_suspend_never {
    pub fn await_ready(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return true;
    }
    pub fn await_suspend(this: LvalueRef<Const<Self>>, mut _a0: std_coroutine_handle_void_) {
        let this = this.const_cast();
    }
    pub fn await_resume(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
    }
}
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
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<i32>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_int_> =
            Rc::new(RefCell::new(<std_default_delete_int_>::default()));
        std_default_delete_int_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<i32>) {
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_2(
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
pub fn make_unique_17(
    __return: Ptr<std_unique_ptr_int__std_default_delete_int__>,
    args: RvalueRef<i32>,
) {
    let args = args.as_pointer();
    std_unique_ptr_int__std_default_delete_int__::constructor_3_1(
        __return.clone(),
        Ptr::alloc(args.read()),
    );
    return;
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_unordered_set_std_coroutine_handle_void___std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void___ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_ , }
impl std_unordered_set_std_coroutine_handle_void___std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void___ { pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_unordered_set_std_coroutine_handle_void___std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::constructor_13(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_unordered_set_std_coroutine_handle_void___std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::constructor_15(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_13(this: Ptr<Self>, __a0: ParameterObject<CxxInitializerList<std_coroutine_handle_void_> >, mut __a1: usize , __a2: LvalueRef<Const<std_hash_std_coroutine_handle_void__ >>, __a3: LvalueRef<Const<std_equal_to_std_coroutine_handle_void__ >>, __a4: LvalueRef<Const<CxxAllocator<std_coroutine_handle_void_> >>, ) { let __a0 = __a0.as_pointer(); let __a2 = __a2.const_cast(); let __a3 = __a3.const_cast(); let __a4 = __a4.const_cast(); std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::constructor_9(field_ptr!(this, __base), ParameterObject::bind(__a0) , __a1 , LvalueRef::bind((__a2 ).clone() ), LvalueRef::bind((__a3 ).clone() ), LvalueRef::bind((__a4 ).clone() )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Fire_promise_type {}
impl Fire_promise_type {
    pub fn get_return_object(this: LvalueRef<Self>) -> Fire {
        let this = this.as_pointer();
        return <Fire>::default();
    }
    pub fn initial_suspend(this: LvalueRef<Self>) -> std_suspend_never {
        let this = this.as_pointer();
        return <std_suspend_never>::default();
    }
    pub fn final_suspend(this: LvalueRef<Self>) -> std_suspend_never {
        let this = this.as_pointer();
        return <std_suspend_never>::default();
    }
    pub fn return_void(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
    pub fn unhandled_exception(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ::libcc2rs::rethrow();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Fire {}
thread_local!(
    pub static queue_18: Value<CxxVector<std_coroutine_handle_void_>> = {
        let __static: Value<CxxVector<std_coroutine_handle_void_>> = Rc::new(RefCell::new({
            let __v: Value<CxxVector<std_coroutine_handle_void_>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            CxxVector::construct(__v.as_pointer(), ());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                queue_18.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Yield {
    #[offset(0)]
    pub really: bool,
}
impl Yield {
    pub fn await_ready(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return false;
    }
    pub fn await_suspend(this: LvalueRef<Self>, mut h: std_coroutine_handle_void_) -> bool {
        let this = this.as_pointer();
        if field!(this, really).read() {
            CxxVector::push_back(
                (queue_18.with(|v| v.as_pointer())).bind_lvalue(),
                (h).clone(),
            );
        }
        return field!(this, really).read();
    }
    pub fn await_resume(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return if field!(this, really).read() { 1 } else { 2 };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Ref {
    #[offset(0)]
    #[byte_size(8)]
    pub r: Ptr<i32>,
}
impl Ref {
    pub fn await_ready(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return true;
    }
    pub fn await_suspend(this: LvalueRef<Self>, mut _a0: std_coroutine_handle_void_) {
        let this = this.as_pointer();
    }
    pub fn await_resume(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        return LvalueRef::bind((field!(this, r).cloned()).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct Str {
    #[offset(0)]
    #[byte_size(32)]
    pub s: Vec<i8>,
}
impl Str {
    pub fn await_ready(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return false;
    }
    pub fn await_suspend(this: LvalueRef<Self>, mut h: std_coroutine_handle_void_) {
        let this = this.as_pointer();
        CxxVector::push_back(
            (queue_18.with(|v| v.as_pointer())).bind_lvalue(),
            (h).clone(),
        );
    }
    pub fn await_resume(this: LvalueRef<Self>, __return: Ptr<Vec<i8>>) {
        let this = this.as_pointer();
        __return.write({
            let mut r = field!(this, s).cloned();
            r.pop();
            (Ptr::<i8>::from_string_literal(b"!")).with_c_str(|__s| r.extend_from_slice(__s));
            r.push(0);
            r
        });
        return;
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Str>) {
        let _a0 = _a0.as_pointer();
        field!(this, s).write(field!(_a0, s).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, s)));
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
    }
}
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct Big {
    #[offset(0)]
    pub v: i32,
}
impl Big {
    pub fn constructor_1(this: Ptr<Self>, mut i: i32) {
        field!(this, v).write(i);
        printf!(b"Big %d\n", i);
    }
}
impl Destructible for Big {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        printf!(b"~Big %d\n", field!(this, v).read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct MakeBig {}
impl MakeBig {
    pub fn await_ready(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return true;
    }
    pub fn await_suspend(this: LvalueRef<Self>, mut _a0: std_coroutine_handle_void_) {
        let this = this.as_pointer();
    }
    pub fn await_resume(this: LvalueRef<Self>, __return: Ptr<Big>) {
        let this = this.as_pointer();
        Big::constructor_1(__return.clone(), 9);
        return;
    }
}
pub fn run_20(
    mut name: Ptr<i8>,
    p: ParameterObject<std_unique_ptr_int__std_default_delete_int__>,
) -> Fire {
    let p = p.as_pointer();
    let p = {
        let __p = Ptr::alloc(
            <std_unique_ptr_int__std_default_delete_int__ as ZeroInitialization>::zero_init(),
        );
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            __p.clone(),
            RvalueRef::bind((p).clone()),
        );
        __p
    };
    let __promise = Ptr::alloc(<Fire_promise_type>::default());
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise).to_any());
    let __object = { Fire_promise_type::get_return_object(LvalueRef::bind((__promise).clone())) };
    ::libcc2rs::coroutine::start(&__frame, {
        let __frame = __frame.clone();
        async move {
            {
                let _owned_p = ::libcc2rs::coroutine::OnDrop::new({
                    let p = p.clone();
                    move || {
                        {
                            let __p = (p).clone();
                            if !__p.is_null() {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                                __p.delete();
                            }
                        };
                    }
                });
                let _ = &name;
                let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                    let __promise = __promise.clone();
                    move || {
                        __promise.delete();
                    }
                });
                {
                    temporary!(__tmp_2: Value<std_suspend_never > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_0: Ptr<std_suspend_never> = temporary!(
                            __tmp_2 = Rc::new(RefCell::new({
                                Fire_promise_type::initial_suspend(LvalueRef::bind(
                                    (__promise).clone(),
                                ))
                            }))
                        );
                        if !({
                            std_suspend_never::await_ready(LvalueRef::bind((__awaiter_0).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_0 = __awaiter_0.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_3: Value<std_coroutine_handle_Fire_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        {
                                            std_suspend_never::await_suspend(
                                                LvalueRef::bind((__awaiter_0).clone()),
                                                {
                                                    std_coroutine_handle_Fire_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_3 = Rc::new(RefCell::new(  { std_coroutine_handle_Fire_promise_type_::from_address ( __frame.clone() , ) }   )))) , )
                                                },
                                            )
                                        }
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        ({
                            std_suspend_never::await_resume(LvalueRef::bind((__awaiter_0).clone()))
                        })
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { { { let mut x : i32 = { temporary!(__tmp_4: Value<Yield > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_1: Ptr< Yield >  = temporary!(__tmp_4 = Rc::new(RefCell::new(Yield { really : true , } ))) ;if !(  { Yield::await_ready ( LvalueRef::bind((__awaiter_1 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_1 = __awaiter_1.clone();let __frame = __frame.clone(); move ||  { ::libcc2rs::coroutine::Resumption::suspend_if({ temporary!(__tmp_5: Value<std_coroutine_handle_Fire_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Yield::await_suspend ( LvalueRef::bind((__awaiter_1 ).clone()) ,   { std_coroutine_handle_Fire_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_5 = Rc::new(RefCell::new(  { std_coroutine_handle_Fire_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ) } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Yield::await_resume ( LvalueRef::bind((__awaiter_1 ).clone()) , ) } ) } } ;
;
;
printf!( b"%s %d\n" , (name ).clone() , x ) ;
{ temporary!(__tmp_6: Value<Yield > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));x = { let __awaiter_2: Ptr< Yield >  = temporary!(__tmp_6 = Rc::new(RefCell::new(Yield { really : false , } ))) ;if !(  { Yield::await_ready ( LvalueRef::bind((__awaiter_2 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_2 = __awaiter_2.clone();let __frame = __frame.clone(); move ||  { ::libcc2rs::coroutine::Resumption::suspend_if({ temporary!(__tmp_7: Value<std_coroutine_handle_Fire_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Yield::await_suspend ( LvalueRef::bind((__awaiter_2 ).clone()) ,   { std_coroutine_handle_Fire_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_7 = Rc::new(RefCell::new(  { std_coroutine_handle_Fire_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ) } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Yield::await_resume ( LvalueRef::bind((__awaiter_2 ).clone()) , ) } ) } } ;
printf!( b"%s %d\n" , (name ).clone() , x ) ;
{ temporary!(__tmp_8: Value<Ref > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));({ let __awaiter_3: Ptr< Ref >  = temporary!(__tmp_8 = Rc::new(RefCell::new(Ref { r : (  { std_unique_ptr_int__std_default_delete_int__ :: operator_deref ( LvalueRef::bind((p ).clone()) , ) }   ).as_pointer() , } ))) ;if !(  { Ref::await_ready ( LvalueRef::bind((__awaiter_3 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_3 = __awaiter_3.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_9: Value<std_coroutine_handle_Fire_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Ref::await_suspend ( LvalueRef::bind((__awaiter_3 ).clone()) ,   { std_coroutine_handle_Fire_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_9 = Rc::new(RefCell::new(  { std_coroutine_handle_Fire_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } (  { Ref::await_resume ( LvalueRef::bind((__awaiter_3 ).clone()) , ) }   ).as_pointer()  }) .write( 42 ) } ;
{ temporary!(__tmp_10: Value<Ref > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));({ let __awaiter_4: Ptr< Ref >  = temporary!(__tmp_10 = Rc::new(RefCell::new(Ref { r : (  { std_unique_ptr_int__std_default_delete_int__ :: operator_deref ( LvalueRef::bind((p ).clone()) , ) }   ).as_pointer() , } ))) ;if !(  { Ref::await_ready ( LvalueRef::bind((__awaiter_4 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_4 = __awaiter_4.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_11: Value<std_coroutine_handle_Fire_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Ref::await_suspend ( LvalueRef::bind((__awaiter_4 ).clone()) ,   { std_coroutine_handle_Fire_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_11 = Rc::new(RefCell::new(  { std_coroutine_handle_Fire_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } (  { Ref::await_resume ( LvalueRef::bind((__awaiter_4 ).clone()) , ) }   ).as_pointer()  }) .with_mut(|__v| { __v. prefix_inc (); }) } ;
printf!( b"%s %d\n" , (name ).clone() ,  (  { std_unique_ptr_int__std_default_delete_int__ :: operator_deref ( LvalueRef::bind((p ).clone()) , ) }   ).as_pointer().read()  ) ;
let r : Ptr< i32 > = { temporary!(__tmp_12: Value<Ref > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_5: Ptr< Ref >  = temporary!(__tmp_12 = Rc::new(RefCell::new(Ref { r : (  { std_unique_ptr_int__std_default_delete_int__ :: operator_deref ( LvalueRef::bind((p ).clone()) , ) }   ).as_pointer() , } ))) ;if !(  { Ref::await_ready ( LvalueRef::bind((__awaiter_5 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_5 = __awaiter_5.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_13: Value<std_coroutine_handle_Fire_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Ref::await_suspend ( LvalueRef::bind((__awaiter_5 ).clone()) ,   { std_coroutine_handle_Fire_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_13 = Rc::new(RefCell::new(  { std_coroutine_handle_Fire_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } (  { Ref::await_resume ( LvalueRef::bind((__awaiter_5 ).clone()) , ) }   ).as_pointer()  } } ;
;
;
r .with_mut(|__v| __v. postfix_inc ()) ;
object!(s,  Vec<i8>  , |s| { temporary!(__tmp_14: Value<Str > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_6: Ptr< Str >  = temporary!(__tmp_14 = Rc::new(RefCell::new(Str { s : {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"abc" ) ).to_c_bytes(); __bytes.push(0); __bytes} , } ))) ;if !(  { Str::await_ready ( LvalueRef::bind((__awaiter_6 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_6 = __awaiter_6.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_15: Value<std_coroutine_handle_Fire_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Str::await_suspend ( LvalueRef::bind((__awaiter_6 ).clone()) ,   { std_coroutine_handle_Fire_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_15 = Rc::new(RefCell::new(  { std_coroutine_handle_Fire_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Str::await_resume ( LvalueRef::bind((__awaiter_6 ).clone()) , s.clone() , ) } ) }  }); ;
;
{ temporary!(__tmp_18: Value<Str > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_17: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));printf!( b"%s %s %d %zu\n" , (name ).clone() ,  s .decay()   ,  (  { std_unique_ptr_int__std_default_delete_int__ :: operator_deref ( LvalueRef::bind((p ).clone()) , ) }   ).as_pointer().read()  , match (temporary!(__tmp_17, { let __awaiter_7: Ptr< Str >  = temporary!(__tmp_18 = Rc::new(RefCell::new(Str { s : {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"xy" ) ).to_c_bytes(); __bytes.push(0); __bytes} , } ))) ;if !(  { Str::await_ready ( LvalueRef::bind((__awaiter_7 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_7 = __awaiter_7.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_19: Value<std_coroutine_handle_Fire_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Str::await_suspend ( LvalueRef::bind((__awaiter_7 ).clone()) ,   { std_coroutine_handle_Fire_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_19 = Rc::new(RefCell::new(  { std_coroutine_handle_Fire_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Str::await_resume ( LvalueRef::bind((__awaiter_7 ).clone()) , __tmp_17.as_pointer() , ) } ) } ),) { (__tmp_16,) => {  ( *__tmp_16.upgrade().deref()  ).len() - 1  } } ) } ;
object!(b,  Big  , |b| { temporary!(__tmp_20: Value<MakeBig > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_8: Ptr< MakeBig >  = temporary!(__tmp_20 = Rc::new(RefCell::new(<MakeBig >::default() ))) ;if !(  { MakeBig::await_ready ( LvalueRef::bind((__awaiter_8 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_8 = __awaiter_8.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_21: Value<std_coroutine_handle_Fire_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { MakeBig::await_suspend ( LvalueRef::bind((__awaiter_8 ).clone()) ,   { std_coroutine_handle_Fire_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_21 = Rc::new(RefCell::new(  { std_coroutine_handle_Fire_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { MakeBig::await_resume ( LvalueRef::bind((__awaiter_8 ).clone()) , b.clone() , ) } ) }  }); ;
;
{ temporary!(__tmp_23: Value<MakeBig > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_22: Value<Big > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));printf!( b"%d\n" ,   { (*b.borrow()) . v  } + field!(temporary!(__tmp_22, { let __awaiter_9: Ptr< MakeBig >  = temporary!(__tmp_23 = Rc::new(RefCell::new(<MakeBig >::default() ))) ;if !(  { MakeBig::await_ready ( LvalueRef::bind((__awaiter_9 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_9 = __awaiter_9.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_24: Value<std_coroutine_handle_Fire_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { MakeBig::await_suspend ( LvalueRef::bind((__awaiter_9 ).clone()) ,   { std_coroutine_handle_Fire_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_24 = Rc::new(RefCell::new(  { std_coroutine_handle_Fire_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { MakeBig::await_resume ( LvalueRef::bind((__awaiter_9 ).clone()) , __tmp_22.as_pointer() , ) } ) } ) , v).read()   ) } ;
} ( { Fire_promise_type::return_void ( LvalueRef::bind((__promise ).clone()) , ) } ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || {
                        {
                            Fire_promise_type::unhandled_exception(LvalueRef::bind(
                                (__promise).clone(),
                            ))
                        };
                    })
                    .await;
                }
                {
                    temporary!(__tmp_25: Value<std_suspend_never > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_10: Ptr<std_suspend_never> = temporary!(
                            __tmp_25 = Rc::new(RefCell::new({
                                Fire_promise_type::final_suspend(LvalueRef::bind(
                                    (__promise).clone(),
                                ))
                            }))
                        );
                        if !({
                            std_suspend_never::await_ready(LvalueRef::bind((__awaiter_10).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_10 = __awaiter_10.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_26: Value<std_coroutine_handle_Fire_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        {
                                            std_suspend_never::await_suspend(
                                                LvalueRef::bind((__awaiter_10).clone()),
                                                {
                                                    std_coroutine_handle_Fire_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_26 = Rc::new(RefCell::new(  { std_coroutine_handle_Fire_promise_type_::from_address ( __frame.clone() , ) }   )))) , )
                                                },
                                            )
                                        }
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        ({
                            std_suspend_never::await_resume(LvalueRef::bind((__awaiter_10).clone()))
                        })
                    }
                };
            }
        }
    });
    __object
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Obj {
    #[offset(0)]
    pub base: i32,
}
impl Obj {
    pub fn member(this: LvalueRef<Self>, mut n: i32) -> Fire {
        let this = this.as_pointer();
        let __promise = Ptr::alloc(<Fire_promise_type>::default());
        let __frame = ::libcc2rs::coroutine::Handle::create((__promise).to_any());
        let __object =
            { Fire_promise_type::get_return_object(LvalueRef::bind((__promise).clone())) };
        ::libcc2rs::coroutine::start(&__frame, {
            let __frame = __frame.clone();
            async move {
                {
                    let _ = &n;
                    let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                        let __promise = __promise.clone();
                        move || {
                            __promise.delete();
                        }
                    });
                    {
                        temporary!(__tmp_27: Value<std_suspend_never > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            let __awaiter_11: Ptr<std_suspend_never> = temporary!(
                                __tmp_27 = Rc::new(RefCell::new({
                                    Fire_promise_type::initial_suspend(LvalueRef::bind(
                                        (__promise).clone(),
                                    ))
                                }))
                            );
                            if !({
                                std_suspend_never::await_ready(LvalueRef::bind(
                                    (__awaiter_11).clone(),
                                ))
                            }) {
                                let __await_suspend = {
                                    let __awaiter_11 = __awaiter_11.clone();
                                    let __frame = __frame.clone();
                                    move || {
                                        {
                                            temporary!(__tmp_28: Value<std_coroutine_handle_Fire_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                            {
                                                std_suspend_never::await_suspend(
                                                    LvalueRef::bind((__awaiter_11).clone()),
                                                    {
                                                        std_coroutine_handle_Fire_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_28 = Rc::new(RefCell::new(  { std_coroutine_handle_Fire_promise_type_::from_address ( __frame.clone() , ) }   )))) , )
                                                    },
                                                )
                                            }
                                        };
                                        ::libcc2rs::coroutine::Resumption::Suspend
                                    }
                                };
                                ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                            }
                            ({
                                std_suspend_never::await_resume(LvalueRef::bind(
                                    (__awaiter_11).clone(),
                                ))
                            })
                        }
                    };
                    let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { { { { let mut i : i32 = 0 ;
;
;
'loop_: while   i < n   { 'for_body: { { temporary!(__tmp_29: Value<Yield > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_12: Ptr< Yield >  = temporary!(__tmp_29 = Rc::new(RefCell::new(Yield { really : true , } ))) ;if !(  { Yield::await_ready ( LvalueRef::bind((__awaiter_12 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_12 = __awaiter_12.clone();let __frame = __frame.clone(); move ||  { ::libcc2rs::coroutine::Resumption::suspend_if({ temporary!(__tmp_30: Value<std_coroutine_handle_Fire_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Yield::await_suspend ( LvalueRef::bind((__awaiter_12 ).clone()) ,   { std_coroutine_handle_Fire_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_30 = Rc::new(RefCell::new(  { std_coroutine_handle_Fire_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ) } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Yield::await_resume ( LvalueRef::bind((__awaiter_12 ).clone()) , ) } ) } } ;
{ field!(this , base).with_mut(|__v| *__v = *__v + i ) } ;
} i . postfix_inc () ;
} } printf!( b"base %d\n" , field!(this , base).read() ) ;
} ( { Fire_promise_type::return_void ( LvalueRef::bind((__promise ).clone()) , ) } ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                    if let Err(__caught) = __result {
                        ::libcc2rs::coroutine::unhandled(&__frame, __caught, || {
                            {
                                Fire_promise_type::unhandled_exception(LvalueRef::bind(
                                    (__promise).clone(),
                                ))
                            };
                        })
                        .await;
                    }
                    {
                        temporary!(__tmp_31: Value<std_suspend_never > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            let __awaiter_13: Ptr<std_suspend_never> = temporary!(
                                __tmp_31 = Rc::new(RefCell::new({
                                    Fire_promise_type::final_suspend(LvalueRef::bind(
                                        (__promise).clone(),
                                    ))
                                }))
                            );
                            if !({
                                std_suspend_never::await_ready(LvalueRef::bind(
                                    (__awaiter_13).clone(),
                                ))
                            }) {
                                let __await_suspend = {
                                    let __awaiter_13 = __awaiter_13.clone();
                                    let __frame = __frame.clone();
                                    move || {
                                        {
                                            temporary!(__tmp_32: Value<std_coroutine_handle_Fire_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                            {
                                                std_suspend_never::await_suspend(
                                                    LvalueRef::bind((__awaiter_13).clone()),
                                                    {
                                                        std_coroutine_handle_Fire_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_32 = Rc::new(RefCell::new(  { std_coroutine_handle_Fire_promise_type_::from_address ( __frame.clone() , ) }   )))) , )
                                                    },
                                                )
                                            }
                                        };
                                        ::libcc2rs::coroutine::Resumption::Suspend
                                    }
                                };
                                ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend)
                                    .await;
                            }
                            ({
                                std_suspend_never::await_resume(LvalueRef::bind(
                                    (__awaiter_13).clone(),
                                ))
                            })
                        }
                    };
                }
            }
        });
        __object
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Obj {
    fn default() -> Self {
        { Obj { base: 100 } }
    }
}
pub fn drain_21() {
    'loop_: while !((*queue_18.with(Value::clone).borrow()).empty()) {
        object!(mut q, CxxVector<std_coroutine_handle_void_>, |q| {
            CxxVector::construct(q, ((queue_18.with(|v| v.as_pointer())).bind_rvalue(),))
        });
        CxxVector::clear((queue_18.with(|v| v.as_pointer())).bind_lvalue());
        {
            let __begin2: Value<RandomAccessIterator<std_coroutine_handle_void_>> =
                Rc::new(RefCell::new((q).begin()));
            let __end2: Value<RandomAccessIterator<std_coroutine_handle_void_>> =
                Rc::new(RefCell::new((q).end()));
            'loop_: for _ in Iterator::new(
                (__begin2.as_pointer()).bind_lvalue(),
                (__end2.as_pointer()).bind_lvalue_const(),
            ) {
                let h: Value<std_coroutine_handle_void_> = Rc::new(RefCell::new(
                    (*(Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const()))
                        .as_pointer()
                        .upgrade()
                        .deref())
                    .clone(),
                ));
                {
                    std_coroutine_handle_void_::resume(LvalueRef::bind(h.as_pointer()))
                };
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Counter_promise_type {
    #[offset(0)]
    pub seen: i32,
    #[offset(4)]
    pub arg: i32,
}
impl Counter_promise_type {
    pub fn constructor_1(this: Ptr<Self>, mut a: i32, s: LvalueRef<Vec<i8>>) {
        let s = s.as_pointer();
        field!(this, seen).write(0);
        field!(this, arg).write(a);
        {
            let __s = (Ptr::<i8>::from_string_literal(b"ctor")).to_c_bytes();
            s.with_mut(|__v: &mut Vec<i8>| __v.append_chars(&__s));
        };
    }
    pub fn get_return_object(this: LvalueRef<Self>) -> std_coroutine_handle_Counter_promise_type_ {
        let this = this.as_pointer();
        return {
            std_coroutine_handle_Counter_promise_type_::from_promise(LvalueRef::bind(
                (this).clone(),
            ))
        };
    }
    pub fn initial_suspend(this: LvalueRef<Self>) -> std_suspend_never {
        let this = this.as_pointer();
        return <std_suspend_never>::default();
    }
    pub fn final_suspend(this: LvalueRef<Self>) -> std_suspend_always {
        let this = this.as_pointer();
        return <std_suspend_always>::default();
    }
    pub fn return_value(this: LvalueRef<Self>, mut v: i32) {
        let this = this.as_pointer();
        field!(this, seen).write(v);
    }
    pub fn unhandled_exception(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
    pub fn await_transform(this: LvalueRef<Self>, mut v: i32) -> std_suspend_always {
        let this = this.as_pointer();
        {
            let __rhs = v * field!(this, arg).read();
            field!(this, seen).with_mut(|__v| *__v = *__v + __rhs)
        };
        return <std_suspend_always>::default();
    }
    pub fn yield_value(this: LvalueRef<Self>, mut v: i32) -> std_suspend_always {
        let this = this.as_pointer();
        field!(this, seen).write(-v);
        return <std_suspend_always>::default();
    }
    pub fn await_transform_8_struct_Yield(
        this: LvalueRef<Self>,
        t: RvalueRef<Yield>,
    ) -> RvalueRef<Yield> {
        let this = this.as_pointer();
        let t = t.as_pointer();
        return RvalueRef::bind((t).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Counter {
    #[offset(0)]
    #[byte_size(8)]
    pub h: std_coroutine_handle_Counter_promise_type_,
}
impl Counter {
    pub fn constructor_1(this: Ptr<Self>, mut h: std_coroutine_handle_Counter_promise_type_) {
        field!(this, h).write((h).clone());
    }
}
pub fn count_22(mut _a0: i32, s: LvalueRef<Vec<i8>>) -> Counter {
    let s = s.as_pointer();
    let __promise = {
        let __p = Ptr::alloc(<Counter_promise_type as ZeroInitialization>::zero_init());
        Counter_promise_type::constructor_1(__p.clone(), _a0, LvalueRef::bind((s).clone()));
        __p
    };
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise).to_any());
    let mut __coro_gro: std_coroutine_handle_Counter_promise_type_ =
        { Counter_promise_type::get_return_object(LvalueRef::bind((__promise).clone())) };
    ::libcc2rs::coroutine::start(&__frame, {
        let __frame = __frame.clone();
        async move {
            {
                let _ = &_a0;
                let _ = &s;
                let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                    let __promise = __promise.clone();
                    move || {
                        __promise.delete();
                    }
                });
                {
                    temporary!(__tmp_33: Value<std_suspend_never > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_14: Ptr<std_suspend_never> = temporary!(
                            __tmp_33 = Rc::new(RefCell::new({
                                Counter_promise_type::initial_suspend(LvalueRef::bind(
                                    (__promise).clone(),
                                ))
                            }))
                        );
                        if !({
                            std_suspend_never::await_ready(LvalueRef::bind((__awaiter_14).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_14 = __awaiter_14.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_34: Value<std_coroutine_handle_Counter_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        {
                                            std_suspend_never::await_suspend(
                                                LvalueRef::bind((__awaiter_14).clone()),
                                                {
                                                    std_coroutine_handle_Counter_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_34 = Rc::new(RefCell::new(  { std_coroutine_handle_Counter_promise_type_::from_address ( __frame.clone() , ) }   )))) , )
                                                },
                                            )
                                        }
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        ({
                            std_suspend_never::await_resume(LvalueRef::bind((__awaiter_14).clone()))
                        })
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { { { { temporary!(__tmp_35: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_15: Ptr< std_suspend_always >  = temporary!(__tmp_35 = Rc::new(RefCell::new(  { Counter_promise_type::await_transform ( LvalueRef::bind((__promise ).clone()) , 5 , ) }   ))) ;if !(  { std_suspend_always::await_ready ( LvalueRef::bind((__awaiter_15 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_15 = __awaiter_15.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_36: Value<std_coroutine_handle_Counter_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_suspend_always::await_suspend ( LvalueRef::bind((__awaiter_15 ).clone()) ,   { std_coroutine_handle_Counter_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_36 = Rc::new(RefCell::new(  { std_coroutine_handle_Counter_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { std_suspend_always::await_resume ( LvalueRef::bind((__awaiter_15 ).clone()) , ) } ) } } ;
{ temporary!(__tmp_37: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_16: Ptr< std_suspend_always >  = temporary!(__tmp_37 = Rc::new(RefCell::new(  { Counter_promise_type::yield_value ( LvalueRef::bind((__promise ).clone()) , 3 , ) }   ))) ;if !(  { std_suspend_always::await_ready ( LvalueRef::bind((__awaiter_16 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_16 = __awaiter_16.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_38: Value<std_coroutine_handle_Counter_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_suspend_always::await_suspend ( LvalueRef::bind((__awaiter_16 ).clone()) ,   { std_coroutine_handle_Counter_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_38 = Rc::new(RefCell::new(  { std_coroutine_handle_Counter_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { std_suspend_always::await_resume ( LvalueRef::bind((__awaiter_16 ).clone()) , ) } ) } } ;
switch! ( match { temporary!(__tmp_39: Value<Yield > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_17: Ptr< Yield >  = (  { temporary!(__tmp_39 = Rc::new(RefCell::new(Yield { really : false , } ))); Counter_promise_type::await_transform_8_struct_Yield ( LvalueRef::bind((__promise ).clone()) , RvalueRef ::bind ( __tmp_39.as_pointer() ) , ) }   ).as_pointer() ;if !(  { Yield::await_ready ( LvalueRef::bind((__awaiter_17 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_17 = __awaiter_17.clone();let __frame = __frame.clone(); move ||  { ::libcc2rs::coroutine::Resumption::suspend_if({ temporary!(__tmp_40: Value<std_coroutine_handle_Counter_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Yield::await_suspend ( LvalueRef::bind((__awaiter_17 ).clone()) ,   { std_coroutine_handle_Counter_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_40 = Rc::new(RefCell::new(  { std_coroutine_handle_Counter_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ) } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Yield::await_resume ( LvalueRef::bind((__awaiter_17 ).clone()) , ) } ) } } { __v if __v == 1  => {   { Counter_promise_type::return_value ( LvalueRef::bind((__promise ).clone()) , 1 , ) }   ;
return ::libcc2rs::Flow::Return ( () ) ;
;
}, __v if __v == 2  => { {let __s = (Ptr::<i8 >::from_string_literal(b"two" ) ).to_c_bytes(); s.with_mut(|__v: &mut Vec<i8>| __v.append_chars(&__s));} ;
break ;
},  _ => {} } ) ;
  { Counter_promise_type::return_value ( LvalueRef::bind((__promise ).clone()) , {   (  ( *s.upgrade().deref()  ).len() - 1  ) as i32    } , ) }   ;
return ::libcc2rs::Flow::Return ( () ) ;
;
} ; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || {
                        {
                            Counter_promise_type::unhandled_exception(LvalueRef::bind(
                                (__promise).clone(),
                            ))
                        };
                    })
                    .await;
                }
                {
                    temporary!(__tmp_41: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_18: Ptr<std_suspend_always> = temporary!(
                            __tmp_41 = Rc::new(RefCell::new({
                                Counter_promise_type::final_suspend(LvalueRef::bind(
                                    (__promise).clone(),
                                ))
                            }))
                        );
                        if !({
                            std_suspend_always::await_ready(LvalueRef::bind((__awaiter_18).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_18 = __awaiter_18.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_42: Value<std_coroutine_handle_Counter_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        {
                                            std_suspend_always::await_suspend(
                                                LvalueRef::bind((__awaiter_18).clone()),
                                                {
                                                    std_coroutine_handle_Counter_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_42 = Rc::new(RefCell::new(  { std_coroutine_handle_Counter_promise_type_::from_address ( __frame.clone() , ) }   )))) , )
                                                },
                                            )
                                        }
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        ({
                            std_suspend_always::await_resume(LvalueRef::bind(
                                (__awaiter_18).clone(),
                            ))
                        })
                    }
                };
            }
        }
    });
    return {
        let __v: Value<Counter> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Counter::constructor_1(__v.as_pointer(), (__coro_gro).clone());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        temporary!(__tmp_44: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_43: Value<std_unique_ptr_int__std_default_delete_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_43, {
                temporary!(__tmp_44 = Rc::new(RefCell::new(1)));
                make_unique_17(
                    __tmp_43.as_pointer(),
                    RvalueRef::bind(__tmp_44.as_pointer()),
                )
            });
            run_20(
                Ptr::<i8>::from_string_literal(b"a"),
                ParameterObject::bind(__tmp_43.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_46: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_45: Value<std_unique_ptr_int__std_default_delete_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_45, {
                temporary!(__tmp_46 = Rc::new(RefCell::new(2)));
                make_unique_17(
                    __tmp_45.as_pointer(),
                    RvalueRef::bind(__tmp_46.as_pointer()),
                )
            });
            run_20(
                Ptr::<i8>::from_string_literal(b"b"),
                ParameterObject::bind(__tmp_45.as_pointer()),
            )
        }
    };
    let o: Value<Obj> = Rc::new(RefCell::new(<Obj>::default()));
    {
        Obj::member(LvalueRef::bind(o.as_pointer()), 4)
    };
    {
        drain_21()
    };
    let s: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_s = DestroyGuard::new(&s);
    let c: Value<Counter> = Rc::new(RefCell::new({
        count_22(10, LvalueRef::bind(s.as_pointer()))
    }));
    printf!(
        b"%s %d\n",
        s.decay(),
        field!(
            ({
                std_coroutine_handle_Counter_promise_type_::promise(LvalueRef::bind(field_ptr!(
                    c.as_pointer(),
                    h
                )))
            })
            .as_pointer(),
            seen
        )
        .read()
    );
    std_coroutine_handle_Counter_promise_type_::operator_call(LvalueRef::bind(field_ptr!(
        c.as_pointer(),
        h
    )));
    printf!(
        b"%d %d\n",
        field!(
            ({
                std_coroutine_handle_Counter_promise_type_::promise(LvalueRef::bind(field_ptr!(
                    c.as_pointer(),
                    h
                )))
            })
            .as_pointer(),
            seen
        )
        .read(),
        ({
            std_coroutine_handle_Counter_promise_type_::done(LvalueRef::bind(field_ptr!(
                c.as_pointer(),
                h
            )))
        }) as i32
    );
    {
        std_coroutine_handle_Counter_promise_type_::resume(LvalueRef::bind(field_ptr!(
            c.as_pointer(),
            h
        )))
    };
    printf!(
        b"%d %d\n",
        field!(
            ({
                std_coroutine_handle_Counter_promise_type_::promise(LvalueRef::bind(field_ptr!(
                    c.as_pointer(),
                    h
                )))
            })
            .as_pointer(),
            seen
        )
        .read(),
        ({
            std_coroutine_handle_Counter_promise_type_::done(LvalueRef::bind(field_ptr!(
                c.as_pointer(),
                h
            )))
        }) as i32
    );
    let any: Value<std_coroutine_handle_void_> = Rc::new(RefCell::new({
        std_coroutine_handle_Counter_promise_type_::to_std_coroutine_handle_void_(LvalueRef::bind(
            field_ptr!(c.as_pointer(), h),
        ))
    }));
    printf!(
        b"%d %d %d\n",
        ({
            operator_eq_0({ (*any.borrow()).clone() }, {
                std_coroutine_handle_Counter_promise_type_::to_std_coroutine_handle_void_(
                    LvalueRef::bind(field_ptr!(c.as_pointer(), h)),
                )
            })
        }) as i32,
        ({
            operator_eq_0({ (*any.borrow()).clone() }, {
                let __v: Value<std_coroutine_handle_void_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_coroutine_handle_void_::constructor_2(
                    __v.as_pointer(),
                    Ptr::<()>::null().to_any(),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            })
        }) as i32,
        ({ std_coroutine_handle_void_::to_bool(LvalueRef::bind(any.as_pointer()),) }) as i32
    );
    let back: Value<std_coroutine_handle_Counter_promise_type_> = Rc::new(RefCell::new({
        std_coroutine_handle_Counter_promise_type_::from_address({
            std_coroutine_handle_void_::address(LvalueRef::bind(any.as_pointer()))
        })
    }));
    printf!(
        b"%d\n",
        field!(
            ({
                std_coroutine_handle_Counter_promise_type_::promise(LvalueRef::bind(
                    back.as_pointer(),
                ))
            })
            .as_pointer(),
            arg
        )
        .read()
    );
    object!(set,  std_unordered_set_std_coroutine_handle_void___std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void___  , |set| { temporary!(__tmp_48: Value<Box<[ std_coroutine_handle_void_ ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));temporary!(__tmp_47: Value<CxxInitializerList<std_coroutine_handle_void_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_49: Value<std_hash_std_coroutine_handle_void__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_50: Value<std_equal_to_std_coroutine_handle_void__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_51: Value<CxxAllocator<std_coroutine_handle_void_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_unordered_set_std_coroutine_handle_void___std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void___::constructor_13(set.clone(), ParameterObject::bind(temporary!(__tmp_47 = Rc::new(RefCell::new(CxxInitializerList::new( temporary!(__tmp_48 = Rc::new(RefCell::new(Box::<[_]>::from( [ ( *any.borrow()  ).clone() ,   { std_coroutine_handle_Counter_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(back .as_pointer() ) , ) }   , ] ) ))).decay()  , 2) )))) , 0_usize , LvalueRef::bind(temporary!(__tmp_49 = Rc::new(RefCell::new(<std_hash_std_coroutine_handle_void__ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_50 = Rc::new(RefCell::new(<std_equal_to_std_coroutine_handle_void__ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_51 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))  });
    printf!(b"%zu\n", {
        std___cpp2rust_hash_table_std_coroutine_handle_void___std_coroutine_handle_void___std___cpp2rust_key_of_set_std_coroutine_handle_void____std_hash_std_coroutine_handle_void____std_equal_to_std_coroutine_handle_void____std_allocator_std_coroutine_handle_void____true_::size ( LvalueRef::bind(field_ptr!(set .as_pointer() , __base) ) , )
    });
    {
        std_coroutine_handle_void_::destroy(LvalueRef::bind(any.as_pointer()))
    };
    let captured: Value<i32> = Rc::new(RefCell::new(7));
    let l: Value<FnPtr<fn(i32) -> Fire>> = Rc::new(RefCell::new(lambda!(
        {
            let captured: Ptr<i32> = captured.as_pointer();
            let k: Value<i32> = Rc::new(RefCell::new(3));
        },
        |mut a: i32| -> Fire {
            let __promise = Ptr::alloc(<Fire_promise_type>::default());
            let __frame = ::libcc2rs::coroutine::Handle::create((__promise).to_any());
            let __object =
                { Fire_promise_type::get_return_object(LvalueRef::bind((__promise).clone())) };
            ::libcc2rs::coroutine::start(&__frame, {
                let __frame = __frame.clone();
                async move {
                    {
                        let _ = &a;
                        let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                            let __promise = __promise.clone();
                            move || {
                                __promise.delete();
                            }
                        });
                        {
                            temporary!(__tmp_52: Value<std_suspend_never > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            {
                                let __awaiter_19: Ptr<std_suspend_never> = temporary!(
                                    __tmp_52 = Rc::new(RefCell::new({
                                        Fire_promise_type::initial_suspend(LvalueRef::bind(
                                            (__promise).clone(),
                                        ))
                                    }))
                                );
                                if !({
                                    std_suspend_never::await_ready(LvalueRef::bind(
                                        (__awaiter_19).clone(),
                                    ))
                                }) {
                                    let __await_suspend = {
                                        let __awaiter_19 = __awaiter_19.clone();
                                        let __frame = __frame.clone();
                                        move || {
                                            {
                                                temporary!(__tmp_53: Value<std_coroutine_handle_Fire_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                                {
                                                    std_suspend_never::await_suspend(
                                                        LvalueRef::bind((__awaiter_19).clone()),
                                                        {
                                                            std_coroutine_handle_Fire_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_53 = Rc::new(RefCell::new(  { std_coroutine_handle_Fire_promise_type_::from_address ( __frame.clone() , ) }   )))) , )
                                                        },
                                                    )
                                                }
                                            };
                                            ::libcc2rs::coroutine::Resumption::Suspend
                                        }
                                    };
                                    ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                                }
                                ({
                                    std_suspend_never::await_resume(LvalueRef::bind(
                                        (__awaiter_19).clone(),
                                    ))
                                })
                            }
                        };
                        let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { { { { temporary!(__tmp_54: Value<Yield > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_20: Ptr< Yield >  = temporary!(__tmp_54 = Rc::new(RefCell::new(Yield { really : true , } ))) ;if !(  { Yield::await_ready ( LvalueRef::bind((__awaiter_20 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_20 = __awaiter_20.clone();let __frame = __frame.clone(); move ||  { ::libcc2rs::coroutine::Resumption::suspend_if({ temporary!(__tmp_55: Value<std_coroutine_handle_Fire_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { Yield::await_suspend ( LvalueRef::bind((__awaiter_20 ).clone()) ,   { std_coroutine_handle_Fire_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_55 = Rc::new(RefCell::new(  { std_coroutine_handle_Fire_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ) } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { Yield::await_resume ( LvalueRef::bind((__awaiter_20 ).clone()) , ) } ) } } ;
{ captured.with_mut(|__v| *__v = *__v + ( a * (*k.borrow()) ) ) } ;
} ( { Fire_promise_type::return_void ( LvalueRef::bind((__promise ).clone()) , ) } ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                        if let Err(__caught) = __result {
                            ::libcc2rs::coroutine::unhandled(&__frame, __caught, || {
                                {
                                    Fire_promise_type::unhandled_exception(LvalueRef::bind(
                                        (__promise).clone(),
                                    ))
                                };
                            })
                            .await;
                        }
                        {
                            temporary!(__tmp_56: Value<std_suspend_never > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            {
                                let __awaiter_21: Ptr<std_suspend_never> = temporary!(
                                    __tmp_56 = Rc::new(RefCell::new({
                                        Fire_promise_type::final_suspend(LvalueRef::bind(
                                            (__promise).clone(),
                                        ))
                                    }))
                                );
                                if !({
                                    std_suspend_never::await_ready(LvalueRef::bind(
                                        (__awaiter_21).clone(),
                                    ))
                                }) {
                                    let __await_suspend = {
                                        let __awaiter_21 = __awaiter_21.clone();
                                        let __frame = __frame.clone();
                                        move || {
                                            {
                                                temporary!(__tmp_57: Value<std_coroutine_handle_Fire_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                                {
                                                    std_suspend_never::await_suspend(
                                                        LvalueRef::bind((__awaiter_21).clone()),
                                                        {
                                                            std_coroutine_handle_Fire_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_57 = Rc::new(RefCell::new(  { std_coroutine_handle_Fire_promise_type_::from_address ( __frame.clone() , ) }   )))) , )
                                                        },
                                                    )
                                                }
                                            };
                                            ::libcc2rs::coroutine::Resumption::Suspend
                                        }
                                    };
                                    ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend)
                                        .await;
                                }
                                ({
                                    std_suspend_never::await_resume(LvalueRef::bind(
                                        (__awaiter_21).clone(),
                                    ))
                                })
                            }
                        };
                    }
                }
            });
            __object
        }
    )));
    {
        (*l.borrow()).call(2)
    };
    {
        (*l.borrow()).call(3)
    };
    {
        drain_21()
    };
    printf!(b"%d\n", *captured.borrow());
    match ::libcc2rs::catch::<()>(&["i"], || {
        {
            FnPtr::<fn(i32 ,) -> Fire >::new ( | mut z : i32 , | -> Fire { { let __promise = Ptr::alloc( <Fire_promise_type >::default() ) ; let __frame = ::libcc2rs::coroutine::Handle::create((  __promise   ).to_any() ); let __object =   { Fire_promise_type::get_return_object ( LvalueRef::bind((__promise ).clone()) , ) }   ; ::libcc2rs::coroutine::start(&__frame, { let __frame = __frame.clone(); async move {  { let _ = &z;let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({ let __promise = __promise.clone(); move ||  { __promise .delete() ; } }); { temporary!(__tmp_58: Value<std_suspend_never > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_22: Ptr< std_suspend_never >  = temporary!(__tmp_58 = Rc::new(RefCell::new(  { Fire_promise_type::initial_suspend ( LvalueRef::bind((__promise ).clone()) , ) }   ))) ;if !(  { std_suspend_never::await_ready ( LvalueRef::bind((__awaiter_22 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_22 = __awaiter_22.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_59: Value<std_coroutine_handle_Fire_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_suspend_never::await_suspend ( LvalueRef::bind((__awaiter_22 ).clone()) ,   { std_coroutine_handle_Fire_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_59 = Rc::new(RefCell::new(  { std_coroutine_handle_Fire_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { std_suspend_never::await_resume ( LvalueRef::bind((__awaiter_22 ).clone()) , ) } ) } } ;
;
let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { { { object!(b, Big::constructor_1(z )); ;
;
::libcc2rs::throw(Ptr::alloc( z ) , "int", [("i", |__p| Box::new(__p)), ]) ;
  { Fire_promise_type::return_void ( LvalueRef::bind((__promise ).clone()) , ) }   ;
return ::libcc2rs::Flow::Return ( () ) ;
;
} ( { Fire_promise_type::return_void ( LvalueRef::bind((__promise ).clone()) , ) } ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await; if let Err(__caught) = __result { ::libcc2rs::coroutine::unhandled(&__frame, __caught, ||  {   { Fire_promise_type::unhandled_exception ( LvalueRef::bind((__promise ).clone()) , ) }   ;
; }).await; } { temporary!(__tmp_60: Value<std_suspend_never > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_23: Ptr< std_suspend_never >  = temporary!(__tmp_60 = Rc::new(RefCell::new(  { Fire_promise_type::final_suspend ( LvalueRef::bind((__promise ).clone()) , ) }   ))) ;if !(  { std_suspend_never::await_ready ( LvalueRef::bind((__awaiter_23 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_23 = __awaiter_23.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_61: Value<std_coroutine_handle_Fire_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_suspend_never::await_suspend ( LvalueRef::bind((__awaiter_23 ).clone()) ,   { std_coroutine_handle_Fire_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_61 = Rc::new(RefCell::new(  { std_coroutine_handle_Fire_promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await; } ( { std_suspend_never::await_resume ( LvalueRef::bind((__awaiter_23 ).clone()) , ) } ) } } ;
;
 } } }); __object } } ) .call ( 5 , )
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                let mut i: i32 = __thrown.read();
                printf!(b"thrown %d\n", i);
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    {
        temporary!(__tmp_62: Value<std_coroutine_handle_std_noop_coroutine_promise_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            std_coroutine_handle_std_noop_coroutine_promise_::resume(LvalueRef::bind(temporary!(
                __tmp_62 = Rc::new(RefCell::new({ noop_coroutine_16() }))
            )))
        }
    };
    {
        temporary!(__tmp_63: Value<std_coroutine_handle_std_noop_coroutine_promise_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            ({
                std_coroutine_handle_std_noop_coroutine_promise_::done(LvalueRef::bind(temporary!(
                    __tmp_63 = Rc::new(RefCell::new({ noop_coroutine_16() }))
                )))
            }) as i32
        )
    };
    0
}
pub fn current_new_handler_23() -> LvalueRef<FnPtr<fn()>> {
    return LvalueRef::bind(handler_24.with(|v| v.as_pointer()));
}
pub fn get_new_handler_25() -> FnPtr<fn()> {
    let _noexcept = ::libcc2rs::NoExcept::new();
    return ({ current_new_handler_23() }).as_pointer().read();
}
thread_local!(
    static handler_24: Value<FnPtr<fn()>> = Rc::new(RefCell::new(FnPtr::<fn()>::null()));
);
pub fn throwing_allocator_allocate_26(
    self_: LvalueRef<CxxAllocator<std_coroutine_handle_void_>>,
    mut n: usize,
) -> Ptr<std_coroutine_handle_void_> {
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
            throwing___throw_bad_alloc_27()
        };
    }
    return <CxxAllocator<std_coroutine_handle_void_> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn throwing___throw_bad_alloc_27() {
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
pub fn throwing___throw_bad_array_new_length_28() {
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
pub fn checked_array_size_14(mut n: usize) -> usize {
    if n > (((-1_i32 as usize) as u64).wrapping_div(8usize as u64) as usize) {
        {
            throwing___throw_bad_array_new_length_28()
        };
    }
    if ((n as u64).wrapping_mul(8usize as u64) >> 47) != 0_u64 {
        {
            throwing___throw_bad_alloc_27()
        };
    }
    return n;
}
pub fn throwing_operator_New_29(mut size: usize) -> AnyPtr {
    'loop_: while true {
        let mut p: AnyPtr = if (size >> 47) == 0_usize {
            libcc2rs::c_malloc(if size != 0_usize { size } else { 1_usize })
        } else {
            AnyPtr::default()
        };
        if !((p).is_null()) {
            return p;
        }
        let mut handler: FnPtr<fn()> = { get_new_handler_25() };
        if (handler).is_null() {
            {
                throwing___throw_bad_alloc_27()
            };
        }
        ({ handler.call() });
    }
    panic!("ub: non-void function does not return a value")
}
impl Swappable for std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_
{
    type IndirectionResult = LvalueRef<Const<std_coroutine_handle_void_>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_coroutine_handle_void_>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_hash_std_coroutine_handle_void__ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_std_coroutine_handle_void__ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_coroutine_handle_void_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_hash_iterator_std_coroutine_handle_void___true_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_coroutine_handle_void_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_int__std_default_delete_int__::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = __cpp2rust_noop_promise_15.with(|_| ());
    let _ = queue_18.with(|_| ());
}
