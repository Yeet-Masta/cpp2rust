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
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false__ { type DifferenceType = i64 ; type ValueType = (Value<i32>, Value<Vec<i8>>) ; type Pointer = Ptr< (Value<i32>, Value<Vec<i8>>) > ; type Reference = LvalueRef<(Value<i32>, Value<Vec<i8>>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true__ { type DifferenceType = i64 ; type ValueType = (Value<i32>, Value<Vec<i8>>) ; type Pointer = Ptr< (Value<i32>, Value<Vec<i8>>) > ; type Reference = LvalueRef<Const<(Value<i32>, Value<Vec<i8>>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_list_iterator_int__false_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {
    type DifferenceType = i64;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_int__true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_list_iterator_int__true_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_int__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_int__true__ {
    type DifferenceType = i64;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {
    #[offset(0)]
    #[byte_size(24)]
    base_: std___cpp2rust_deque_iterator_int__false_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {
    pub fn constructor_2(this: Ptr<Self>, mut base: std___cpp2rust_deque_iterator_int__false_) {
        field!(this, base_).write((base).clone());
    }
    pub fn base(this: LvalueRef<Const<Self>>) -> std___cpp2rust_deque_iterator_int__false_ {
        let this = this.const_cast();
        return field!(this, base_).cloned();
    }
}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {
    type DifferenceType = i64;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ {
    #[offset(0)]
    #[byte_size(24)]
    base_: std___cpp2rust_deque_iterator_int__true_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ {
    pub fn constructor_2(this: Ptr<Self>, mut base: std___cpp2rust_deque_iterator_int__true_) {
        field!(this, base_).write((base).clone());
    }
    pub fn base(this: LvalueRef<Const<Self>>) -> std___cpp2rust_deque_iterator_int__true_ {
        let this = this.const_cast();
        return field!(this, base_).cloned();
    }
}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ {
    type DifferenceType = i64;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_int__true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ {
    type DifferenceType = i64;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_cmp_0(
    a: LvalueRef<Const<std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__>>,
    b: LvalueRef<Const<std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_0: Value<std___cpp2rust_deque_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<std___cpp2rust_deque_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_0 = Rc::new(RefCell::new({
                    std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__::base(
                        LvalueRef::bind((b).clone()),
                    )
                }))
            );
            temporary!(
                __tmp_1 = Rc::new(RefCell::new({
                    std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__::base(
                        LvalueRef::bind((a).clone()),
                    )
                }))
            );
            operator_cmp_1(
                LvalueRef::bind(__tmp_0.as_pointer()),
                LvalueRef::bind(__tmp_1.as_pointer()),
            )
        }
    };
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
pub struct std___cpp2rust_mapped {}pub fn __cpp2rust_new_node_2 ( allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Vec<i8>>)> >>, args: LvalueRef<Const<(Value<i32>, Value<Vec<i8>>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ >{
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_1_1(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_3 ( allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Vec<i8>>)> >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<i32 >, args_3 : Ptr< i8 > , ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ >{
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_2_2(__p.clone(), {  *args_1.upgrade().deref()   }, RvalueRef::bind((args_2 ).clone() ), (args_3 ).clone() ) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_4(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args: RvalueRef<(Value<i32>, Value<i32>)>,
) -> Ptr<std___cpp2rust_hash_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_int__int__::constructor_1_1(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_5(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args: LvalueRef<(Value<i32>, Value<i32>)>,
) -> Ptr<std___cpp2rust_hash_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_int__int__::constructor_1_2(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_6(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args: RvalueRef<(Value<i64>, Value<i64>)>,
) -> Ptr<std___cpp2rust_hash_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_int__int__::constructor_1_3(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_7(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
    args_3: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_hash_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_int__int__::constructor_2_4(
                __p.clone(),
                { *args_1.upgrade().deref() },
                RvalueRef::bind((args_2).clone()),
                RvalueRef::bind((args_3).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_8(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_hash_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_int__int__::constructor_1_5(
                __p.clone(),
                RvalueRef::bind((args_1).clone()),
                RvalueRef::bind((args_2).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_9(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_hash_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_int__int__::constructor_2_6(
                __p.clone(),
                { *args_1.upgrade().deref() },
                RvalueRef::bind((args_2).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_10(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> Ptr<std___cpp2rust_list_node_int_> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p =
                Ptr::alloc(<std___cpp2rust_list_node_int_ as ZeroInitialization>::zero_init());
            std___cpp2rust_list_node_int_::constructor_1_1(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_11(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> Ptr<i32> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return Ptr::alloc(args.read());
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_12(allocator: LvalueRef<Const<CxxAllocator<i32>>>) -> Ptr<i32> {
    let allocator = allocator.const_cast();
    {
        return Ptr::alloc(0_i32);
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_13(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> Ptr<std___cpp2rust_tree_node_int_> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p =
                Ptr::alloc(<std___cpp2rust_tree_node_int_ as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_int_::constructor_1_1(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_14(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> Ptr<i32> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return Ptr::alloc(args.read());
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_15 ( allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Vec<i8>>)> >>, args: RvalueRef<(Value<i32>, Value<Vec<i8>>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ >{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_1_3(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_16(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_tree_node_int_> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p =
                Ptr::alloc(<std___cpp2rust_tree_node_int_ as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_int_::constructor_1_2(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_17(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> Ptr<i32> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            __cpp2rust_new_node_11(
                LvalueRef::bind((allocator).clone()),
                RvalueRef::bind((args).clone()),
            )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_18(allocator: LvalueRef<Const<CxxAllocator<i32>>>) -> Ptr<i32> {
    let allocator = allocator.const_cast();
    {
        return { __cpp2rust_new_node_12(LvalueRef::bind((allocator).clone())) };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_19(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> Ptr<i32> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            __cpp2rust_new_node_14(
                LvalueRef::bind((allocator).clone()),
                LvalueRef::bind((args).clone()),
            )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_20(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>>,
    mut object : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ >,
) {
    let allocator = allocator.const_cast();
    {
        {
            let __p = (object).clone();
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
pub fn __cpp2rust_delete_21(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    mut object: Ptr<std___cpp2rust_hash_node_std_pair_const_int__int__>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_delete_22(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    mut object: Ptr<std___cpp2rust_list_node_int_>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_delete_23(allocator: LvalueRef<Const<CxxAllocator<i32>>>, mut object: Ptr<i32>) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_delete_24(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    mut object: Ptr<std___cpp2rust_tree_node_int_>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_copied_25(
    __return: Ptr<CxxAllocator<i32>>,
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_26(
    __return: Ptr<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_27(
    __return: Ptr<CxxAllocator<(Value<i32>, Value<i32>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_28(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_29(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_30(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_31(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_32(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_33(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_34(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<CxxAllocator<i32>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_35(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>,
    other: LvalueRef<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_36(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
    other: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_replaces_allocator_37(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copy_allocator_38(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_39(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_40(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_swap_allocators_41(
    a: LvalueRef<CxxAllocator<i32>>,
    b: LvalueRef<CxxAllocator<i32>>,
) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    {}
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_equal_to_int_ {}
impl std_equal_to_int_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return { a.read() } == { b.read() };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_less_int_ {}
impl std_less_int_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return { a.read() } < { b.read() };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_set_int_ {}
impl std___cpp2rust_key_of_set_int_ {
    pub fn key(value: LvalueRef<Const<i32>>) -> LvalueRef<Const<i32>> {
        let value = value.const_cast();
        return LvalueRef::bind((value).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char___
{}
impl std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub fn key ( value: LvalueRef<Const<(Value<i32>, Value<Vec<i8>>) >>, ) -> LvalueRef<Const<i32 >> { let value = value.const_cast(); return LvalueRef ::bind ( ( *value.upgrade().deref()  ).0 .as_pointer() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_int__int_ {}
impl std___cpp2rust_key_of_map_int__int_ {
    pub fn key(value: LvalueRef<Const<(Value<i32>, Value<i32>)>>) -> LvalueRef<Const<i32>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { #[offset(0)] #[byte_size(8)] pub __node_ : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ > , #[offset(8)] #[byte_size(8)] pub __allocator_ : Ptr< CxxAllocator<(Value<i32>, Value<Vec<i8>>)> > , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut node: Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ > , allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Vec<i8>>)> >>, ) { let allocator = allocator.const_cast(); field!(this, __node_).write((node ).clone() ); field!(this, __allocator_).write(Ptr::alloc( Default::default() ) ); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>::null() ) ;
} pub fn empty ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return ( field!(this , __node_).cloned() ).is_null() ;
} pub fn value ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Value<i32>, Value<Vec<i8>>) > { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!(field!(this , __node_).cloned() , value) ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<i32>, Value<Vec<i8>>)> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} pub fn __release ( this: LvalueRef<Self> , ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = this.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____>::null() ) ;
return node ;
} pub fn key_10_struct_std_pair_const_int__class_std_basic_string_char___ ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<i32 > { let this = this.const_cast(); return LvalueRef ::bind ( ((*field!(this , __node_).cloned() .upgrade().deref()) . value ).0 .as_pointer() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_20 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_hash_node_std_pair_const_int__int__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<i32>, Value<i32>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut node: Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > , allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)> >>, ) { let allocator = allocator.const_cast(); field!(this, __node_).write((node ).clone() ); field!(this, __allocator_).write(Ptr::alloc( Default::default() ) ); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<i32>, Value<i32>)>>::null() ) ;
} pub fn empty ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return ( field!(this , __node_).cloned() ).is_null() ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<i32>, Value<i32>)> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} pub fn __release ( this: LvalueRef<Self> , ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > { let this = this.as_pointer(); let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( Ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>::null() ) ;
return node ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_21 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { __node_ : Ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<i32>, Value<i32>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_int_>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<i32>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        other: RvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
        >,
    ) {
        let other = other.as_pointer();
        field!(this, __node_).write(field!(other, __node_).cloned());
        field!(this, __allocator_).write(field!(other, __allocator_).cloned());
        field!(other, __node_).write(Ptr::<std___cpp2rust_tree_node_int_>::null());
        field!(other, __allocator_).write(Ptr::<CxxAllocator<i32>>::null());
    }
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        let mut node: Ptr<std___cpp2rust_tree_node_int_> = field!(this, __node_).cloned();
        field!(this, __node_).write(field!(other, __node_).cloned());
        field!(other, __node_).write((node).clone());
        let mut allocator: Ptr<CxxAllocator<i32>> = field!(this, __allocator_).cloned();
        field!(this, __allocator_).write(field!(other, __allocator_).cloned());
        field!(other, __allocator_).write((allocator).clone());
    }
}
impl MoveAssignable
    for std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__
{
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
        >,
    ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__>
    {
        let this = this.as_pointer();
        let other = other.as_pointer();
        object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__::constructor_3(RvalueRef::bind((other ).clone() )));
        if this != (other) {
            {
                std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible
    for std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__
{
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !((field!(this, __node_).cloned()).is_null()) {
            {
                __cpp2rust_delete_24(
                    LvalueRef::bind(field!(this, __allocator_).cloned()),
                    field!(this, __node_).cloned(),
                )
            };
        }
        {
            let __p = field!(this, __allocator_).cloned();
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
impl Default
    for std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__
{
    fn default() -> Self {
        {
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ {
                __node_: Ptr::<std___cpp2rust_tree_node_int_>::null(),
                __allocator_: Ptr::<CxxAllocator<i32>>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, node)));
 } }); } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, node)));
 } }); } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { position : <std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___
{
    #[offset(0)]
    #[byte_size(8)]
    pub position: std___cpp2rust_tree_iterator_int__true_,
    #[offset(8)]
    pub inserted: bool,
    #[offset(16)]
    #[byte_size(16)]
    pub node: std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
}
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, node)));
 } }); } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ { position : <std___cpp2rust_tree_iterator_int__true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ >::default() , } } } }
pub fn __cpp2rust_equal_42(
    a: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    let i: Value<std___cpp2rust_deque_iterator_int__true_> = Rc::new(RefCell::new({
        std_deque_int__std_allocator_int__::begin_20(LvalueRef::bind((a).clone()))
    }));
    let j: Value<std___cpp2rust_deque_iterator_int__true_> = Rc::new(RefCell::new({
        std_deque_int__std_allocator_int__::begin_20(LvalueRef::bind((b).clone()))
    }));
    'loop_: while {
        temporary!(__tmp_2: Value<std___cpp2rust_deque_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<std___cpp2rust_deque_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (!({
            temporary!(
                __tmp_2 = Rc::new(RefCell::new({
                    std_deque_int__std_allocator_int__::end_23(LvalueRef::bind((a).clone()))
                }))
            );
            operator_eq_43(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_2.as_pointer()),
            )
        })) && (!({
            temporary!(
                __tmp_3 = Rc::new(RefCell::new({
                    std_deque_int__std_allocator_int__::end_23(LvalueRef::bind((b).clone()))
                }))
            );
            operator_eq_43(
                LvalueRef::bind(j.as_pointer()),
                LvalueRef::bind(__tmp_3.as_pointer()),
            )
        }))
    } {
        if !((({
            std___cpp2rust_deque_iterator_int__true_::operator_deref(LvalueRef::bind(
                i.as_pointer(),
            ))
        })
        .const_cast()
        .read())
            == (({
                std___cpp2rust_deque_iterator_int__true_::operator_deref(LvalueRef::bind(
                    j.as_pointer(),
                ))
            })
            .const_cast()
            .read()))
        {
            return false;
        }
        std___cpp2rust_deque_iterator_int__true_::operator_inc_7(LvalueRef::bind(i.as_pointer()));
        std___cpp2rust_deque_iterator_int__true_::operator_inc_7(LvalueRef::bind(j.as_pointer()));
    }
    return {
        temporary!(__tmp_4: Value<std___cpp2rust_deque_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<std___cpp2rust_deque_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_4 = Rc::new(RefCell::new({
                    std_deque_int__std_allocator_int__::end_23(LvalueRef::bind((a).clone()))
                }))
            );
            operator_eq_43(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_4.as_pointer()),
            )
        }) && ({
            temporary!(
                __tmp_5 = Rc::new(RefCell::new({
                    std_deque_int__std_allocator_int__::end_23(LvalueRef::bind((b).clone()))
                }))
            );
            operator_eq_43(
                LvalueRef::bind(j.as_pointer()),
                LvalueRef::bind(__tmp_5.as_pointer()),
            )
        })
    };
}
pub fn __cpp2rust_three_way_44(
    a: LvalueRef<Const<i32>>,
    b: LvalueRef<Const<i32>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(a.read()), &(b.read())));
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_compare_45(
    a: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    let i: Value<std___cpp2rust_deque_iterator_int__true_> = Rc::new(RefCell::new({
        std_deque_int__std_allocator_int__::begin_20(LvalueRef::bind((a).clone()))
    }));
    let j: Value<std___cpp2rust_deque_iterator_int__true_> = Rc::new(RefCell::new({
        std_deque_int__std_allocator_int__::begin_20(LvalueRef::bind((b).clone()))
    }));
    'loop_: while {
        temporary!(__tmp_6: Value<std___cpp2rust_deque_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<std___cpp2rust_deque_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (!({
            temporary!(
                __tmp_6 = Rc::new(RefCell::new({
                    std_deque_int__std_allocator_int__::end_23(LvalueRef::bind((a).clone()))
                }))
            );
            operator_eq_43(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_6.as_pointer()),
            )
        })) && (!({
            temporary!(
                __tmp_7 = Rc::new(RefCell::new({
                    std_deque_int__std_allocator_int__::end_23(LvalueRef::bind((b).clone()))
                }))
            );
            operator_eq_43(
                LvalueRef::bind(j.as_pointer()),
                LvalueRef::bind(__tmp_7.as_pointer()),
            )
        }))
    } {
        let order: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new({
            __cpp2rust_three_way_44(
                LvalueRef::bind(
                    ({
                        std___cpp2rust_deque_iterator_int__true_::operator_deref(LvalueRef::bind(
                            i.as_pointer(),
                        ))
                    })
                    .const_cast(),
                ),
                LvalueRef::bind(
                    ({
                        std___cpp2rust_deque_iterator_int__true_::operator_deref(LvalueRef::bind(
                            j.as_pointer(),
                        ))
                    })
                    .const_cast(),
                ),
            )
        }));
        if !(libcc2rs::is_eq({ *order.borrow() })) {
            return *order.borrow();
        }
        std___cpp2rust_deque_iterator_int__true_::operator_inc_7(LvalueRef::bind(i.as_pointer()));
        std___cpp2rust_deque_iterator_int__true_::operator_inc_7(LvalueRef::bind(j.as_pointer()));
    }
    return if {
        temporary!(__tmp_8: Value<std___cpp2rust_deque_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        !({
            temporary!(
                __tmp_8 = Rc::new(RefCell::new({
                    std_deque_int__std_allocator_int__::end_23(LvalueRef::bind((a).clone()))
                }))
            );
            operator_eq_43(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_8.as_pointer()),
            )
        })
    } {
        *libcc2rs::strong_ordering_greater().upgrade().deref()
    } else {
        if {
            temporary!(__tmp_9: Value<std___cpp2rust_deque_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(
                    __tmp_9 = Rc::new(RefCell::new({
                        std_deque_int__std_allocator_int__::end_23(LvalueRef::bind((b).clone()))
                    }))
                );
                operator_eq_43(
                    LvalueRef::bind(j.as_pointer()),
                    LvalueRef::bind(__tmp_9.as_pointer()),
                )
            })
        } {
            *libcc2rs::strong_ordering_less().upgrade().deref()
        } else {
            *libcc2rs::strong_ordering_equal().upgrade().deref()
        }
    };
}
pub fn __cpp2rust_erase_nodes_if_46(
    container: LvalueRef<std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ >,
    pred: LvalueRef<FnPtr<Generic>>,
) -> usize {
    let container = container.as_pointer();
    let pred = pred.as_pointer();
    let mut old_size: usize = {
        std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::size ( LvalueRef::bind(field_ptr!(container , __base) ) , )
    };
    {
        let position : Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::begin_18 ( LvalueRef::bind(field_ptr!(container , __base) ) , ) }   )) ;
        'loop_: while {
            temporary!(__tmp_10: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(
                    __tmp_10 = Rc::new(RefCell::new({
                        std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::end_21 ( LvalueRef::bind(field_ptr!(container , __base) ) , )
                    }))
                );
                operator_eq_47(
                    LvalueRef::bind(position.as_pointer()),
                    LvalueRef::bind(__tmp_10.as_pointer()),
                )
            })
        } {
            if {
                ({ ( *pred.upgrade().deref()  ).clone() }) .spec::<fn(LvalueRef<(Value<i32>, Value<Vec<i8>>) >,) -> bool >(0) .call ( LvalueRef ::bind ( (  { std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , )
            } {
                MoveAssignable::move_assign((position .as_pointer() ).bind_lvalue(), ((Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::erase_47 ( LvalueRef::bind(field_ptr!(container , __base) ) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(position .as_pointer() )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ) }   ))).as_pointer()).bind_rvalue()).as_pointer() ;
            } else {
                std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
            };
        }
    }
    return ( old_size ) . wrapping_sub (   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::size ( LvalueRef::bind(field_ptr!(container , __base) ) , ) }   ) ;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_deque_iterator_int__false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __slots_: Ptr<Ptr<i32>>,
    #[offset(8)]
    pub __mask_: usize,
    #[offset(16)]
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_int__false_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        mut slots: Ptr<Ptr<i32>>,
        mut mask: usize,
        mut position: usize,
    ) {
        field!(this, __slots_).write((slots).clone());
        field!(this, __mask_).write(mask);
        field!(this, __position_).write(position);
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(
            elem!(
                field!(this, __slots_).cloned(),
                field!(this, __position_).read() & field!(this, __mask_).read()
            )
            .read(),
        );
    }
    pub fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_int__false_> {
        let this = this.as_pointer();
        field!(this, __position_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std___cpp2rust_deque_iterator_int__false_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_deque_iterator_int__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __slots_: Ptr<Ptr<i32>>,
    #[offset(8)]
    pub __mask_: usize,
    #[offset(16)]
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_int__true_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        mut slots: Ptr<Ptr<i32>>,
        mut mask: usize,
        mut position: usize,
    ) {
        field!(this, __slots_).write((slots).clone());
        field!(this, __mask_).write(mask);
        field!(this, __position_).write(position);
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            elem!(
                field!(this, __slots_).cloned(),
                field!(this, __position_).read() & field!(this, __mask_).read()
            )
            .read(),
        );
    }
    pub fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_int__true_> {
        let this = this.as_pointer();
        field!(this, __position_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std___cpp2rust_deque_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub fn operator_sub_48(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_int__true_>>,
) -> isize {
    let a = a.const_cast();
    let b = b.const_cast();
    return ((field!(a, __position_).read()).wrapping_sub(field!(b, __position_).read())) as isize;
}
pub fn operator_eq_43(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_int__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __position_).read() } == { field!(b, __position_).read() };
}
pub fn operator_eq_49(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __position_).read() } == { field!(b, __position_).read() };
}
pub fn operator_cmp_1(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_int__true_>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &({ operator_sub_48(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        &(0_isize),
    ));
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(40)]
pub struct std_deque_int__std_allocator_int__ {
    #[offset(0)]
    #[byte_size(8)]
    slots_: Ptr<Ptr<i32>>,
    #[offset(8)]
    capacity_: usize,
    #[offset(16)]
    first_: usize,
    #[offset(24)]
    size_: usize,
    #[offset(32)]
    #[byte_size(1)]
    allocator_: CxxAllocator<i32>,
}
impl std_deque_int__std_allocator_int__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, slots_).write(Ptr::<Ptr<i32>>::null());
        field!(this, capacity_).write(0_usize);
        field!(this, first_).write(0_usize);
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(CxxAllocator::zero_init());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
            }
        });
    }
    pub fn constructor_7(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
    ) {
        let other = other.const_cast();
        field!(this, slots_).write(Ptr::<Ptr<i32>>::null());
        field!(this, capacity_).write(0_usize);
        field!(this, first_).write(0_usize);
        field!(this, size_).write(0_usize);
        {
            __cpp2rust_copied_25(
                field_ptr!(this, allocator_),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
            }
        });
        {
            std_deque_int__std_allocator_int__::__append_70_class_std___cpp2rust_deque_iterator_int__true_ ( LvalueRef::bind(this.clone()) ,   { std_deque_int__std_allocator_int__::begin_20 ( LvalueRef::bind((other ).clone()) , ) }   ,   { std_deque_int__std_allocator_int__::end_23 ( LvalueRef::bind((other ).clone()) , ) }   , )
        };
    }
    pub fn constructor_9(this: Ptr<Self>, other: RvalueRef<std_deque_int__std_allocator_int__>) {
        let other = other.as_pointer();
        field!(this, slots_).write(field!(other, slots_).cloned());
        field!(this, capacity_).write(field!(other, capacity_).read());
        field!(this, first_).write(field!(other, first_).read());
        field!(this, size_).write(field!(other, size_).read());
        field!(this, allocator_).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
            }
        });
        field!(other, slots_).write(Ptr::<Ptr<i32>>::null());
        field!(other, capacity_).write(0_usize);
        field!(other, first_).write(0_usize);
        field!(other, size_).write(0_usize);
    }
    pub fn begin_19(this: LvalueRef<Self>) -> std___cpp2rust_deque_iterator_int__false_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        return {
            std_deque_int__std_allocator_int__::__iterator(LvalueRef::bind(this.clone()), 0_usize)
        };
    }
    pub fn begin_20(this: LvalueRef<Const<Self>>) -> std___cpp2rust_deque_iterator_int__true_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        return {
            std_deque_int__std_allocator_int__::__const_iterator(
                LvalueRef::bind(this.clone()),
                0_usize,
            )
        };
    }
    pub fn end_22(this: LvalueRef<Self>) -> std___cpp2rust_deque_iterator_int__false_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        return {
            std_deque_int__std_allocator_int__::__iterator(
                LvalueRef::bind(this.clone()),
                field!(this, size_).read(),
            )
        };
    }
    pub fn end_23(this: LvalueRef<Const<Self>>) -> std___cpp2rust_deque_iterator_int__true_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        return {
            std_deque_int__std_allocator_int__::__const_iterator(
                LvalueRef::bind(this.clone()),
                field!(this, size_).read(),
            )
        };
    }
    pub fn rbegin_25(
        this: LvalueRef<Self>,
    ) -> std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        return {
            let __v: Value<std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__::constructor_2(
                __v.as_pointer(),
                { std_deque_int__std_allocator_int__::end_22(LvalueRef::bind(this.clone())) },
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn crbegin(
        this: LvalueRef<Const<Self>>,
    ) -> std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        return {
            let __v: Value<std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__::constructor_2(
                __v.as_pointer(),
                { std_deque_int__std_allocator_int__::end_23(LvalueRef::bind(this.clone())) },
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
            .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
    }
    pub fn resize_35(this: LvalueRef<Self>, mut count: usize) {
        let this = this.as_pointer();
        if count > ({ std_deque_int__std_allocator_int__::max_size(LvalueRef::bind(this.clone())) })
        {
            {
                throwing___throw_length_error_50(Ptr::<i8>::from_string_literal(b"deque::resize"))
            };
        }
        'loop_: while field!(this, size_).read() > count {
            {
                std_deque_int__std_allocator_int__::pop_back(LvalueRef::bind(this.clone()))
            };
        }
        'loop_: while field!(this, size_).read() < count {
            {
                std_deque_int__std_allocator_int__::emplace_back_47(LvalueRef::bind(this.clone()))
            };
        }
    }
    pub fn operator_index_37(this: LvalueRef<Self>, mut i: usize) -> LvalueRef<i32> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            elem!(
                field!(this, slots_).cloned(),
                ((field!(this, first_).read()).wrapping_add(i))
                    & ((field!(this, capacity_).read()).wrapping_sub(1_usize))
            )
            .read(),
        );
    }
    pub fn back_43(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            ({
                std_deque_int__std_allocator_int__::operator_index_37(
                    LvalueRef::bind((this).clone()),
                    (field!(this, size_).read()).wrapping_sub(1_usize),
                )
            })
            .as_pointer(),
        );
    }
    pub fn push_back_45(this: LvalueRef<Self>, value: LvalueRef<Const<i32>>) {
        let this = this.as_pointer();
        let value = value.const_cast();
        {
            std_deque_int__std_allocator_int__::__link_back(LvalueRef::bind(this.clone()), {
                std_deque_int__std_allocator_int__::__new_63_const_int_ref(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((value).clone()),
                )
            })
        };
    }
    pub fn push_back_46(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        {
            std_deque_int__std_allocator_int__::__link_back(LvalueRef::bind(this.clone()), {
                std_deque_int__std_allocator_int__::__new_63_int(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind((value).clone()),
                )
            })
        };
    }
    pub fn pop_back(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, size_).with_mut(|__v| {
            __v.prefix_dec();
        });
        {
            std_deque_int__std_allocator_int__::__delete(
                LvalueRef::bind(this.clone()),
                elem!(
                    field!(this, slots_).cloned(),
                    ((field!(this, first_).read()).wrapping_add(field!(this, size_).read()))
                        & ((field!(this, capacity_).read()).wrapping_sub(1_usize))
                )
                .read(),
            )
        };
    }
    pub fn pop_front(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_deque_int__std_allocator_int__::__delete(
                LvalueRef::bind(this.clone()),
                elem!(
                    field!(this, slots_).cloned(),
                    field!(this, first_).read()
                        & ((field!(this, capacity_).read()).wrapping_sub(1_usize))
                )
                .read(),
            )
        };
        field!(this, first_).with_mut(|__v| {
            __v.prefix_inc();
        });
        field!(this, size_).with_mut(|__v| {
            __v.prefix_dec();
        });
    }
    pub fn clear(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        'loop_: while field!(this, size_).read() > 0_usize {
            {
                std_deque_int__std_allocator_int__::pop_front(LvalueRef::bind(this.clone()))
            };
        }
    }
    fn __delete(this: LvalueRef<Self>, mut value: Ptr<i32>) {
        let this = this.as_pointer();
        {
            __cpp2rust_delete_23(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (value).clone(),
            )
        };
    }
    fn __swap(this: LvalueRef<Self>, other: LvalueRef<std_deque_int__std_allocator_int__>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        swap(
            (field_ptr!(this, slots_)).bind_lvalue(),
            (field_ptr!(other, slots_)).bind_lvalue(),
        );
        swap(
            ((field_ptr!(this, capacity_)).reinterpret_cast::<u64>()).bind_lvalue(),
            ((field_ptr!(other, capacity_)).reinterpret_cast::<u64>()).bind_lvalue(),
        );
        swap(
            ((field_ptr!(this, first_)).reinterpret_cast::<u64>()).bind_lvalue(),
            ((field_ptr!(other, first_)).reinterpret_cast::<u64>()).bind_lvalue(),
        );
        swap(
            ((field_ptr!(this, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
            ((field_ptr!(other, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
        );
    }
    fn __take(this: LvalueRef<Self>, other: LvalueRef<std_deque_int__std_allocator_int__>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if {
            __cpp2rust_same_allocator_28(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        } {
            {
                std_deque_int__std_allocator_int__::__swap(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((other).clone()),
                )
            };
        } else {
            {
                let position: Value<std___cpp2rust_deque_iterator_int__false_> =
                    Rc::new(RefCell::new({
                        std_deque_int__std_allocator_int__::begin_19(LvalueRef::bind(
                            (other).clone(),
                        ))
                    }));
                'loop_: while {
                    temporary!(__tmp_11: Value<std___cpp2rust_deque_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    !({
                        temporary!(
                            __tmp_11 = Rc::new(RefCell::new({
                                std_deque_int__std_allocator_int__::end_22(LvalueRef::bind(
                                    (other).clone(),
                                ))
                            }))
                        );
                        operator_eq_49(
                            LvalueRef::bind(position.as_pointer()),
                            LvalueRef::bind(__tmp_11.as_pointer()),
                        )
                    })
                } {
                    'for_body: {
                        {
                            std_deque_int__std_allocator_int__::push_back_46(
                                LvalueRef::bind(this.clone()),
                                RvalueRef::bind(
                                    ({
                                        std___cpp2rust_deque_iterator_int__false_::operator_deref(
                                            LvalueRef::bind(position.as_pointer()),
                                        )
                                    })
                                    .as_pointer(),
                                ),
                            )
                        };
                    }
                    std___cpp2rust_deque_iterator_int__false_::operator_inc_7(LvalueRef::bind(
                        position.as_pointer(),
                    ));
                }
            }
            ({ std_deque_int__std_allocator_int__::clear(LvalueRef::bind((other).clone())) });
        }
    }
    fn __iterator(
        this: LvalueRef<Const<Self>>,
        mut index: usize,
    ) -> std___cpp2rust_deque_iterator_int__false_ {
        let this = this.const_cast();
        return {
            let __v: Value<std___cpp2rust_deque_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_deque_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                field!(this, slots_).cloned(),
                (field!(this, capacity_).read()).wrapping_sub(1_usize),
                (field!(this, first_).read()).wrapping_add(index),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __const_iterator(
        this: LvalueRef<Const<Self>>,
        mut index: usize,
    ) -> std___cpp2rust_deque_iterator_int__true_ {
        let this = this.const_cast();
        return {
            let __v: Value<std___cpp2rust_deque_iterator_int__true_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_deque_iterator_int__true_::constructor_2(
                __v.as_pointer(),
                field!(this, slots_).cloned(),
                (field!(this, capacity_).read()).wrapping_sub(1_usize),
                (field!(this, first_).read()).wrapping_add(index),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __reserve_one(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if field!(this, size_).read() < field!(this, capacity_).read() {
            return;
        }
        let mut capacity: usize = if field!(this, capacity_).read() == 0_usize {
            8_usize
        } else {
            (field!(this, capacity_).read()).wrapping_mul(2_usize)
        };
        let mut slots: Ptr<Ptr<i32>> = Ptr::alloc_array(
            (0..({ checked_array_size_51(capacity) }))
                .map(|_| Ptr::<i32>::null())
                .collect::<Box<[Ptr<i32>]>>(),
        );
        {
            let mut i: usize = 0_usize;
            'loop_: while i < field!(this, size_).read() {
                'for_body: {
                    elem!(slots, i).write(
                        elem!(
                            field!(this, slots_).cloned(),
                            ((field!(this, first_).read()).wrapping_add(i))
                                & ((field!(this, capacity_).read()).wrapping_sub(1_usize))
                        )
                        .read(),
                    );
                }
                i.prefix_inc();
            }
        }
        field!(this, slots_).cloned().delete();
        field!(this, slots_).write((slots).clone());
        field!(this, capacity_).write(capacity);
        field!(this, first_).write(0_usize);
    }
    fn __link_back(this: LvalueRef<Self>, mut value: Ptr<i32>) {
        let this = this.as_pointer();
        {
            std_deque_int__std_allocator_int__::__reserve_one(LvalueRef::bind(this.clone()))
        };
        elem!(
            field!(this, slots_).cloned(),
            ((field!(this, first_).read()).wrapping_add(field!(this, size_).read()))
                & ((field!(this, capacity_).read()).wrapping_sub(1_usize))
        )
        .write((value).clone());
        field!(this, size_).with_mut(|__v| {
            __v.prefix_inc();
        });
    }
    pub fn assign_15_class_std___cpp2rust_deque_iterator_int__true__0(
        this: LvalueRef<Self>,
        first: std___cpp2rust_deque_iterator_int__true_,
        last: std___cpp2rust_deque_iterator_int__true_,
    ) {
        let this = this.as_pointer();
        let first: Value<std___cpp2rust_deque_iterator_int__true_> = Rc::new(RefCell::new(first));
        let last: Value<std___cpp2rust_deque_iterator_int__true_> = Rc::new(RefCell::new(last));
        let mut assigned: usize = 0_usize;
        'loop_: while (assigned < field!(this, size_).read())
            && (!({
                operator_eq_43(
                    LvalueRef::bind(first.as_pointer()),
                    LvalueRef::bind(last.as_pointer()),
                )
            }))
        {
            let __rhs = ({
                std___cpp2rust_deque_iterator_int__true_::operator_deref(LvalueRef::bind(
                    first.as_pointer(),
                ))
            })
            .const_cast()
            .read();
            ({
                std_deque_int__std_allocator_int__::operator_index_37(
                    LvalueRef::bind((this).clone()),
                    assigned,
                )
            })
            .as_pointer()
            .write(__rhs);
            assigned.prefix_inc();
            std___cpp2rust_deque_iterator_int__true_::operator_inc_7(LvalueRef::bind(
                first.as_pointer(),
            ));
        }
        'loop_: while field!(this, size_).read() > assigned {
            {
                std_deque_int__std_allocator_int__::pop_back(LvalueRef::bind(this.clone()))
            };
        }
        ({
            std_deque_int__std_allocator_int__::__append_70_class_std___cpp2rust_deque_iterator_int__true_ ( LvalueRef::bind(this.clone()) , { ( *first.borrow()  ).clone()  } , { ( *last.borrow()  ).clone()  } , )
        });
    }
    pub fn emplace_back_47(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        {
            std_deque_int__std_allocator_int__::__link_back(LvalueRef::bind(this.clone()), {
                std_deque_int__std_allocator_int__::__new_63(LvalueRef::bind(this.clone()))
            })
        };
        return LvalueRef::bind(
            ({ std_deque_int__std_allocator_int__::back_43(LvalueRef::bind(this.clone())) })
                .as_pointer(),
        );
    }
    fn __new_63_int(this: LvalueRef<Self>, args: RvalueRef<i32>) -> Ptr<i32> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return {
            __cpp2rust_new_element_17(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                RvalueRef::bind((args).clone()),
            )
        };
    }
    fn __new_63(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return { __cpp2rust_new_element_18(LvalueRef::bind(field_ptr!(this, allocator_))) };
    }
    fn __new_63_const_int_ref(this: LvalueRef<Self>, args: LvalueRef<Const<i32>>) -> Ptr<i32> {
        let this = this.as_pointer();
        let args = args.const_cast();
        return {
            __cpp2rust_new_element_19(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind((args).clone()),
            )
        };
    }
    fn __append_70_class_std___cpp2rust_deque_iterator_int__true_(
        this: LvalueRef<Self>,
        first: std___cpp2rust_deque_iterator_int__true_,
        last: std___cpp2rust_deque_iterator_int__true_,
    ) {
        let this = this.as_pointer();
        let first: Value<std___cpp2rust_deque_iterator_int__true_> = Rc::new(RefCell::new(first));
        let last: Value<std___cpp2rust_deque_iterator_int__true_> = Rc::new(RefCell::new(last));
        'loop_: while !({
            operator_eq_43(
                LvalueRef::bind(first.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        }) {
            {
                std_deque_int__std_allocator_int__::push_back_45(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(
                        ({
                            std___cpp2rust_deque_iterator_int__true_::operator_deref(
                                LvalueRef::bind(first.as_pointer()),
                            )
                        })
                        .const_cast(),
                    ),
                )
            };
            std___cpp2rust_deque_iterator_int__true_::operator_inc_7(LvalueRef::bind(
                first.as_pointer(),
            ));
        }
    }
}
impl Destructible for std_deque_int__std_allocator_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_deque_int__std_allocator_int__::clear(LvalueRef::bind(this.clone()))
        };
        field!(this, slots_).cloned().delete();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
impl CopyAssignable for std_deque_int__std_allocator_int__ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
    ) -> LvalueRef<std_deque_int__std_allocator_int__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        if this != (other) {
            if {
                __cpp2rust_replaces_allocator_37(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            } {
                {
                    std_deque_int__std_allocator_int__::clear(LvalueRef::bind(this.clone()))
                };
            }
            ({
                __cpp2rust_copy_allocator_38(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            });
            {
                std_deque_int__std_allocator_int__::assign_15_class_std___cpp2rust_deque_iterator_int__true__0 ( LvalueRef::bind(this.clone()) ,   { std_deque_int__std_allocator_int__::begin_20 ( LvalueRef::bind((other ).clone()) , ) }   ,   { std_deque_int__std_allocator_int__::end_23 ( LvalueRef::bind((other ).clone()) , ) }   , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_deque_int__std_allocator_int__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_deque_int__std_allocator_int__>,
    ) -> LvalueRef<std_deque_int__std_allocator_int__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if this != (other) {
            {
                std_deque_int__std_allocator_int__::clear(LvalueRef::bind(this.clone()))
            };
            if {
                __cpp2rust_takes_memory_31(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            } {
                {
                    __cpp2rust_move_allocator_34(
                        LvalueRef::bind(field_ptr!(this, allocator_)),
                        LvalueRef::bind(field_ptr!(other, allocator_)),
                    )
                };
                {
                    std_deque_int__std_allocator_int__::__swap(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            } else {
                {
                    std_deque_int__std_allocator_int__::__take(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
        return LvalueRef::bind((this).clone());
    }
}
pub fn operator_eq_52(
    a: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ { std_deque_int__std_allocator_int__::size(LvalueRef::bind((a).clone())) } } == {
        { std_deque_int__std_allocator_int__::size(LvalueRef::bind((b).clone())) }
    }) && ({
        __cpp2rust_equal_42(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    });
}
pub fn operator_cmp_53(
    a: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return { __cpp2rust_compare_45(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_hash_int_ {}
impl std_hash_int_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut value: i32) -> usize {
        let this = this.const_cast();
        return value as usize;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_logic_error {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
    #[offset(8)]
    #[byte_size(32)]
    __what: Vec<i8>,
}
impl std_logic_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_logic_error>(c"St11logic_error"),
        __cast: |__this, __type| {
            let __p =
                (__this).derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p =
                (__this).derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p =
                (__this).derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_logic_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base)),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_logic_error>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std_logic_error {
    fn delete_virtual(__p: Ptr<std_logic_error>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_logic_error {
    fn destroy_virtual(this: LvalueRef<std_logic_error>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_logic_error {
    pub fn constructor_1(this: Ptr<Self>, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what).write((*what.upgrade().deref()).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn constructor_2(this: Ptr<Self>, mut what: Ptr<i8>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what).write({
            let mut __bytes = (what).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_logic_error>>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what).write(((*_a0.upgrade().deref()).__what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_logic_error>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what)
            .write(field!(_a0, __what).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field_ref!(this, __what).decay();
    }
}
impl Destructible for std_logic_error {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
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
#[byte_size(40)]
pub struct std_length_error {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_logic_error,
}
impl std_length_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_length_error>(c"St12length_error"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_length_error>(offset_of_field!(std_length_error, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_length_error>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_length_error>(offset_of_field!(std_length_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_length_error>(offset_of_field!(std_length_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_logic_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base)),
            ))
        },
    };
}
impl std_length_error {
    fn delete_virtual(__p: Ptr<std_length_error>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_length_error {
    fn destroy_virtual(this: LvalueRef<std_length_error>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_length_error {
    pub fn constructor_1(this: Ptr<Self>, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        std_logic_error::constructor_1(field_ptr!(this, __base), LvalueRef::bind((what).clone()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_length_error::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, mut what: Ptr<i8>) {
        std_logic_error::constructor_2(field_ptr!(this, __base), (what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_length_error::__VTABLE_0));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_length_error>>) {
        let _a0 = _a0.const_cast();
        std_logic_error::constructor_3(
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
            .write(VPtr::new(&std_length_error::__VTABLE_0));
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_length_error>) {
        let _a0 = _a0.as_pointer();
        std_logic_error::constructor_4(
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
            .write(VPtr::new(&std_length_error::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_list_link {
    #[offset(0)]
    #[byte_size(8)]
    pub next: Ptr<std___cpp2rust_list_link>,
    #[offset(8)]
    #[byte_size(8)]
    pub previous: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_link {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_list_link {
    fn default() -> Self {
        {
            std___cpp2rust_list_link {
                next: Ptr::<std___cpp2rust_list_link>::null(),
                previous: Ptr::<std___cpp2rust_list_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_list_node_int_ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<i32>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_list_link>::default());
        field!(this, value).write(args.read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_list_node_int_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_list_link,
    #[offset(16)]
    pub value: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_list_iterator_int__false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_int__false_ {
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_list_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (field!(this, __link_).cloned()).map_non_null(|__p| __p
                .derived_ptr::<std___cpp2rust_list_node_int_>(offset_of_field!(
                    std___cpp2rust_list_node_int_,
                    __base
                ))),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_int__false_> {
        let this = this.as_pointer();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_int__false_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl std___cpp2rust_list_iterator_int__true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
    ) {
        let other = other.const_cast();
        field!(this, __link_).write(field!(other, __link_).cloned());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_list_iterator_int__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_int__true_ {
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_int__true_> {
        let this = this.as_pointer();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_eq_55(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_int__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } == { field!(b, __link_).cloned() };
}
pub fn operator_eq_56(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } == { field!(b, __link_).cloned() };
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std_list_int__std_allocator_int__ {
    #[offset(0)]
    #[byte_size(8)]
    end_: Ptr<std___cpp2rust_list_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    allocator_: CxxAllocator<i32>,
}
impl std_list_int__std_allocator_int__ {
    pub fn constructor_2(this: Ptr<Self>, allocator: LvalueRef<Const<CxxAllocator<i32>>>) {
        let allocator = allocator.const_cast();
        field!(this, end_).write(Ptr::alloc(<std___cpp2rust_list_link>::default()));
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
            }
        });
        {
            std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this.clone()))
        };
    }
    pub fn constructor_6(
        this: Ptr<Self>,
        values: ParameterObject<CxxInitializerList<i32>>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let values = values.as_pointer();
        let allocator = allocator.const_cast();
        field!(this, end_).write(Ptr::alloc(<std___cpp2rust_list_link>::default()));
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
            }
        });
        {
            std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this.clone()))
        };
        {
            temporary!(__tmp_12: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_list_int__std_allocator_int__::insert_52_const_int_ptr_0(
                    LvalueRef::bind(this.clone()),
                    {
                        let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_12 = Rc::new(RefCell::new({
                                    std_list_int__std_allocator_int__::end_22(LvalueRef::bind(
                                        this.clone(),
                                    ))
                                }))
                            )),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    { (*values.upgrade().deref()).begin() },
                    { (*values.upgrade().deref()).end() },
                )
            }
        };
    }
    pub fn begin_19(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                field!(field!(this, end_).cloned(), next).cloned(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn end_22(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                field!(this, end_).cloned(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(this, size_).read() == 0_usize;
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn front_36(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        return LvalueRef::bind(field_ptr!(
            (field!(field!(this, end_).cloned(), next).cloned()).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_list_node_int_>(offset_of_field!(
                    std___cpp2rust_list_node_int_,
                    __base
                ))
            }),
            value
        ));
    }
    pub fn clear(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let mut link: Ptr<std___cpp2rust_list_link> =
            field!(field!(this, end_).cloned(), next).cloned();
        'loop_: while { (link).clone() } != { field!(this, end_).cloned() } {
            let mut next: Ptr<std___cpp2rust_list_link> = field!(link, next).cloned();
            {
                std_list_int__std_allocator_int__::__delete(
                    LvalueRef::bind(this.clone()),
                    (link).map_non_null(|__p| {
                        __p.derived_ptr::<std___cpp2rust_list_node_int_>(offset_of_field!(
                            std___cpp2rust_list_node_int_,
                            __base
                        ))
                    }),
                )
            };
            link = (next).clone();
        }
        ({ std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this.clone())) });
    }
    pub fn splice_58(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
        other: LvalueRef<std_list_int__std_allocator_int__>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if this != (other) {
            {
                temporary!(__tmp_13: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_14: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    std_list_int__std_allocator_int__::splice_62(
                        LvalueRef::bind(this.clone()),
                        (position).clone(),
                        LvalueRef::bind((other).clone()),
                        {
                            let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                                __v.as_pointer(),
                                LvalueRef::bind(temporary!(
                                    __tmp_13 = Rc::new(RefCell::new({
                                        std_list_int__std_allocator_int__::begin_19(
                                            LvalueRef::bind((other).clone()),
                                        )
                                    }))
                                )),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        },
                        {
                            let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                                __v.as_pointer(),
                                LvalueRef::bind(temporary!(
                                    __tmp_14 = Rc::new(RefCell::new({
                                        std_list_int__std_allocator_int__::end_22(LvalueRef::bind(
                                            (other).clone(),
                                        ))
                                    }))
                                )),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        },
                    )
                }
            };
        }
    }
    pub fn splice_60(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
        other: LvalueRef<std_list_int__std_allocator_int__>,
        mut element: std___cpp2rust_list_iterator_int__true_,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if ({ (position.__link_).clone() } != { (element.__link_).clone() })
            && ({ (position.__link_).clone() } != { field!(element.__link_, next).cloned() })
        {
            {
                std_list_int__std_allocator_int__::__link(
                    LvalueRef::bind(this.clone()),
                    (position.__link_).clone(),
                    ({
                        std_list_int__std_allocator_int__::__unlink(
                            LvalueRef::bind((other).clone()),
                            (element.__link_).clone(),
                        )
                    })
                    .map_non_null(|__p| field_ptr!(__p, __base)),
                )
            };
        }
    }
    pub fn splice_62(
        this: LvalueRef<Self>,
        position: std___cpp2rust_list_iterator_int__true_,
        other: LvalueRef<std_list_int__std_allocator_int__>,
        first: std___cpp2rust_list_iterator_int__true_,
        last: std___cpp2rust_list_iterator_int__true_,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        let position: Value<std___cpp2rust_list_iterator_int__true_> =
            Rc::new(RefCell::new(position));
        let first: Value<std___cpp2rust_list_iterator_int__true_> = Rc::new(RefCell::new(first));
        let last: Value<std___cpp2rust_list_iterator_int__true_> = Rc::new(RefCell::new(last));
        if {
            operator_eq_55(
                LvalueRef::bind(position.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        } {
            return;
        }
        'loop_: while !({
            operator_eq_55(
                LvalueRef::bind(first.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        }) {
            let mut link: Ptr<std___cpp2rust_list_link> = { (*first.borrow()).__link_.clone() };
            std___cpp2rust_list_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                first.as_pointer(),
            ));
            {
                std_list_int__std_allocator_int__::__link(
                    LvalueRef::bind(this.clone()),
                    { (*position.borrow()).__link_.clone() },
                    ({
                        std_list_int__std_allocator_int__::__unlink(
                            LvalueRef::bind((other).clone()),
                            (link).clone(),
                        )
                    })
                    .map_non_null(|__p| field_ptr!(__p, __base)),
                )
            };
        }
    }
    fn __delete(this: LvalueRef<Self>, mut node: Ptr<std___cpp2rust_list_node_int_>) {
        let this = this.as_pointer();
        {
            __cpp2rust_delete_22(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (node).clone(),
            )
        };
    }
    fn __reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, end_).cloned(), next).write(field!(this, end_).cloned());
        field!(field!(this, end_).cloned(), previous).write(field!(this, end_).cloned());
        field!(this, size_).write(0_usize);
    }
    fn __link(
        this: LvalueRef<Self>,
        mut next: Ptr<std___cpp2rust_list_link>,
        mut link: Ptr<std___cpp2rust_list_link>,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        field!(link, next).write((next).clone());
        field!(link, previous).write(field!(next, previous).cloned());
        field!(field!(next, previous).cloned(), next).write((link).clone());
        field!(next, previous).write((link).clone());
        field!(this, size_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                (link).clone(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __unlink(
        this: LvalueRef<Self>,
        mut link: Ptr<std___cpp2rust_list_link>,
    ) -> Ptr<std___cpp2rust_list_node_int_> {
        let this = this.as_pointer();
        field!(field!(link, previous).cloned(), next).write(field!(link, next).cloned());
        field!(field!(link, next).cloned(), previous).write(field!(link, previous).cloned());
        field!(this, size_).with_mut(|__v| {
            __v.prefix_dec();
        });
        return (link).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_list_node_int_>(offset_of_field!(
                std___cpp2rust_list_node_int_,
                __base
            ))
        });
    }
    pub fn insert_52_const_int_ptr_0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
        mut first: Ptr<i32>,
        mut last: Ptr<i32>,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        let mut before: Ptr<std___cpp2rust_list_link> = field!(position.__link_, previous).cloned();
        'loop_: while { (first).clone() } != { (last).clone() } {
            {
                std_list_int__std_allocator_int__::__link(
                    LvalueRef::bind(this.clone()),
                    (position.__link_).clone(),
                    ({
                        std_list_int__std_allocator_int__::__new_75_const_int_ref(
                            LvalueRef::bind(this.clone()),
                            LvalueRef::bind((first).clone()),
                        )
                    })
                    .map_non_null(|__p| field_ptr!(__p, __base)),
                )
            };
            first.prefix_inc();
        }
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                field!(before, next).cloned(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn merge_70_struct_Throws(
        this: LvalueRef<Self>,
        other: LvalueRef<std_list_int__std_allocator_int__>,
        compare: Throws,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        let compare: Value<Throws> = Rc::new(RefCell::new(compare));
        if this == (other) {
            return;
        }
        let position: Value<std___cpp2rust_list_iterator_int__false_> = Rc::new(RefCell::new({
            std_list_int__std_allocator_int__::begin_19(LvalueRef::bind(this.clone()))
        }));
        'loop_: while {
            temporary!(__tmp_15: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (!({
                temporary!(
                    __tmp_15 = Rc::new(RefCell::new({
                        std_list_int__std_allocator_int__::end_22(LvalueRef::bind(this.clone()))
                    }))
                );
                operator_eq_56(
                    LvalueRef::bind(position.as_pointer()),
                    LvalueRef::bind(__tmp_15.as_pointer()),
                )
            })) && (!({
                std_list_int__std_allocator_int__::empty(LvalueRef::bind((other).clone()))
            }))
        } {
            if {
                Throws::operator_call(
                    LvalueRef::bind(compare.as_pointer()),
                    ({
                        std_list_int__std_allocator_int__::front_36(LvalueRef::bind(
                            (other).clone(),
                        ))
                    })
                    .as_pointer()
                    .read(),
                    ({
                        std___cpp2rust_list_iterator_int__false_::operator_deref(LvalueRef::bind(
                            position.as_pointer(),
                        ))
                    })
                    .as_pointer()
                    .read(),
                )
            } {
                {
                    temporary!(__tmp_16: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        std_list_int__std_allocator_int__::splice_60(
                            LvalueRef::bind(this.clone()),
                            {
                                let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                                    __v.as_pointer(),
                                    LvalueRef::bind(position.as_pointer()),
                                );
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            },
                            LvalueRef::bind((other).clone()),
                            {
                                let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                                    __v.as_pointer(),
                                    LvalueRef::bind(temporary!(
                                        __tmp_16 = Rc::new(RefCell::new({
                                            std_list_int__std_allocator_int__::begin_19(
                                                LvalueRef::bind((other).clone()),
                                            )
                                        }))
                                    )),
                                );
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            },
                        )
                    }
                };
            } else {
                std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                    position.as_pointer(),
                ));
            }
        }
        {
            temporary!(__tmp_17: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_list_int__std_allocator_int__::splice_58(
                    LvalueRef::bind(this.clone()),
                    {
                        let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_17 = Rc::new(RefCell::new({
                                    std_list_int__std_allocator_int__::end_22(LvalueRef::bind(
                                        this.clone(),
                                    ))
                                }))
                            )),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    LvalueRef::bind((other).clone()),
                )
            }
        };
    }
    pub fn sort_73_struct_Throws(this: LvalueRef<Self>, mut compare: Throws) {
        let this = this.as_pointer();
        if field!(this, size_).read() < 2_usize {
            return;
        }
        object!(
            half,
            std_list_int__std_allocator_int__::constructor_2(LvalueRef::bind(field_ptr!(
                this, allocator_
            )))
        );
        let middle: Value<std___cpp2rust_list_iterator_int__false_> = Rc::new(RefCell::new({
            std_list_int__std_allocator_int__::begin_19(LvalueRef::bind(this.clone()))
        }));
        {
            let mut i: usize = (field!(this, size_).read()).wrapping_div(2_usize);
            'loop_: while i > 0_usize {
                'for_body: {
                    std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                        middle.as_pointer(),
                    ));
                }
                i.prefix_dec();
            }
        }
        {
            temporary!(__tmp_18: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_19: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_list_int__std_allocator_int__::splice_62(
                    LvalueRef::bind(half.as_pointer()),
                    {
                        let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_18 = Rc::new(RefCell::new({
                                    std_list_int__std_allocator_int__::end_22(LvalueRef::bind(
                                        half.as_pointer(),
                                    ))
                                }))
                            )),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    LvalueRef::bind((this).clone()),
                    {
                        let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(middle.as_pointer()),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    {
                        let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_19 = Rc::new(RefCell::new({
                                    std_list_int__std_allocator_int__::end_22(LvalueRef::bind(
                                        this.clone(),
                                    ))
                                }))
                            )),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                )
            }
        };
        let rest: Value<Rest_57> = Rc::new(RefCell::new(Rest_57 {
            self_: (this).clone(),
            half: half.as_pointer(),
        }));
        let _dtor_rest = DestroyGuard::new(&rest);
        {
            std_list_int__std_allocator_int__::sort_73_struct_Throws(
                LvalueRef::bind(this.clone()),
                compare,
            )
        };
        {
            std_list_int__std_allocator_int__::sort_73_struct_Throws(
                LvalueRef::bind(half.as_pointer()),
                compare,
            )
        };
        {
            std_list_int__std_allocator_int__::merge_70_struct_Throws(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind(half.as_pointer()),
                compare,
            )
        };
    }
    fn __new_75_const_int_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<i32>>,
    ) -> Ptr<std___cpp2rust_list_node_int_> {
        let this = this.as_pointer();
        let args = args.const_cast();
        return {
            __cpp2rust_new_node_10(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind((args).clone()),
            )
        };
    }
}
impl Destructible for std_list_int__std_allocator_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_list_int__std_allocator_int__::clear(LvalueRef::bind(this.clone()))
        };
        field!(this, end_).cloned().delete();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, TriviallyDefaultConstructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(16)]
pub struct Rest_57 {
    #[offset(0)]
    #[byte_size(8)]
    pub self_: Ptr<std_list_int__std_allocator_int__>,
    #[offset(8)]
    #[byte_size(8)]
    pub half: Ptr<std_list_int__std_allocator_int__>,
}
impl Destructible for Rest_57 {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        {
            temporary!(__tmp_20: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_list_int__std_allocator_int__::splice_58(
                    LvalueRef::bind((field!(this, self_).cloned()).clone()),
                    {
                        let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_20 = Rc::new(RefCell::new({
                                    std_list_int__std_allocator_int__::end_22(LvalueRef::bind(
                                        (field!(this, self_).cloned()).clone(),
                                    ))
                                }))
                            )),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    LvalueRef::bind((field!(this, half).cloned()).clone()),
                )
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct std___cpp2rust_tree_link {
    #[offset(0)]
    #[byte_size(8)]
    pub parent: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    #[byte_size(8)]
    pub left: Ptr<std___cpp2rust_tree_link>,
    #[offset(16)]
    #[byte_size(8)]
    pub right: Ptr<std___cpp2rust_tree_link>,
    #[offset(24)]
    pub red: bool,
}
impl std___cpp2rust_tree_link {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tree_link {
    fn default() -> Self {
        {
            std___cpp2rust_tree_link {
                parent: Ptr::<std___cpp2rust_tree_link>::null(),
                left: Ptr::<std___cpp2rust_tree_link>::null(),
                right: Ptr::<std___cpp2rust_tree_link>::null(),
                red: true,
            }
        }
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<(Value<i32>, Value<Vec<i8>>) >>, ) { let args = args.const_cast(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct( field_ptr!(this, value) , (((args ).clone()).bind_lvalue_const(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<(Value<i32>, Value<Vec<i8>>) >, ) { let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); move_keyed_pair( field_ptr!(this, value) , ((args ).clone()).bind_rvalue()) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_2_2(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped , key: RvalueRef<i32 >, args: Ptr< i8 > , ) { let key = key.as_pointer(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); { ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write( key.read()  ) ;
((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write({let mut __bytes = (args ).to_c_bytes(); __bytes.push(0); __bytes} ) ;
} ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(72)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____
{
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(40)]
    pub value: (Value<i32>, Value<Vec<i8>>),
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_6(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base .clone() } ); move_keyed_pair( field_ptr!(this, value) , (field_ptr!(_a0 , value) ).bind_rvalue()) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
impl std___cpp2rust_tree_node_int_ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<i32>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        field!(this, value).write(args.read());
    }
}
impl std___cpp2rust_tree_node_int_ {
    pub fn constructor_1_2(this: Ptr<Self>, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        field!(this, value).write(args.read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct std___cpp2rust_tree_node_int_ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(28)]
    pub value: i32,
}
pub fn __cpp2rust_tree_next_58(
    mut link: Ptr<std___cpp2rust_tree_link>,
) -> Ptr<std___cpp2rust_tree_link> {
    if !((field!(link, right).cloned()).is_null()) {
        link = field!(link, right).cloned();
        'loop_: while !((field!(link, left).cloned()).is_null()) {
            link = field!(link, left).cloned();
        }
        return link;
    }
    let mut parent: Ptr<std___cpp2rust_tree_link> = field!(link, parent).cloned();
    'loop_: while { (link).clone() } == { field!(parent, right).cloned() } {
        link = (parent).clone();
        parent = field!(parent, parent).cloned();
    }
    return if { field!(link, right).cloned() } != { (parent).clone() } {
        (parent).clone()
    } else {
        (link).clone()
    };
}
pub fn __cpp2rust_tree_previous_59(
    mut link: Ptr<std___cpp2rust_tree_link>,
) -> Ptr<std___cpp2rust_tree_link> {
    if (field!(link, red).read())
        && (((field!(link, parent).cloned()).is_null())
            || ({ field!(field!(link, parent).cloned(), parent).cloned() } == { (link).clone() }))
    {
        return field!(link, right).cloned();
    }
    if !((field!(link, left).cloned()).is_null()) {
        link = field!(link, left).cloned();
        'loop_: while !((field!(link, right).cloned()).is_null()) {
            link = field!(link, right).cloned();
        }
        return link;
    }
    let mut parent: Ptr<std___cpp2rust_tree_link> = field!(link, parent).cloned();
    'loop_: while { (link).clone() } == { field!(parent, left).cloned() } {
        link = (parent).clone();
        parent = field!(parent, parent).cloned();
    }
    return parent;
}
pub fn __cpp2rust_tree_replace_60(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut from: Ptr<std___cpp2rust_tree_link>,
    mut to: Ptr<std___cpp2rust_tree_link>,
) {
    let mut parent: Ptr<std___cpp2rust_tree_link> = field!(from, parent).cloned();
    if { (parent).clone() } == { (header).clone() } {
        field!(header, parent).write((to).clone());
    } else if { (from).clone() } == { field!(parent, left).cloned() } {
        field!(parent, left).write((to).clone());
    } else {
        field!(parent, right).write((to).clone());
    }
    if !((to).is_null()) {
        field!(to, parent).write((parent).clone());
    }
}
pub fn __cpp2rust_tree_rotate_left_61(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, right).cloned();
    field!(link, right).write(field!(up, left).cloned());
    if !((field!(up, left).cloned()).is_null()) {
        field!(field!(up, left).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_60((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_62(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, left).cloned();
    field!(link, left).write(field!(up, right).cloned());
    if !((field!(up, right).cloned()).is_null()) {
        field!(field!(up, right).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_60((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_63(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut parent: Ptr<std___cpp2rust_tree_link>,
    mut left: bool,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    field!(link, parent).write((parent).clone());
    field!(link, left).write(Ptr::<std___cpp2rust_tree_link>::null());
    field!(link, right).write(Ptr::<std___cpp2rust_tree_link>::null());
    field!(link, red).write(true);
    if { (parent).clone() } == { (header).clone() } {
        field!(header, parent).write((link).clone());
        field!(header, left).write((link).clone());
        field!(header, right).write((link).clone());
    } else if left {
        field!(parent, left).write((link).clone());
        if { (parent).clone() } == { field!(header, left).cloned() } {
            field!(header, left).write((link).clone());
        }
    } else {
        field!(parent, right).write((link).clone());
        if { (parent).clone() } == { field!(header, right).cloned() } {
            field!(header, right).write((link).clone());
        }
    }
    'loop_: while ({ (link).clone() } != { field!(header, parent).cloned() })
        && (field!(field!(link, parent).cloned(), red).read())
    {
        parent = field!(link, parent).cloned();
        let mut grandparent: Ptr<std___cpp2rust_tree_link> = field!(parent, parent).cloned();
        let mut parent_left: bool = { (parent).clone() } == { field!(grandparent, left).cloned() };
        let mut uncle: Ptr<std___cpp2rust_tree_link> = if parent_left {
            field!(grandparent, right).cloned()
        } else {
            field!(grandparent, left).cloned()
        };
        if (!((uncle).is_null())) && (field!(uncle, red).read()) {
            field!(parent, red).write(false);
            field!(uncle, red).write(false);
            field!(grandparent, red).write(true);
            link = (grandparent).clone();
            continue 'loop_;
        }
        if parent_left {
            if { (link).clone() } == { field!(parent, right).cloned() } {
                {
                    __cpp2rust_tree_rotate_left_61((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_right_62((header).clone(), (grandparent).clone())
            };
        } else {
            if { (link).clone() } == { field!(parent, left).cloned() } {
                {
                    __cpp2rust_tree_rotate_right_62((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_left_61((header).clone(), (grandparent).clone())
            };
        }
    }
    field!(field!(header, parent).cloned(), red).write(false);
}
pub fn __cpp2rust_tree_is_black_64(mut link: Ptr<std___cpp2rust_tree_link>) -> bool {
    return ((link).is_null()) || (!(field!(link, red).read()));
}
pub fn __cpp2rust_tree_erase_65(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    if { (link).clone() } == { field!(header, left).cloned() } {
        let __rhs = if { field!(header, left).cloned() } == { field!(header, right).cloned() } {
            (header).clone()
        } else {
            { __cpp2rust_tree_next_58((link).clone()) }
        };
        field!(header, left).write(__rhs);
        if { field!(header, left).cloned() } == { (header).clone() } {
            field!(header, right).write((header).clone());
        }
    } else if { (link).clone() } == { field!(header, right).cloned() } {
        let __rhs = { __cpp2rust_tree_previous_59((link).clone()) };
        field!(header, right).write(__rhs);
    }
    let mut child: Ptr<std___cpp2rust_tree_link> = Ptr::<std___cpp2rust_tree_link>::null();
    let mut parent: Ptr<std___cpp2rust_tree_link> = Ptr::<std___cpp2rust_tree_link>::null();
    let mut was_black: bool = false;
    if ((field!(link, left).cloned()).is_null()) || ((field!(link, right).cloned()).is_null()) {
        child = if !((field!(link, left).cloned()).is_null()) {
            field!(link, left).cloned()
        } else {
            field!(link, right).cloned()
        };
        parent = field!(link, parent).cloned();
        was_black = !(field!(link, red).read());
        {
            __cpp2rust_tree_replace_60((header).clone(), (link).clone(), (child).clone())
        };
    } else {
        let mut next: Ptr<std___cpp2rust_tree_link> = field!(link, right).cloned();
        'loop_: while !((field!(next, left).cloned()).is_null()) {
            next = field!(next, left).cloned();
        }
        child = field!(next, right).cloned();
        was_black = !(field!(next, red).read());
        if { field!(next, parent).cloned() } == { (link).clone() } {
            parent = (next).clone();
        } else {
            parent = field!(next, parent).cloned();
            {
                __cpp2rust_tree_replace_60((header).clone(), (next).clone(), (child).clone())
            };
            field!(next, right).write(field!(link, right).cloned());
            field!(field!(next, right).cloned(), parent).write((next).clone());
        }
        ({ __cpp2rust_tree_replace_60((header).clone(), (link).clone(), (next).clone()) });
        field!(next, left).write(field!(link, left).cloned());
        field!(field!(next, left).cloned(), parent).write((next).clone());
        field!(next, red).write(field!(link, red).read());
    }
    if !(was_black) {
        return;
    }
    'loop_: while ({ (child).clone() } != { field!(header, parent).cloned() })
        && ({ __cpp2rust_tree_is_black_64((child).clone()) })
    {
        if { (child).clone() } == { field!(parent, left).cloned() } {
            let mut sibling: Ptr<std___cpp2rust_tree_link> = field!(parent, right).cloned();
            if field!(sibling, red).read() {
                field!(sibling, red).write(false);
                field!(parent, red).write(true);
                {
                    __cpp2rust_tree_rotate_left_61((header).clone(), (parent).clone())
                };
                sibling = field!(parent, right).cloned();
            }
            if ({ __cpp2rust_tree_is_black_64(field!(sibling, left).cloned()) })
                && ({ __cpp2rust_tree_is_black_64(field!(sibling, right).cloned()) })
            {
                field!(sibling, red).write(true);
                child = (parent).clone();
                parent = field!(parent, parent).cloned();
                continue 'loop_;
            }
            if { __cpp2rust_tree_is_black_64(field!(sibling, right).cloned()) } {
                field!(field!(sibling, left).cloned(), red).write(false);
                field!(sibling, red).write(true);
                {
                    __cpp2rust_tree_rotate_right_62((header).clone(), (sibling).clone())
                };
                sibling = field!(parent, right).cloned();
            }
            field!(sibling, red).write(field!(parent, red).read());
            field!(parent, red).write(false);
            field!(field!(sibling, right).cloned(), red).write(false);
            {
                __cpp2rust_tree_rotate_left_61((header).clone(), (parent).clone())
            };
        } else {
            let mut sibling: Ptr<std___cpp2rust_tree_link> = field!(parent, left).cloned();
            if field!(sibling, red).read() {
                field!(sibling, red).write(false);
                field!(parent, red).write(true);
                {
                    __cpp2rust_tree_rotate_right_62((header).clone(), (parent).clone())
                };
                sibling = field!(parent, left).cloned();
            }
            if ({ __cpp2rust_tree_is_black_64(field!(sibling, left).cloned()) })
                && ({ __cpp2rust_tree_is_black_64(field!(sibling, right).cloned()) })
            {
                field!(sibling, red).write(true);
                child = (parent).clone();
                parent = field!(parent, parent).cloned();
                continue 'loop_;
            }
            if { __cpp2rust_tree_is_black_64(field!(sibling, left).cloned()) } {
                field!(field!(sibling, right).cloned(), red).write(false);
                field!(sibling, red).write(true);
                {
                    __cpp2rust_tree_rotate_left_61((header).clone(), (sibling).clone())
                };
                sibling = field!(parent, left).cloned();
            }
            field!(sibling, red).write(field!(parent, red).read());
            field!(parent, red).write(false);
            field!(field!(sibling, left).cloned(), red).write(false);
            {
                __cpp2rust_tree_rotate_right_62((header).clone(), (parent).clone())
            };
        }
        break;
    }
    if !((child).is_null()) {
        field!(child, red).write(false);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_tree_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Value<i32>, Value<Vec<i8>>) > { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____, __base))) , value) ) ;
} pub fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> Ptr< (Value<i32>, Value<Vec<i8>>) > { let this = this.const_cast(); return   field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____, __base))) , value)   ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ > { let this = this.as_pointer(); let __rhs =   { __cpp2rust_tree_next_58 ( field!(this , __link_).cloned() , ) }   ;
field!(this , __link_) .write( __rhs ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { let this = this.as_pointer(); let mut old : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ = (  * this .upgrade().deref()   ).clone() ;
;
;
let __rhs =   { __cpp2rust_tree_next_58 ( field!(this , __link_).cloned() , ) }   ;
field!(this , __link_) .write( __rhs ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { type DifferenceType = isize ; type ValueType = (Value<i32>, Value<Vec<i8>>) ; type Pointer = Ptr< (Value<i32>, Value<Vec<i8>>) > ; type Reference = LvalueRef<(Value<i32>, Value<Vec<i8>>) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { fn default() -> Self { { std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { __link_ : Ptr::<std___cpp2rust_tree_link>::null() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { pub  fn constructor_3_1(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ >>, ) { let other = other.const_cast(); field!(this, __link_).write(field!(other, __link_).cloned() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { type DifferenceType = isize ; type ValueType = (Value<i32>, Value<Vec<i8>>) ; type Pointer = Ptr< (Value<i32>, Value<Vec<i8>>) > ; type Reference = LvalueRef<Const<(Value<i32>, Value<Vec<i8>>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_int__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_int__true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (field!(this, __link_).cloned()).map_non_null(|__p| __p
                .derived_ptr::<std___cpp2rust_tree_node_int_>(offset_of_field!(
                    std___cpp2rust_tree_node_int_,
                    __base
                ))),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_int__true_> {
        let this = this.as_pointer();
        let __rhs = { __cpp2rust_tree_next_58(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_int__true_ = (*this.upgrade().deref()).clone();
        let __rhs = { __cpp2rust_tree_next_58(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_int__true_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_int__true_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
pub fn operator_eq_47(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } == { field!(b, __link_).cloned() };
}
pub fn operator_eq_66(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_int__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } == { field!(b, __link_).cloned() };
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_int_,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<i32>, Value<Vec<i8>>)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ { pub  fn constructor_7(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<(Value<i32>, Value<Vec<i8>>)> >, ) { let values = values.as_pointer(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } });   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::insert_43_const_struct_std_pair_const_int__class_std_basic_string_char____ptr_0 ( LvalueRef::bind(this.clone()) ,  { ( *values.upgrade().deref()  ).begin() }  ,  { ( *values.upgrade().deref()  ).end() }  , ) }   ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(field!(other, compare_).read() );   { __cpp2rust_copied_26 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } });   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(field!(other, header_).cloned() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, compare_).write(field!(other, compare_).read() ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__reset ( LvalueRef::bind((other ).clone()) , ) }   ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_::constructor_2(__v.as_pointer(), field!(field!(this , header_).cloned() , left).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return field!(this , size_).read() ;
} pub fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer();   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn insert_37 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_>, Value<bool>) > , value: LvalueRef<Const<(Value<i32>, Value<Vec<i8>>) >>, ) { let this = this.as_pointer(); let value = value.const_cast(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() ,   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__new_77_const_struct_std_pair_const_int__class_std_basic_string_char____ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn insert_40 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ , value: LvalueRef<Const<(Value<i32>, Value<Vec<i8>>) >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { let this = this.as_pointer(); let value = value.const_cast(); { return { temporary!(__tmp_21: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_21,   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::insert_37 ( LvalueRef::bind(this.clone()) , __tmp_21.as_pointer() , LvalueRef ::bind ( (value ).clone() ) , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } pub fn erase_47 ( this: LvalueRef<Self> , mut position : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { let this = this.as_pointer(); let mut next : Ptr< std___cpp2rust_tree_link > =   { __cpp2rust_tree_next_58 ( (position . __link_ ).clone() , ) }   ;
;
;
  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__delete ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__detach ( LvalueRef::bind(this.clone()) , (position . __link_ ).clone() , ) }   , ) }   ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_::constructor_2(__v.as_pointer(), (next ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn extract_51 ( this: LvalueRef<Self> , __return: Ptr< std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ > , key: LvalueRef<Const<i32 >>, ) { let this = this.as_pointer(); let key = key.const_cast(); let position : Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::find_56 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   )) ;
;
;
if { temporary!(__tmp_22: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_22 = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ))); operator_eq_47 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_22.as_pointer() ) , ) }   } { __return .write ( <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ >::default() ) ;
return ;
;
} std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____::constructor_2(__return.clone(),   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__detach ( LvalueRef::bind(this.clone()) , { (*position.borrow()) . __link_ .clone() } , ) }   , LvalueRef::bind(field_ptr!(this , allocator_) )) ;
return ;
;
} pub fn insert_53 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ , node: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ >, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { let this = this.as_pointer(); let node = node.as_pointer(); if   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____::empty ( LvalueRef::bind((node ).clone()) , ) }   { return   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ;
} { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind ( (  { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____::value ( LvalueRef::bind((node ).clone()) , ) }   ).as_pointer() ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { return   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind ( (  { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____::value ( LvalueRef::bind((node ).clone()) , ) }   ).as_pointer() ) , ) }   ).const_cast() ) , ) }   ;
} return   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__attach ( LvalueRef::bind(this.clone()) , parent ,   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____::__release ( LvalueRef::bind((node ).clone()) , ) }   , ) }   ;
} panic!("ub: non-void function does not return a value") } pub fn find_56 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__find_83_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__lower_bound_81_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn __detach ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = this.as_pointer();   { __cpp2rust_tree_erase_65 ( field!(this , header_).cloned() , (link ).clone() , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_dec (); }) ;
return (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____, __base))) ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ > , ) { let this = this.const_cast();   { __cpp2rust_delete_20 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_29 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_23: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! (   { temporary!(__tmp_23 = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::end_21 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_eq_47 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_23.as_pointer() ) , ) }   ) } { 'for_body: { { temporary!(__tmp_24: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_24 = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ,   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__new_77_struct_std_pair_const_int__class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , ) }   , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left =   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ;
link = if left { field!(link , left).cloned() } else { field!(link , right).cloned() } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if  { (parent ).clone() } == { field!(field!(this , header_).cloned() , left).cloned()  }  { return parent ;
} previous =   { __cpp2rust_tree_previous_59 ( (parent ).clone() , ) }   ;
} return if   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__key ( previous , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { let this = this.as_pointer(); let mut left : bool = (  { (parent ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__key ( (parent ).clone() , ) }   ).const_cast() ) , ) }   ) ;
;
;
  { __cpp2rust_tree_insert_63 ( field!(this , header_).cloned() , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ =   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( (position ).clone() )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { let this = this.as_pointer(); { return { temporary!(__tmp_25: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_25,   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_25.as_pointer() , node , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(this , header_).cloned() , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(field!(this , header_).cloned() , left) .write( field!(this , header_).cloned() ) ;
field!(field!(this , header_).cloned() , right) .write( field!(this , header_).cloned() ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) {   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__destroy ( LvalueRef::bind(this.clone()) , field!(link , right).cloned() , ) }   ;
let mut left : Ptr< std___cpp2rust_tree_link > = field!(link , left).cloned() ;
;
;
  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____, __base))) , ) }   ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__new_77_const_struct_std_pair_const_int__class_std_basic_string_char____ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____, __base))) , value) ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( field!(from , red).read() ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs =   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__copy ( LvalueRef::bind(this.clone()) , field!(from , right).cloned() , (link ).clone() , ) }   ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = field!(from , left).cloned() ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if   field!(other, size_).read() == 0_usize   { ;
return ;
;
} let __rhs =   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__copy ( LvalueRef::bind(this.clone()) , field!(field!(other, header_).cloned() , parent).cloned() , field!(this , header_).cloned() , ) }   ;
field!(field!(this , header_).cloned() , parent) .write( __rhs ) ;
field!(field!(this , header_).cloned() , left) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , left) .write( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ) ;
} field!(field!(this , header_).cloned() , right) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , right) .write( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ) ;
} field!(this , size_) .write( field!(other, size_).read() ) ;
} pub fn insert_43_const_struct_std_pair_const_int__class_std_basic_string_char____ptr_0 ( this: LvalueRef<Self> , mut first : Ptr< (Value<i32>, Value<Vec<i8>>) > , mut last : Ptr< (Value<i32>, Value<Vec<i8>>) > , ) { let this = this.as_pointer(); 'loop_: while  { (first ).clone() } != { (last ).clone() }  { { { temporary!(__tmp_26: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::insert_40 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_26 = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , LvalueRef ::bind ( (first ).clone() ) , ) }   } ;
} first . prefix_inc () ;
} } fn __new_77_const_struct_std_pair_const_int__class_std_basic_string_char____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<i32>, Value<Vec<i8>>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_2 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_struct_std___cpp2rust_mapped_int_const_char__ref_arr2arr ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, args_2 : Ptr< i8 > , ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return   { __cpp2rust_new_node_3 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , (args_2 ).clone() , ) }   ;
} fn __new_77_struct_std_pair_const_int__class_std_basic_string_char___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<Vec<i8>>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_15 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __lower_bound_81_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! (   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__key ( (link ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return bound ;
} fn __find_83_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__lower_bound_81_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
;
;
return if (  { (bound ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__key ( (bound ).clone() , ) }   ).const_cast() ) , ) }   ) { field!(this , header_).cloned() } else { (bound ).clone() } ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer();   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
field!(this , header_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , compare_) .write( field!(other, compare_).read() ) ;
  { __cpp2rust_copy_allocator_39 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_32 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_35 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else {   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} field!(this , compare_) .write( field!(other, compare_).read() ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_int_,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<i32>,
}
impl std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { pub  fn constructor_7(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<i32> >, ) { let values = values.as_pointer(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } });   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::insert_43_const_int_ptr_0 ( LvalueRef::bind(this.clone()) ,  { ( *values.upgrade().deref()  ).begin() }  ,  { ( *values.upgrade().deref()  ).end() }  , ) }   ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(field!(other, compare_).read() );   { __cpp2rust_copied_25 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } });   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(field!(other, header_).cloned() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, compare_).write(field!(other, compare_).read() ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind((other ).clone()) , ) }   ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), field!(field!(this , header_).cloned() , left).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return field!(this , size_).read() ;
} pub fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer();   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , compare_) ).bind_lvalue(), (field_ptr!(other , compare_) ).bind_lvalue()) ;
  { __cpp2rust_swap_allocators_41 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
} pub fn insert_37 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_int__true_>, Value<bool>) > , value: LvalueRef<Const<i32 >>, ) { let this = this.as_pointer(); let value = value.const_cast(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() ,   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__new_77_const_int_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn insert_40 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_int__true_ , value: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); let value = value.const_cast(); { return { temporary!(__tmp_27: Value<(Value<std___cpp2rust_tree_iterator_int__true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_27,   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::insert_37 ( LvalueRef::bind(this.clone()) , __tmp_27.as_pointer() , LvalueRef ::bind ( (value ).clone() ) , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } pub fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__lower_bound_81_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_int_ > , ) { let this = this.const_cast();   { __cpp2rust_delete_24 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_28 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_28: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! (   { temporary!(__tmp_28 = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_eq_66 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_28.as_pointer() ) , ) }   ) } { 'for_body: {   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__insert_hint ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ,   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__new_77_int ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_tree_iterator_int__true_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).const_cast() ) , ) }   , ) }   ;
} std___cpp2rust_tree_iterator_int__true_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_int_>(offset_of_field!(std___cpp2rust_tree_node_int_, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left =   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ;
link = if left { field!(link , left).cloned() } else { field!(link , right).cloned() } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if  { (parent ).clone() } == { field!(field!(this , header_).cloned() , left).cloned()  }  { return parent ;
} previous =   { __cpp2rust_tree_previous_59 ( (parent ).clone() , ) }   ;
} return if   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( previous , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_int_ > , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); let mut left : bool = (  { (parent ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( (parent ).clone() , ) }   ).const_cast() ) , ) }   ) ;
;
;
  { __cpp2rust_tree_insert_63 ( field!(this , header_).cloned() , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_int__true_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_int_ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_int__true_ =   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( (position ).clone() )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_int__true_ , mut node : Ptr< std___cpp2rust_tree_node_int_ > , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); { return { temporary!(__tmp_29: Value<(Value<std___cpp2rust_tree_iterator_int__true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_29,   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_29.as_pointer() , node , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(this , header_).cloned() , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(field!(this , header_).cloned() , left) .write( field!(this , header_).cloned() ) ;
field!(field!(this , header_).cloned() , right) .write( field!(this , header_).cloned() ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) {   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this.clone()) , field!(link , right).cloned() , ) }   ;
let mut left : Ptr< std___cpp2rust_tree_link > = field!(link , left).cloned() ;
;
;
  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_int_>(offset_of_field!(std___cpp2rust_tree_node_int_, __base))) , ) }   ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__new_77_const_int_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_int_>(offset_of_field!(std___cpp2rust_tree_node_int_, __base))) , value) ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( field!(from , red).read() ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs =   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy ( LvalueRef::bind(this.clone()) , field!(from , right).cloned() , (link ).clone() , ) }   ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = field!(from , left).cloned() ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if   field!(other, size_).read() == 0_usize   { ;
return ;
;
} let __rhs =   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy ( LvalueRef::bind(this.clone()) , field!(field!(other, header_).cloned() , parent).cloned() , field!(this , header_).cloned() , ) }   ;
field!(field!(this , header_).cloned() , parent) .write( __rhs ) ;
field!(field!(this , header_).cloned() , left) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , left) .write( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ) ;
} field!(field!(this , header_).cloned() , right) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , right) .write( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ) ;
} field!(this , size_) .write( field!(other, size_).read() ) ;
} pub fn insert_43_const_int_ptr_0 ( this: LvalueRef<Self> , mut first : Ptr< i32 > , mut last : Ptr< i32 > , ) { let this = this.as_pointer(); 'loop_: while  { (first ).clone() } != { (last ).clone() }  { {   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::insert_40 ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   , LvalueRef ::bind ( (first ).clone() ) , ) }   ;
} first . prefix_inc () ;
} } fn __new_77_const_int_ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_node_int_ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_13 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_int ( this: LvalueRef<Const<Self>> , args: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_tree_node_int_ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_16 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __lower_bound_81_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! (   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( (link ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer();   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
field!(this , header_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , compare_) .write( field!(other, compare_).read() ) ;
  { __cpp2rust_copy_allocator_38 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_31 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_34 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else {   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} field!(this , compare_) .write( field!(other, compare_).read() ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_int__std_basic_string_char___value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_int_,
}
impl std_map_int__std_basic_string_char___value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ , }
impl std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_11(this: Ptr<Self>, __a0: ParameterObject<CxxInitializerList<(Value<i32>, Value<Vec<i8>>)> >, ) { let __a0 = __a0.as_pointer(); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::constructor_7(field_ptr!(this, __base), ParameterObject::bind(__a0) ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub fn emplace_8_int_const_char__ref_arr2arr_0 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_>, Value<bool>) > , key: RvalueRef<i32 >, value : Ptr< i8 > , ) { let this = this.as_pointer(); let key = key.as_pointer();   { std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____::__try_emplace_18_int_const_char__ref_arr2arr ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , (value ).clone() , ) }   ;
return ;
;
} pub fn insert_or_assign_13_const_char__ref_arr2arr ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_>, Value<bool>) > , key: RvalueRef<i32 >, value : Ptr< i8 > , ) { let this = this.as_pointer(); let key = key.as_pointer(); let position : Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::find_56 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }   )) ;
;
;
if { temporary!(__tmp_30: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! (   { temporary!(__tmp_30 = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::end_21 ( LvalueRef::bind(field_ptr!(this , __base) ) , ) }   ))); operator_eq_47 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_30.as_pointer() ) , ) }   ) } { match ({ (value ).clone() }, (  * ( { std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: operator_arrow ( LvalueRef::bind(position .as_pointer() ) , ) } ) .upgrade().deref()   ).1 .as_pointer() ,) { (mut __tmp_31, __tmp_32,) => { {let __s = (__tmp_31 ).to_c_bytes(); __tmp_32.with_mut(|__v: &mut Vec<i8>| __v.replace_chars(0, usize::MAX, &__s));} } } ;
__return .write ( (Rc::new(RefCell::new( { ( *position.borrow()  ).clone() } )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} ( { std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____::emplace_8_int_const_char__ref_arr2arr_0 ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , (value ).clone() , ) } ) ;
return ;
;
} pub fn try_emplace_15_const_char__ref_arr2arr ( this: LvalueRef<Self> , mut _a0 : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ , key: RvalueRef<i32 >, args : Ptr< i8 > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { let this = this.as_pointer(); let key = key.as_pointer(); return { temporary!(__tmp_33: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_33,   { std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____::__try_emplace_18_int_const_char__ref_arr2arr ( LvalueRef::bind(this.clone()) , __tmp_33.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , (args ).clone() , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} pub fn insert_or_assign_17_const_char__ref_arr2arr ( this: LvalueRef<Self> , mut _a0 : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ , key: RvalueRef<i32 >, value : Ptr< i8 > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { let this = this.as_pointer(); let key = key.as_pointer(); return { temporary!(__tmp_34: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_34,   { std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____::insert_or_assign_13_const_char__ref_arr2arr ( LvalueRef::bind(this.clone()) , __tmp_34.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , (value ).clone() , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} fn __try_emplace_18_int_const_char__ref_arr2arr ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_>, Value<bool>) > , key: RvalueRef<i32 >, args : Ptr< i8 > , ) { let this = this.as_pointer(); let key = key.as_pointer(); let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::lower_bound_60 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_35: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new(   { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() ,   { temporary!(__tmp_35 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__new_77_struct_std___cpp2rust_mapped_int_const_char__ref_arr2arr ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_35.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , (args ).clone() , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) } ) ;
return ;
;
} }
pub fn erase_if_67(
    container: LvalueRef<std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____ >,
    predicate: FnPtr<Generic>,
) -> usize {
    let container = container.as_pointer();
    let predicate: Value<FnPtr<Generic>> = Rc::new(RefCell::new(predicate));
    return {
        __cpp2rust_erase_nodes_if_46(
            LvalueRef::bind((container).clone()),
            LvalueRef::bind(predicate.as_pointer()),
        )
    };
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_queue_int__std_deque_int__std_allocator_int___ {
    #[offset(0)]
    #[byte_size(40)]
    c: std_deque_int__std_allocator_int__,
}
impl std_queue_int__std_deque_int__std_allocator_int___ {
    pub fn constructor_1(this: Ptr<Self>) {
        std_deque_int__std_allocator_int__::constructor_1(field_ptr!(this, c));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, c)));
            }
        });
    }
    pub fn push_16(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        {
            std_deque_int__std_allocator_int__::push_back_46(
                LvalueRef::bind(field_ptr!(this, c)),
                RvalueRef::bind((value).clone()),
            )
        };
    }
    pub fn __container(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_deque_int__std_allocator_int__>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, c));
    }
    pub fn constructor_10(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_queue_int__std_deque_int__std_allocator_int___>>,
    ) {
        let _a0 = _a0.const_cast();
        std_deque_int__std_allocator_int__::constructor_7(
            field_ptr!(this, c),
            LvalueRef::bind(field_ptr!(_a0, c)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, c)));
            }
        });
    }
    pub fn constructor_11(
        this: Ptr<Self>,
        _a0: RvalueRef<std_queue_int__std_deque_int__std_allocator_int___>,
    ) {
        let _a0 = _a0.as_pointer();
        std_deque_int__std_allocator_int__::constructor_9(
            field_ptr!(this, c),
            RvalueRef::bind(field_ptr!(_a0, c)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, c)));
            }
        });
    }
}
pub fn operator_eq_68(
    a: LvalueRef<Const<std_queue_int__std_deque_int__std_allocator_int___>>,
    b: LvalueRef<Const<std_queue_int__std_deque_int__std_allocator_int___>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        operator_eq_52(
            LvalueRef::bind(
                ({
                    std_queue_int__std_deque_int__std_allocator_int___::__container(
                        LvalueRef::bind((a).clone()),
                    )
                })
                .const_cast(),
            ),
            LvalueRef::bind(
                ({
                    std_queue_int__std_deque_int__std_allocator_int___::__container(
                        LvalueRef::bind((b).clone()),
                    )
                })
                .const_cast(),
            ),
        )
    };
}
pub fn operator_cmp_69(
    a: LvalueRef<Const<std_queue_int__std_deque_int__std_allocator_int___>>,
    b: LvalueRef<Const<std_queue_int__std_deque_int__std_allocator_int___>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        operator_cmp_53(
            LvalueRef::bind(
                ({
                    std_queue_int__std_deque_int__std_allocator_int___::__container(
                        LvalueRef::bind((a).clone()),
                    )
                })
                .const_cast(),
            ),
            LvalueRef::bind(
                ({
                    std_queue_int__std_deque_int__std_allocator_int___::__container(
                        LvalueRef::bind((b).clone()),
                    )
                })
                .const_cast(),
            ),
        )
    };
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_set_int__std_less_int___std_allocator_int__ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ , }
impl std_set_int__std_less_int___std_allocator_int__ {
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_set_int__std_less_int___std_allocator_int__>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::swap ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( field_ptr!(other , __base) ) , )
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_set_int__std_less_int___std_allocator_int__>>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std_set_int__std_less_int___std_allocator_int__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn constructor_11(this: Ptr<Self>, __a0: ParameterObject<CxxInitializerList<i32>>) {
        let __a0 = __a0.as_pointer();
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::constructor_7(field_ptr!(this, __base), ParameterObject::bind(__a0) ) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_stack_int__std_deque_int__std_allocator_int___ {
    #[offset(0)]
    #[byte_size(40)]
    c: std_deque_int__std_allocator_int__,
}
impl std_stack_int__std_deque_int__std_allocator_int___ {
    pub fn constructor_1(this: Ptr<Self>) {
        std_deque_int__std_allocator_int__::constructor_1(field_ptr!(this, c));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, c)));
            }
        });
    }
    pub fn push_14(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        {
            std_deque_int__std_allocator_int__::push_back_46(
                LvalueRef::bind(field_ptr!(this, c)),
                RvalueRef::bind((value).clone()),
            )
        };
    }
    pub fn __container(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_deque_int__std_allocator_int__>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, c));
    }
    pub fn constructor_10(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_stack_int__std_deque_int__std_allocator_int___>>,
    ) {
        let _a0 = _a0.const_cast();
        std_deque_int__std_allocator_int__::constructor_7(
            field_ptr!(this, c),
            LvalueRef::bind(field_ptr!(_a0, c)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, c)));
            }
        });
    }
    pub fn constructor_11(
        this: Ptr<Self>,
        _a0: RvalueRef<std_stack_int__std_deque_int__std_allocator_int___>,
    ) {
        let _a0 = _a0.as_pointer();
        std_deque_int__std_allocator_int__::constructor_9(
            field_ptr!(this, c),
            RvalueRef::bind(field_ptr!(_a0, c)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, c)));
            }
        });
    }
}
pub fn operator_cmp_70(
    a: LvalueRef<Const<std_stack_int__std_deque_int__std_allocator_int___>>,
    b: LvalueRef<Const<std_stack_int__std_deque_int__std_allocator_int___>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        operator_cmp_53(
            LvalueRef::bind(
                ({
                    std_stack_int__std_deque_int__std_allocator_int___::__container(
                        LvalueRef::bind((a).clone()),
                    )
                })
                .const_cast(),
            ),
            LvalueRef::bind(
                ({
                    std_stack_int__std_deque_int__std_allocator_int___::__container(
                        LvalueRef::bind((b).clone()),
                    )
                })
                .const_cast(),
            ),
        )
    };
}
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
impl std___cpp2rust_hash_node_std_pair_const_int__int__ {
    pub fn constructor_1_1(this: Ptr<Self>, args: RvalueRef<(Value<i32>, Value<i32>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        move_keyed_pair(field_ptr!(this, value), ((args).clone()).bind_rvalue());
    }
}
impl std___cpp2rust_hash_node_std_pair_const_int__int__ {
    pub fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<(Value<i32>, Value<i32>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        Constructor::construct(
            field_ptr!(this, value),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_hash_node_std_pair_const_int__int__ {
    pub fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<(Value<i64>, Value<i64>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        Constructor::construct(field_ptr!(this, value), (((args).clone()).bind_rvalue(),));
    }
}
impl std___cpp2rust_hash_node_std_pair_const_int__int__ {
    pub fn constructor_1_5(this: Ptr<Self>, args_0: RvalueRef<i32>, args_1: RvalueRef<i32>) {
        let args_0 = args_0.as_pointer();
        let args_1 = args_1.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        field!(this, value).write((
            Rc::new(RefCell::new(args_0.read())),
            Rc::new(RefCell::new(args_1.read())),
        ));
    }
}
impl std___cpp2rust_hash_node_std_pair_const_int__int__ {
    pub fn constructor_2_4(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<i32>,
        args: RvalueRef<i32>,
    ) {
        let key = key.as_pointer();
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write(key.read());
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(args.read());
        };
    }
}
impl std___cpp2rust_hash_node_std_pair_const_int__int__ {
    pub fn constructor_2_6(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped, key: RvalueRef<i32>) {
        let key = key.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write(key.read());
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(0_i32);
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_hash_node_std_pair_const_int__int__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_link,
    #[offset(8)]
    pub code: usize,
    #[offset(16)]
    #[byte_size(8)]
    pub value: (Value<i32>, Value<i32>),
}
pub fn __cpp2rust_next_bucket_count_71(mut n: usize) -> usize {
    if n < 14_usize {
        return ({
            let __idx0 = (n) as usize;
            small_72.with(|rc| rc.borrow()[__idx0])
        }) as usize;
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div(::std::mem::size_of::<u32>() as usize);
    let mut first: usize = 0_usize;
    'loop_: while count > 0_usize {
        let mut half: usize = (count).wrapping_div(2_usize);
        if (({
            let __idx0 = ((first).wrapping_add(half)) as usize;
            primes_73.with(|rc| rc.borrow()[__idx0])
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
            primes_73.with(|rc| rc.borrow()[__idx0])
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
pub struct std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_hash_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<i32>)> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (field!(this, __link_).cloned()).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(
                    offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<i32>, Value<i32>)> {
        let this = this.const_cast();
        return field_ptr!(
            (field!(this, __link_).cloned()).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(
                    offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base),
                )
            }),
            value
        );
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_> {
        let this = this.as_pointer();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ =
            (*this.upgrade().deref()).clone();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<(Value<i32>, Value<i32>)>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
                __link_: Ptr::<std___cpp2rust_hash_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>>,
    ) {
        let other = other.const_cast();
        field!(this, __link_).write(field!(other, __link_).cloned());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ {}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<i32>)>>;
    type IteratorCategory = ForwardIteratorTag;
}
pub fn operator_eq_74(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>>,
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
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_int__int___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_,
    #[offset(8)]
    pub __bucket_: usize,
    #[offset(16)]
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_std_pair_const_int__int___false_ {}
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_pair_const_int__int___false_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<(Value<i32>, Value<i32>)>;
    type IteratorCategory = ForwardIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_int__int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_iterator_std_pair_const_int__int___true_,
    #[offset(8)]
    pub __bucket_: usize,
    #[offset(16)]
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_std_pair_const_int__int___true_ {}
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_pair_const_int__int___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<i32>)>>;
    type IteratorCategory = ForwardIteratorTag;
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_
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
    hash_: std_hash_int_,
    #[offset(49)]
    #[byte_size(1)]
    equal_: std_equal_to_int_,
    #[offset(50)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<i32>, Value<i32>)>,
}
impl std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_ { pub  fn constructor_1(this: Ptr<Self>, mut buckets: usize , hash: LvalueRef<Const<std_hash_int_ >>, equal: LvalueRef<Const<std_equal_to_int_ >>, allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)> >>, ) { let hash = hash.const_cast(); let equal = equal.const_cast(); let allocator = allocator.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(hash.read() ); field!(this, equal_).write(equal.read() ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } });   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__reset ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__reset ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) }   , ) }   ;
} pub  fn constructor_13(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() );   { __cpp2rust_copied_27 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } });   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_15(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_ >, ) { let other = other.as_pointer(); field!(this, head_).write(field!(other, head_).cloned() ); field!(this, buckets_).write(field!(other, buckets_).cloned() ); field!(this, bucket_count_).write(field!(other, bucket_count_).read() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, max_load_factor_).write(field!(other, max_load_factor_).read() ); field!(this, next_resize_).write(field!(other, next_resize_).read() ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} pub fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), field!(field!(this , head_).cloned() , next).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return field!(this , size_).read() ;
} pub fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer();   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__reset ( LvalueRef::bind(this.clone()) , field!(this , bucket_count_).read() , ) }   ;
} pub fn insert_42 ( this: LvalueRef<Self> , value: RvalueRef<(Value<i32>, Value<i32>) >, ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let value = value.as_pointer(); { return   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__insert_node ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__new_83_struct_std_pair_const_int__int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , ) }   , ) }   ;
} panic!("ub: non-void function does not return a value") } pub fn insert_45 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ , value: RvalueRef<(Value<i32>, Value<i32>) >, ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let value = value.as_pointer(); { return   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__insert_hint ( LvalueRef::bind(this.clone()) , hint ,   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__new_83_struct_std_pair_const_int__int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , ) }   , ) }   ;
} panic!("ub: non-void function does not return a value") } pub fn extract_54 ( this: LvalueRef<Self> , __return: Ptr< std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ > , mut position : std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ , ) { let this = this.as_pointer(); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_2(__return.clone(),   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__detach ( LvalueRef::bind(this.clone()) , (position . __link_ ).clone() , ) }   , LvalueRef::bind(field_ptr!(this , allocator_) )) ;
return ;
;
} pub fn insert_57 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ , node: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let node = node.as_pointer(); { return if   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::empty ( LvalueRef::bind((node ).clone()) , ) }   {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::end_24 ( LvalueRef::bind(this.clone()) , ) }   } else {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__insert_hint ( LvalueRef::bind(this.clone()) , hint ,   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::__release ( LvalueRef::bind((node ).clone()) , ) }   , ) }   } ;
} panic!("ub: non-void function does not return a value") } pub fn rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut needed : usize =   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__buckets_for ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( 1_usize ) , ) }   ;
;
;
count =   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__next_bucket_count ( LvalueRef::bind(this.clone()) , if   count < needed   { needed } else { count } , ) }   ;
if   count != field!(this , bucket_count_).read()   {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__rehash ( LvalueRef::bind(this.clone()) , count , ) }   ;
} } pub fn reserve ( this: LvalueRef<Self> , mut size : usize , ) { let this = this.as_pointer();   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::rehash ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__buckets_for ( LvalueRef::bind(this.clone()) , size , ) }   , ) }   ;
} pub fn __detach ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > { let this = this.as_pointer(); let mut bucket : usize =   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }   ;
;
;
let mut previous : Ptr< std___cpp2rust_hash_link > =   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ;
;
;
'loop_: while  { field!(previous , next).cloned()  } != { (link ).clone() }  { previous = field!(previous , next).cloned() ;
} let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
let mut next_bucket : usize = if ! ( ( next ).is_null() ) {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__bucket ( LvalueRef::bind(this.clone()) , (next ).clone() , ) }   } else { bucket } ;
;
;
if   next_bucket != bucket   { elem!(field!(this , buckets_).cloned() , next_bucket ) .write( (previous ).clone() ) ;
} if (  { (previous ).clone() } == {   elem!(field!(this , buckets_).cloned() , bucket ) .read()    }  ) && (   ( ( next ).is_null() ) || (   next_bucket != bucket   )   ) { elem!(field!(this , buckets_).cloned() , bucket ) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} field!(previous , next) .write( (next ).clone() ) ;
field!(link , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_dec (); }) ;
return (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > , ) { let this = this.const_cast();   { __cpp2rust_delete_21 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_30 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} else { { let position : Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::begin_21 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_36: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! (   { temporary!(__tmp_36 = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::end_24 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_eq_74 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_36.as_pointer() ) , ) }   ) } { 'for_body: {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__insert_node ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__new_83_struct_std_pair_const_int__int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , ) }   , ) }   ;
} std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} } fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) , code).read() ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize =   { __cpp2rust_next_bucket_count_71 ( n , ) }   ;
;
;
if   n != 0_usize   { field!(this , next_resize_) .write(   (   ( count as f64 ) * ( field!(this , max_load_factor_).read() as f64 )   ) as usize   ) ;
} return count ;
} fn __buckets_for ( this: LvalueRef<Const<Self>> , mut size : usize , ) -> usize { let this = this.const_cast(); let mut count : f64 =   ( size as f64 ) / ( field!(this , max_load_factor_).read() as f64 )   ;
;
;
let mut buckets : usize =   count as usize   ;
;
;
return if   ( buckets as f64 ) < count   { ( buckets ) . wrapping_add ( 1_usize ) } else { buckets } ;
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
} ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__rehash ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) }   , ) } ) ;
} else { field!(this , next_resize_) .write(   (   ( field!(this , bucket_count_).read() as f64 ) * ( field!(this , max_load_factor_).read() as f64 )   ) as usize   ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > , mut code : usize , mut hint : Ptr< std___cpp2rust_hash_link > , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); { let mut after : bool = ( ! ( true ) ) && (   field!(this , size_).read() <= 20_usize   ) ;
;
;
let key : Ptr< i32 > = (  { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ;
;
;
'loop_: while ( ! ( ( hint ).is_null() ) ) && ( ! (   { std_equal_to_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__key ( (hint ).clone() , ) }   ).const_cast() ) , ) }   ) ) { hint = if after { field!(hint , next).cloned() } else { Ptr::<std___cpp2rust_hash_link>::null() } ;
} ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__grow ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
field!(node , code) .write( code ) ;
let mut bucket : usize = ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
;
;
let mut previous : Ptr< std___cpp2rust_hash_link > = if ! ( ( hint ).is_null() ) { (hint ).clone() } else {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__before ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , code , ) }   } ;
;
;
if ( previous ).is_null() {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , bucket , ) }   ;
} else { if ( after ) && ( ( hint ).is_null() ) { previous = field!(previous , next).cloned() ;
} field!(field!(node , __base), next) .write( field!(previous , next).cloned() ) ;
field!(previous , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
if ( ! ( ( field!(field!(node , __base), next).cloned() ).is_null() ) ) && (  {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__bucket ( LvalueRef::bind(this.clone()) , field!(field!(node , __base), next).cloned() , ) }    } != { bucket  }  ) { let __rhs = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
elem!(field!(this , buckets_).cloned() ,   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__bucket ( LvalueRef::bind(this.clone()) , field!(field!(node , __base), next).cloned() , ) }   ) .write( __rhs ) ;
} } } field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __before ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
;
;
let mut previous : Ptr< std___cpp2rust_hash_link > =   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ;
;
;
if ( previous ).is_null() { return Ptr::<std___cpp2rust_hash_link>::null() ;
} 'loop_: while ( ! ( ( field!(previous , next).cloned() ).is_null() ) ) && (  {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__bucket ( LvalueRef::bind(this.clone()) , field!(previous , next).cloned() , ) }    } == { bucket  }  ) { if (  { field!((field!(previous , next).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) , code).read()  } == { code  }  ) && (   { std_equal_to_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__key ( field!(previous , next).cloned() , ) }   ).const_cast() ) , ) }   ) { return previous ;
} previous = field!(previous , next).cloned() ;
} return Ptr::<std___cpp2rust_hash_link>::null() ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() ) { field!(link , next) .write( field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ) ;
field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( field!(field!(this , head_).cloned() , next).cloned() ) ;
field!(field!(this , head_).cloned() , next) .write( (link ).clone() ) ;
if ! ( ( field!(link , next).cloned() ).is_null() ) { let __rhs = (link ).clone() ;
elem!(field!(this , buckets_).cloned() ,   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__bucket ( LvalueRef::bind(this.clone()) , field!(link , next).cloned() , ) }   ) .write( __rhs ) ;
} elem!(field!(this , buckets_).cloned() , bucket ) .write( field!(this , head_).cloned() ) ;
} fn __insert_node ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let mut code : usize =   { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) ,  (  { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast().read()  , ) }   ;
;
;
{ return   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__attach ( LvalueRef::bind(this.clone()) , node , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }   ;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); { let mut code : usize =   { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) ,  (  { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast().read()  , ) }   ;
;
;
return   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__attach ( LvalueRef::bind(this.clone()) , node , code , (hint . __link_ ).clone() , ) }   ;
} panic!("ub: non-void function does not return a value") } fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
let mut bucket : usize =   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }   ;
;
;
if ( ! ( false ) ) && ( ! ( ( previous ).is_null() ) ) && (   previous_bucket == bucket   ) { field!(link , next) .write( field!(previous , next).cloned() ) ;
field!(previous , next) .write( (link ).clone() ) ;
if ( ! ( ( field!(link , next).cloned() ).is_null() ) ) && (  {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__bucket ( LvalueRef::bind(this.clone()) , field!(link , next).cloned() , ) }    } != { bucket  }  ) { let __rhs = (link ).clone() ;
elem!(field!(this , buckets_).cloned() ,   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__bucket ( LvalueRef::bind(this.clone()) , field!(link , next).cloned() , ) }   ) .write( __rhs ) ;
} } else {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) }   ;
} previous = (link ).clone() ;
previous_bucket = bucket ;
link = (next ).clone() ;
} } fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); if (   count != field!(this , bucket_count_).read()   ) || ( ( field!(this , buckets_).cloned() ).is_null() ) { field!(this , buckets_).cloned() .delete() ;
let __rhs = Ptr::alloc_array((0..( { checked_array_size_75 ( count , ) } ) ).map(|_| Ptr::<std___cpp2rust_hash_link>::null()).collect::<Box<[Ptr< std___cpp2rust_hash_link > ]>>()) ;
field!(this , buckets_) .write( __rhs ) ;
field!(this , bucket_count_) .write( count ) ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while   i < count   { 'for_body: { elem!(field!(this , buckets_).cloned() , i ) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} i . prefix_inc () ;
} } } fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
field!(this , size_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) , ) }   ;
link = (next ).clone() ;
} field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_ >>, ) { let this = this.as_pointer(); let other = other.const_cast();   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__reset ( LvalueRef::bind(this.clone()) , field!(other, bucket_count_).read() , ) }   ;
let mut last : Ptr< std___cpp2rust_hash_link > = field!(this , head_).cloned() ;
;
;
{ let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(other, head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > =   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__new_83_struct_std_pair_const_int__int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) , value) ) , ) }   ;
;
;
field!(node , code) .write( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) , code).read() ) ;
field!(last , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
let mut bucket : usize =   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__bucket ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { elem!(field!(this , buckets_).cloned() , bucket ) .write( (last ).clone() ) ;
} last = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} link = field!(link , next).cloned() ;
} } field!(this , size_) .write( field!(other, size_).read() ) ;
field!(this , max_load_factor_) .write( field!(other, max_load_factor_).read() ) ;
field!(this , next_resize_) .write( field!(other, next_resize_).read() ) ;
} pub fn insert_46_struct_std_pair_const_int__int__ref_0 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ , value: LvalueRef<(Value<i32>, Value<i32>) >, ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let value = value.as_pointer(); return   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__insert_hint ( LvalueRef::bind(this.clone()) , hint ,   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__new_83_struct_std_pair_const_int__int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) }   , ) }   ;
} fn __new_83_struct_std_pair_const_int__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<i32>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_4 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_83_struct_std_pair_const_int__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<(Value<i32>, Value<i32>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_5 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} }
impl Destructible for std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer();   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , buckets_).cloned() .delete() ;
field!(this , head_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , hash_) .write( field!(other, hash_).read() ) ;
field!(this , equal_) .write( field!(other, equal_).read() ) ;
  { __cpp2rust_copy_allocator_40 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_ >, ) -> LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_33 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_36 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} else {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_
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
    hash_: std_hash_int_,
    #[offset(49)]
    #[byte_size(1)]
    equal_: std_equal_to_int_,
    #[offset(50)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<i32>, Value<i32>)>,
}
impl std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ { pub  fn constructor_1(this: Ptr<Self>, mut buckets: usize , hash: LvalueRef<Const<std_hash_int_ >>, equal: LvalueRef<Const<std_equal_to_int_ >>, allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)> >>, ) { let hash = hash.const_cast(); let equal = equal.const_cast(); let allocator = allocator.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(hash.read() ); field!(this, equal_).write(equal.read() ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } });   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) }   , ) }   ;
} pub  fn constructor_13(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() );   { __cpp2rust_copied_27 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } });   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_15(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >, ) { let other = other.as_pointer(); field!(this, head_).write(field!(other, head_).cloned() ); field!(this, buckets_).write(field!(other, buckets_).cloned() ); field!(this, bucket_count_).write(field!(other, bucket_count_).read() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, max_load_factor_).write(field!(other, max_load_factor_).read() ); field!(this, next_resize_).write(field!(other, next_resize_).read() ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} pub fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), field!(field!(this , head_).cloned() , next).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer();   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , field!(this , bucket_count_).read() , ) }   ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > , ) { let this = this.const_cast();   { __cpp2rust_delete_21 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_30 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} else { { let position : Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::begin_21 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_37: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! (   { temporary!(__tmp_37 = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::end_24 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_eq_74 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_37.as_pointer() ) , ) }   ) } { 'for_body: { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __v.as_pointer() ,   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__new_83_struct_std_pair_const_int__int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , ) }   , ) }   ;
} ;
} std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} } fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) , code).read() ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize =   { __cpp2rust_next_bucket_count_71 ( n , ) }   ;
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
} ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__rehash ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) }   , ) } ) ;
} else { field!(this , next_resize_) .write(   (   ( field!(this , bucket_count_).read() as f64 ) * ( field!(this , max_load_factor_).read() as f64 )   ) as usize   ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > , mut code : usize , mut hint : Ptr< std___cpp2rust_hash_link > , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__grow ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
field!(node , code) .write( code ) ;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) , ) }   ;
} field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() ) { field!(link , next) .write( field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ) ;
field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( field!(field!(this , head_).cloned() , next).cloned() ) ;
field!(field!(this , head_).cloned() , next) .write( (link ).clone() ) ;
if ! ( ( field!(link , next).cloned() ).is_null() ) { let __rhs = (link ).clone() ;
elem!(field!(this , buckets_).cloned() ,   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__bucket ( LvalueRef::bind(this.clone()) , field!(link , next).cloned() , ) }   ) .write( __rhs ) ;
} elem!(field!(this , buckets_).cloned() , bucket ) .write( field!(this , head_).cloned() ) ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > , ) { let this = this.as_pointer(); let mut code : usize =   { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) ,  (  { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast().read()  , ) }   ;
;
;
{ { let mut found : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > =   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__find_97_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , code , ) }   ;
;
;
if ! ( found ).is_null() {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), (found ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(this.clone()) , (node ).clone() , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_38: Value<(Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_38,   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_38.as_pointer() , node , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
let mut bucket : usize =   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }   ;
;
;
{   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) }   ;
} previous = (link ).clone() ;
previous_bucket = bucket ;
link = (next ).clone() ;
} } fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); if (   count != field!(this , bucket_count_).read()   ) || ( ( field!(this , buckets_).cloned() ).is_null() ) { field!(this , buckets_).cloned() .delete() ;
let __rhs = Ptr::alloc_array((0..( { checked_array_size_75 ( count , ) } ) ).map(|_| Ptr::<std___cpp2rust_hash_link>::null()).collect::<Box<[Ptr< std___cpp2rust_hash_link > ]>>()) ;
field!(this , buckets_) .write( __rhs ) ;
field!(this , bucket_count_) .write( count ) ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while   i < count   { 'for_body: { elem!(field!(this , buckets_).cloned() , i ) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} i . prefix_inc () ;
} } } fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
field!(this , size_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) , ) }   ;
link = (next ).clone() ;
} field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast();   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , field!(other, bucket_count_).read() , ) }   ;
let mut last : Ptr< std___cpp2rust_hash_link > = field!(this , head_).cloned() ;
;
;
{ let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(other, head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > =   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__new_83_struct_std_pair_const_int__int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) , value) ) , ) }   ;
;
;
field!(node , code) .write( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) , code).read() ) ;
field!(last , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
let mut bucket : usize =   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__bucket ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { elem!(field!(this , buckets_).cloned() , bucket ) .write( (last ).clone() ) ;
} last = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} link = field!(link , next).cloned() ;
} } field!(this , size_) .write( field!(other, size_).read() ) ;
field!(this , max_load_factor_) .write( field!(other, max_load_factor_).read() ) ;
field!(this , next_resize_) .write( field!(other, next_resize_).read() ) ;
} pub fn insert_46_struct_std_pair_long__long__0 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ , value: RvalueRef<(Value<i64>, Value<i64>) >, ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let value = value.as_pointer(); return   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__insert_hint ( LvalueRef::bind(this.clone()) , hint ,   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__new_83_struct_std_pair_long__long_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , ) }   , ) }   ;
} fn __new_83_struct_std_pair_long__long_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i64>, Value<i64>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_6 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_83_struct_std___cpp2rust_mapped_int_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, args_2: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); let args_2 = args_2.as_pointer(); return   { __cpp2rust_new_node_7 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , RvalueRef ::bind ( (args_2 ).clone() ) , ) }   ;
} fn __new_83_int_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<i32 >, args_1: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return   { __cpp2rust_new_node_8 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) }   ;
} fn __new_83_struct_std___cpp2rust_mapped_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return   { __cpp2rust_new_node_9 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) }   ;
} fn __new_83_struct_std_pair_const_int__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<(Value<i32>, Value<i32>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_5 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_83_struct_std_pair_const_int__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<i32>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_4 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __find_97_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { return Ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (  {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }    } == { bucket  }  ) { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) ;
;
;
if (  { field!(node , code).read()  } == { code  }  ) && (   { std_equal_to_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ) { return node ;
} link = field!(link , next).cloned() ;
} return Ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>::null() ;
} }
impl Destructible for std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer();   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , buckets_).cloned() .delete() ;
field!(this , head_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , hash_) .write( field!(other, hash_).read() ) ;
field!(this , equal_) .write( field!(other, equal_).read() ) ;
  { __cpp2rust_copy_allocator_40 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_33 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_36 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} else {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
thread_local!(
    static small_72: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ])));
);
thread_local!(
    static primes_73: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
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
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ , }
impl std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ { pub  fn constructor_1(this: Ptr<Self>, ) { { temporary!(__tmp_39: Value<std_hash_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_40: Value<std_equal_to_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_41: Value<CxxAllocator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::constructor_1(field_ptr!(this, __base), 0_usize , LvalueRef::bind(temporary!(__tmp_39 = Rc::new(RefCell::new(<std_hash_int_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_40 = Rc::new(RefCell::new(<std_equal_to_int_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_41 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) } ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<i32 >, ) -> LvalueRef<i32 > { let this = this.as_pointer(); let key = key.as_pointer(); let mut code : usize =   { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(field_ptr!(this , __base) , hash_) ) ,  key.read()  , ) }   ;
;
;
let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > =   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__find_97_int ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , code , ) }   ;
;
;
if ( node ).is_null() { { temporary!(__tmp_42: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));node =   { temporary!(__tmp_42 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__new_83_struct_std___cpp2rust_mapped_int ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_42.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) }   } ;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (node ).clone() , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }   ;
} return LvalueRef ::bind ( ((*node .upgrade().deref()) . value ).1 .as_pointer() ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::constructor_13(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::constructor_15(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub fn try_emplace_9_int ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>, Value<bool>) > , key: RvalueRef<i32 >, args: RvalueRef<i32 >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let args = args.as_pointer(); let mut code : usize =   { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(field_ptr!(this , __base) , hash_) ) ,  key.read()  , ) }   ;
;
;
{ let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > =   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__find_97_int ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , code , ) }   ;
;
;
if ! ( node ).is_null() { __return .write ( (Rc::new(RefCell::new( { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} } __return .write ( { temporary!(__tmp_43: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new(   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) ,   { temporary!(__tmp_43 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__new_83_struct_std___cpp2rust_mapped_int_int ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_43.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (args ).clone() ) , ) }   , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }    )), Rc::new(RefCell::new( true  ))) } ) ;
return ;
;
} pub fn insert_or_assign_10_int ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>, Value<bool>) > , key: RvalueRef<i32 >, value: RvalueRef<i32 >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let value = value.as_pointer(); let mut code : usize =   { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(field_ptr!(this , __base) , hash_) ) ,  key.read()  , ) }   ;
;
;
{ let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > =   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__find_97_int ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , code , ) }   ;
;
;
if ! ( node ).is_null() { (*((*node .upgrade().deref()) . value ).1.borrow_mut()) =  value.read()  ;
__return .write ( (Rc::new(RefCell::new( { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) ,   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__new_83_int_int ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (value ).clone() ) , ) }   , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} pub fn try_emplace_12_int ( this: LvalueRef<Self> , mut _a0 : std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ , key: RvalueRef<i32 >, args: RvalueRef<i32 >, ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let key = key.as_pointer(); let args = args.as_pointer(); return { temporary!(__tmp_44: Value<(Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_44,   { std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___::try_emplace_9_int ( LvalueRef::bind(this.clone()) , __tmp_44.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} pub fn insert_or_assign_14_int ( this: LvalueRef<Self> , mut _a0 : std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ , key: RvalueRef<i32 >, value: RvalueRef<i32 >, ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let key = key.as_pointer(); let value = value.as_pointer(); return { temporary!(__tmp_45: Value<(Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_45,   { std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___::insert_or_assign_10_int ( LvalueRef::bind(this.clone()) , __tmp_45.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (value ).clone() ) , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_unordered_multimap_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_ , }
impl std_unordered_multimap_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ { pub  fn constructor_1(this: Ptr<Self>, ) { { temporary!(__tmp_46: Value<std_hash_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_47: Value<std_equal_to_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_48: Value<CxxAllocator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::constructor_1(field_ptr!(this, __base), 0_usize , LvalueRef::bind(temporary!(__tmp_46 = Rc::new(RefCell::new(<std_hash_int_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_47 = Rc::new(RefCell::new(<std_equal_to_int_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_48 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) } ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_unordered_multimap_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::constructor_13(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_unordered_multimap_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::constructor_15(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct H {}
impl H {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut v: i32) -> usize {
        let this = this.const_cast();
        return (v / 2) as usize;
    }
}
thread_local!(
    pub static calls_76: Value<i32> = Rc::new(RefCell::new(0_i32));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Throws {}
impl Throws {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut a: i32, mut b: i32) -> bool {
        let this = this.const_cast();
        if (*(*calls_76.with(Value::clone).borrow_mut()).prefix_inc()) > 5 {
            ::libcc2rs::throw(Ptr::alloc(1), "int", [("i", |__p| Box::new(__p))]);
        }
        return a < b;
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(m,  std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____  , |m| { temporary!(__tmp_50: Value<Box<[ (Value<i32>, Value<Vec<i8>>) ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));temporary!(__tmp_49: Value<CxxInitializerList<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____::constructor_11(m.clone(), ParameterObject::bind(temporary!(__tmp_49 = Rc::new(RefCell::new(CxxInitializerList::new( temporary!(__tmp_50 = Rc::new(RefCell::new(Box::<[_]>::from( [ (Rc::new(RefCell::new( 1  )), Rc::new(RefCell::new( {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"a" ) ).to_c_bytes(); __bytes.push(0); __bytes}  ))) , (Rc::new(RefCell::new( 2  )), Rc::new(RefCell::new( {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"b" ) ).to_c_bytes(); __bytes.push(0); __bytes}  ))) , (Rc::new(RefCell::new( 3  )), Rc::new(RefCell::new( {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"c" ) ).to_c_bytes(); __bytes.push(0); __bytes}  ))) , ] ) ))).decay()  , 3) )))) )  });
    object!(n,  std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____  , |n| { temporary!(__tmp_51: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_51 = Rc::new(RefCell::new(2 ))); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::extract_51 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , n.clone() , LvalueRef ::bind ( __tmp_51.as_pointer() ) , ) }    });
    (  { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____::key_10_struct_std_pair_const_int__class_std_basic_string_char___ ( LvalueRef::bind(n .as_pointer() ) , ) }   ).as_pointer() .write( 5 ) ;
    let it : Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ > = Rc::new(RefCell::new({ temporary!(__tmp_52: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::insert_53 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_52 = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::begin_18 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , RvalueRef ::bind ( n .as_pointer() ) , ) }   } )) ;
    {
        match (
            match (
                match (
                    {
                        let mut __tmp_56 = {
                            *(  * ( { std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: operator_arrow ( LvalueRef::bind(it .as_pointer() ) , ) } ) .upgrade().deref()   ).0.borrow()
                        };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_56));
                        libcc2rs::cout()
                    },
                    {
                        ( *(  * ( { std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: operator_arrow ( LvalueRef::bind(it .as_pointer() ) , ) } ) .upgrade().deref()   ).1.borrow()  ).clone()
                    },
                ) {
                    (__tmp_55, mut __tmp_57) => {
                        __tmp_55.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_57)));
                        (__tmp_55).clone()
                    }
                },
                {
                    ({
                        std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::size ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , )
                    }) as u64
                },
            ) {
                (__tmp_54, mut __tmp_58) => {
                    __tmp_54.with_mut(|__v: &mut Stream| __v.put(__tmp_58));
                    (__tmp_54).clone()
                }
            },
            {
                {
                    std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____::empty ( LvalueRef::bind(n .as_pointer() ) , )
                }
            },
        ) {
            (__tmp_53, mut __tmp_59) => {
                __tmp_53.with_mut(|__v: &mut Stream| __v.put(__tmp_59));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    {
        temporary!(__tmp_60: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_61: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        MoveAssignable::move_assign((it .as_pointer() ).bind_lvalue(), ((Rc::new(RefCell::new(  { let __object = m .as_pointer() ; temporary!(__tmp_60 = Rc::new(RefCell::new(5 ))); std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____::try_emplace_15_const_char__ref_arr2arr ( LvalueRef::bind(__object) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_61 = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::begin_18 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , RvalueRef ::bind ( __tmp_60.as_pointer() ) , Ptr::<i8 >::from_string_literal(b"x" ) , ) }   ))).as_pointer()).bind_rvalue()).as_pointer()
    };
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&string_bytes( &(*(  * ( { std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: operator_arrow ( LvalueRef::bind(it .as_pointer() ) , ) } ) .upgrade().deref()   ).1.borrow())  )));
    };
    {
        temporary!(__tmp_62: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_63: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        MoveAssignable::move_assign((it .as_pointer() ).bind_lvalue(), ((Rc::new(RefCell::new(  { let __object = m .as_pointer() ; temporary!(__tmp_62 = Rc::new(RefCell::new(5 ))); std_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____::insert_or_assign_17_const_char__ref_arr2arr ( LvalueRef::bind(__object) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_63 = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::end_21 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , RvalueRef ::bind ( __tmp_62.as_pointer() ) , Ptr::<i8 >::from_string_literal(b"y" ) , ) }   ))).as_pointer()).bind_rvalue()).as_pointer()
    };
    {
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&string_bytes( &(*(  * ( { std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: operator_arrow ( LvalueRef::bind(it .as_pointer() ) , ) } ) .upgrade().deref()   ).1.borrow())  )));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    object!(um, std_unordered_multimap_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___::constructor_1());
    {
        std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::reserve ( LvalueRef::bind(field_ptr!(um .as_pointer() , __base) ) , 3_usize , )
    };
    let i1: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_> = Rc::new(
        RefCell::new({
            temporary!(__tmp_64: Value<(Value<i32>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_64 = Rc::new(RefCell::new((
                        Rc::new(RefCell::new(0)),
                        Rc::new(RefCell::new(0))
                    )))
                );
                std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::insert_42 ( LvalueRef::bind(field_ptr!(um .as_pointer() , __base) ) , RvalueRef ::bind ( __tmp_64.as_pointer() ) , )
            }
        }),
    );
    let i2: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_> = Rc::new(
        RefCell::new({
            temporary!(__tmp_65: Value<(Value<i32>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = field_ptr!(um.as_pointer(), __base);
                temporary!(
                    __tmp_65 = Rc::new(RefCell::new((
                        Rc::new(RefCell::new(0)),
                        Rc::new(RefCell::new(2))
                    )))
                );
                std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::insert_45 ( LvalueRef::bind(__object) , { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(i1 .as_pointer() )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , RvalueRef ::bind ( __tmp_65.as_pointer() ) , )
            }
        }),
    );
    {
        temporary!(__tmp_67: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let mut __tmp_66 = {
                {
                    temporary!(
                        __tmp_67 = Rc::new(RefCell::new({
                            next_77({ (*i1.borrow()).clone() }, 1_isize)
                        }))
                    );
                    operator_eq_74(
                        LvalueRef::bind(i2.as_pointer()),
                        LvalueRef::bind(__tmp_67.as_pointer()),
                    )
                }
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_66));
        }
    };
    let p: Value<(Value<i32>, Value<i32>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(0)),
        Rc::new(RefCell::new(1)),
    )));
    MoveAssignable::move_assign((i2 .as_pointer() ).bind_lvalue(), ((Rc::new(RefCell::new(  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::insert_46_struct_std_pair_const_int__int__ref_0 ( LvalueRef::bind(field_ptr!(um .as_pointer() , __base) ) , { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(i1 .as_pointer() )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , LvalueRef ::bind ( p .as_pointer() ) , ) }   ))).as_pointer()).bind_rvalue()).as_pointer() ;
    {
        temporary!(__tmp_69: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let mut __tmp_68 = {
                {
                    temporary!(
                        __tmp_69 = Rc::new(RefCell::new({
                            next_77({ (*i1.borrow()).clone() }, 1_isize)
                        }))
                    );
                    operator_eq_74(
                        LvalueRef::bind(i2.as_pointer()),
                        LvalueRef::bind(__tmp_69.as_pointer()),
                    )
                }
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_68));
        }
    };
    object!(un,  std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  , |un| ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::extract_54 ( LvalueRef::bind(field_ptr!(um .as_pointer() , __base) ) , un.clone() , { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(i2 .as_pointer() )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ) } ) );
    MoveAssignable::move_assign((i2 .as_pointer() ).bind_lvalue(), ((Rc::new(RefCell::new(  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::insert_57 ( LvalueRef::bind(field_ptr!(um .as_pointer() , __base) ) , { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(i1 .as_pointer() )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , RvalueRef ::bind ( un .as_pointer() ) , ) }   ))).as_pointer()).bind_rvalue()).as_pointer() ;
    {
        match (
            {
                let mut __tmp_71 = {
                    *(  * ( { std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ :: operator_arrow ( LvalueRef::bind(i2 .as_pointer() ) , ) } ) .upgrade().deref()   ).1.borrow()
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_71));
                libcc2rs::cout()
            },
            {
                ({
                    std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____false_::size ( LvalueRef::bind(field_ptr!(um .as_pointer() , __base) ) , )
                }) as u64
            },
        ) {
            (__tmp_70, mut __tmp_72) => {
                __tmp_70.with_mut(|__v: &mut Stream| __v.put(__tmp_72));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    object!(uu, std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___::constructor_1());
    {
        temporary!(__tmp_73: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_74: Value<(Value<i64>, Value<i64>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __object = field_ptr!(uu.as_pointer(), __base);
            let _hint: std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ = {
                let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std___cpp2rust_hash_iterator_std_pair_const_int__int___true_::constructor_3_1(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_73 = Rc::new(RefCell::new({
                            std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::begin_21 ( LvalueRef::bind(field_ptr!(uu .as_pointer() , __base) ) , )
                        }))
                    )),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
            temporary!(
                __tmp_74 = Rc::new(RefCell::new((
                    Rc::new(RefCell::new(1_i64)),
                    Rc::new(RefCell::new(2_i64))
                )))
            );
            std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::insert_46_struct_std_pair_long__long__0 ( LvalueRef::bind(__object) , _hint , RvalueRef ::bind ( __tmp_74.as_pointer() ) , )
        }
    };
    {
        temporary!(__tmp_75: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_76: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_77: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __object = uu.as_pointer();
            temporary!(__tmp_75 = Rc::new(RefCell::new(4)));
            temporary!(__tmp_76 = Rc::new(RefCell::new(5)));
            std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___::try_emplace_12_int ( LvalueRef::bind(__object) , { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_77 = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::begin_21 ( LvalueRef::bind(field_ptr!(uu .as_pointer() , __base) ) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , RvalueRef ::bind ( __tmp_75.as_pointer() ) , RvalueRef ::bind ( __tmp_76.as_pointer() ) , )
        }
    };
    {
        temporary!(__tmp_78: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_79: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_80: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __object = uu.as_pointer();
            temporary!(__tmp_78 = Rc::new(RefCell::new(1)));
            temporary!(__tmp_79 = Rc::new(RefCell::new(7)));
            std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___::insert_or_assign_14_int ( LvalueRef::bind(__object) , { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_80 = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::begin_21 ( LvalueRef::bind(field_ptr!(uu .as_pointer() , __base) ) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , RvalueRef ::bind ( __tmp_78.as_pointer() ) , RvalueRef ::bind ( __tmp_79.as_pointer() ) , )
        }
    };
    {
        temporary!(__tmp_83: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_85: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                {
                    let mut __tmp_82 = {
                        (  { temporary!(__tmp_83 = Rc::new(RefCell::new(1 ))); std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ :: operator_index_4 ( LvalueRef::bind(uu .as_pointer() ) , RvalueRef ::bind ( __tmp_83.as_pointer() ) , ) }   ).as_pointer().read()
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_82));
                    libcc2rs::cout()
                },
                {
                    (  { temporary!(__tmp_85 = Rc::new(RefCell::new(4 ))); std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ :: operator_index_4 ( LvalueRef::bind(uu .as_pointer() ) , RvalueRef ::bind ( __tmp_85.as_pointer() ) , ) }   ).as_pointer().read()
                },
            ) {
                (__tmp_81, mut __tmp_84) => {
                    __tmp_81.with_mut(|__v: &mut Stream| __v.put(__tmp_84));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    object!(l, std_list_int__std_allocator_int__, |l| {
        temporary!(__tmp_87: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..8).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_86: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_88: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_list_int__std_allocator_int__::constructor_6(
            l.clone(),
            ParameterObject::bind(temporary!(
                __tmp_86 = Rc::new(RefCell::new(CxxInitializerList::new(
                    temporary!(
                        __tmp_87 =
                            Rc::new(RefCell::new(Box::<[_]>::from([5, 6, 7, 1, 2, 3, 9, 8,])))
                    )
                    .decay(),
                    8
                )))
            )),
            LvalueRef::bind(temporary!(
                __tmp_88 = Rc::new(RefCell::new(CxxAllocator::zero_init()))
            )),
        )
    });
    match ::libcc2rs::catch::<()>(&["i"], || {
        {
            std_list_int__std_allocator_int__::sort_73_struct_Throws(
                LvalueRef::bind(l.as_pointer()),
                <Throws>::default(),
            )
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"thrown ")))
                    });
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    {
        {
            let mut __tmp_89 = {
                ({ std_list_int__std_allocator_int__::size(LvalueRef::bind(l.as_pointer())) })
                    as u64
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_89));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    object!(
        s1,
        std_stack_int__std_deque_int__std_allocator_int___::constructor_1()
    );
    object!(
        s2,
        std_stack_int__std_deque_int__std_allocator_int___::constructor_1()
    );
    {
        temporary!(__tmp_90: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_90 = Rc::new(RefCell::new(1)));
            std_stack_int__std_deque_int__std_allocator_int___::push_14(
                LvalueRef::bind(s1.as_pointer()),
                RvalueRef::bind(__tmp_90.as_pointer()),
            )
        }
    };
    match (
        match (
            match (
                {
                    let mut __tmp_94 = {
                        libcc2rs::is_lt({
                            operator_cmp_70(
                                LvalueRef::bind(s1.as_pointer()),
                                LvalueRef::bind(s2.as_pointer()),
                            )
                        })
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_94));
                    libcc2rs::cout()
                },
                {
                    libcc2rs::is_gteq({
                        operator_cmp_70(
                            LvalueRef::bind(s1.as_pointer()),
                            LvalueRef::bind(s2.as_pointer()),
                        )
                    })
                },
            ) {
                (__tmp_93, mut __tmp_95) => {
                    __tmp_93.with_mut(|__v: &mut Stream| __v.put(__tmp_95));
                    (__tmp_93).clone()
                }
            },
            {
                libcc2rs::is_gt({
                    operator_cmp_70(
                        LvalueRef::bind(s1.as_pointer()),
                        LvalueRef::bind(s2.as_pointer()),
                    )
                })
            },
        ) {
            (__tmp_92, mut __tmp_96) => {
                __tmp_92.with_mut(|__v: &mut Stream| __v.put(__tmp_96));
                (__tmp_92).clone()
            }
        },
        {
            libcc2rs::is_lteq({
                operator_cmp_70(
                    LvalueRef::bind(s1.as_pointer()),
                    LvalueRef::bind(s2.as_pointer()),
                )
            })
        },
    ) {
        (__tmp_91, mut __tmp_97) => {
            __tmp_91.with_mut(|__v: &mut Stream| __v.put(__tmp_97));
        }
    };
    object!(
        q1,
        std_queue_int__std_deque_int__std_allocator_int___::constructor_1()
    );
    object!(
        q2,
        std_queue_int__std_deque_int__std_allocator_int___::constructor_1()
    );
    {
        temporary!(__tmp_98: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_98 = Rc::new(RefCell::new(1)));
            std_queue_int__std_deque_int__std_allocator_int___::push_16(
                LvalueRef::bind(q2.as_pointer()),
                RvalueRef::bind(__tmp_98.as_pointer()),
            )
        }
    };
    {
        match (
            {
                let mut __tmp_100 = {
                    !({
                        operator_eq_68(
                            LvalueRef::bind(q1.as_pointer()),
                            LvalueRef::bind(q2.as_pointer()),
                        )
                    })
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_100));
                libcc2rs::cout()
            },
            {
                libcc2rs::is_lteq({
                    operator_cmp_69(
                        LvalueRef::bind(q1.as_pointer()),
                        LvalueRef::bind(q2.as_pointer()),
                    )
                })
            },
        ) {
            (__tmp_99, mut __tmp_101) => {
                __tmp_99.with_mut(|__v: &mut Stream| __v.put(__tmp_101));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    object!(d, std_deque_int__std_allocator_int__::constructor_1());
    match ::libcc2rs::catch::<()>(&["St12length_error"], || {
        {
            std_deque_int__std_allocator_int__::resize_35(
                LvalueRef::bind(d.as_pointer()),
                -1_i32 as usize,
            )
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_length_error>>("St12length_error") {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"length_error\n")))
                    });
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    {
        temporary!(__tmp_107: Value<std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_108: Value<std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    match (
                        {
                            let mut __tmp_105 = {
                                libcc2rs::is_lt({
                                    operator_cmp_69(
                                        LvalueRef::bind(q1.as_pointer()),
                                        LvalueRef::bind(q2.as_pointer()),
                                    )
                                })
                            };
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_105));
                            libcc2rs::cout()
                        },
                        {
                            libcc2rs::is_eq({
                                temporary!(
                                    __tmp_107 = Rc::new(RefCell::new({
                                        std_deque_int__std_allocator_int__::crbegin(
                                            LvalueRef::bind(d.as_pointer()),
                                        )
                                    }))
                                );
                                temporary!(
                                    __tmp_108 = Rc::new(RefCell::new({
                                        std_deque_int__std_allocator_int__::rbegin_25(
                                            LvalueRef::bind(d.as_pointer()),
                                        )
                                    }))
                                );
                                operator_cmp_0(
                                    LvalueRef::bind(__tmp_107.as_pointer()),
                                    LvalueRef::bind(__tmp_108.as_pointer()),
                                )
                            })
                        },
                    ) {
                        (__tmp_104, mut __tmp_106) => {
                            __tmp_104.with_mut(|__v: &mut Stream| __v.put(__tmp_106));
                            (__tmp_104).clone()
                        }
                    },
                    {
                        ({
                            erase_if_67(LvalueRef::bind(m.as_pointer()), {
                                lambda!(Generic, {}, |e: LvalueRef<(
                                    Value<i32>,
                                    Value<Vec<i8>>
                                )>|
                                 -> bool {
                                    let e = e.as_pointer();
                                    return (*(*e.upgrade().deref()).0.borrow()) > 1;
                                })
                            })
                        }) as u64
                    },
                ) {
                    (__tmp_103, mut __tmp_109) => {
                        __tmp_103.with_mut(|__v: &mut Stream| __v.put(__tmp_109));
                        (__tmp_103).clone()
                    }
                },
                {
                    ({
                        std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_less_int___std_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::size ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , )
                    }) as u64
                },
            ) {
                (__tmp_102, mut __tmp_110) => {
                    __tmp_102.with_mut(|__v: &mut Stream| __v.put(__tmp_110));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"\n")))
                });
            }
        }
    };
    object!(a, std_set_int__std_less_int___std_allocator_int__, |a| {
        temporary!(__tmp_112: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_111: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_set_int__std_less_int___std_allocator_int__::constructor_11(
            a.clone(),
            ParameterObject::bind(temporary!(
                __tmp_111 = Rc::new(RefCell::new(CxxInitializerList::new(
                    temporary!(__tmp_112 = Rc::new(RefCell::new(Box::<[_]>::from([1,])))).decay(),
                    1
                )))
            )),
        )
    });
    object!(b, std_set_int__std_less_int___std_allocator_int__, |b| {
        temporary!(__tmp_114: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_113: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_set_int__std_less_int___std_allocator_int__::constructor_11(
            b.clone(),
            ParameterObject::bind(temporary!(
                __tmp_113 = Rc::new(RefCell::new(CxxInitializerList::new(
                    temporary!(__tmp_114 = Rc::new(RefCell::new(Box::<[_]>::from([2, 3,]))))
                        .decay(),
                    2
                )))
            )),
        )
    });
    {
        std_set_int__std_less_int___std_allocator_int__::swap(
            LvalueRef::bind(a.as_pointer()),
            LvalueRef::bind(b.as_pointer()),
        )
    };
    {
        match (
            {
                let mut __tmp_116 = {
                    ({
                        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::size ( LvalueRef::bind(field_ptr!(a .as_pointer() , __base) ) , )
                    }) as u64
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_116));
                libcc2rs::cout()
            },
            {
                ({
                    std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::size ( LvalueRef::bind(field_ptr!(b .as_pointer() , __base) ) , )
                }) as u64
            },
        ) {
            (__tmp_115, mut __tmp_117) => {
                __tmp_115.with_mut(|__v: &mut Stream| __v.put(__tmp_117));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    0
}
pub fn advance_by_78(
    it: LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>,
    mut n: i64,
    _a2: InputIteratorTag,
) {
    let it = it.as_pointer();
    let _a2: Value<InputIteratorTag> = Rc::new(RefCell::new(_a2));
    'loop_: while n > 0_i64 {
        'for_body: {
            std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::operator_inc_6(
                LvalueRef::bind((it).clone()),
            );
        }
        n.prefix_dec();
    }
}
pub fn advance_79(
    it: LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>,
    mut n: i64,
) {
    let it = it.as_pointer();
    {
        advance_by_78(LvalueRef::bind((it).clone()), n, InputIteratorTag)
    };
}
pub fn next_77(
    it: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_,
    mut n: isize,
) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
    let it: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_> =
        Rc::new(RefCell::new(it));
    {
        advance_79(LvalueRef::bind(it.as_pointer()), n as i64)
    };
    return (*it.borrow()).clone();
}
pub fn throwing___throw_length_error_50(mut what: Ptr<i8>) {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_length_error as ZeroInitialization>::zero_init());
            std_length_error::constructor_2(__p.clone(), (what).clone());
            __p
        },
        "std::length_error",
        [
            ("St12length_error", |__p| Box::new(__p)),
            ("St11logic_error", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))
            }),
        ],
    );
}
pub fn throwing___throw_bad_alloc_80() {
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
pub fn throwing___throw_bad_array_new_length_81() {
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
pub fn checked_array_size_51(mut n: usize) -> usize {
    if n > (((-1_i32 as usize) as u64).wrapping_div(8usize as u64) as usize) {
        {
            throwing___throw_bad_array_new_length_81()
        };
    }
    if ((n as u64).wrapping_mul(8usize as u64) >> 47) != 0_u64 {
        {
            throwing___throw_bad_alloc_80()
        };
    }
    return n;
}
pub fn checked_array_size_75(mut n: usize) -> usize {
    if n > (((-1_i32 as usize) as u64).wrapping_div(8usize as u64) as usize) {
        {
            throwing___throw_bad_array_new_length_81()
        };
    }
    if ((n as u64).wrapping_mul(8usize as u64) >> 47) != 0_u64 {
        {
            throwing___throw_bad_alloc_80()
        };
    }
    return n;
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { type IndirectionResult = LvalueRef<(Value<i32>, Value<Vec<i8>>) >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Value<i32>, Value<Vec<i8>>) > { let a = a.const_cast(); LvalueRef ::bind ( (  { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (  { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write (   { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) }   ) ;
} }
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_
{
    type IndirectionResult = LvalueRef<(Value<i32>, Value<i32>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<i32>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Swappable for std___cpp2rust_tree_iterator_int__true_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_tree_iterator_int__true_ {
    type IndirectionResult = LvalueRef<Const<i32>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_int__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_int__true_ {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_less_int_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_hash_int_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_int_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_tree_iterator_int__true_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_tree_iterator_int__true_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl CopyAssignable for std_list_int__std_allocator_int__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_list_int__std_allocator_int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_list_int__std_allocator_int__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_list_int__std_allocator_int__::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = calls_76.with(|_| ());
}
