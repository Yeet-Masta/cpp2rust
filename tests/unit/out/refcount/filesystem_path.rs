extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static __is_ratio_v_0: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __is_ratio_v_1: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __is_ratio_v_2: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_hash_std_basic_string_char__ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_hash_std_filesystem_path_ {}
impl std_hash_std_filesystem_path_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) -> usize {
        let this = this.const_cast();
        let p = p.const_cast();
        return { hash_value_3(LvalueRef::bind((p).clone())) };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_equal_to_std_filesystem_path_ {}
impl std_equal_to_std_filesystem_path_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<std_filesystem_path>>,
        b: LvalueRef<Const<std_filesystem_path>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return { operator_eq_4(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_less_std_filesystem_path_ {}
impl std_less_std_filesystem_path_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<std_filesystem_path>>,
        b: LvalueRef<Const<std_filesystem_path>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return { operator_lt_5(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_const_char_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<i8>,
}
impl std_reverse_iterator_const_char_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_char_ptr_ {
    type DifferenceType = isize;
    type ValueType = i8;
    type Pointer = Ptr<i8>;
    type Reference = LvalueRef<Const<i8>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_const_wchar_t_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<i32>,
}
impl std_reverse_iterator_const_wchar_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_wchar_t_ptr_ {
    type DifferenceType = isize;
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
pub struct std_reverse_iterator_const_char16_t_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<u16>,
}
impl std_reverse_iterator_const_char16_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_char16_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = u16;
    type Pointer = Ptr<u16>;
    type Reference = LvalueRef<Const<u16>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_const_char32_t_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<u32>,
}
impl std_reverse_iterator_const_char32_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_char32_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = u32;
    type Pointer = Ptr<u32>;
    type Reference = LvalueRef<Const<u32>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_wchar_t_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<i32>,
}
impl std_reverse_iterator_wchar_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_wchar_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_char16_t_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<u16>,
}
impl std_reverse_iterator_char16_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_char16_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = u16;
    type Pointer = Ptr<u16>;
    type Reference = LvalueRef<u16>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_char32_t_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<u32>,
}
impl std_reverse_iterator_char32_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_char32_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = u32;
    type Pointer = Ptr<u32>;
    type Reference = LvalueRef<u32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_filesystem_path__true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_filesystem_path__true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_filesystem_path__true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_filesystem_path__true__
{
    type DifferenceType = isize;
    type ValueType = std_filesystem_path;
    type Pointer = Ptr<std_filesystem_path>;
    type Reference = LvalueRef<Const<std_filesystem_path>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
thread_local!(
    pub static in_place_index_6: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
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
pub fn __cpp2rust_new_node_7(
    allocator: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
    args: LvalueRef<Const<std_filesystem_path>>,
) -> Ptr<std___cpp2rust_tree_node_std_filesystem_path_> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(
                <std___cpp2rust_tree_node_std_filesystem_path_ as ZeroInitialization>::zero_init(),
            );
            std___cpp2rust_tree_node_std_filesystem_path_::constructor_1_1(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_8(
    allocator: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
    args: LvalueRef<Const<std_filesystem_path>>,
) -> Ptr<std___cpp2rust_hash_node_std_filesystem_path_> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(
                <std___cpp2rust_hash_node_std_filesystem_path_ as ZeroInitialization>::zero_init(),
            );
            std___cpp2rust_hash_node_std_filesystem_path_::constructor_1_1(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_9(
    allocator: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
    args: RvalueRef<std_filesystem_path>,
) -> Ptr<std___cpp2rust_tree_node_std_filesystem_path_> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(
                <std___cpp2rust_tree_node_std_filesystem_path_ as ZeroInitialization>::zero_init(),
            );
            std___cpp2rust_tree_node_std_filesystem_path_::constructor_1_2(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_10(
    allocator: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
    args: LvalueRef<std_filesystem_path>,
) -> Ptr<std___cpp2rust_hash_node_std_filesystem_path_> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(
                <std___cpp2rust_hash_node_std_filesystem_path_ as ZeroInitialization>::zero_init(),
            );
            std___cpp2rust_hash_node_std_filesystem_path_::constructor_1_2(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_11(
    allocator: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
    args: RvalueRef<std_filesystem_path>,
) -> Ptr<std___cpp2rust_hash_node_std_filesystem_path_> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(
                <std___cpp2rust_hash_node_std_filesystem_path_ as ZeroInitialization>::zero_init(),
            );
            std___cpp2rust_hash_node_std_filesystem_path_::constructor_1_3(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_12(
    allocator: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_filesystem_path_>,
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
pub fn __cpp2rust_delete_13(
    allocator: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
    mut object: Ptr<std___cpp2rust_hash_node_std_filesystem_path_>,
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
pub fn __cpp2rust_copied_14(
    __return: Ptr<CxxAllocator<std_filesystem_path>>,
    allocator: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_15(
    a: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
    b: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_16(
    a: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
    b: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_17(
    allocator: LvalueRef<CxxAllocator<std_filesystem_path>>,
    other: LvalueRef<CxxAllocator<std_filesystem_path>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_18(
    allocator: LvalueRef<CxxAllocator<std_filesystem_path>>,
    other: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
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
pub struct std___cpp2rust_key_of_set_std_filesystem_path_ {}
impl std___cpp2rust_key_of_set_std_filesystem_path_ {
    pub fn key(
        value: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<Const<std_filesystem_path>> {
        let value = value.const_cast();
        return LvalueRef::bind((value).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_filesystem_path_>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<std_filesystem_path>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_filesystem_path_>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<std_filesystem_path>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_filesystem_path_ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<std_filesystem_path> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_12 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ { __node_ : Ptr::<std___cpp2rust_tree_node_std_filesystem_path_>::null() , __allocator_ : Ptr::<CxxAllocator<std_filesystem_path>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_hash_node_std_filesystem_path_>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<std_filesystem_path>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_hash_node_std_filesystem_path_>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<std_filesystem_path>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_hash_node_std_filesystem_path_ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<std_filesystem_path> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_13 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ { __node_ : Ptr::<std___cpp2rust_hash_node_std_filesystem_path_>::null() , __allocator_ : Ptr::<CxxAllocator<std_filesystem_path>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_filesystem_path__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path___ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_filesystem_path__true_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_filesystem_path__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path___ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_filesystem_path__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path___ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_filesystem_path__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path___ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_filesystem_path__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path___ { position : <std___cpp2rust_tree_iterator_std_filesystem_path__true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_filesystem_path__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path___ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_hash_iterator_std_filesystem_path__true_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_filesystem_path__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path___ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_filesystem_path__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path___ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_filesystem_path__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path___ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_filesystem_path__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path___ { position : <std___cpp2rust_hash_iterator_std_filesystem_path__true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_filesystem_path___std_filesystem_path__std_allocator_std_filesystem_path__ >::default() , } } } }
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
impl std___cpp2rust_hash_node_std_filesystem_path_ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<std_filesystem_path>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        field!(this, value).write((*args.upgrade().deref()).clone());
    }
}
impl std___cpp2rust_hash_node_std_filesystem_path_ {
    pub fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<std_filesystem_path>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        field!(this, value).write((*args.upgrade().deref()).clone());
    }
}
impl std___cpp2rust_hash_node_std_filesystem_path_ {
    pub fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<std_filesystem_path>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        std_filesystem_path::constructor_3(
            field_ptr!(this, value),
            RvalueRef::bind((args).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct std___cpp2rust_hash_node_std_filesystem_path_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_link,
    #[offset(8)]
    pub code: usize,
    #[offset(16)]
    #[byte_size(32)]
    pub value: std_filesystem_path,
}
impl std___cpp2rust_hash_node_std_filesystem_path_ {
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_hash_node_std_filesystem_path_>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base.clone() });
        field!(this, code).write({ (*_a0.upgrade().deref()).code });
        std_filesystem_path::constructor_3(
            field_ptr!(this, value),
            RvalueRef::bind(field_ptr!(_a0, value)),
        );
    }
}
pub fn __cpp2rust_next_bucket_count_20(mut n: usize) -> usize {
    if n < 14_usize {
        return ({
            let __idx0 = (n) as usize;
            small_21.with(|rc| rc.borrow()[__idx0])
        }) as usize;
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div(::std::mem::size_of::<u32>() as usize);
    let mut first: usize = 0_usize;
    'loop_: while count > 0_usize {
        let mut half: usize = (count).wrapping_div(2_usize);
        if (({
            let __idx0 = ((first).wrapping_add(half)) as usize;
            primes_22.with(|rc| rc.borrow()[__idx0])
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
            primes_22.with(|rc| rc.borrow()[__idx0])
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
pub struct std___cpp2rust_hash_iterator_std_filesystem_path__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_filesystem_path__true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_hash_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_filesystem_path>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (field!(this, __link_).cloned()).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_hash_node_std_filesystem_path_>(offset_of_field!(
                    std___cpp2rust_hash_node_std_filesystem_path_,
                    __base
                ))
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_std_filesystem_path__true_> {
        let this = this.as_pointer();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_filesystem_path__true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_hash_iterator_std_filesystem_path__true_ =
            (*this.upgrade().deref()).clone();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_filesystem_path__true_ {
    type DifferenceType = isize;
    type ValueType = std_filesystem_path;
    type Pointer = Ptr<std_filesystem_path>;
    type Reference = LvalueRef<Const<std_filesystem_path>>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for std___cpp2rust_hash_iterator_std_filesystem_path__true_ {
    fn default() -> Self {
        {
            std___cpp2rust_hash_iterator_std_filesystem_path__true_ {
                __link_: Ptr::<std___cpp2rust_hash_link>::null(),
            }
        }
    }
}
pub fn operator_ne_23(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_filesystem_path__true_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_filesystem_path__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_hash_local_iterator_std_filesystem_path__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_iterator_std_filesystem_path__true_,
    #[offset(8)]
    pub __bucket_: usize,
    #[offset(16)]
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_std_filesystem_path__true_ {}
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_filesystem_path__true_ {
    type DifferenceType = isize;
    type ValueType = std_filesystem_path;
    type Pointer = Ptr<std_filesystem_path>;
    type Reference = LvalueRef<Const<std_filesystem_path>>;
    type IteratorCategory = ForwardIteratorTag;
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_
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
    hash_: std_hash_std_filesystem_path_,
    #[offset(49)]
    #[byte_size(1)]
    equal_: std_equal_to_std_filesystem_path_,
    #[offset(50)]
    #[byte_size(1)]
    allocator_: CxxAllocator<std_filesystem_path>,
}
impl std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ { pub  fn constructor_9(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<std_filesystem_path> >, mut buckets: usize , hash: LvalueRef<Const<std_hash_std_filesystem_path_ >>, equal: LvalueRef<Const<std_equal_to_std_filesystem_path_ >>, allocator: LvalueRef<Const<CxxAllocator<std_filesystem_path> >>, ) { let values = values.as_pointer(); let hash = hash.const_cast(); let equal = equal.const_cast(); let allocator = allocator.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(hash.read() ); field!(this, equal_).write(equal.read() ); field!(this, allocator_).write(Default::default() );   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__reset ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
  { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__insert_all_80_const_class_std_filesystem_path_ptr ( LvalueRef::bind(this.clone()) ,  { ( *values.upgrade().deref()  ).begin() }  ,  { ( *values.upgrade().deref()  ).end() }  , buckets , ) }   ;
} pub  fn constructor_13(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() );   { __cpp2rust_copied_14 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_15(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ >, ) { let other = other.as_pointer(); field!(this, head_).write(field!(other, head_).cloned() ); field!(this, buckets_).write(field!(other, buckets_).cloned() ); field!(this, bucket_count_).write(field!(other, bucket_count_).read() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, max_load_factor_).write(field!(other, max_load_factor_).read() ); field!(this, next_resize_).write(field!(other, next_resize_).read() ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} pub fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_filesystem_path__true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_filesystem_path__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_filesystem_path__true_::constructor_2(__v.as_pointer(), field!(field!(this , head_).cloned() , next).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_filesystem_path__true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_filesystem_path__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_filesystem_path__true_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return field!(this , size_).read() ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__reset ( LvalueRef::bind(this.clone()) , field!(this , bucket_count_).read() , ) }   ;
} pub fn insert_41 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_filesystem_path__true_>, Value<bool>) > , value: LvalueRef<Const<std_filesystem_path >>, ) { let this = this.as_pointer(); let value = value.const_cast(); { let mut code : usize =   { std_hash_std_filesystem_path_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_filesystem_path_::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }   ;
;
;
{ let mut node : Ptr< std___cpp2rust_hash_node_std_filesystem_path_ > =   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__find_91_class_std_filesystem_path ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_filesystem_path_::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , code , ) }   ;
;
;
if ! ( node ).is_null() { __return .write ( (Rc::new(RefCell::new( { let __v: Value<std___cpp2rust_hash_iterator_std_filesystem_path__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_filesystem_path__true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__attach ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__new_77_const_class_std_filesystem_path_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) }   , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn count ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_filesystem_path >>, ) -> usize { let this = this.const_cast(); let key = key.const_cast(); return   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__count_90_class_std_filesystem_path ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_hash_node_std_filesystem_path_ > , ) { let this = this.const_cast();   { __cpp2rust_delete_13 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_15 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} else { { let position : Value<std___cpp2rust_hash_iterator_std_filesystem_path__true_ > = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::begin_21 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_0: Value<std___cpp2rust_hash_iterator_std_filesystem_path__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_0 = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::end_24 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_23 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_0.as_pointer() ) , ) }   } { 'for_body: { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_filesystem_path__true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__insert_node ( LvalueRef::bind(this.clone()) , __v.as_pointer() ,   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__new_77_class_std_filesystem_path ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_hash_iterator_std_filesystem_path__true_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).const_cast() ) , ) }   , ) }   ;
} ;
} std___cpp2rust_hash_iterator_std_filesystem_path__true_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} } fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<std_filesystem_path >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_filesystem_path_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_filesystem_path_>(offset_of_field!(std___cpp2rust_hash_node_std_filesystem_path_, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_filesystem_path_>(offset_of_field!(std___cpp2rust_hash_node_std_filesystem_path_, __base))) , code).read() ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize =   { __cpp2rust_next_bucket_count_20 ( n , ) }   ;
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
} ( { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__rehash ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) }   , ) } ) ;
} else { field!(this , next_resize_) .write(   (   ( field!(this , bucket_count_).read() as f64 ) * ( field!(this , max_load_factor_).read() as f64 )   ) as usize   ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_std_filesystem_path_ > , mut code : usize , mut hint : Ptr< std___cpp2rust_hash_link > , ) -> std___cpp2rust_hash_iterator_std_filesystem_path__true_ { let this = this.as_pointer(); {   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__grow ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
field!(node , code) .write( code ) ;
  { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) , ) }   ;
} field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_std_filesystem_path__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_filesystem_path__true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() ) { field!(link , next) .write( field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ) ;
field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( field!(field!(this , head_).cloned() , next).cloned() ) ;
field!(field!(this , head_).cloned() , next) .write( (link ).clone() ) ;
if ! ( ( field!(link , next).cloned() ).is_null() ) { elem!(field!(this , buckets_).cloned() ,   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__bucket ( LvalueRef::bind(this.clone()) , field!(link , next).cloned() , ) }   ) .write( (link ).clone() ) ;
} elem!(field!(this , buckets_).cloned() , bucket ) .write( field!(this , head_).cloned() ) ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_filesystem_path__true_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_hash_node_std_filesystem_path_ > , ) { let this = this.as_pointer(); let mut code : usize =   { std_hash_std_filesystem_path_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_filesystem_path_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
{ { let mut found : Ptr< std___cpp2rust_hash_node_std_filesystem_path_ > =   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__find_91_class_std_filesystem_path ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_filesystem_path_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , code , ) }   ;
;
;
if ! ( found ).is_null() {   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( { let __v: Value<std___cpp2rust_hash_iterator_std_filesystem_path__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_filesystem_path__true_::constructor_2(__v.as_pointer(), (found ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__attach ( LvalueRef::bind(this.clone()) , (node ).clone() , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
  { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
let mut bucket : usize =   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }   ;
;
;
{   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) }   ;
} previous = (link ).clone() ;
previous_bucket = bucket ;
link = (next ).clone() ;
} } fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); if (   count != field!(this , bucket_count_).read()   ) || ( ( field!(this , buckets_).cloned() ).is_null() ) { field!(this , buckets_).cloned() .delete() ;
field!(this , buckets_) .write( Ptr::alloc_array((0..count ).map(|_| Ptr::<std___cpp2rust_hash_link>::null()).collect::<Box<[Ptr< std___cpp2rust_hash_link > ]>>()) ) ;
field!(this , bucket_count_) .write( count ) ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while   i < count   { 'for_body: { elem!(field!(this , buckets_).cloned() , i ) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} i . prefix_inc () ;
} } } fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
field!(this , size_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
  { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_filesystem_path_>(offset_of_field!(std___cpp2rust_hash_node_std_filesystem_path_, __base))) , ) }   ;
link = (next ).clone() ;
} field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast();   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__reset ( LvalueRef::bind(this.clone()) , field!(other, bucket_count_).read() , ) }   ;
let mut last : Ptr< std___cpp2rust_hash_link > = field!(this , head_).cloned() ;
;
;
{ let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(other, head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : Ptr< std___cpp2rust_hash_node_std_filesystem_path_ > =   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__new_77_class_std_filesystem_path_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_filesystem_path_>(offset_of_field!(std___cpp2rust_hash_node_std_filesystem_path_, __base))) , value) ) , ) }   ;
;
;
field!(node , code) .write( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_filesystem_path_>(offset_of_field!(std___cpp2rust_hash_node_std_filesystem_path_, __base))) , code).read() ) ;
field!(last , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
let mut bucket : usize =   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__bucket ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { elem!(field!(this , buckets_).cloned() , bucket ) .write( (last ).clone() ) ;
} last = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} link = field!(link , next).cloned() ;
} } field!(this , size_) .write( field!(other, size_).read() ) ;
field!(this , max_load_factor_) .write( field!(other, max_load_factor_).read() ) ;
field!(this , next_resize_) .write( field!(other, next_resize_).read() ) ;
} fn __new_77_const_class_std_filesystem_path_ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<std_filesystem_path >>, ) -> Ptr< std___cpp2rust_hash_node_std_filesystem_path_ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_8 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_class_std_filesystem_path_ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<std_filesystem_path >, ) -> Ptr< std___cpp2rust_hash_node_std_filesystem_path_ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_10 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_class_std_filesystem_path ( this: LvalueRef<Const<Self>> , args: RvalueRef<std_filesystem_path >, ) -> Ptr< std___cpp2rust_hash_node_std_filesystem_path_ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_11 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __insert_all_80_const_class_std_filesystem_path_ptr ( this: LvalueRef<Self> , mut first : Ptr< std_filesystem_path > , mut last : Ptr< std_filesystem_path > , mut buckets : usize , ) { let this = this.as_pointer(); { } ( { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__reset ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) }   , ) } ) ;
'loop_: while  { (first ).clone() } != { (last ).clone() }  { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_filesystem_path__true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::insert_41 ( LvalueRef::bind(this.clone()) , __v.as_pointer() , LvalueRef ::bind ( (first ).clone() ) , ) }   ;
} ;
first . prefix_inc () ;
} } fn __count_90_class_std_filesystem_path ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_filesystem_path >>, ) -> usize { let this = this.const_cast(); let key = key.const_cast(); let mut link : Ptr< std___cpp2rust_hash_link > = (  { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__find_91_class_std_filesystem_path ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) ,   { std_hash_std_filesystem_path_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , LvalueRef ::bind ( (key ).clone() ) , ) }   , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
let mut count : usize = 0_usize ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (   { std_equal_to_std_filesystem_path_ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ) { count . prefix_inc () ;
link = field!(link , next).cloned() ;
} return count ;
} fn __find_91_class_std_filesystem_path ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_filesystem_path >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_std_filesystem_path_ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { return Ptr::<std___cpp2rust_hash_node_std_filesystem_path_>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (  {   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }    } == { bucket  }  ) { let mut node : Ptr< std___cpp2rust_hash_node_std_filesystem_path_ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_filesystem_path_>(offset_of_field!(std___cpp2rust_hash_node_std_filesystem_path_, __base))) ;
;
;
if (  { field!(node , code).read()  } == { code  }  ) && (   { std_equal_to_std_filesystem_path_ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ) { return node ;
} link = field!(link , next).cloned() ;
} return Ptr::<std___cpp2rust_hash_node_std_filesystem_path_>::null() ;
} }
impl Destructible for std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , buckets_).cloned() .delete() ;
field!(this , head_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , hash_) .write( field!(other, hash_).read() ) ;
field!(this , equal_) .write( field!(other, equal_).read() ) ;
  { __cpp2rust_copy_allocator_18 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_16 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_17 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} else {   { std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
thread_local!(
    static small_21: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ])));
);
thread_local!(
    static primes_22: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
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
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_string_view_char__std_char_traits_char__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i8>,
    #[offset(8)]
    size_: usize,
}
impl std_basic_string_view_char__std_char_traits_char__ {
    pub fn constructor_3(this: Ptr<Self>, mut chars: Ptr<i8>, mut n: usize) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write(n);
    }
    pub fn constructor_4(this: Ptr<Self>, mut chars: Ptr<i8>) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write({
            std_basic_string_view_char__std_char_traits_char__::__length((chars).clone())
        });
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn data(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
    fn __length(mut chars: Ptr<i8>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_1: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_1 = Rc::new(RefCell::new(0_i8)));
                char_traits_eq_25(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_1.as_pointer()),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i32>,
    #[offset(8)]
    size_: usize,
}
impl std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
    pub fn constructor_3(this: Ptr<Self>, mut chars: Ptr<i32>, mut n: usize) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write(n);
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn data(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_string_view_char16_t__std_char_traits_char16_t__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<u16>,
    #[offset(8)]
    size_: usize,
}
impl std_basic_string_view_char16_t__std_char_traits_char16_t__ {
    pub fn constructor_3(this: Ptr<Self>, mut chars: Ptr<u16>, mut n: usize) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write(n);
    }
    pub fn constructor_4(this: Ptr<Self>, mut chars: Ptr<u16>) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write({
            std_basic_string_view_char16_t__std_char_traits_char16_t__::__length((chars).clone())
        });
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn operator_index(this: LvalueRef<Const<Self>>, mut pos: usize) -> LvalueRef<Const<u16>> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(this, data_).cloned().offset((pos) as isize));
    }
    fn __length(mut chars: Ptr<u16>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_2: Value<u16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_2 = Rc::new(RefCell::new(0_u16)));
                char_traits_eq_28(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_2.as_pointer()),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_string_view_char32_t__std_char_traits_char32_t__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<u32>,
    #[offset(8)]
    size_: usize,
}
impl std_basic_string_view_char32_t__std_char_traits_char32_t__ {
    pub fn constructor_3(this: Ptr<Self>, mut chars: Ptr<u32>, mut n: usize) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write(n);
    }
    pub fn constructor_4(this: Ptr<Self>, mut chars: Ptr<u32>) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write({
            std_basic_string_view_char32_t__std_char_traits_char32_t__::__length((chars).clone())
        });
    }
    pub fn begin(this: LvalueRef<Const<Self>>) -> Ptr<u32> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
    pub fn end(this: LvalueRef<Const<Self>>) -> Ptr<u32> {
        let this = this.const_cast();
        return field!(this, data_)
            .cloned()
            .offset((field!(this, size_).read()) as isize);
    }
    fn __length(mut chars: Ptr<u32>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_3: Value<u32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_3 = Rc::new(RefCell::new(0_u32)));
                char_traits_eq_30(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_3.as_pointer()),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
}
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub fn constructor_12_1(
        this: Ptr<Self>,
        mut first: Ptr<i8>,
        mut last: Ptr<i8>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_61_const_char_ptr_void ( LvalueRef::bind(this.clone()) , (first ).clone() , (last ).clone() , )
        };
    }
}
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub fn constructor_12_2(
        this: Ptr<Self>,
        mut first: Ptr<u32>,
        mut last: Ptr<u32>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_61_const_char32_t_ptr_void ( LvalueRef::bind(this.clone()) , (first ).clone() , (last ).clone() , )
        };
    }
}
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub fn constructor_14_3(
        this: Ptr<Self>,
        chars: LvalueRef<Const<std_basic_string_view_wchar_t__std_char_traits_wchar_t__>>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let chars = chars.const_cast();
        let allocator = allocator.const_cast();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_63_class_std_basic_string_view_wchar_t_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (chars ).clone() ) , )
        };
    }
}
thread_local!(
    pub static npos_31: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
pub type anon_32 = usize;
pub const anon_32___local: anon_32 = 3;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(32)]
pub struct std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i32>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    capacity_: usize,
    #[offset(24)]
    empty_: i32,
    #[offset(28)]
    #[byte_size(1)]
    allocator_: CxxAllocator<i32>,
}
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, data_).write(Ptr::<i32>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_i32);
        field!(this, allocator_).write(CxxAllocator::zero_init());
    }
    pub fn constructor_2(this: Ptr<Self>, allocator: LvalueRef<Const<CxxAllocator<i32>>>) {
        let allocator = allocator.const_cast();
        field!(this, data_).write(Ptr::<i32>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_i32);
        field!(this, allocator_).write(Default::default());
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        other: RvalueRef<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >,
    ) {
        let other = other.as_pointer();
        field!(this, data_).write(field!(other, data_).cloned());
        field!(this, size_).write(field!(other, size_).read());
        field!(this, capacity_).write(field!(other, capacity_).read());
        field!(this, empty_).write(0_i32);
        field!(this, allocator_).write(Default::default());
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__release(
                LvalueRef::bind((other).clone()),
            )
        };
    }
    pub fn constructor_9(
        this: Ptr<Self>,
        mut chars: Ptr<i32>,
        mut n: usize,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56(
                LvalueRef::bind(this.clone()),
                (chars).clone(),
                n,
            )
        };
    }
    pub fn constructor_10(
        this: Ptr<Self>,
        mut chars: Ptr<i32>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56(
                LvalueRef::bind(this.clone()),
                (chars).clone(),
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__length ( (chars ).clone() , )
                },
            )
        };
    }
    pub fn begin_24(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data(
                LvalueRef::bind(this.clone()),
            )
        };
    }
    pub fn begin_25(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113(
                LvalueRef::bind(this.clone()),
            )
        };
    }
    pub fn end_26(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data(
                LvalueRef::bind(this.clone()),
            )
        })
        .offset((field!(this, size_).read()) as isize);
    }
    pub fn end_27(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113(
                LvalueRef::bind(this.clone()),
            )
        })
        .offset((field!(this, size_).read()) as isize);
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return (((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div(::std::mem::size_of::<i32>() as u64) as u64)
            .wrapping_sub(1_u64) as usize;
    }
    pub fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if field!(this, capacity_).read() > (anon_32___local as usize) {
            field!(this, capacity_).read()
        } else {
            anon_32___local as usize
        };
    }
    pub fn operator_index_49(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
    ) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef ::bind ( ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this.clone()) , ) } ) . offset ( ( pos ) as isize ) ) ;
    }
    pub fn append_56(
        this: LvalueRef<Self>,
        mut chars: Ptr<i32>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        if n > (field!(this, capacity_).read()).wrapping_sub(field!(this, size_).read()) {
            let mut old_capacity: usize = field!(this, capacity_).read();
            let mut old: Ptr<i32> = {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__grow(
                    LvalueRef::bind(this.clone()),
                    (field!(this, size_).read()).wrapping_add(n),
                )
            };
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                    field!(this, data_)
                        .cloned()
                        .offset((field!(this, size_).read()) as isize),
                    (chars).clone(),
                    n,
                )
            };
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this.clone()) , (old ).clone() , old_capacity , )
            };
        } else {
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                    field!(this, data_)
                        .cloned()
                        .offset((field!(this, size_).read()) as isize),
                    (chars).clone(),
                    n,
                )
            };
        }
        if n != 0_usize {
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn append_58(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        let other = other.const_cast();
        return LvalueRef ::bind ( (  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56 ( LvalueRef::bind(this.clone()) ,   { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind((other ).clone()) , ) }   , field!(other, size_).read() , ) }   ).as_pointer() ) ;
    }
    pub fn append_60(
        this: LvalueRef<Self>,
        mut n: usize,
        mut c: i32,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        if n > (field!(this, capacity_).read()).wrapping_sub(field!(this, size_).read()) {
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__reallocate ( LvalueRef::bind(this.clone()) ,   { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__next_capacity ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , ) }   , )
            };
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while i < n {
                'for_body: {
                    elem!(
                        field!(this, data_).cloned(),
                        (field!(this, size_).read()).wrapping_add(i)
                    )
                    .write(c);
                }
                i.prefix_inc();
            }
        }
        if n != 0_usize {
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn push_back(this: LvalueRef<Self>, mut c: i32) {
        let this = this.as_pointer();
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_60(
                LvalueRef::bind(this.clone()),
                1_usize,
                c,
            )
        };
    }
    pub fn c_str(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113(
                LvalueRef::bind(this.clone()),
            )
        };
    }
    pub fn data_113(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return if !(field!(this, data_).cloned()).is_null() {
            field!(this, data_).cloned()
        } else {
            field_ptr!(this, empty_)
        };
    }
    fn __length(mut chars: Ptr<i32>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_4: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_4 = Rc::new(RefCell::new(0_i32)));
                char_traits_eq_33(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_4.as_pointer()),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
    fn __copy(mut to: Ptr<i32>, mut from: Ptr<i32>, mut n: usize) {
        {
            let mut i: usize = 0_usize;
            'loop_: while i < n {
                'for_body: {
                    elem!(to, i).write(elem!(from, i).read());
                }
                i.prefix_inc();
            }
        }
    }
    fn __data(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return if !(field!(this, data_).cloned()).is_null() {
            field!(this, data_).cloned()
        } else {
            field_ptr!(this, empty_)
        };
    }
    fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        field!(this, size_).write(n);
        if !(field!(this, data_).cloned()).is_null() {
            elem!(field!(this, data_).cloned(), n).write(0_i32);
        }
    }
    fn __release(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, data_).write(Ptr::<i32>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
    }
    fn __allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<i32> {
        let this = this.as_pointer();
        {
            return Ptr::alloc_array(
                (0..(n).wrapping_add(1_usize))
                    .map(|_| 0_i32)
                    .collect::<Box<[i32]>>(),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
    fn __deallocate(this: LvalueRef<Self>, mut allocated: Ptr<i32>, mut n: usize) {
        let this = this.as_pointer();
        {
            allocated.delete();
        }
    }
    fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = this.const_cast();
        if n > ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::max_size(
                LvalueRef::bind(this.clone()),
            )
        }) {
            std::process::abort();
        }
        return if (n < (2_usize).wrapping_mul({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::capacity(
                LvalueRef::bind(this.clone()),
            )
        })) && (n > (anon_32___local as usize))
        {
            ( 2_usize ) . wrapping_mul (   { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::capacity ( LvalueRef::bind(this.clone()) , ) }   )
        } else {
            n
        };
    }
    fn __grow(this: LvalueRef<Self>, mut n: usize) -> Ptr<i32> {
        let this = this.as_pointer();
        let mut capacity: usize = {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__next_capacity ( LvalueRef::bind(this.clone()) , n , )
        };
        let mut grown: Ptr<i32> = {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__allocate(
                LvalueRef::bind(this.clone()),
                capacity,
            )
        };
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                (grown).clone(),
                field!(this, data_).cloned(),
                field!(this, size_).read(),
            )
        };
        field!(this, capacity_).write(capacity);
        let mut old: Ptr<i32> = field!(this, data_).cloned();
        field!(this, data_).write((grown).clone());
        return old;
    }
    fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        let mut moved: Ptr<i32> = {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__allocate(
                LvalueRef::bind(this.clone()),
                n,
            )
        };
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                (moved).clone(),
                field!(this, data_).cloned(),
                field!(this, size_).read(),
            )
        };
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
        };
        field!(this, data_).write((moved).clone());
        field!(this, capacity_).write(n);
    }
    pub fn append_61_const_char_ptr_void(
        this: LvalueRef<Self>,
        mut first: Ptr<i8>,
        mut last: Ptr<i8>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        object!(chars, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1());
        'loop_: while { (first).clone() } != { (last).clone() } {
            'for_body: {
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(chars .as_pointer() ) ,   ( first .read() ) as i32   , )
                };
            }
            first.prefix_inc();
        }
        return LvalueRef ::bind ( (  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( chars .as_pointer() ) , ) }   ).as_pointer() ) ;
    }
    pub fn append_61_const_char32_t_ptr_void(
        this: LvalueRef<Self>,
        mut first: Ptr<u32>,
        mut last: Ptr<u32>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        object!(chars, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1());
        'loop_: while { (first).clone() } != { (last).clone() } {
            'for_body: {
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(chars .as_pointer() ) ,   ( first .read() ) as i32   , )
                };
            }
            first.prefix_inc();
        }
        return LvalueRef ::bind ( (  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( chars .as_pointer() ) , ) }   ).as_pointer() ) ;
    }
    pub fn append_63_class_std_basic_string_view_wchar_t_(
        this: LvalueRef<Self>,
        chars: LvalueRef<Const<std_basic_string_view_wchar_t__std_char_traits_wchar_t__>>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        let chars = chars.const_cast();
        let view: Value<std_basic_string_view_wchar_t__std_char_traits_wchar_t__> =
            Rc::new(RefCell::new(chars.read()));
        return LvalueRef ::bind ( (  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56 ( LvalueRef::bind(this.clone()) ,   { std_basic_string_view_wchar_t__std_char_traits_wchar_t__::data ( LvalueRef::bind(view .as_pointer() ) , ) }   ,   { std_basic_string_view_wchar_t__std_char_traits_wchar_t__::size ( LvalueRef::bind(view .as_pointer() ) , ) }   , ) }   ).as_pointer() ) ;
    }
}
impl Destructible for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
thread_local!(
    pub static npos_34: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
pub type anon_35 = usize;
pub const anon_35___local: anon_35 = 7;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(32)]
pub struct std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<u16>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    capacity_: usize,
    #[offset(24)]
    empty_: u16,
    #[offset(26)]
    #[byte_size(1)]
    allocator_: CxxAllocator<u16>,
}
impl std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, data_).write(Ptr::<u16>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_u16);
        field!(this, allocator_).write(CxxAllocator::zero_init());
    }
    pub fn constructor_2(this: Ptr<Self>, allocator: LvalueRef<Const<CxxAllocator<u16>>>) {
        let allocator = allocator.const_cast();
        field!(this, data_).write(Ptr::<u16>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_u16);
        field!(this, allocator_).write(Default::default());
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        other: RvalueRef<
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
        >,
    ) {
        let other = other.as_pointer();
        field!(this, data_).write(field!(other, data_).cloned());
        field!(this, size_).write(field!(other, size_).read());
        field!(this, capacity_).write(field!(other, capacity_).read());
        field!(this, empty_).write(0_u16);
        field!(this, allocator_).write(Default::default());
        {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__release ( LvalueRef::bind((other ).clone()) , )
        };
    }
    pub fn constructor_9(
        this: Ptr<Self>,
        mut chars: Ptr<u16>,
        mut n: usize,
        allocator: LvalueRef<Const<CxxAllocator<u16>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_2(this.clone(), LvalueRef::bind((allocator ).clone() )) ;
        {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_56 ( LvalueRef::bind(this.clone()) , (chars ).clone() , n , )
        };
    }
    pub fn to_std_basic_string_view_char16_t__std_char_traits_char16_t__(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char16_t__std_char_traits_char16_t__ {
        let this = this.const_cast();
        return {
            let __v: Value<std_basic_string_view_char16_t__std_char_traits_char16_t__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_basic_string_view_char16_t__std_char_traits_char16_t__::constructor_3(
                __v.as_pointer(),
                {
                    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind(this.clone()) , )
                },
                field!(this, size_).read(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return (((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div(::std::mem::size_of::<u16>() as u64) as u64)
            .wrapping_sub(1_u64) as usize;
    }
    pub fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if field!(this, capacity_).read() > (anon_35___local as usize) {
            field!(this, capacity_).read()
        } else {
            anon_35___local as usize
        };
    }
    pub fn append_56(
        this: LvalueRef<Self>,
        mut chars: Ptr<u16>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = this.as_pointer();
        if n > (field!(this, capacity_).read()).wrapping_sub(field!(this, size_).read()) {
            let mut old_capacity: usize = field!(this, capacity_).read();
            let mut old: Ptr<u16> = {
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__grow ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , )
            };
            {
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy ( field!(this , data_).cloned() . offset ( ( field!(this , size_).read() ) as isize ) , (chars ).clone() , n , )
            };
            {
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__deallocate ( LvalueRef::bind(this.clone()) , (old ).clone() , old_capacity , )
            };
        } else {
            {
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy ( field!(this , data_).cloned() . offset ( ( field!(this , size_).read() ) as isize ) , (chars ).clone() , n , )
            };
        }
        if n != 0_usize {
            {
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__set_size ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn append_60(
        this: LvalueRef<Self>,
        mut n: usize,
        mut c: u16,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = this.as_pointer();
        if n > (field!(this, capacity_).read()).wrapping_sub(field!(this, size_).read()) {
            {
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__reallocate ( LvalueRef::bind(this.clone()) ,   { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__next_capacity ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , ) }   , )
            };
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while i < n {
                'for_body: {
                    elem!(
                        field!(this, data_).cloned(),
                        (field!(this, size_).read()).wrapping_add(i)
                    )
                    .write(c);
                }
                i.prefix_inc();
            }
        }
        if n != 0_usize {
            {
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__set_size ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn push_back(this: LvalueRef<Self>, mut c: u16) {
        let this = this.as_pointer();
        {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_60 ( LvalueRef::bind(this.clone()) , 1_usize , c , )
        };
    }
    pub fn data_113(this: LvalueRef<Const<Self>>) -> Ptr<u16> {
        let this = this.const_cast();
        return if !(field!(this, data_).cloned()).is_null() {
            field!(this, data_).cloned()
        } else {
            field_ptr!(this, empty_)
        };
    }
    fn __copy(mut to: Ptr<u16>, mut from: Ptr<u16>, mut n: usize) {
        {
            let mut i: usize = 0_usize;
            'loop_: while i < n {
                'for_body: {
                    elem!(to, i).write(elem!(from, i).read());
                }
                i.prefix_inc();
            }
        }
    }
    fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        field!(this, size_).write(n);
        if !(field!(this, data_).cloned()).is_null() {
            elem!(field!(this, data_).cloned(), n).write(0_u16);
        }
    }
    fn __release(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, data_).write(Ptr::<u16>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
    }
    fn __allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<u16> {
        let this = this.as_pointer();
        {
            return Ptr::alloc_array(
                (0..(n).wrapping_add(1_usize))
                    .map(|_| 0_u16)
                    .collect::<Box<[u16]>>(),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
    fn __deallocate(this: LvalueRef<Self>, mut allocated: Ptr<u16>, mut n: usize) {
        let this = this.as_pointer();
        {
            allocated.delete();
        }
    }
    fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = this.const_cast();
        if n > ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::max_size(
                LvalueRef::bind(this.clone()),
            )
        }) {
            std::process::abort();
        }
        return if (   n < ( 2_usize ) . wrapping_mul (   { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::capacity ( LvalueRef::bind(this.clone()) , ) }   )   ) && (   n > ( anon_35___local as usize )   ) { ( 2_usize ) . wrapping_mul (   { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::capacity ( LvalueRef::bind(this.clone()) , ) }   ) } else { n } ;
    }
    fn __grow(this: LvalueRef<Self>, mut n: usize) -> Ptr<u16> {
        let this = this.as_pointer();
        let mut capacity: usize = {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__next_capacity ( LvalueRef::bind(this.clone()) , n , )
        };
        let mut grown: Ptr<u16> = {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__allocate ( LvalueRef::bind(this.clone()) , capacity , )
        };
        {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy(
                (grown).clone(),
                field!(this, data_).cloned(),
                field!(this, size_).read(),
            )
        };
        field!(this, capacity_).write(capacity);
        let mut old: Ptr<u16> = field!(this, data_).cloned();
        field!(this, data_).write((grown).clone());
        return old;
    }
    fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        let mut moved: Ptr<u16> = {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__allocate ( LvalueRef::bind(this.clone()) , n , )
        };
        {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy(
                (moved).clone(),
                field!(this, data_).cloned(),
                field!(this, size_).read(),
            )
        };
        {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
        };
        field!(this, data_).write((moved).clone());
        field!(this, capacity_).write(n);
    }
}
impl Destructible
    for std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
impl std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ {
    pub fn constructor_12_1(
        this: Ptr<Self>,
        mut first: Ptr<i32>,
        mut last: Ptr<i32>,
        allocator: LvalueRef<Const<CxxAllocator<u32>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_2(this.clone(), LvalueRef::bind((allocator ).clone() )) ;
        {
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_61_const_wchar_t_ptr_void ( LvalueRef::bind(this.clone()) , (first ).clone() , (last ).clone() , )
        };
    }
}
thread_local!(
    pub static npos_36: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
pub type anon_37 = usize;
pub const anon_37___local: anon_37 = 3;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(32)]
pub struct std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<u32>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    capacity_: usize,
    #[offset(24)]
    empty_: u32,
    #[offset(28)]
    #[byte_size(1)]
    allocator_: CxxAllocator<u32>,
}
impl std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, data_).write(Ptr::<u32>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_u32);
        field!(this, allocator_).write(CxxAllocator::zero_init());
    }
    pub fn constructor_2(this: Ptr<Self>, allocator: LvalueRef<Const<CxxAllocator<u32>>>) {
        let allocator = allocator.const_cast();
        field!(this, data_).write(Ptr::<u32>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_u32);
        field!(this, allocator_).write(Default::default());
    }
    pub fn constructor_9(
        this: Ptr<Self>,
        mut chars: Ptr<u32>,
        mut n: usize,
        allocator: LvalueRef<Const<CxxAllocator<u32>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_2(this.clone(), LvalueRef::bind((allocator ).clone() )) ;
        {
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_56 ( LvalueRef::bind(this.clone()) , (chars ).clone() , n , )
        };
    }
    pub fn to_std_basic_string_view_char32_t__std_char_traits_char32_t__(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char32_t__std_char_traits_char32_t__ {
        let this = this.const_cast();
        return {
            let __v: Value<std_basic_string_view_char32_t__std_char_traits_char32_t__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_basic_string_view_char32_t__std_char_traits_char32_t__::constructor_3(
                __v.as_pointer(),
                {
                    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind(this.clone()) , )
                },
                field!(this, size_).read(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return (((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div(::std::mem::size_of::<u32>() as u64) as u64)
            .wrapping_sub(1_u64) as usize;
    }
    pub fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if field!(this, capacity_).read() > (anon_37___local as usize) {
            field!(this, capacity_).read()
        } else {
            anon_37___local as usize
        };
    }
    pub fn append_56(
        this: LvalueRef<Self>,
        mut chars: Ptr<u32>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_pointer();
        if n > (field!(this, capacity_).read()).wrapping_sub(field!(this, size_).read()) {
            let mut old_capacity: usize = field!(this, capacity_).read();
            let mut old: Ptr<u32> = {
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__grow ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , )
            };
            {
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__copy ( field!(this , data_).cloned() . offset ( ( field!(this , size_).read() ) as isize ) , (chars ).clone() , n , )
            };
            {
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__deallocate ( LvalueRef::bind(this.clone()) , (old ).clone() , old_capacity , )
            };
        } else {
            {
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__copy ( field!(this , data_).cloned() . offset ( ( field!(this , size_).read() ) as isize ) , (chars ).clone() , n , )
            };
        }
        if n != 0_usize {
            {
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__set_size ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn append_58(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
        >,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_pointer();
        let other = other.const_cast();
        return LvalueRef ::bind ( (  { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_56 ( LvalueRef::bind(this.clone()) ,   { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind((other ).clone()) , ) }   , field!(other, size_).read() , ) }   ).as_pointer() ) ;
    }
    pub fn append_60(
        this: LvalueRef<Self>,
        mut n: usize,
        mut c: u32,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_pointer();
        if n > (field!(this, capacity_).read()).wrapping_sub(field!(this, size_).read()) {
            {
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__reallocate ( LvalueRef::bind(this.clone()) ,   { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__next_capacity ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , ) }   , )
            };
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while i < n {
                'for_body: {
                    elem!(
                        field!(this, data_).cloned(),
                        (field!(this, size_).read()).wrapping_add(i)
                    )
                    .write(c);
                }
                i.prefix_inc();
            }
        }
        if n != 0_usize {
            {
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__set_size ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn push_back(this: LvalueRef<Self>, mut c: u32) {
        let this = this.as_pointer();
        {
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_60 ( LvalueRef::bind(this.clone()) , 1_usize , c , )
        };
    }
    pub fn data_113(this: LvalueRef<Const<Self>>) -> Ptr<u32> {
        let this = this.const_cast();
        return if !(field!(this, data_).cloned()).is_null() {
            field!(this, data_).cloned()
        } else {
            field_ptr!(this, empty_)
        };
    }
    fn __copy(mut to: Ptr<u32>, mut from: Ptr<u32>, mut n: usize) {
        {
            let mut i: usize = 0_usize;
            'loop_: while i < n {
                'for_body: {
                    elem!(to, i).write(elem!(from, i).read());
                }
                i.prefix_inc();
            }
        }
    }
    fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        field!(this, size_).write(n);
        if !(field!(this, data_).cloned()).is_null() {
            elem!(field!(this, data_).cloned(), n).write(0_u32);
        }
    }
    fn __allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<u32> {
        let this = this.as_pointer();
        {
            return Ptr::alloc_array(
                (0..(n).wrapping_add(1_usize))
                    .map(|_| 0_u32)
                    .collect::<Box<[u32]>>(),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
    fn __deallocate(this: LvalueRef<Self>, mut allocated: Ptr<u32>, mut n: usize) {
        let this = this.as_pointer();
        {
            allocated.delete();
        }
    }
    fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = this.const_cast();
        if n > ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::max_size(
                LvalueRef::bind(this.clone()),
            )
        }) {
            std::process::abort();
        }
        return if (   n < ( 2_usize ) . wrapping_mul (   { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::capacity ( LvalueRef::bind(this.clone()) , ) }   )   ) && (   n > ( anon_37___local as usize )   ) { ( 2_usize ) . wrapping_mul (   { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::capacity ( LvalueRef::bind(this.clone()) , ) }   ) } else { n } ;
    }
    fn __grow(this: LvalueRef<Self>, mut n: usize) -> Ptr<u32> {
        let this = this.as_pointer();
        let mut capacity: usize = {
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__next_capacity ( LvalueRef::bind(this.clone()) , n , )
        };
        let mut grown: Ptr<u32> = {
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__allocate ( LvalueRef::bind(this.clone()) , capacity , )
        };
        {
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__copy(
                (grown).clone(),
                field!(this, data_).cloned(),
                field!(this, size_).read(),
            )
        };
        field!(this, capacity_).write(capacity);
        let mut old: Ptr<u32> = field!(this, data_).cloned();
        field!(this, data_).write((grown).clone());
        return old;
    }
    fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        let mut moved: Ptr<u32> = {
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__allocate ( LvalueRef::bind(this.clone()) , n , )
        };
        {
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__copy(
                (moved).clone(),
                field!(this, data_).cloned(),
                field!(this, size_).read(),
            )
        };
        {
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
        };
        field!(this, data_).write((moved).clone());
        field!(this, capacity_).write(n);
    }
    pub fn append_61_const_wchar_t_ptr_void(
        this: LvalueRef<Self>,
        mut first: Ptr<i32>,
        mut last: Ptr<i32>,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_pointer();
        object!(chars, std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_1());
        'loop_: while { (first).clone() } != { (last).clone() } {
            'for_body: {
                {
                    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::push_back ( LvalueRef::bind(chars .as_pointer() ) ,   ( first .read() ) as u32   , )
                };
            }
            first.prefix_inc();
        }
        return LvalueRef ::bind ( (  { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( chars .as_pointer() ) , ) }   ).as_pointer() ) ;
    }
}
impl Destructible
    for std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
thread_local!(
    pub static preferred_separator_38: Value<i8> = Rc::new(RefCell::new('/' as i8));
);
pub type std_filesystem_path_format = u8;
pub const std_filesystem_path_format_native_format: std_filesystem_path_format = 0;
pub const std_filesystem_path_format_generic_format: std_filesystem_path_format = 1;
pub const std_filesystem_path_format_auto_format: std_filesystem_path_format = 2;
pub fn operator_div_39(
    __return: Ptr<std_filesystem_path>,
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) {
    let a = a.const_cast();
    let b = b.const_cast();
    let result: Ptr<std_filesystem_path> = __return.clone();
    __return.write((*a.upgrade().deref()).clone());
    let _returned_result = ::libcc2rs::ReturnGuard::new({
        let __object = __return.clone();
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
        }
    });
    std_filesystem_path::operator_div_assign(
        LvalueRef::bind((result).clone()),
        LvalueRef::bind((b).clone()),
    );
    _returned_result.release();
    return;
}
pub fn operator_eq_4(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        std_filesystem_path::compare_56(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    }) == 0;
}
pub fn operator_ne_40(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        std_filesystem_path::compare_56(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    }) != 0;
}
pub fn operator_lt_5(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        std_filesystem_path::compare_56(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    }) < 0;
}
pub fn operator_le_41(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        std_filesystem_path::compare_56(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    }) <= 0;
}
pub fn operator_gt_42(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        std_filesystem_path::compare_56(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    }) > 0;
}
pub fn operator_ge_43(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        std_filesystem_path::compare_56(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    }) >= 0;
}
pub fn operator_shl_44(
    os: LvalueRef<Stream>,
    p: LvalueRef<Const<std_filesystem_path>>,
) -> LvalueRef<Stream> {
    let os = os.as_pointer();
    let p = p.const_cast();
    return LvalueRef::bind({
        let mut __tmp_5 = {
            {
                let __v: Value<Vec<i8>> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                {
                    std_filesystem_path::__cpp2rust_quoted(
                        LvalueRef::bind((p).clone()),
                        __v.as_pointer(),
                    )
                };
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
        os.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_5)));
        (os).clone()
    });
}
pub fn operator_shr_45(
    is: LvalueRef<Stream>,
    p: LvalueRef<std_filesystem_path>,
) -> LvalueRef<Stream> {
    let is = is.as_pointer();
    let p = p.as_pointer();
    let text: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_text = DestroyGuard::new(&text);
    let mut c: i8 = '\0' as i8;
    if (*{
        is.with_mut(|__v: &mut Stream| __v.extract(&mut c));
        (is).clone()
    }
    .upgrade()
    .deref())
    .is_failed()
    {
        return LvalueRef::bind((is).clone());
    }
    if (c as i32) == (('\"' as i8) as i32) {
        'loop_: while (!(*{
            is.with_mut(|__v: &mut Stream| __v.get_char(&mut c));
            (is).clone()
        }
        .upgrade()
        .deref())
        .is_failed())
            && ((c as i32) != (('\"' as i8) as i32))
        {
            if ((c as i32) == (('\\' as i8) as i32))
                && ((*{
                    is.with_mut(|__v: &mut Stream| __v.get_char(&mut c));
                    (is).clone()
                }
                .upgrade()
                .deref())
                .is_failed())
            {
                break;
            }
            text.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push(c);
                (*__b0).push(0)
            });
        }
    } else {
        {
            is.with_mut(|__v: &mut Stream| __v.unget());
        };
        {
            is.with_mut(|__v: &mut Stream| __v.extract_string(&mut (*text.borrow_mut())));
        };
    }
    {
        temporary!(__tmp_6: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_6,
                std_filesystem_path::constructor_5(
                    __tmp_6.as_pointer(),
                    LvalueRef::bind(text.as_pointer()),
                    std_filesystem_path_format_auto_format
                )
            );
            assign!(p = RvalueRef(__tmp_6))
        }
    };
    return LvalueRef::bind((is).clone());
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign)]
#[byte_size(32)]
pub struct std_filesystem_path {
    #[offset(0)]
    #[byte_size(32)]
    pathname_: Vec<i8>,
}
impl std_filesystem_path {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, pathname_).write(vec![0]);
    }
    pub fn constructor_3(this: Ptr<Self>, other: RvalueRef<std_filesystem_path>) {
        let other = other.as_pointer();
        field!(this, pathname_)
            .write(field!(other, pathname_).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        field!(other, pathname_).with_mut(|__b0| {
            (*__b0).clear();
            (*__b0).push(0)
        });
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        s: RvalueRef<Vec<i8>>,
        mut _a1: std_filesystem_path_format,
    ) {
        let s = s.as_pointer();
        field!(this, pathname_).write(s.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        s: LvalueRef<Const<Vec<i8>>>,
        mut _a1: std_filesystem_path_format,
    ) {
        let s = s.const_cast();
        field!(this, pathname_).write((*s.upgrade().deref()).clone());
    }
    pub fn constructor_6(
        this: Ptr<Self>,
        s: std_basic_string_view_char__std_char_traits_char__,
        mut _a1: std_filesystem_path_format,
    ) {
        let s: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(s));
        {
            temporary!(__tmp_7: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_7 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                basic_string_construct_46(
                    field_ptr!(this, pathname_),
                    LvalueRef::bind(s.as_pointer()),
                    LvalueRef::bind(__tmp_7.as_pointer()),
                )
            }
        };
    }
    pub fn constructor_7(this: Ptr<Self>, mut s: Ptr<i8>, mut _a1: std_filesystem_path_format) {
        field!(this, pathname_).write({
            let mut __bytes = (s).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
    }
    pub fn constructor_8(this: Ptr<Self>, mut s: Ptr<i32>, mut _a1: std_filesystem_path_format) {
        {
            temporary!(__tmp_9: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_8: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_8, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_10(__tmp_8.as_pointer(), (s ).clone() , LvalueRef::bind(temporary!(__tmp_9 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) );
                std_filesystem_path::__cpp2rust_encode(
                    field_ptr!(this, pathname_),
                    LvalueRef::bind(__tmp_8.as_pointer()),
                )
            }
        };
    }
    pub fn constructor_9(
        this: Ptr<Self>,
        s: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
        mut _a1: std_filesystem_path_format,
    ) {
        let s = s.const_cast();
        {
            std_filesystem_path::__cpp2rust_encode(
                field_ptr!(this, pathname_),
                LvalueRef::bind((s).clone()),
            )
        };
    }
    pub fn constructor_10(
        this: Ptr<Self>,
        s: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
        mut _a1: std_filesystem_path_format,
    ) {
        let s: Value<std_basic_string_view_wchar_t__std_char_traits_wchar_t__> =
            Rc::new(RefCell::new(s));
        {
            temporary!(__tmp_11: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_10: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_10, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_14_3(__tmp_10.as_pointer(), LvalueRef::bind(s .as_pointer() ), LvalueRef::bind(temporary!(__tmp_11 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) );
                std_filesystem_path::__cpp2rust_encode(
                    field_ptr!(this, pathname_),
                    LvalueRef::bind(__tmp_10.as_pointer()),
                )
            }
        };
    }
    pub fn constructor_11(this: Ptr<Self>, mut s: Ptr<u16>, mut _a1: std_filesystem_path_format) {
        std_filesystem_path::constructor_13(
            this.clone(),
            {
                let __v: Value<std_basic_string_view_char16_t__std_char_traits_char16_t__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_basic_string_view_char16_t__std_char_traits_char16_t__::constructor_4(
                    __v.as_pointer(),
                    (s).clone(),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            std_filesystem_path_format_auto_format,
        );
    }
    pub fn constructor_12(
        this: Ptr<Self>,
        s: LvalueRef<
            Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
        >,
        mut _a1: std_filesystem_path_format,
    ) {
        let s = s.const_cast();
        std_filesystem_path::constructor_13(
            this.clone(),
            {
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::to_std_basic_string_view_char16_t__std_char_traits_char16_t__ ( LvalueRef::bind((s ).clone()) , )
            },
            std_filesystem_path_format_auto_format,
        );
    }
    pub fn constructor_13(
        this: Ptr<Self>,
        s: std_basic_string_view_char16_t__std_char_traits_char16_t__,
        mut _a1: std_filesystem_path_format,
    ) {
        let s: Value<std_basic_string_view_char16_t__std_char_traits_char16_t__> =
            Rc::new(RefCell::new(s));
        field!(this, pathname_).write(vec![0]);
        object!(wide, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1());
        {
            let mut i: usize = 0_usize;
            'loop_: while i
                < ({
                    std_basic_string_view_char16_t__std_char_traits_char16_t__::size(
                        LvalueRef::bind(s.as_pointer()),
                    )
                })
            {
                'for_body: {
                    let mut c: u32 = (({
                        std_basic_string_view_char16_t__std_char_traits_char16_t__::operator_index(
                            LvalueRef::bind(s.as_pointer()),
                            i,
                        )
                    })
                    .const_cast()
                    .read()) as u32;
                    if (c >= 55296_u32)
                        && (c < 56320_u32)
                        && ((i).wrapping_add(1_usize)
                            < ({
                                std_basic_string_view_char16_t__std_char_traits_char16_t__::size(
                                    LvalueRef::bind(s.as_pointer()),
                                )
                            }))
                    {
                        c = ( ( 65536_u32 ) . wrapping_add (     ( ( c ) . wrapping_sub ( 55296_u32 ) ) << 10     ) ) . wrapping_add (   (   ( ((  { std_basic_string_view_char16_t__std_char_traits_char16_t__ :: operator_index ( LvalueRef::bind(s .as_pointer() ) ,  *i .prefix_inc()  , ) }   ).const_cast().read()) as i32 ) - 56320   ) as u32   ) ;
                    }
                    ({
                        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(wide .as_pointer() ) ,   c as i32   , )
                    });
                }
                i.prefix_inc();
            }
        }
        {
            temporary!(__tmp_12: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                field!(this, pathname_).write(
                    (temporary!(__tmp_12, {
                        std_filesystem_path::__cpp2rust_encode(
                            __tmp_12.as_pointer(),
                            LvalueRef::bind(wide.as_pointer()),
                        )
                    }))
                    .with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
                );
            }
        };
    }
    pub fn constructor_14(this: Ptr<Self>, mut s: Ptr<u32>, mut _a1: std_filesystem_path_format) {
        std_filesystem_path::constructor_16(
            this.clone(),
            {
                let __v: Value<std_basic_string_view_char32_t__std_char_traits_char32_t__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_basic_string_view_char32_t__std_char_traits_char32_t__::constructor_4(
                    __v.as_pointer(),
                    (s).clone(),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            std_filesystem_path_format_auto_format,
        );
    }
    pub fn constructor_15(
        this: Ptr<Self>,
        s: LvalueRef<
            Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
        >,
        mut _a1: std_filesystem_path_format,
    ) {
        let s = s.const_cast();
        std_filesystem_path::constructor_16(
            this.clone(),
            {
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::to_std_basic_string_view_char32_t__std_char_traits_char32_t__ ( LvalueRef::bind((s ).clone()) , )
            },
            std_filesystem_path_format_auto_format,
        );
    }
    pub fn constructor_16(
        this: Ptr<Self>,
        s: std_basic_string_view_char32_t__std_char_traits_char32_t__,
        mut _a1: std_filesystem_path_format,
    ) {
        let s: Value<std_basic_string_view_char32_t__std_char_traits_char32_t__> =
            Rc::new(RefCell::new(s));
        {
            temporary!(__tmp_14: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_13: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_13, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_12_2(__tmp_13.as_pointer(),   { std_basic_string_view_char32_t__std_char_traits_char32_t__::begin ( LvalueRef::bind(s .as_pointer() ) , ) }   ,   { std_basic_string_view_char32_t__std_char_traits_char32_t__::end ( LvalueRef::bind(s .as_pointer() ) , ) }   , LvalueRef::bind(temporary!(__tmp_14 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) );
                std_filesystem_path::__cpp2rust_encode(
                    field_ptr!(this, pathname_),
                    LvalueRef::bind(__tmp_13.as_pointer()),
                )
            }
        };
    }
    pub fn operator_assign_20(
        this: LvalueRef<Self>,
        s: RvalueRef<Vec<i8>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let s = s.as_pointer();
        {
            field!(this, pathname_).write(s.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_assign_21(
        this: LvalueRef<Self>,
        s: LvalueRef<Const<Vec<i8>>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let s = s.const_cast();
        {
            field!(this, pathname_).write({ (*s.upgrade().deref()).clone() });
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_assign_22(
        this: LvalueRef<Self>,
        mut s: Ptr<i8>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        {
            let __s = (s).to_c_bytes();
            field!(this, pathname_)
                .with_mut(|__v: &mut Vec<i8>| __v.replace_chars(0, usize::MAX, &__s));
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn assign_23(
        this: LvalueRef<Self>,
        s: RvalueRef<Vec<i8>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let s = s.as_pointer();
        return LvalueRef::bind(
            ({
                std_filesystem_path::operator_assign_20(
                    LvalueRef::bind((this).clone()),
                    RvalueRef::bind((s).clone()),
                )
            })
            .as_pointer(),
        );
    }
    pub fn assign_24(
        this: LvalueRef<Self>,
        s: LvalueRef<Const<Vec<i8>>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let s = s.const_cast();
        return LvalueRef::bind(
            ({
                std_filesystem_path::operator_assign_21(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind((s).clone()),
                )
            })
            .as_pointer(),
        );
    }
    pub fn assign_25(this: LvalueRef<Self>, mut s: Ptr<i8>) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            ({ std_filesystem_path::operator_assign_22(LvalueRef::bind((this).clone()), s) })
                .as_pointer(),
        );
    }
    pub fn operator_div_assign(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let p = p.const_cast();
        if ({ std_filesystem_path::is_absolute(LvalueRef::bind((p).clone())) })
            || ({ std_filesystem_path::empty(LvalueRef::bind(this.clone())) })
        {
            return LvalueRef::bind((assign!(*this = p)).as_pointer());
        }
        if { std_filesystem_path::has_filename(LvalueRef::bind(this.clone())) } {
            field!(this, pathname_).with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push('/' as i8);
                (*__b0).push(0)
            });
        }
        {
            let mut __tmp_15 = { field!(p, pathname_).cloned() };
            field!(this, pathname_)
                .with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_15).chars()));
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn append(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let p = p.const_cast();
        return LvalueRef::bind(
            ({
                std_filesystem_path::operator_div_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind((p).clone()),
                )
            })
            .as_pointer(),
        );
    }
    pub fn operator_add_assign_30(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let p = p.const_cast();
        {
            let mut __tmp_16 = { field!(p, pathname_).cloned() };
            field!(this, pathname_)
                .with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_16).chars()));
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_add_assign_31(
        this: LvalueRef<Self>,
        s: LvalueRef<Const<Vec<i8>>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let s = s.const_cast();
        {
            let mut __tmp_17 = { (*s.upgrade().deref()).clone() };
            field!(this, pathname_)
                .with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_17).chars()));
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_add_assign_32(
        this: LvalueRef<Self>,
        s: std_basic_string_view_char__std_char_traits_char__,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let s: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(s));
        {
            basic_string_operator_PlusEqual_47(
                LvalueRef::bind(field_ref!(this, pathname_).as_pointer()),
                LvalueRef::bind(s.as_pointer()),
            )
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_add_assign_33(
        this: LvalueRef<Self>,
        mut s: Ptr<i8>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        {
            let __s = (s).to_c_bytes();
            field!(this, pathname_).with_mut(|__v: &mut Vec<i8>| __v.append_chars(&__s));
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_add_assign_34(
        this: LvalueRef<Self>,
        mut c: i8,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        {
            let mut __tmp_18 = { c };
            field!(this, pathname_).with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push(__tmp_18);
                (*__b0).push(0)
            })
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn concat(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let p = p.const_cast();
        return LvalueRef::bind(
            ({
                std_filesystem_path::operator_add_assign_30(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind((p).clone()),
                )
            })
            .as_pointer(),
        );
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, pathname_).with_mut(|__b0| {
            (*__b0).clear();
            (*__b0).push(0)
        });
    }
    pub fn make_preferred(this: LvalueRef<Self>) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        return LvalueRef::bind((this).clone());
    }
    pub fn remove_filename(this: LvalueRef<Self>) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        {
            let mut __tmp_19 =
                { { std_filesystem_path::filename_position(LvalueRef::bind(this.clone())) } };
            field!(this, pathname_)
                .with_mut(|__v: &mut Vec<i8>| __v.replace_chars(__tmp_19, usize::MAX, &[]));
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn replace_filename(
        this: LvalueRef<Self>,
        replacement: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let replacement = replacement.const_cast();
        {
            std_filesystem_path::remove_filename(LvalueRef::bind(this.clone()))
        };
        return LvalueRef::bind(
            ({
                std_filesystem_path::operator_div_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind((replacement).clone()),
                )
            })
            .as_pointer(),
        );
    }
    pub fn replace_extension(
        this: LvalueRef<Self>,
        replacement: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let replacement = replacement.const_cast();
        let mut position: usize =
            { std_filesystem_path::extension_position(LvalueRef::bind(this.clone())) };
        if position != usize::MAX {
            {
                field!(this, pathname_)
                    .with_mut(|__v: &mut Vec<i8>| __v.replace_chars(position, usize::MAX, &[]));
            };
        }
        if (!({ std_filesystem_path::empty(LvalueRef::bind((replacement).clone())) }))
            && (((vec_elem!(replacement, pathname_, 0_usize).read()) as i32)
                != (('.' as i8) as i32))
        {
            field!(this, pathname_).with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push('.' as i8);
                (*__b0).push(0)
            });
        }
        {
            let mut __tmp_20 = { field!(replacement, pathname_).cloned() };
            field!(this, pathname_)
                .with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_20).chars()));
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_filesystem_path>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            basic_string_swap_48(
                LvalueRef::bind(field_ref!(this, pathname_).as_pointer()),
                LvalueRef::bind(field_ref!(other, pathname_).as_pointer()),
            )
        };
    }
    pub fn native(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<i8>>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ref!(this, pathname_).as_pointer());
    }
    pub fn c_str(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field_ref!(this, pathname_).decay();
    }
    pub fn to_Veci8(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        __return.write(((*this.upgrade().deref()).pathname_).clone());
        return;
    }
    pub fn string(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        __return.write(((*this.upgrade().deref()).pathname_).clone());
        return;
    }
    pub fn generic_string(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        __return.write(((*this.upgrade().deref()).pathname_).clone());
        return;
    }
    pub fn wstring(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    ) {
        let this = this.const_cast();
        {
            std_filesystem_path::__cpp2rust_decode(
                __return.clone(),
                LvalueRef::bind(field_ref!(this, pathname_).as_pointer()),
            )
        };
        return;
    }
    pub fn generic_wstring(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    ) {
        let this = this.const_cast();
        {
            std_filesystem_path::wstring(LvalueRef::bind(this.clone()), __return.clone())
        };
        return;
    }
    pub fn u16string(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
        >,
    ) {
        let this = this.const_cast();
        let result: Ptr<
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
        > = __return.clone();
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_1(__return.clone()) ;
        let _returned_result = ::libcc2rs::ReturnGuard::new({
            let __object = __return.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
            }
        });
        {
            temporary!(__tmp_21: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            let __range2: Ptr<
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            > = temporary!(__tmp_21, {
                std_filesystem_path::wstring(LvalueRef::bind(this.clone()), __tmp_21.as_pointer())
            });
            let __begin2: Value<Ptr<i32>> = Rc::new(RefCell::new({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_24 ( LvalueRef::bind((__range2 ).clone()) , )
            }));
            let __end2: Value<Ptr<i32>> = Rc::new(RefCell::new({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_26(
                    LvalueRef::bind((__range2).clone()),
                )
            }));
            'loop_: for _ in Iterator::new(
                (__begin2.as_pointer()).bind_lvalue(),
                (__end2.as_pointer()).bind_lvalue_const(),
            ) {
                let mut c: i32 = (*__begin2.borrow()).read();
                let mut code: u32 = c as u32;
                if code >= 65536_u32 {
                    code = { (code).wrapping_sub(65536_u32) };
                    {
                        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::push_back ( LvalueRef::bind((result ).clone()) ,   ( ( 55296_u32 ) . wrapping_add (     code >> 10     ) ) as u16   , )
                    };
                    code = (56320_u32).wrapping_add(code & 1023_u32);
                }
                ({
                    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::push_back ( LvalueRef::bind((result ).clone()) ,   code as u16   , )
                });
            }
        }
        _returned_result.release();
        return;
    }
    pub fn generic_u16string(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
        >,
    ) {
        let this = this.const_cast();
        {
            std_filesystem_path::u16string(LvalueRef::bind(this.clone()), __return.clone())
        };
        return;
    }
    pub fn u32string(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
        >,
    ) {
        let this = this.const_cast();
        object!(
            wide,
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            |wide| ({ std_filesystem_path::wstring(LvalueRef::bind(this.clone()), wide.clone(),) })
        );
        {
            temporary!(__tmp_22: Value<CxxAllocator<u32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_12_1(__return.clone(),   { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_25 ( LvalueRef::bind(wide .as_pointer() ) , ) }   ,   { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_27 ( LvalueRef::bind(wide .as_pointer() ) , ) }   , LvalueRef::bind(temporary!(__tmp_22 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))
        };
        return;
    }
    pub fn generic_u32string(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
        >,
    ) {
        let this = this.const_cast();
        {
            std_filesystem_path::u32string(LvalueRef::bind(this.clone()), __return.clone())
        };
        return;
    }
    pub fn u8string(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        __return.write(((*this.upgrade().deref()).pathname_).clone());
        return;
    }
    pub fn generic_u8string(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        __return.write(((*this.upgrade().deref()).pathname_).clone());
        return;
    }
    pub fn compare_57(this: LvalueRef<Const<Self>>, s: LvalueRef<Const<Vec<i8>>>) -> i32 {
        let this = this.const_cast();
        let s = s.const_cast();
        return {
            temporary!(__tmp_23: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = this.clone();
                temporary!(
                    __tmp_23,
                    std_filesystem_path::constructor_5(
                        __tmp_23.as_pointer(),
                        LvalueRef::bind((s).clone()),
                        std_filesystem_path_format_auto_format
                    )
                );
                std_filesystem_path::compare_56(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(__tmp_23.as_pointer()),
                )
            }
        };
    }
    pub fn compare_58(
        this: LvalueRef<Const<Self>>,
        mut s: std_basic_string_view_char__std_char_traits_char__,
    ) -> i32 {
        let this = this.const_cast();
        return {
            temporary!(__tmp_24: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = this.clone();
                temporary!(
                    __tmp_24,
                    std_filesystem_path::constructor_6(
                        __tmp_24.as_pointer(),
                        (s).clone(),
                        std_filesystem_path_format_auto_format
                    )
                );
                std_filesystem_path::compare_56(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(__tmp_24.as_pointer()),
                )
            }
        };
    }
    pub fn compare_59(this: LvalueRef<Const<Self>>, mut s: Ptr<i8>) -> i32 {
        let this = this.const_cast();
        return {
            temporary!(__tmp_25: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = this.clone();
                temporary!(
                    __tmp_25,
                    std_filesystem_path::constructor_7(
                        __tmp_25.as_pointer(),
                        (s).clone(),
                        std_filesystem_path_format_auto_format
                    )
                );
                std_filesystem_path::compare_56(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(__tmp_25.as_pointer()),
                )
            }
        };
    }
    pub fn root_name(this: LvalueRef<Const<Self>>, __return: Ptr<std_filesystem_path>) {
        let this = this.const_cast();
        std_filesystem_path::constructor_1(__return.clone());
        return;
    }
    pub fn root_directory(this: LvalueRef<Const<Self>>, __return: Ptr<std_filesystem_path>) {
        let this = this.const_cast();
        if { std_filesystem_path::has_root_directory(LvalueRef::bind(this.clone())) } {
            std_filesystem_path::constructor_7(
                __return.clone(),
                Ptr::<i8>::from_string_literal(b"/"),
                std_filesystem_path_format_auto_format,
            );
        } else {
            std_filesystem_path::constructor_1(__return.clone());
        };
        return;
    }
    pub fn root_path(this: LvalueRef<Const<Self>>, __return: Ptr<std_filesystem_path>) {
        let this = this.const_cast();
        {
            std_filesystem_path::root_directory(LvalueRef::bind(this.clone()), __return.clone())
        };
        return;
    }
    pub fn relative_path(this: LvalueRef<Const<Self>>, __return: Ptr<std_filesystem_path>) {
        let this = this.const_cast();
        {
            temporary!(__tmp_26: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_filesystem_path::constructor_4(
                __return.clone(),
                RvalueRef::bind(temporary!(
                    __tmp_26 = Rc::new(RefCell::new({
                        let mut __tmp_27 = {
                            {
                                std_filesystem_path::relative_position(LvalueRef::bind(
                                    this.clone(),
                                ))
                            }
                        };
                        let mut __tmp1 = ((*this.upgrade().deref()).pathname_)[(__tmp_27)
                            ..::std::cmp::min(
                                (__tmp_27).saturating_add(usize::MAX),
                                ((*this.upgrade().deref()).pathname_)
                                    .len()
                                    .saturating_sub(1),
                            )]
                            .to_vec();
                        __tmp1.push(0);
                        __tmp1
                    }))
                )),
                std_filesystem_path_format_auto_format,
            )
        };
        return;
    }
    pub fn parent_path(this: LvalueRef<Const<Self>>, __return: Ptr<std_filesystem_path>) {
        let this = this.const_cast();
        if !({ std_filesystem_path::has_relative_path(LvalueRef::bind(this.clone())) }) {
            __return.write((*this.upgrade().deref()).clone());
            return;
        }
        let mut end: usize =
            { std_filesystem_path::filename_position(LvalueRef::bind(this.clone())) };
        'loop_: while (end > 0_usize)
            && (((vec_elem!(this, pathname_, (end).wrapping_sub(1_usize)).read()) as i32)
                == (('/' as i8) as i32))
        {
            end.prefix_dec();
        }
        {
            temporary!(__tmp_28: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            if (end == 0_usize)
                && ({ std_filesystem_path::has_root_directory(LvalueRef::bind(this.clone())) })
            {
                std_filesystem_path::constructor_7(
                    __return.clone(),
                    Ptr::<i8>::from_string_literal(b"/"),
                    std_filesystem_path_format_auto_format,
                );
            } else {
                std_filesystem_path::constructor_4(
                    __return.clone(),
                    RvalueRef::bind(temporary!(
                        __tmp_28 = Rc::new(RefCell::new({
                            let mut __tmp1 = ((*this.upgrade().deref()).pathname_)[(0_usize)
                                ..::std::cmp::min(
                                    (0_usize).saturating_add(end),
                                    ((*this.upgrade().deref()).pathname_)
                                        .len()
                                        .saturating_sub(1),
                                )]
                                .to_vec();
                            __tmp1.push(0);
                            __tmp1
                        }))
                    )),
                    std_filesystem_path_format_auto_format,
                );
            }
        };
        return;
    }
    pub fn filename(this: LvalueRef<Const<Self>>, __return: Ptr<std_filesystem_path>) {
        let this = this.const_cast();
        {
            temporary!(__tmp_29: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_filesystem_path::constructor_4(
                __return.clone(),
                RvalueRef::bind(temporary!(
                    __tmp_29 = Rc::new(RefCell::new({
                        let mut __tmp_30 = {
                            {
                                std_filesystem_path::filename_position(LvalueRef::bind(
                                    this.clone(),
                                ))
                            }
                        };
                        let mut __tmp1 = ((*this.upgrade().deref()).pathname_)[(__tmp_30)
                            ..::std::cmp::min(
                                (__tmp_30).saturating_add(usize::MAX),
                                ((*this.upgrade().deref()).pathname_)
                                    .len()
                                    .saturating_sub(1),
                            )]
                            .to_vec();
                        __tmp1.push(0);
                        __tmp1
                    }))
                )),
                std_filesystem_path_format_auto_format,
            )
        };
        return;
    }
    pub fn stem(this: LvalueRef<Const<Self>>, __return: Ptr<std_filesystem_path>) {
        let this = this.const_cast();
        let mut start: usize =
            { std_filesystem_path::filename_position(LvalueRef::bind(this.clone())) };
        let mut end: usize =
            { std_filesystem_path::extension_position(LvalueRef::bind(this.clone())) };
        {
            temporary!(__tmp_31: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_filesystem_path::constructor_4(
                __return.clone(),
                RvalueRef::bind(temporary!(
                    __tmp_31 = Rc::new(RefCell::new(if end == usize::MAX {
                        {
                            let mut __tmp1 = ((*this.upgrade().deref()).pathname_)[(start)
                                ..::std::cmp::min(
                                    (start).saturating_add(usize::MAX),
                                    ((*this.upgrade().deref()).pathname_)
                                        .len()
                                        .saturating_sub(1),
                                )]
                                .to_vec();
                            __tmp1.push(0);
                            __tmp1
                        }
                    } else {
                        {
                            let mut __tmp1 = ((*this.upgrade().deref()).pathname_)[(start)
                                ..::std::cmp::min(
                                    (start).saturating_add((end).wrapping_sub(start)),
                                    ((*this.upgrade().deref()).pathname_)
                                        .len()
                                        .saturating_sub(1),
                                )]
                                .to_vec();
                            __tmp1.push(0);
                            __tmp1
                        }
                    }))
                )),
                std_filesystem_path_format_auto_format,
            )
        };
        return;
    }
    pub fn extension(this: LvalueRef<Const<Self>>, __return: Ptr<std_filesystem_path>) {
        let this = this.const_cast();
        let mut start: usize =
            { std_filesystem_path::extension_position(LvalueRef::bind(this.clone())) };
        {
            temporary!(__tmp_32: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            if start == usize::MAX {
                std_filesystem_path::constructor_1(__return.clone());
            } else {
                std_filesystem_path::constructor_4(
                    __return.clone(),
                    RvalueRef::bind(temporary!(
                        __tmp_32 = Rc::new(RefCell::new({
                            let mut __tmp1 = ((*this.upgrade().deref()).pathname_)[(start)
                                ..::std::cmp::min(
                                    (start).saturating_add(usize::MAX),
                                    ((*this.upgrade().deref()).pathname_)
                                        .len()
                                        .saturating_sub(1),
                                )]
                                .to_vec();
                            __tmp1.push(0);
                            __tmp1
                        }))
                    )),
                    std_filesystem_path_format_auto_format,
                );
            }
        };
        return;
    }
    pub fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ((*this.upgrade().deref()).pathname_).len() <= 1;
    }
    pub fn has_root_name(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return false;
    }
    pub fn has_root_directory(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (!(((*this.upgrade().deref()).pathname_).len() <= 1))
            && (((vec_elem!(this, pathname_, 0_usize).read()) as i32) == (('/' as i8) as i32));
    }
    pub fn has_root_path(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return { std_filesystem_path::has_root_directory(LvalueRef::bind(this.clone())) };
    }
    pub fn has_relative_path(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({ std_filesystem_path::relative_position(LvalueRef::bind(this.clone())) })
            != (((*this.upgrade().deref()).pathname_).len() - 1);
    }
    pub fn has_parent_path(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return {
            temporary!(__tmp_33: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                std_filesystem_path::empty(LvalueRef::bind(temporary!(__tmp_33, {
                    std_filesystem_path::parent_path(
                        LvalueRef::bind(this.clone()),
                        __tmp_33.as_pointer(),
                    )
                })))
            })
        };
    }
    pub fn has_filename(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({ std_filesystem_path::filename_position(LvalueRef::bind(this.clone())) })
            != (((*this.upgrade().deref()).pathname_).len() - 1);
    }
    pub fn has_stem(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return { std_filesystem_path::has_filename(LvalueRef::bind(this.clone())) };
    }
    pub fn has_extension(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({ std_filesystem_path::extension_position(LvalueRef::bind(this.clone())) })
            != usize::MAX;
    }
    pub fn is_absolute(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return { std_filesystem_path::has_root_directory(LvalueRef::bind(this.clone())) };
    }
    pub fn is_relative(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !({ std_filesystem_path::has_root_directory(LvalueRef::bind(this.clone())) });
    }
    pub fn lexically_proximate(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<std_filesystem_path>,
        base: LvalueRef<Const<std_filesystem_path>>,
    ) {
        let this = this.const_cast();
        let base = base.const_cast();
        object!(result, std_filesystem_path, |result| ({
            std_filesystem_path::lexically_relative(
                LvalueRef::bind(this.clone()),
                result.clone(),
                LvalueRef::bind((base).clone()),
            )
        }));
        __return.write(
            if { std_filesystem_path::empty(LvalueRef::bind(result.as_pointer())) } {
                (*this.upgrade().deref()).clone()
            } else {
                (*result.borrow()).clone()
            },
        );
        return;
    }
    pub fn __cpp2rust_quoted(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        let result: Value<Vec<i8>> = Rc::new(RefCell::new(
            vec!['\"' as i8; (1_usize) as usize]
                .iter()
                .cloned()
                .chain(std::iter::once(0))
                .collect::<Vec<_>>(),
        ));
        let _dtor_result = DestroyGuard::new(&result);
        {
            let mut i: usize = 0_usize;
            'loop_: while i < (((*this.upgrade().deref()).pathname_).len() - 1) {
                'for_body: {
                    if (((vec_elem!(this, pathname_, i).read()) as i32) == (('\"' as i8) as i32))
                        || (((vec_elem!(this, pathname_, i).read()) as i32)
                            == (('\\' as i8) as i32))
                    {
                        result.with_mut(|__b0| {
                            (*__b0).pop();
                            (*__b0).push('\\' as i8);
                            (*__b0).push(0)
                        });
                    }
                    {
                        let mut __tmp_34 = { vec_elem!(this, pathname_, i).read() };
                        result.with_mut(|__b0| {
                            (*__b0).pop();
                            (*__b0).push(__tmp_34);
                            (*__b0).push(0)
                        })
                    };
                }
                i.prefix_inc();
            }
        }
        result.with_mut(|__b0| {
            (*__b0).pop();
            (*__b0).push('\"' as i8);
            (*__b0).push(0)
        });
        __return.write((*result.borrow_mut()).take_chars());
        return;
    }
    fn filename_position(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        let mut separator: usize =
            ((*this.upgrade().deref()).pathname_).rfind_chars(&['/' as i8], usize::MAX);
        return if separator == usize::MAX {
            0_usize
        } else {
            (separator).wrapping_add(1_usize)
        };
    }
    fn extension_position(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        let mut start: usize =
            { std_filesystem_path::filename_position(LvalueRef::bind(this.clone())) };
        let mut dot: usize =
            ((*this.upgrade().deref()).pathname_).rfind_chars(&['.' as i8], usize::MAX);
        if (dot == usize::MAX)
            || (dot <= start)
            || ((dot == (start).wrapping_add(1_usize))
                && (((vec_elem!(this, pathname_, start).read()) as i32) == (('.' as i8) as i32))
                && ((dot).wrapping_add(1_usize)
                    == (((*this.upgrade().deref()).pathname_).len() - 1)))
        {
            return usize::MAX;
        }
        return dot;
    }
    fn relative_position(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        let mut position: usize = 0_usize;
        'loop_: while (position < (((*this.upgrade().deref()).pathname_).len() - 1))
            && (((vec_elem!(this, pathname_, position).read()) as i32) == (('/' as i8) as i32))
        {
            position.prefix_inc();
        }
        return position;
    }
    fn __cpp2rust_encode(
        __return: Ptr<Vec<i8>>,
        s: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) {
        let s = s.const_cast();
        let result: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_result = DestroyGuard::new(&result);
        {
            let mut i: usize = 0_usize;
            'loop_: while { i }
                < {
                    {
                        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size ( LvalueRef::bind((s ).clone()) , )
                    }
                }
            {
                'for_body: {
                    let mut c : u32 =   ((  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ :: operator_index_49 ( LvalueRef::bind((s ).clone()) , i , ) }   ).const_cast().read()) as u32   ;
                    if c < 128_u32 {
                        result.with_mut(|__b0| {
                            (*__b0).pop();
                            (*__b0).push(c as i8);
                            (*__b0).push(0)
                        });
                        break 'for_body;
                    }
                    if c < 2048_u32 {
                        result.with_mut(|__b0| {
                            (*__b0).pop();
                            (*__b0).push((192_u32 | (c >> 6)) as i8);
                            (*__b0).push(0)
                        });
                    } else {
                        if c < 65536_u32 {
                            result.with_mut(|__b0| {
                                (*__b0).pop();
                                (*__b0).push((224_u32 | (c >> 12)) as i8);
                                (*__b0).push(0)
                            });
                        } else {
                            result.with_mut(|__b0| {
                                (*__b0).pop();
                                (*__b0).push((240_u32 | (c >> 18)) as i8);
                                (*__b0).push(0)
                            });
                            result.with_mut(|__b0| {
                                (*__b0).pop();
                                (*__b0).push((128_u32 | ((c >> 12) & 63_u32)) as i8);
                                (*__b0).push(0)
                            });
                        }
                        result.with_mut(|__b0| {
                            (*__b0).pop();
                            (*__b0).push((128_u32 | ((c >> 6) & 63_u32)) as i8);
                            (*__b0).push(0)
                        });
                    }
                    result.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).push((128_u32 | (c & 63_u32)) as i8);
                        (*__b0).push(0)
                    });
                }
                i.prefix_inc();
            }
        }
        __return.write((*result.borrow_mut()).take_chars());
        return;
    }
    fn __cpp2rust_decode(
        __return: Ptr<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        s: LvalueRef<Const<Vec<i8>>>,
    ) {
        let s = s.const_cast();
        let result: Ptr<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        > = __return.clone();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1(
            __return.clone(),
        );
        let _returned_result = ::libcc2rs::ReturnGuard::new({
            let __object = __return.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
            }
        });
        let mut i: usize = 0_usize;
        'loop_: while { i } < { (*s.upgrade().deref()).len() - 1 } {
            let mut first: u32 = ((index!(s, i).read()) as u8) as u32;
            let mut length: usize = if first < 128_u32 {
                1
            } else {
                if first < 224_u32 {
                    2
                } else {
                    if first < 240_u32 { 3 } else { 4 }
                }
            } as usize;
            let mut c: u32 = if length == 1_usize {
                first
            } else {
                first & (255_u32 >> ((length).wrapping_add(1_usize)))
            };
            {
                let mut j: usize = 1_usize;
                'loop_: while (j < length)
                    && ({ (i).wrapping_add(j) } < { (*s.upgrade().deref()).len() - 1 })
                {
                    'for_body: {
                        c = { c << 6 } | {
                            (((index!(s, (i).wrapping_add(j)).read()) as u8) as u32) & 63_u32
                        };
                    }
                    j.prefix_inc();
                }
            }
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind((result ).clone()) ,   c as i32   , )
            });
            i = { (i).wrapping_add(length) };
        }
        _returned_result.release();
        return;
    }
}
impl MoveAssignable for std_filesystem_path {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_filesystem_path>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if this != (other) {
            {
                field!(this, pathname_)
                    .write(field!(other, pathname_).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
            };
            field!(other, pathname_).with_mut(|__b0| {
                (*__b0).clear();
                (*__b0).push(0)
            });
        }
        return LvalueRef::bind((this).clone());
    }
}
pub fn operator_eq_49(
    a: LvalueRef<Const<std_filesystem_path_iterator>>,
    b: LvalueRef<Const<std_filesystem_path_iterator>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ field!(a, path_).cloned() } == { field!(b, path_).cloned() })
        && ({ field!(a, position_).read() } == { field!(b, position_).read() });
}
pub fn operator_ne_50(
    a: LvalueRef<Const<std_filesystem_path_iterator>>,
    b: LvalueRef<Const<std_filesystem_path_iterator>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return !({ operator_eq_49(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct std_filesystem_path_iterator {
    #[offset(0)]
    #[byte_size(8)]
    path_: Ptr<std_filesystem_path>,
    #[offset(8)]
    position_: usize,
    #[offset(16)]
    #[byte_size(32)]
    element_: std_filesystem_path,
}
impl std_filesystem_path_iterator {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, path_).write(Ptr::<std_filesystem_path>::null());
        field!(this, position_).write(0_usize);
        std_filesystem_path::constructor_1(field_ptr!(this, element_));
    }
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<std_filesystem_path>, mut position: usize) {
        field!(this, path_).write((p).clone());
        field!(this, position_).write(position);
        std_filesystem_path::constructor_1(field_ptr!(this, element_));
        {
            std_filesystem_path_iterator::load(LvalueRef::bind(this.clone()))
        };
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_filesystem_path>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, element_));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<std_filesystem_path> {
        let this = this.const_cast();
        return field_ptr!(this, element_);
    }
    pub fn operator_inc_5(this: LvalueRef<Self>) -> LvalueRef<std_filesystem_path_iterator> {
        let this = this.as_pointer();
        let s: Ptr<Vec<i8>> =
            ({ std_filesystem_path::native(LvalueRef::bind(field!(this, path_).cloned())) })
                .const_cast();
        let mut size: usize = (*s.upgrade().deref()).len() - 1;
        if (field!(this, position_).read() < size)
            && (((index!(s, field!(this, position_).read()).read()) as i32) != (('/' as i8) as i32))
        {
            field!(this, position_).write({
                (*s.upgrade().deref()).find_chars(&['/' as i8], field!(this, position_).read())
            });
            if field!(this, position_).read() == usize::MAX {
                field!(this, position_).write((size).wrapping_add(1_usize));
            } else {
                {
                    std_filesystem_path_iterator::skip_separators(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((s).clone()),
                    )
                };
            }
        } else if field!(this, position_).read() < size {
            {
                std_filesystem_path_iterator::skip_separators(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((s).clone()),
                )
            };
            if field!(this, position_).read() == size {
                field!(this, position_).write((size).wrapping_add(1_usize));
            }
        } else {
            field!(this, position_).write((size).wrapping_add(1_usize));
        }
        ({ std_filesystem_path_iterator::load(LvalueRef::bind(this.clone())) });
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_6(
        this: LvalueRef<Self>,
        __return: Ptr<std_filesystem_path_iterator>,
        mut _a0: i32,
    ) {
        let this = this.as_pointer();
        let old: Ptr<std_filesystem_path_iterator> = __return.clone();
        __return.write((*this.upgrade().deref()).clone());
        let _returned_old = ::libcc2rs::ReturnGuard::new({
            let __object = __return.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
            }
        });
        std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind((this).clone()));
        _returned_old.release();
        return;
    }
    pub fn operator_dec_7(this: LvalueRef<Self>) -> LvalueRef<std_filesystem_path_iterator> {
        let this = this.as_pointer();
        let s: Ptr<Vec<i8>> =
            ({ std_filesystem_path::native(LvalueRef::bind(field!(this, path_).cloned())) })
                .const_cast();
        let mut end: usize = field!(this, position_).read();
        if ({ end } > { (*s.upgrade().deref()).len() - 1 }) {
            end = (*s.upgrade().deref()).len() - 1;
            if (((index!(s, (end).wrapping_sub(1_usize)).read()) as i32) == (('/' as i8) as i32))
                && ({
                    std_filesystem_path::has_relative_path(LvalueRef::bind(
                        field!(this, path_).cloned(),
                    ))
                })
            {
                field!(this, position_).write(end);
                {
                    std_filesystem_path_iterator::load(LvalueRef::bind(this.clone()))
                };
                return LvalueRef::bind((this).clone());
            }
        }
        'loop_: while (end > 0_usize)
            && (((index!(s, (end).wrapping_sub(1_usize)).read()) as i32) == (('/' as i8) as i32))
        {
            end.prefix_dec();
        }
        'loop_: while (end > 0_usize)
            && (((index!(s, (end).wrapping_sub(1_usize)).read()) as i32) != (('/' as i8) as i32))
        {
            end.prefix_dec();
        }
        field!(this, position_).write(end);
        {
            std_filesystem_path_iterator::load(LvalueRef::bind(this.clone()))
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_dec_8(
        this: LvalueRef<Self>,
        __return: Ptr<std_filesystem_path_iterator>,
        mut _a0: i32,
    ) {
        let this = this.as_pointer();
        let old: Ptr<std_filesystem_path_iterator> = __return.clone();
        __return.write((*this.upgrade().deref()).clone());
        let _returned_old = ::libcc2rs::ReturnGuard::new({
            let __object = __return.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
            }
        });
        std_filesystem_path_iterator::operator_dec_7(LvalueRef::bind((this).clone()));
        _returned_old.release();
        return;
    }
    fn skip_separators(this: LvalueRef<Self>, s: LvalueRef<Const<Vec<i8>>>) {
        let this = this.as_pointer();
        let s = s.const_cast();
        'loop_: while ({ field!(this, position_).read() } < { (*s.upgrade().deref()).len() - 1 })
            && (((index!(s, field!(this, position_).read()).read()) as i32) == (('/' as i8) as i32))
        {
            field!(this, position_).with_mut(|__v| {
                __v.prefix_inc();
            });
        }
    }
    fn load(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let s: Ptr<Vec<i8>> =
            ({ std_filesystem_path::native(LvalueRef::bind(field!(this, path_).cloned())) })
                .const_cast();
        if { field!(this, position_).read() } >= { (*s.upgrade().deref()).len() - 1 } {
            {
                std_filesystem_path::clear(LvalueRef::bind(field_ptr!(this, element_)))
            };
        } else if ((index!(s, field!(this, position_).read()).read()) as i32)
            == (('/' as i8) as i32)
        {
            std_filesystem_path::operator_assign_22(
                LvalueRef::bind(field_ptr!(this, element_)),
                Ptr::<i8>::from_string_literal(b"/"),
            );
        } else {
            let mut end: usize =
                (*s.upgrade().deref()).find_chars(&['/' as i8], field!(this, position_).read());
            if end == usize::MAX {
                end = (*s.upgrade().deref()).len() - 1;
            }
            {
                temporary!(__tmp_35: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_35 = Rc::new(RefCell::new({
                            let mut __tmp_36 = { field!(this, position_).read() };
                            let mut __tmp1 = (*s.upgrade().deref())[(__tmp_36)
                                ..::std::cmp::min(
                                    (__tmp_36).saturating_add(
                                        (end).wrapping_sub(field!(this, position_).read()),
                                    ),
                                    (*s.upgrade().deref()).len().saturating_sub(1),
                                )]
                                .to_vec();
                            __tmp1.push(0);
                            __tmp1
                        }))
                    );
                    std_filesystem_path::operator_assign_20(
                        LvalueRef::bind(field_ptr!(this, element_)),
                        RvalueRef::bind(__tmp_35.as_pointer()),
                    )
                }
            };
        }
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_filesystem_path_iterator>) {
        let _a0 = _a0.as_pointer();
        field!(this, path_).write({ (*_a0.upgrade().deref()).path_.clone() });
        field!(this, position_).write({ (*_a0.upgrade().deref()).position_ });
        std_filesystem_path::constructor_3(
            field_ptr!(this, element_),
            RvalueRef::bind(field_ptr!(_a0, element_)),
        );
    }
}
impl IteratorTraits for std_filesystem_path_iterator {
    type DifferenceType = isize;
    type ValueType = std_filesystem_path;
    type Pointer = Ptr<std_filesystem_path>;
    type Reference = LvalueRef<Const<std_filesystem_path>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl std_filesystem_path {
    pub fn begin(this: LvalueRef<Const<Self>>, __return: Ptr<std_filesystem_path_iterator>) {
        let this = this.const_cast();
        std_filesystem_path_iterator::constructor_2(
            __return.clone(),
            (this).clone(),
            if { std_filesystem_path::empty(LvalueRef::bind(this.clone())) } {
                1
            } else {
                0
            } as usize,
        );
        return;
    }
}
impl std_filesystem_path {
    pub fn end(this: LvalueRef<Const<Self>>, __return: Ptr<std_filesystem_path_iterator>) {
        let this = this.const_cast();
        std_filesystem_path_iterator::constructor_2(__return.clone(), (this).clone(), {
            (((*this.upgrade().deref()).pathname_).len() - 1).wrapping_add(1_usize)
        });
        return;
    }
}
impl std_filesystem_path {
    pub fn compare_56(
        this: LvalueRef<Const<Self>>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) -> i32 {
        let this = this.const_cast();
        let p = p.const_cast();
        if { ({ std_filesystem_path::has_root_directory(LvalueRef::bind(this.clone())) }) as i32 }
            != {
                ({ std_filesystem_path::has_root_directory(LvalueRef::bind((p).clone())) }) as i32
            }
        {
            return if { std_filesystem_path::has_root_directory(LvalueRef::bind(this.clone())) } {
                1
            } else {
                -1_i32
            };
        }
        object!(a, std_filesystem_path_iterator, |a| ({
            std_filesystem_path::begin(LvalueRef::bind(this.clone()), a.clone())
        }));
        object!(b, std_filesystem_path_iterator, |b| ({
            std_filesystem_path::begin(LvalueRef::bind((p).clone()), b.clone())
        }));
        object!(a_end, std_filesystem_path_iterator, |a_end| ({
            std_filesystem_path::end(LvalueRef::bind(this.clone()), a_end.clone())
        }));
        object!(b_end, std_filesystem_path_iterator, |b_end| ({
            std_filesystem_path::end(LvalueRef::bind((p).clone()), b_end.clone())
        }));
        'loop_: while ({
            operator_ne_50(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(a_end.as_pointer()),
            )
        }) && ({
            operator_ne_50(
                LvalueRef::bind(b.as_pointer()),
                LvalueRef::bind(b_end.as_pointer()),
            )
        }) {
            let mut order: i32 = (*({
                std_filesystem_path::native(LvalueRef::bind({
                    std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(a.as_pointer()))
                }))
            })
            .const_cast()
            .upgrade()
            .deref())
            .compare_chars(
                (*({
                    std_filesystem_path::native(LvalueRef::bind({
                        std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(
                            b.as_pointer(),
                        ))
                    }))
                })
                .const_cast()
                .upgrade()
                .deref())
                .chars(),
            ) as i32;
            if order != 0 {
                return order;
            }
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(a.as_pointer()));
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(b.as_pointer()));
        }
        return if {
            operator_ne_50(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(a_end.as_pointer()),
            )
        } {
            1
        } else {
            if {
                operator_ne_50(
                    LvalueRef::bind(b.as_pointer()),
                    LvalueRef::bind(b_end.as_pointer()),
                )
            } {
                -1_i32
            } else {
                0
            }
        };
    }
}
impl std_filesystem_path {
    pub fn lexically_normal(this: LvalueRef<Const<Self>>, __return: Ptr<std_filesystem_path>) {
        let this = this.const_cast();
        if { std_filesystem_path::empty(LvalueRef::bind(this.clone())) } {
            std_filesystem_path::constructor_1(__return.clone());
            return;
        }
        let mut absolute: bool =
            { std_filesystem_path::has_root_directory(LvalueRef::bind(this.clone())) };
        object!(mut names, CxxVector<Vec<i8>>, |names| CxxVector::construct(
            names,
            ()
        ));
        let mut is_directory: bool = false;
        {
            object!(it, std_filesystem_path_iterator, |it| ({
                std_filesystem_path::begin(LvalueRef::bind(this.clone()), it.clone())
            }));
            'loop_: while {
                temporary!(__tmp_37: Value<std_filesystem_path_iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(__tmp_37, {
                        std_filesystem_path::end(
                            LvalueRef::bind(this.clone()),
                            __tmp_37.as_pointer(),
                        )
                    });
                    operator_ne_50(
                        LvalueRef::bind(it.as_pointer()),
                        LvalueRef::bind(__tmp_37.as_pointer()),
                    )
                }
            } {
                'for_body: {
                    let name: Ptr<Vec<i8>> = ({
                        std_filesystem_path::native(LvalueRef::bind({
                            std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(
                                it.as_pointer(),
                            ))
                        }))
                    })
                    .const_cast();
                    if (Ptr::<i8>::from_string_literal(b"/")).with_c_str(|__s| {
                        (*name.upgrade().deref())
                            [..(*name.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    }) {
                        break 'for_body;
                    }
                    if ((*name.upgrade().deref()).len() <= 1)
                        || ((Ptr::<i8>::from_string_literal(b".")).with_c_str(|__s| {
                            (*name.upgrade().deref())
                                [..(*name.upgrade().deref()).len().saturating_sub(1)]
                                == *__s
                        }))
                    {
                        is_directory = true;
                    } else if (Ptr::<i8>::from_string_literal(b"..")).with_c_str(|__s| {
                        (*name.upgrade().deref())
                            [..(*name.upgrade().deref()).len().saturating_sub(1)]
                            != *__s
                    }) {
                        CxxVector::push_back(&mut names, ((name).clone()).bind_lvalue_const());
                        is_directory = false;
                    } else if (!((names).empty()))
                        && (match ((names).back(),) {
                            (__tmp_38,) => {
                                (Ptr::<i8>::from_string_literal(b"..")).with_c_str(|__s| {
                                    (*__tmp_38.upgrade().deref())
                                        [..(*__tmp_38.upgrade().deref()).len().saturating_sub(1)]
                                        != *__s
                                })
                            }
                        })
                    {
                        CxxVector::pop_back(&mut names);
                        is_directory = true;
                    } else if !(absolute) {
                        CxxVector::push_back(&mut names, ((name).clone()).bind_lvalue_const());
                        is_directory = false;
                    }
                }
                std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(it.as_pointer()));
            }
        }
        let result: Value<Vec<i8>> = Rc::new(RefCell::new({
            let mut __bytes = (if absolute {
                Ptr::<i8>::from_string_literal(b"/")
            } else {
                Ptr::<i8>::from_string_literal(b"")
            })
            .to_c_bytes();
            __bytes.push(0);
            __bytes
        }));
        let _dtor_result = DestroyGuard::new(&result);
        {
            let mut i: usize = 0_usize;
            'loop_: while i < (names).size() {
                'for_body: {
                    if i > 0_usize {
                        result.with_mut(|__b0| {
                            (*__b0).pop();
                            (*__b0).push('/' as i8);
                            (*__b0).push(0)
                        });
                    }
                    {
                        let mut __tmp_39 = { (*(names).element(i).upgrade().deref()).clone() };
                        (*result.borrow_mut()).append_chars((__tmp_39).chars());
                    };
                }
                i.prefix_inc();
            }
        }
        if (is_directory)
            && (!((names).empty()))
            && (match ((names).back(),) {
                (__tmp_40,) => (Ptr::<i8>::from_string_literal(b"..")).with_c_str(|__s| {
                    (*__tmp_40.upgrade().deref())
                        [..(*__tmp_40.upgrade().deref()).len().saturating_sub(1)]
                        != *__s
                }),
            })
        {
            result.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push('/' as i8);
                (*__b0).push(0)
            });
        }
        if (*result.borrow()).len() <= 1 {
            std_filesystem_path::constructor_7(
                __return.clone(),
                Ptr::<i8>::from_string_literal(b"."),
                std_filesystem_path_format_auto_format,
            );
        } else {
            std_filesystem_path::constructor_5(
                __return.clone(),
                LvalueRef::bind(result.as_pointer()),
                std_filesystem_path_format_auto_format,
            );
        };
        return;
    }
}
impl std_filesystem_path {
    pub fn lexically_relative(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<std_filesystem_path>,
        base: LvalueRef<Const<std_filesystem_path>>,
    ) {
        let this = this.const_cast();
        let base = base.const_cast();
        if { ({ std_filesystem_path::is_absolute(LvalueRef::bind(this.clone())) }) as i32 } != {
            ({ std_filesystem_path::is_absolute(LvalueRef::bind((base).clone())) }) as i32
        } {
            std_filesystem_path::constructor_1(__return.clone());
            return;
        }
        object!(a, std_filesystem_path_iterator, |a| ({
            std_filesystem_path::begin(LvalueRef::bind(this.clone()), a.clone())
        }));
        object!(b, std_filesystem_path_iterator, |b| ({
            std_filesystem_path::begin(LvalueRef::bind((base).clone()), b.clone())
        }));
        object!(a_end, std_filesystem_path_iterator, |a_end| ({
            std_filesystem_path::end(LvalueRef::bind(this.clone()), a_end.clone())
        }));
        object!(b_end, std_filesystem_path_iterator, |b_end| ({
            std_filesystem_path::end(LvalueRef::bind((base).clone()), b_end.clone())
        }));
        'loop_: while ({
            operator_ne_50(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(a_end.as_pointer()),
            )
        }) && ({
            operator_ne_50(
                LvalueRef::bind(b.as_pointer()),
                LvalueRef::bind(b_end.as_pointer()),
            )
        }) && ({
            operator_eq_4(
                LvalueRef::bind(
                    ({
                        std_filesystem_path_iterator::operator_deref(LvalueRef::bind(
                            a.as_pointer(),
                        ))
                    })
                    .const_cast(),
                ),
                LvalueRef::bind(
                    ({
                        std_filesystem_path_iterator::operator_deref(LvalueRef::bind(
                            b.as_pointer(),
                        ))
                    })
                    .const_cast(),
                ),
            )
        }) {
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(a.as_pointer()));
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(b.as_pointer()));
        }
        if ({
            operator_eq_49(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(a_end.as_pointer()),
            )
        }) && ({
            operator_eq_49(
                LvalueRef::bind(b.as_pointer()),
                LvalueRef::bind(b_end.as_pointer()),
            )
        }) {
            std_filesystem_path::constructor_7(
                __return.clone(),
                Ptr::<i8>::from_string_literal(b"."),
                std_filesystem_path_format_auto_format,
            );
            return;
        }
        let mut depth: i32 = 0;
        'loop_: while {
            operator_ne_50(
                LvalueRef::bind(b.as_pointer()),
                LvalueRef::bind(b_end.as_pointer()),
            )
        } {
            'for_body: {
                if match (({
                    std_filesystem_path::native(LvalueRef::bind({
                        std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(
                            b.as_pointer(),
                        ))
                    }))
                })
                .const_cast(),)
                {
                    (__tmp_41,) => (Ptr::<i8>::from_string_literal(b"..")).with_c_str(|__s| {
                        (*__tmp_41.upgrade().deref())
                            [..(*__tmp_41.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    }),
                } {
                    depth.prefix_dec();
                } else if (!({
                    std_filesystem_path::empty(LvalueRef::bind({
                        std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(
                            b.as_pointer(),
                        ))
                    }))
                })) && (match (({
                    std_filesystem_path::native(LvalueRef::bind({
                        std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(
                            b.as_pointer(),
                        ))
                    }))
                })
                .const_cast(),)
                {
                    (__tmp_42,) => (Ptr::<i8>::from_string_literal(b".")).with_c_str(|__s| {
                        (*__tmp_42.upgrade().deref())
                            [..(*__tmp_42.upgrade().deref()).len().saturating_sub(1)]
                            != *__s
                    }),
                }) {
                    depth.prefix_inc();
                }
            }
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(b.as_pointer()));
        }
        if (depth == 0)
            && (({
                operator_eq_49(
                    LvalueRef::bind(a.as_pointer()),
                    LvalueRef::bind(a_end.as_pointer()),
                )
            }) || ({
                std_filesystem_path::empty(LvalueRef::bind({
                    std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(a.as_pointer()))
                }))
            }))
        {
            std_filesystem_path::constructor_7(
                __return.clone(),
                Ptr::<i8>::from_string_literal(b"."),
                std_filesystem_path_format_auto_format,
            );
            return;
        }
        let result: Ptr<std_filesystem_path> = __return.clone();
        std_filesystem_path::constructor_1(__return.clone());
        let _returned_result = ::libcc2rs::ReturnGuard::new({
            let __object = __return.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
            }
        });
        if depth >= 0 {
            'loop_: while depth > 0 {
                'for_body: {
                    {
                        temporary!(__tmp_43: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            temporary!(
                                __tmp_43,
                                std_filesystem_path::constructor_7(
                                    __tmp_43.as_pointer(),
                                    Ptr::<i8>::from_string_literal(b".."),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            std_filesystem_path::operator_div_assign(
                                LvalueRef::bind((result).clone()),
                                LvalueRef::bind(__tmp_43.as_pointer()),
                            )
                        }
                    };
                }
                depth.prefix_dec();
            }
            'loop_: while {
                operator_ne_50(
                    LvalueRef::bind(a.as_pointer()),
                    LvalueRef::bind(a_end.as_pointer()),
                )
            } {
                'for_body: {
                    std_filesystem_path::operator_div_assign(
                        LvalueRef::bind((result).clone()),
                        LvalueRef::bind(
                            ({
                                std_filesystem_path_iterator::operator_deref(LvalueRef::bind(
                                    a.as_pointer(),
                                ))
                            })
                            .const_cast(),
                        ),
                    );
                }
                std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(a.as_pointer()));
            }
        }
        _returned_result.release();
        return;
    }
}
pub fn swap_51(a: LvalueRef<std_filesystem_path>, b: LvalueRef<std_filesystem_path>) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    {
        std_filesystem_path::swap(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    };
}
pub fn hash_value_3(p: LvalueRef<Const<std_filesystem_path>>) -> usize {
    let p = p.const_cast();
    let mut seed: usize = 0_usize;
    {
        object!(it, std_filesystem_path_iterator, |it| ({
            std_filesystem_path::begin(LvalueRef::bind((p).clone()), it.clone())
        }));
        'loop_: while {
            temporary!(__tmp_44: Value<std_filesystem_path_iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_44, {
                    std_filesystem_path::end(LvalueRef::bind((p).clone()), __tmp_44.as_pointer())
                });
                operator_ne_50(
                    LvalueRef::bind(it.as_pointer()),
                    LvalueRef::bind(__tmp_44.as_pointer()),
                )
            }
        } {
            'for_body: {
                seed ^= (((StringHash::hash(
                    &(*({
                        std_filesystem_path::native(LvalueRef::bind({
                            std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(
                                it.as_pointer(),
                            ))
                        }))
                    })
                    .const_cast()
                    .upgrade()
                    .deref()),
                ))
                .wrapping_add(2654435769_usize))
                .wrapping_add(seed << 6))
                .wrapping_add(seed >> 2);
            }
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(it.as_pointer()));
        }
    }
    return seed;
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
impl std___cpp2rust_tree_node_std_filesystem_path_ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<std_filesystem_path>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        field!(this, value).write((*args.upgrade().deref()).clone());
    }
}
impl std___cpp2rust_tree_node_std_filesystem_path_ {
    pub fn constructor_1_2(this: Ptr<Self>, args: RvalueRef<std_filesystem_path>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        std_filesystem_path::constructor_3(
            field_ptr!(this, value),
            RvalueRef::bind((args).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(64)]
pub struct std___cpp2rust_tree_node_std_filesystem_path_ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(32)]
    pub value: std_filesystem_path,
}
impl std___cpp2rust_tree_node_std_filesystem_path_ {
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_filesystem_path_>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base.clone() });
        std_filesystem_path::constructor_3(
            field_ptr!(this, value),
            RvalueRef::bind(field_ptr!(_a0, value)),
        );
    }
}
pub fn __cpp2rust_tree_next_52(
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
pub fn __cpp2rust_tree_previous_53(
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
pub fn __cpp2rust_tree_replace_54(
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
pub fn __cpp2rust_tree_rotate_left_55(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, right).cloned();
    field!(link, right).write(field!(up, left).cloned());
    if !((field!(up, left).cloned()).is_null()) {
        field!(field!(up, left).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_54((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_56(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, left).cloned();
    field!(link, left).write(field!(up, right).cloned());
    if !((field!(up, right).cloned()).is_null()) {
        field!(field!(up, right).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_54((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_57(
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
                    __cpp2rust_tree_rotate_left_55((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_right_56((header).clone(), (grandparent).clone())
            };
        } else {
            if { (link).clone() } == { field!(parent, left).cloned() } {
                {
                    __cpp2rust_tree_rotate_right_56((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_left_55((header).clone(), (grandparent).clone())
            };
        }
    }
    field!(field!(header, parent).cloned(), red).write(false);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_filesystem_path__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_filesystem_path__true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_filesystem_path>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (field!(this, __link_).cloned()).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_filesystem_path_>(offset_of_field!(
                    std___cpp2rust_tree_node_std_filesystem_path_,
                    __base
                ))
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_filesystem_path__true_> {
        let this = this.as_pointer();
        let __rhs = { __cpp2rust_tree_next_52(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_filesystem_path__true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_filesystem_path__true_ =
            (*this.upgrade().deref()).clone();
        let __rhs = { __cpp2rust_tree_next_52(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_filesystem_path__true_ {
    type DifferenceType = isize;
    type ValueType = std_filesystem_path;
    type Pointer = Ptr<std_filesystem_path>;
    type Reference = LvalueRef<Const<std_filesystem_path>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_filesystem_path__true_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_filesystem_path__true_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
pub fn operator_ne_58(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_filesystem_path__true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_filesystem_path__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_std_filesystem_path_,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<std_filesystem_path>,
}
impl std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ { pub  fn constructor_7(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<std_filesystem_path> >, ) { let values = values.as_pointer(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_std_filesystem_path_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() );   { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::insert_43_const_class_std_filesystem_path_ptr_0 ( LvalueRef::bind(this.clone()) ,  { ( *values.upgrade().deref()  ).begin() }  ,  { ( *values.upgrade().deref()  ).end() }  , ) }   ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(field!(other, compare_).read() );   { __cpp2rust_copied_14 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(field!(other, header_).cloned() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, compare_).write(field!(other, compare_).read() ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
  { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__reset ( LvalueRef::bind((other ).clone()) , ) }   ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_filesystem_path__true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_filesystem_path__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_filesystem_path__true_::constructor_2(__v.as_pointer(), field!(field!(this , header_).cloned() , left).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_filesystem_path__true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_filesystem_path__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_filesystem_path__true_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
  { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<std_filesystem_path >>, ) -> std___cpp2rust_tree_iterator_std_filesystem_path__true_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_filesystem_path__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_filesystem_path__true_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__lower_bound_81_class_std_filesystem_path ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_filesystem_path_ > , ) { let this = this.const_cast();   { __cpp2rust_delete_12 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_15 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_filesystem_path__true_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_45: Value<std___cpp2rust_tree_iterator_std_filesystem_path__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_45 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::end_21 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_58 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_45.as_pointer() ) , ) }   } { 'for_body: {   { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__insert_hint ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ,   { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__new_77_class_std_filesystem_path ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_tree_iterator_std_filesystem_path__true_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).const_cast() ) , ) }   , ) }   ;
} std___cpp2rust_tree_iterator_std_filesystem_path__true_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<std_filesystem_path >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_filesystem_path_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_filesystem_path_>(offset_of_field!(std___cpp2rust_tree_node_std_filesystem_path_, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_filesystem_path >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left =   { std_less_std_filesystem_path_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ;
link = if left { field!(link , left).cloned() } else { field!(link , right).cloned() } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if  { (parent ).clone() } == { field!(field!(this , header_).cloned() , left).cloned()  }  { return parent ;
} previous =   { __cpp2rust_tree_previous_53 ( (parent ).clone() , ) }   ;
} return if   { std_less_std_filesystem_path_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__key ( previous , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_filesystem_path_ > , ) -> std___cpp2rust_tree_iterator_std_filesystem_path__true_ { let this = this.as_pointer(); let mut left : bool = (  { (parent ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_std_filesystem_path_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_filesystem_path_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__key ( (parent ).clone() , ) }   ).const_cast() ) , ) }   ) ;
;
;
  { __cpp2rust_tree_insert_57 ( field!(this , header_).cloned() , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_filesystem_path__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_filesystem_path__true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_filesystem_path__true_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_filesystem_path_ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_filesystem_path_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_filesystem_path__true_ =   { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_std_filesystem_path_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
  { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( (position ).clone() )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_filesystem_path__true_ , mut node : Ptr< std___cpp2rust_tree_node_std_filesystem_path_ > , ) -> std___cpp2rust_tree_iterator_std_filesystem_path__true_ { let this = this.as_pointer(); { return { temporary!(__tmp_46: Value<(Value<std___cpp2rust_tree_iterator_std_filesystem_path__true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_46,   { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_46.as_pointer() , node , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(this , header_).cloned() , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(field!(this , header_).cloned() , left) .write( field!(this , header_).cloned() ) ;
field!(field!(this , header_).cloned() , right) .write( field!(this , header_).cloned() ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) {   { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__destroy ( LvalueRef::bind(this.clone()) , field!(link , right).cloned() , ) }   ;
let mut left : Ptr< std___cpp2rust_tree_link > = field!(link , left).cloned() ;
;
;
  { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_filesystem_path_>(offset_of_field!(std___cpp2rust_tree_node_std_filesystem_path_, __base))) , ) }   ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (  { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__new_77_const_class_std_filesystem_path_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_filesystem_path_>(offset_of_field!(std___cpp2rust_tree_node_std_filesystem_path_, __base))) , value) ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( field!(from , red).read() ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs =   { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__copy ( LvalueRef::bind(this.clone()) , field!(from , right).cloned() , (link ).clone() , ) }   ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = field!(from , left).cloned() ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if   field!(other, size_).read() == 0_usize   { ;
return ;
;
} let __rhs =   { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__copy ( LvalueRef::bind(this.clone()) , field!(field!(other, header_).cloned() , parent).cloned() , field!(this , header_).cloned() , ) }   ;
field!(field!(this , header_).cloned() , parent) .write( __rhs ) ;
field!(field!(this , header_).cloned() , left) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , left) .write( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ) ;
} field!(field!(this , header_).cloned() , right) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , right) .write( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ) ;
} field!(this , size_) .write( field!(other, size_).read() ) ;
} pub fn insert_43_const_class_std_filesystem_path_ptr_0 ( this: LvalueRef<Self> , mut first : Ptr< std_filesystem_path > , mut last : Ptr< std_filesystem_path > , ) { let this = this.as_pointer(); 'loop_: while  { (first ).clone() } != { (last ).clone() }  {   { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__insert_hint ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ,   { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__new_77_const_class_std_filesystem_path_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (first ).clone() ) , ) }   , ) }   ;
first . prefix_inc () ;
} } fn __new_77_const_class_std_filesystem_path_ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<std_filesystem_path >>, ) -> Ptr< std___cpp2rust_tree_node_std_filesystem_path_ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_7 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_class_std_filesystem_path ( this: LvalueRef<Const<Self>> , args: RvalueRef<std_filesystem_path >, ) -> Ptr< std___cpp2rust_tree_node_std_filesystem_path_ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_9 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __lower_bound_81_class_std_filesystem_path ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_filesystem_path >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! (   { std_less_std_filesystem_path_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__key ( (link ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
field!(this , header_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , compare_) .write( field!(other, compare_).read() ) ;
  { __cpp2rust_copy_allocator_18 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_16 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_17 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else {   { std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} field!(this , compare_) .write( field!(other, compare_).read() ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_set_std_filesystem_path__std_less_std_filesystem_path___std_allocator_std_filesystem_path__ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_ , }
impl
    std_set_std_filesystem_path__std_less_std_filesystem_path___std_allocator_std_filesystem_path__
{
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_set_std_filesystem_path__std_less_std_filesystem_path___std_allocator_std_filesystem_path__ >>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std_set_std_filesystem_path__std_less_std_filesystem_path___std_allocator_std_filesystem_path__ >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_11(
        this: Ptr<Self>,
        __a0: ParameterObject<CxxInitializerList<std_filesystem_path>>,
    ) {
        let __a0 = __a0.as_pointer();
        std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::constructor_7(field_ptr!(this, __base), ParameterObject::bind(__a0) ) ;
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_unordered_set_std_filesystem_path__std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path__ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_ , }
impl std_unordered_set_std_filesystem_path__std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path__ { pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_unordered_set_std_filesystem_path__std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path__ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::constructor_13(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_unordered_set_std_filesystem_path__std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path__ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::constructor_15(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_13(this: Ptr<Self>, __a0: ParameterObject<CxxInitializerList<std_filesystem_path> >, mut __a1: usize , __a2: LvalueRef<Const<std_hash_std_filesystem_path_ >>, __a3: LvalueRef<Const<std_equal_to_std_filesystem_path_ >>, __a4: LvalueRef<Const<CxxAllocator<std_filesystem_path> >>, ) { let __a0 = __a0.as_pointer(); let __a2 = __a2.const_cast(); let __a3 = __a3.const_cast(); let __a4 = __a4.const_cast(); std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::constructor_9(field_ptr!(this, __base), ParameterObject::bind(__a0) , __a1 , LvalueRef::bind((__a2 ).clone() ), LvalueRef::bind((__a3 ).clone() ), LvalueRef::bind((__a4 ).clone() )) ;
} }
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        temporary!(__tmp_48: Value<Box<[ Ptr< i8 > ]> > = Rc::new(RefCell::new((0..32).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_47: Value<CxxInitializerList<Ptr< i8 >> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<CxxInitializerList<Ptr<i8>>> = temporary!(
            __tmp_47 = Rc::new(RefCell::new(CxxInitializerList::new(
                temporary!(
                    __tmp_48 = Rc::new(RefCell::new(Box::<[_]>::from([
                        Ptr::<i8>::from_string_literal(b""),
                        Ptr::<i8>::from_string_literal(b"/"),
                        Ptr::<i8>::from_string_literal(b"a"),
                        Ptr::<i8>::from_string_literal(b"/a"),
                        Ptr::<i8>::from_string_literal(b"a/"),
                        Ptr::<i8>::from_string_literal(b"a/b"),
                        Ptr::<i8>::from_string_literal(b"/a/b/c.txt"),
                        Ptr::<i8>::from_string_literal(b"a//b"),
                        Ptr::<i8>::from_string_literal(b"//a//b//"),
                        Ptr::<i8>::from_string_literal(b".."),
                        Ptr::<i8>::from_string_literal(b"."),
                        Ptr::<i8>::from_string_literal(b"a/.."),
                        Ptr::<i8>::from_string_literal(b"a/../"),
                        Ptr::<i8>::from_string_literal(b"a/./b/../c"),
                        Ptr::<i8>::from_string_literal(b"../a"),
                        Ptr::<i8>::from_string_literal(b"../../a/b/.."),
                        Ptr::<i8>::from_string_literal(b"/.."),
                        Ptr::<i8>::from_string_literal(b"/../a"),
                        Ptr::<i8>::from_string_literal(b"./"),
                        Ptr::<i8>::from_string_literal(b"./a"),
                        Ptr::<i8>::from_string_literal(b"a/b/../.."),
                        Ptr::<i8>::from_string_literal(b"a/b/../../.."),
                        Ptr::<i8>::from_string_literal(b".bashrc"),
                        Ptr::<i8>::from_string_literal(b"a."),
                        Ptr::<i8>::from_string_literal(b"a.b.c"),
                        Ptr::<i8>::from_string_literal(b"..a"),
                        Ptr::<i8>::from_string_literal(b"dir.d/file"),
                        Ptr::<i8>::from_string_literal(b"dir/.hidden.txt"),
                        Ptr::<i8>::from_string_literal(b"a/b/."),
                        Ptr::<i8>::from_string_literal(b"/a/b/../"),
                        Ptr::<i8>::from_string_literal(b"a/../.."),
                        Ptr::<i8>::from_string_literal(b"../"),
                    ])))
                )
                .decay(),
                32
            )))
        );
        let __begin1: Value<Ptr<Ptr<i8>>> =
            Rc::new(RefCell::new({ (*__range1.upgrade().deref()).begin() }));
        let __end1: Value<Ptr<Ptr<i8>>> =
            Rc::new(RefCell::new({ (*__range1.upgrade().deref()).end() }));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut s: Ptr<i8> = (*__begin1.borrow()).read();
            object!(
                p,
                std_filesystem_path::constructor_7(
                    (s).clone(),
                    std_filesystem_path_format_auto_format
                )
            );
            {
                temporary!(__tmp_64: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_65: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_66: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_67: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_68: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_69: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_70: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                match (match (match (match (match (match (match (match (match ((  { let _os: Ptr<Stream>  = match ((  { let _os: Ptr<Stream>  = match ((  { let _os: Ptr<Stream>  = match ((  { let _os: Ptr<Stream>  = match ((  { let _os: Ptr<Stream>  = match ((  { let _os: Ptr<Stream>  = match ((  { let _os: Ptr<Stream>  = { { {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(   '[' as i8    ));} ;
 {let __bytes = (s ).to_c_u8_bytes(); libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));} } ;
 {let __bytes = (Ptr::<i8 >::from_string_literal(b"] root=" ) ).to_c_u8_bytes(); libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));libcc2rs::cout() } } ; temporary!(__tmp_64,   { std_filesystem_path::root_path ( LvalueRef::bind(p .as_pointer() ) , __tmp_64.as_pointer() , ) }   ); operator_shl_44 ( LvalueRef ::bind ( _os ) , LvalueRef ::bind ( __tmp_64.as_pointer() ) , ) }   ).as_pointer() ,) { (__tmp_63,) => { {let __bytes = (Ptr::<i8 >::from_string_literal(b" rel=" ) ).to_c_u8_bytes(); __tmp_63.with_mut(|__v: &mut Stream| __v.put_str(&__bytes));(__tmp_63 ).clone()} } } ; temporary!(__tmp_65,   { std_filesystem_path::relative_path ( LvalueRef::bind(p .as_pointer() ) , __tmp_65.as_pointer() , ) }   ); operator_shl_44 ( LvalueRef ::bind ( _os ) , LvalueRef ::bind ( __tmp_65.as_pointer() ) , ) }   ).as_pointer() ,) { (__tmp_62,) => { {let __bytes = (Ptr::<i8 >::from_string_literal(b" parent=" ) ).to_c_u8_bytes(); __tmp_62.with_mut(|__v: &mut Stream| __v.put_str(&__bytes));(__tmp_62 ).clone()} } } ; temporary!(__tmp_66,   { std_filesystem_path::parent_path ( LvalueRef::bind(p .as_pointer() ) , __tmp_66.as_pointer() , ) }   ); operator_shl_44 ( LvalueRef ::bind ( _os ) , LvalueRef ::bind ( __tmp_66.as_pointer() ) , ) }   ).as_pointer() ,) { (__tmp_61,) => { {let __bytes = (Ptr::<i8 >::from_string_literal(b" name=" ) ).to_c_u8_bytes(); __tmp_61.with_mut(|__v: &mut Stream| __v.put_str(&__bytes));(__tmp_61 ).clone()} } } ; temporary!(__tmp_67,   { std_filesystem_path::filename ( LvalueRef::bind(p .as_pointer() ) , __tmp_67.as_pointer() , ) }   ); operator_shl_44 ( LvalueRef ::bind ( _os ) , LvalueRef ::bind ( __tmp_67.as_pointer() ) , ) }   ).as_pointer() ,) { (__tmp_60,) => { {let __bytes = (Ptr::<i8 >::from_string_literal(b" stem=" ) ).to_c_u8_bytes(); __tmp_60.with_mut(|__v: &mut Stream| __v.put_str(&__bytes));(__tmp_60 ).clone()} } } ; temporary!(__tmp_68,   { std_filesystem_path::stem ( LvalueRef::bind(p .as_pointer() ) , __tmp_68.as_pointer() , ) }   ); operator_shl_44 ( LvalueRef ::bind ( _os ) , LvalueRef ::bind ( __tmp_68.as_pointer() ) , ) }   ).as_pointer() ,) { (__tmp_59,) => { {let __bytes = (Ptr::<i8 >::from_string_literal(b" ext=" ) ).to_c_u8_bytes(); __tmp_59.with_mut(|__v: &mut Stream| __v.put_str(&__bytes));(__tmp_59 ).clone()} } } ; temporary!(__tmp_69,   { std_filesystem_path::extension ( LvalueRef::bind(p .as_pointer() ) , __tmp_69.as_pointer() , ) }   ); operator_shl_44 ( LvalueRef ::bind ( _os ) , LvalueRef ::bind ( __tmp_69.as_pointer() ) , ) }   ).as_pointer() ,) { (__tmp_58,) => { {let __bytes = (Ptr::<i8 >::from_string_literal(b" norm=" ) ).to_c_u8_bytes(); __tmp_58.with_mut(|__v: &mut Stream| __v.put_str(&__bytes));(__tmp_58 ).clone()} } } ; temporary!(__tmp_70,   { std_filesystem_path::lexically_normal ( LvalueRef::bind(p .as_pointer() ) , __tmp_70.as_pointer() , ) }   ); operator_shl_44 ( LvalueRef ::bind ( _os ) , LvalueRef ::bind ( __tmp_70.as_pointer() ) , ) }   ).as_pointer() ,) { (__tmp_57,) => { {__tmp_57.with_mut(|__v: &mut Stream| __v.put(   ' ' as i8    ));(__tmp_57 ).clone()} } } , {   { std_filesystem_path::is_absolute ( LvalueRef::bind(p .as_pointer() ) , ) }    },) { (__tmp_56, mut __tmp_71,) => { {__tmp_56.with_mut(|__v: &mut Stream| __v.put( __tmp_71  ));(__tmp_56 ).clone()} } } , {   { std_filesystem_path::has_root_directory ( LvalueRef::bind(p .as_pointer() ) , ) }    },) { (__tmp_55, mut __tmp_72,) => { {__tmp_55.with_mut(|__v: &mut Stream| __v.put( __tmp_72  ));(__tmp_55 ).clone()} } } , {   { std_filesystem_path::has_relative_path ( LvalueRef::bind(p .as_pointer() ) , ) }    },) { (__tmp_54, mut __tmp_73,) => { {__tmp_54.with_mut(|__v: &mut Stream| __v.put( __tmp_73  ));(__tmp_54 ).clone()} } } , {   { std_filesystem_path::has_parent_path ( LvalueRef::bind(p .as_pointer() ) , ) }    },) { (__tmp_53, mut __tmp_74,) => { {__tmp_53.with_mut(|__v: &mut Stream| __v.put( __tmp_74  ));(__tmp_53 ).clone()} } } , {   { std_filesystem_path::has_filename ( LvalueRef::bind(p .as_pointer() ) , ) }    },) { (__tmp_52, mut __tmp_75,) => { {__tmp_52.with_mut(|__v: &mut Stream| __v.put( __tmp_75  ));(__tmp_52 ).clone()} } } , {   { std_filesystem_path::has_stem ( LvalueRef::bind(p .as_pointer() ) , ) }    },) { (__tmp_51, mut __tmp_76,) => { {__tmp_51.with_mut(|__v: &mut Stream| __v.put( __tmp_76  ));(__tmp_51 ).clone()} } } , {   { std_filesystem_path::has_extension ( LvalueRef::bind(p .as_pointer() ) , ) }    },) { (__tmp_50, mut __tmp_77,) => { {__tmp_50.with_mut(|__v: &mut Stream| __v.put( __tmp_77  ));(__tmp_50 ).clone()} } } ,) { (__tmp_49,) => { {let __bytes = (Ptr::<i8 >::from_string_literal(b" {" ) ).to_c_u8_bytes(); __tmp_49.with_mut(|__v: &mut Stream| __v.put_str(&__bytes));} } }
            };
            {
                object!(__begin2, std_filesystem_path_iterator, |__begin2| ({
                    std_filesystem_path::begin(LvalueRef::bind(p.as_pointer()), __begin2.clone())
                }));
                object!(__end2, std_filesystem_path_iterator, |__end2| ({
                    std_filesystem_path::end(LvalueRef::bind(p.as_pointer()), __end2.clone())
                }));
                'loop_: while {
                    operator_ne_50(
                        LvalueRef::bind(__begin2.as_pointer()),
                        LvalueRef::bind(__end2.as_pointer()),
                    )
                } {
                    'for_body: {
                        let e: Ptr<std_filesystem_path> = ({
                            std_filesystem_path_iterator::operator_deref(LvalueRef::bind(
                                __begin2.as_pointer(),
                            ))
                        })
                        .const_cast();
                        {
                            {
                                let mut __tmp_78 = {
                                    {
                                        let __v: Value<Vec<i8>> =
                                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                        {
                                            std_filesystem_path::string(
                                                LvalueRef::bind((e).clone()),
                                                __v.as_pointer(),
                                            )
                                        };
                                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                    }
                                };
                                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                    __v.put_str(&string_bytes(&__tmp_78))
                                });
                            };
                            {
                                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('|' as i8));
                            }
                        };
                    }
                    std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(
                        __begin2.as_pointer(),
                    ));
                }
            }
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b"}")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            };
            object!(it, std_filesystem_path_iterator, |it| ({
                std_filesystem_path::end(LvalueRef::bind(p.as_pointer()), it.clone())
            }));
            'loop_: while {
                temporary!(__tmp_79: Value<std_filesystem_path_iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(__tmp_79, {
                        std_filesystem_path::begin(
                            LvalueRef::bind(p.as_pointer()),
                            __tmp_79.as_pointer(),
                        )
                    });
                    operator_ne_50(
                        LvalueRef::bind(it.as_pointer()),
                        LvalueRef::bind(__tmp_79.as_pointer()),
                    )
                }
            } {
                std_filesystem_path_iterator::operator_dec_7(LvalueRef::bind(it.as_pointer()));
                {
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| {
                            __v.put_str(&string_bytes(
                                &(*({
                                    std_filesystem_path::native(LvalueRef::bind({
                                        std_filesystem_path_iterator::operator_arrow(
                                            LvalueRef::bind(it.as_pointer()),
                                        )
                                    }))
                                })
                                .const_cast()
                                .upgrade()
                                .deref()),
                            ))
                        });
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(';' as i8));
                    }
                };
            }
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            };
        }
    }
    let all: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Ptr::<i8>::from_string_literal(b""),
        Ptr::<i8>::from_string_literal(b"/"),
        Ptr::<i8>::from_string_literal(b"a"),
        Ptr::<i8>::from_string_literal(b"a/"),
        Ptr::<i8>::from_string_literal(b"/b"),
        Ptr::<i8>::from_string_literal(b"b/c"),
        Ptr::<i8>::from_string_literal(b"../x"),
        Ptr::<i8>::from_string_literal(b"."),
    ])));
    {
        let __begin1: Value<Ptr<Ptr<i8>>> = Rc::new(RefCell::new(all.decay()));
        let __end1: Value<Ptr<Ptr<i8>>> =
            Rc::new(RefCell::new(all.decay().offset((8_i64) as isize)));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut a: Ptr<i8> = (*__begin1.borrow()).read();
            {
                let __begin2: Value<Ptr<Ptr<i8>>> = Rc::new(RefCell::new(all.decay()));
                let __end2: Value<Ptr<Ptr<i8>>> =
                    Rc::new(RefCell::new(all.decay().offset((8_i64) as isize)));
                'loop_: for _ in Iterator::new(
                    (__begin2.as_pointer()).bind_lvalue(),
                    (__end2.as_pointer()).bind_lvalue_const(),
                ) {
                    let mut b: Ptr<i8> = (*__begin2.borrow()).read();
                    object!(
                        x,
                        std_filesystem_path::constructor_7(
                            (a).clone(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    object!(
                        y,
                        std_filesystem_path::constructor_7(
                            (b).clone(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    {
                        temporary!(__tmp_84: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_88: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_89: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        match (({
                            let _os: Ptr<Stream> = ({
                                let _os: Ptr<Stream> = match (
                                    match (
                                        match (
                                            ({
                                                temporary!(
                                                    __tmp_84,
                                                    operator_div_39(
                                                        __tmp_84.as_pointer(),
                                                        LvalueRef::bind(x.as_pointer()),
                                                        LvalueRef::bind(y.as_pointer()),
                                                    )
                                                );
                                                operator_shl_44(
                                                    LvalueRef::bind(libcc2rs::cout()),
                                                    LvalueRef::bind(__tmp_84.as_pointer()),
                                                )
                                            })
                                            .as_pointer(),
                                            {
                                                ({
                                                    std_filesystem_path::compare_56(
                                                        LvalueRef::bind(x.as_pointer()),
                                                        LvalueRef::bind(y.as_pointer()),
                                                    )
                                                }) < 0
                                            },
                                        ) {
                                            (__tmp_83, mut __tmp_85) => {
                                                __tmp_83
                                                    .with_mut(|__v: &mut Stream| __v.put(__tmp_85));
                                                (__tmp_83).clone()
                                            }
                                        },
                                        {
                                            {
                                                operator_eq_4(
                                                    LvalueRef::bind(x.as_pointer()),
                                                    LvalueRef::bind(y.as_pointer()),
                                                )
                                            }
                                        },
                                    ) {
                                        (__tmp_82, mut __tmp_86) => {
                                            __tmp_82.with_mut(|__v: &mut Stream| __v.put(__tmp_86));
                                            (__tmp_82).clone()
                                        }
                                    },
                                    {
                                        {
                                            operator_lt_5(
                                                LvalueRef::bind(x.as_pointer()),
                                                LvalueRef::bind(y.as_pointer()),
                                            )
                                        }
                                    },
                                ) {
                                    (__tmp_81, mut __tmp_87) => {
                                        __tmp_81.with_mut(|__v: &mut Stream| __v.put(__tmp_87));
                                        (__tmp_81).clone()
                                    }
                                };
                                temporary!(__tmp_88, {
                                    std_filesystem_path::lexically_relative(
                                        LvalueRef::bind(x.as_pointer()),
                                        __tmp_88.as_pointer(),
                                        LvalueRef::bind(y.as_pointer()),
                                    )
                                });
                                operator_shl_44(
                                    LvalueRef::bind(_os),
                                    LvalueRef::bind(__tmp_88.as_pointer()),
                                )
                            })
                            .as_pointer();
                            temporary!(__tmp_89, {
                                std_filesystem_path::lexically_proximate(
                                    LvalueRef::bind(x.as_pointer()),
                                    __tmp_89.as_pointer(),
                                    LvalueRef::bind(y.as_pointer()),
                                )
                            });
                            operator_shl_44(
                                LvalueRef::bind(_os),
                                LvalueRef::bind(__tmp_89.as_pointer()),
                            )
                        })
                        .as_pointer(),)
                        {
                            (__tmp_80,) => {
                                __tmp_80.with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                            }
                        }
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
                    };
                }
            }
        }
    }
    object!(
        p,
        std_filesystem_path::constructor_7(
            Ptr::<i8>::from_string_literal(b"/usr/lib/foo.tar.gz"),
            std_filesystem_path_format_auto_format
        )
    );
    {
        temporary!(__tmp_91: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_92: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_93: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_94: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_95: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match ((  { operator_shl_44 ( LvalueRef ::bind ( (  { operator_shl_44 ( LvalueRef ::bind ( (  { operator_shl_44 ( LvalueRef ::bind ( (  { operator_shl_44 ( LvalueRef ::bind ( (  { operator_shl_44 ( LvalueRef ::bind ( (  { operator_shl_44 ( LvalueRef ::bind ( libcc2rs::cout() ) , LvalueRef ::bind ( (  { let __object = p .as_pointer() ; temporary!(__tmp_91, std_filesystem_path::constructor_7(__tmp_91.as_pointer(), Ptr::<i8 >::from_string_literal(b".xz" ) , std_filesystem_path_format_auto_format ) ); std_filesystem_path::replace_extension ( LvalueRef::bind(__object) , LvalueRef ::bind ( __tmp_91.as_pointer() ) , ) }   ).as_pointer() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { let __object = p .as_pointer() ; temporary!(__tmp_92, std_filesystem_path::constructor_7(__tmp_92.as_pointer(), Ptr::<i8 >::from_string_literal(b"zip" ) , std_filesystem_path_format_auto_format ) ); std_filesystem_path::replace_extension ( LvalueRef::bind(__object) , LvalueRef ::bind ( __tmp_92.as_pointer() ) , ) }   ).as_pointer() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { temporary!(__tmp_93, std_filesystem_path::constructor_1(__tmp_93.as_pointer()) ); std_filesystem_path::replace_extension ( LvalueRef::bind(p .as_pointer() ) , LvalueRef ::bind ( __tmp_93.as_pointer() ) , ) }   ).as_pointer() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { let __object = p .as_pointer() ; temporary!(__tmp_94, std_filesystem_path::constructor_7(__tmp_94.as_pointer(), Ptr::<i8 >::from_string_literal(b"bar" ) , std_filesystem_path_format_auto_format ) ); std_filesystem_path::replace_filename ( LvalueRef::bind(__object) , LvalueRef ::bind ( __tmp_94.as_pointer() ) , ) }   ).as_pointer() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { std_filesystem_path::remove_filename ( LvalueRef::bind(p .as_pointer() ) , ) }   ).as_pointer() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { let __object = p .as_pointer() ; temporary!(__tmp_95, std_filesystem_path::constructor_7(__tmp_95.as_pointer(), Ptr::<i8 >::from_string_literal(b"z" ) , std_filesystem_path_format_auto_format ) ); std_filesystem_path::replace_filename ( LvalueRef::bind(__object) , LvalueRef ::bind ( __tmp_95.as_pointer() ) , ) }   ).as_pointer() ) , ) }   ).as_pointer() ,) { (__tmp_90,) => { {__tmp_90.with_mut(|__v: &mut Stream| __v.put(   '\n' as i8    ));} } }
    };
    {
        temporary!(__tmp_96: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_97: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_filesystem_path::operator_add_assign_34(
            LvalueRef::bind(
                ({
                    let __object = ({
                        let __object = p.as_pointer();
                        temporary!(
                            __tmp_96,
                            std_filesystem_path::constructor_7(
                                __tmp_96.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"x"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        std_filesystem_path::append(
                            LvalueRef::bind(__object),
                            LvalueRef::bind(__tmp_96.as_pointer()),
                        )
                    })
                    .as_pointer();
                    temporary!(
                        __tmp_97,
                        std_filesystem_path::constructor_7(
                            __tmp_97.as_pointer(),
                            Ptr::<i8>::from_string_literal(b".c"),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    std_filesystem_path::concat(
                        LvalueRef::bind(__object),
                        LvalueRef::bind(__tmp_97.as_pointer()),
                    )
                })
                .as_pointer(),
            ),
            'c' as i8,
        )
    };
    {
        temporary!(__tmp_99: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_98: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_98,
                std_filesystem_path::constructor_4(
                    __tmp_98.as_pointer(),
                    RvalueRef::bind(temporary!(
                        __tmp_99 = Rc::new(RefCell::new({
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"y")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    )),
                    std_filesystem_path_format_auto_format
                )
            );
            std_filesystem_path::operator_div_assign(
                LvalueRef::bind(p.as_pointer()),
                LvalueRef::bind(__tmp_98.as_pointer()),
            )
        }
    };
    std_filesystem_path::operator_add_assign_32(LvalueRef::bind(p.as_pointer()), {
        let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            __v.as_pointer(),
            Ptr::<i8>::from_string_literal(b"zz"),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    });
    {
        temporary!(__tmp_103: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            match (
                ({
                    operator_shl_44(
                        LvalueRef::bind(libcc2rs::cout()),
                        LvalueRef::bind(p.as_pointer()),
                    )
                })
                .as_pointer(),
                {
                    ((*temporary!(__tmp_103, {
                        std_filesystem_path::string(
                            LvalueRef::bind(p.as_pointer()),
                            __tmp_103.as_pointer(),
                        )
                    })
                    .upgrade()
                    .deref())
                    .len()
                        - 1) as u64
                },
            ) {
                (__tmp_101, mut __tmp_102) => {
                    __tmp_101.with_mut(|__v: &mut Stream| __v.put(__tmp_102));
                    (__tmp_101).clone()
                }
            },
        ) {
            (__tmp_100,) => {
                __tmp_100.with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    {
        temporary!(__tmp_105: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_106: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (({
            let _os: Ptr<Stream> = ({
                temporary!(
                    __tmp_105,
                    std_filesystem_path::constructor_7(
                        __tmp_105.as_pointer(),
                        Ptr::<i8>::from_string_literal(b"a\"b\\c"),
                        std_filesystem_path_format_auto_format
                    )
                );
                operator_shl_44(
                    LvalueRef::bind(libcc2rs::cout()),
                    LvalueRef::bind(__tmp_105.as_pointer()),
                )
            })
            .as_pointer();
            temporary!(
                __tmp_106,
                std_filesystem_path::constructor_7(
                    __tmp_106.as_pointer(),
                    Ptr::<i8>::from_string_literal(b"sp ace"),
                    std_filesystem_path_format_auto_format
                )
            );
            operator_shl_44(
                LvalueRef::bind(_os),
                LvalueRef::bind(__tmp_106.as_pointer()),
            )
        })
        .as_pointer(),)
        {
            (__tmp_104,) => {
                __tmp_104.with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    object!(set,  std_set_std_filesystem_path__std_less_std_filesystem_path___std_allocator_std_filesystem_path__  , |set| { temporary!(__tmp_108: Value<Box<[ std_filesystem_path ]> > = Rc::new(RefCell::new((0..5).map(|_| ZeroInitialization::zero_init()).collect())));temporary!(__tmp_107: Value<CxxInitializerList<std_filesystem_path> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_set_std_filesystem_path__std_less_std_filesystem_path___std_allocator_std_filesystem_path__::constructor_11(set.clone(), ParameterObject::bind(temporary!(__tmp_107 = Rc::new(RefCell::new(CxxInitializerList::new( temporary!(__tmp_108, { std_filesystem_path::constructor_7(__tmp_108.as_pointer().decay().offset(0), Ptr::<i8 >::from_string_literal(b"b" ) , std_filesystem_path_format_auto_format ) ;
std_filesystem_path::constructor_7(__tmp_108.as_pointer().decay().offset(1), Ptr::<i8 >::from_string_literal(b"a/b" ) , std_filesystem_path_format_auto_format ) ;
std_filesystem_path::constructor_7(__tmp_108.as_pointer().decay().offset(2), Ptr::<i8 >::from_string_literal(b"a" ) , std_filesystem_path_format_auto_format ) ;
std_filesystem_path::constructor_7(__tmp_108.as_pointer().decay().offset(3), Ptr::<i8 >::from_string_literal(b"/a" ) , std_filesystem_path_format_auto_format ) ;
std_filesystem_path::constructor_7(__tmp_108.as_pointer().decay().offset(4), Ptr::<i8 >::from_string_literal(b"a/b/" ) , std_filesystem_path_format_auto_format ) ;
} ).decay()  , 5) )))) )  });
    {
        let __begin1: Value<std___cpp2rust_tree_iterator_std_filesystem_path__true_> = Rc::new(
            RefCell::new({
                std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::begin_18 ( LvalueRef::bind(field_ptr!(set .as_pointer() , __base) ) , )
            }),
        );
        let __end1: Value<std___cpp2rust_tree_iterator_std_filesystem_path__true_> = Rc::new(
            RefCell::new({
                std___cpp2rust_tree_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_less_std_filesystem_path___std_allocator_std_filesystem_path___true_::end_21 ( LvalueRef::bind(field_ptr!(set .as_pointer() , __base) ) , )
            }),
        );
        'loop_: while {
            operator_ne_58(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        } {
            'for_body: {
                let q: Ptr<std_filesystem_path> = ({
                    std___cpp2rust_tree_iterator_std_filesystem_path__true_::operator_deref(
                        LvalueRef::bind(__begin1.as_pointer()),
                    )
                })
                .const_cast();
                match (({
                    operator_shl_44(
                        LvalueRef::bind(libcc2rs::cout()),
                        LvalueRef::bind((q).clone()),
                    )
                })
                .as_pointer(),)
                {
                    (__tmp_109,) => {
                        __tmp_109.with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                    }
                };
            }
            std___cpp2rust_tree_iterator_std_filesystem_path__true_::operator_inc_6(
                LvalueRef::bind(__begin1.as_pointer()),
            );
        }
    }
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
    };
    object!(us,  std_unordered_set_std_filesystem_path__std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path__  , |us| { temporary!(__tmp_111: Value<Box<[ std_filesystem_path ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));temporary!(__tmp_110: Value<CxxInitializerList<std_filesystem_path> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_112: Value<std_hash_std_filesystem_path_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_113: Value<std_equal_to_std_filesystem_path_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_114: Value<CxxAllocator<std_filesystem_path> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_unordered_set_std_filesystem_path__std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path__::constructor_13(us.clone(), ParameterObject::bind(temporary!(__tmp_110 = Rc::new(RefCell::new(CxxInitializerList::new( temporary!(__tmp_111, { std_filesystem_path::constructor_7(__tmp_111.as_pointer().decay().offset(0), Ptr::<i8 >::from_string_literal(b"x" ) , std_filesystem_path_format_auto_format ) ;
std_filesystem_path::constructor_7(__tmp_111.as_pointer().decay().offset(1), Ptr::<i8 >::from_string_literal(b"y" ) , std_filesystem_path_format_auto_format ) ;
std_filesystem_path::constructor_7(__tmp_111.as_pointer().decay().offset(2), Ptr::<i8 >::from_string_literal(b"x" ) , std_filesystem_path_format_auto_format ) ;
} ).decay()  , 3) )))) , 0_usize , LvalueRef::bind(temporary!(__tmp_112 = Rc::new(RefCell::new(<std_hash_std_filesystem_path_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_113 = Rc::new(RefCell::new(<std_equal_to_std_filesystem_path_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_114 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))  });
    {
        temporary!(__tmp_119: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_121: Value<std_hash_std_filesystem_path_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_122: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_123: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_117 = {
                            ({
                                std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::size ( LvalueRef::bind(field_ptr!(us .as_pointer() , __base) ) , )
                            }) as u64
                        };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_117));
                        libcc2rs::cout()
                    },
                    {
                        ({
                            let __object = field_ptr!(us.as_pointer(), __base);
                            temporary!(
                                __tmp_119,
                                std_filesystem_path::constructor_7(
                                    __tmp_119.as_pointer(),
                                    Ptr::<i8>::from_string_literal(b"y"),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            std___cpp2rust_hash_table_std_filesystem_path__std_filesystem_path__std___cpp2rust_key_of_set_std_filesystem_path___std_hash_std_filesystem_path___std_equal_to_std_filesystem_path___std_allocator_std_filesystem_path___true_::count ( LvalueRef::bind(__object) , LvalueRef ::bind ( __tmp_119.as_pointer() ) , )
                        }) as u64
                    },
                ) {
                    (__tmp_116, mut __tmp_118) => {
                        __tmp_116.with_mut(|__v: &mut Stream| __v.put(__tmp_118));
                        (__tmp_116).clone()
                    }
                },
                {
                    ({
                        let __object = temporary!(
                            __tmp_121 =
                                Rc::new(RefCell::new(<std_hash_std_filesystem_path_>::default()))
                        );
                        temporary!(
                            __tmp_122,
                            std_filesystem_path::constructor_7(
                                __tmp_122.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"a//b"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        std_hash_std_filesystem_path_::operator_call(
                            LvalueRef::bind(__object),
                            LvalueRef::bind(__tmp_122.as_pointer()),
                        )
                    }) == ({
                        temporary!(
                            __tmp_123,
                            std_filesystem_path::constructor_7(
                                __tmp_123.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"a/b"),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        hash_value_3(LvalueRef::bind(__tmp_123.as_pointer()))
                    })
                },
            ) {
                (__tmp_115, mut __tmp_120) => {
                    __tmp_115.with_mut(|__v: &mut Stream| __v.put(__tmp_120));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    object!(str, Vec<i8>, |str| ({
        std_filesystem_path::to_Veci8(LvalueRef::bind(p.as_pointer()), str.clone())
    }));
    let mut cs: Ptr<i8> = { std_filesystem_path::c_str(LvalueRef::bind(p.as_pointer())) };
    {
        {
            {
                libcc2rs::cout()
                    .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&(*str.borrow()))));
            };
            {
                let __bytes = (cs).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    object!(
        q,
        std_filesystem_path::constructor_3(RvalueRef::bind(p.as_pointer()))
    );
    match (({
        operator_shl_44(
            LvalueRef::bind({
                let mut __tmp_125 =
                    { { std_filesystem_path::empty(LvalueRef::bind(p.as_pointer())) } };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_125));
                libcc2rs::cout()
            }),
            LvalueRef::bind(q.as_pointer()),
        )
    })
    .as_pointer(),)
    {
        (__tmp_124,) => {
            __tmp_124.with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    {
        swap_51(
            LvalueRef::bind(p.as_pointer()),
            LvalueRef::bind(q.as_pointer()),
        )
    };
    match (({
        operator_shl_44(
            LvalueRef::bind(
                ({
                    operator_shl_44(
                        LvalueRef::bind(libcc2rs::cout()),
                        LvalueRef::bind(p.as_pointer()),
                    )
                })
                .as_pointer(),
            ),
            LvalueRef::bind(q.as_pointer()),
        )
    })
    .as_pointer(),)
    {
        (__tmp_126,) => {
            __tmp_126.with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    let is: Value<Stream> = Rc::new(RefCell::new({
        temporary!(__tmp_127: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Stream::from_bytes(
            string_bytes(
                &(*temporary!(
                    __tmp_127 = Rc::new(RefCell::new({
                        let mut __bytes =
                            (Ptr::<i8>::from_string_literal(b"\"quoted \\\" name\" plain"))
                                .to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )
                .upgrade()
                .deref()),
            ),
            (Stream::IN) | Stream::IN,
        )
    }));
    let _dtor_is = DestroyGuard::new(&is);
    object!(r1, std_filesystem_path::constructor_1());
    object!(r2, std_filesystem_path::constructor_1());
    operator_shr_45(
        LvalueRef::bind(
            ({
                operator_shr_45(
                    LvalueRef::bind(is.as_pointer()),
                    LvalueRef::bind(r1.as_pointer()),
                )
            })
            .as_pointer(),
        ),
        LvalueRef::bind(r2.as_pointer()),
    );
    match (({
        operator_shl_44(
            LvalueRef::bind(
                ({
                    operator_shl_44(
                        LvalueRef::bind(libcc2rs::cout()),
                        LvalueRef::bind(r1.as_pointer()),
                    )
                })
                .as_pointer(),
            ),
            LvalueRef::bind(r2.as_pointer()),
        )
    })
    .as_pointer(),)
    {
        (__tmp_128,) => {
            __tmp_128.with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    object!(mut parts, CxxVector<std_filesystem_path>, |parts| {
        temporary!(__tmp_129: Value<std_filesystem_path_iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_130: Value<std_filesystem_path_iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::construct_range(
            parts,
            (temporary!(__tmp_129, {
                std_filesystem_path::begin(LvalueRef::bind(p.as_pointer()), __tmp_129.as_pointer())
            }))
            .bind_parameter_object(),
            (temporary!(__tmp_130, {
                std_filesystem_path::end(LvalueRef::bind(p.as_pointer()), __tmp_130.as_pointer())
            }))
            .bind_parameter_object(),
            (),
        )
    });
    {
        temporary!(__tmp_134: Value<std_filesystem_path_iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_135: Value<std_filesystem_path_iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                {
                    let mut __tmp_132 = { ((parts).size()) as u64 };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_132));
                    libcc2rs::cout()
                },
                {
                    ({
                        temporary!(__tmp_134, {
                            std_filesystem_path::begin(
                                LvalueRef::bind(p.as_pointer()),
                                __tmp_134.as_pointer(),
                            )
                        });
                        temporary!(__tmp_135, {
                            std_filesystem_path::end(
                                LvalueRef::bind(p.as_pointer()),
                                __tmp_135.as_pointer(),
                            )
                        });
                        distance_59(
                            ParameterObject::bind(__tmp_134.as_pointer()),
                            ParameterObject::bind(__tmp_135.as_pointer()),
                        )
                    }) as i64
                },
            ) {
                (__tmp_131, mut __tmp_133) => {
                    __tmp_131.with_mut(|__v: &mut Stream| __v.put(__tmp_133));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    {
        temporary!(__tmp_138: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_139: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_142: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_141: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                {
                    let mut __tmp_137 = {
                        {
                            temporary!(
                                __tmp_138,
                                std_filesystem_path::constructor_8(
                                    __tmp_138.as_pointer(),
                                    Ptr::<i32>::from_string_literal(&[
                                        119 as i32, 233 as i32, 0 as i32,
                                    ]),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            temporary!(
                                __tmp_139,
                                std_filesystem_path::constructor_7(
                                    __tmp_139.as_pointer(),
                                    Ptr::<i8>::from_string_literal(b"w\xc3\xa9"),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            operator_eq_4(
                                LvalueRef::bind(__tmp_138.as_pointer()),
                                LvalueRef::bind(__tmp_139.as_pointer()),
                            )
                        }
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_137));
                    libcc2rs::cout()
                },
                {
                    ({
                        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size ( LvalueRef::bind(temporary!(__tmp_141,   { std_filesystem_path::wstring ( LvalueRef::bind(temporary!(__tmp_142, std_filesystem_path::constructor_7(__tmp_142.as_pointer(), Ptr::<i8 >::from_string_literal(b"w\xc3\xa9" ) , std_filesystem_path_format_auto_format ) )) , __tmp_141.as_pointer() , ) }   )) , )
                    }) as u64
                },
            ) {
                (__tmp_136, mut __tmp_140) => {
                    __tmp_136.with_mut(|__v: &mut Stream| __v.put(__tmp_140));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    if {
        temporary!(__tmp_143: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({ std_filesystem_path::has_extension(LvalueRef::bind(p.as_pointer())) })
            && ({
                temporary!(
                    __tmp_143,
                    std_filesystem_path::constructor_7(
                        __tmp_143.as_pointer(),
                        Ptr::<i8>::from_string_literal(b"foo"),
                        std_filesystem_path_format_auto_format
                    )
                );
                operator_ne_40(
                    LvalueRef::bind(p.as_pointer()),
                    LvalueRef::bind(__tmp_143.as_pointer()),
                )
            })
    } {
        {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"ok")).to_c_u8_bytes();
            __bytes.push(b'\n');
            match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                true => __bytes.len() as i32,
                false => -1,
            }
        };
    }
    0
}
pub fn distance_between_60(
    first: ParameterObject<std_filesystem_path_iterator>,
    last: ParameterObject<std_filesystem_path_iterator>,
    _a2: InputIteratorTag,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let _a2: Value<InputIteratorTag> = Rc::new(RefCell::new(_a2));
    let mut n: isize = 0_isize;
    'loop_: while {
        operator_ne_50(
            LvalueRef::bind((first).clone()),
            LvalueRef::bind((last).clone()),
        )
    } {
        'for_body: {
            n.prefix_inc();
        }
        std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind((first).clone()));
    }
    return n;
}
pub fn distance_59(
    first: ParameterObject<std_filesystem_path_iterator>,
    last: ParameterObject<std_filesystem_path_iterator>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    return {
        temporary!(__tmp_144: Value<std_filesystem_path_iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_145: Value<std_filesystem_path_iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_144 = Rc::new(RefCell::new((*first.upgrade().deref()).clone())));
            temporary!(__tmp_145 = Rc::new(RefCell::new((*last.upgrade().deref()).clone())));
            distance_between_60(
                ParameterObject::bind(__tmp_144.as_pointer()),
                ParameterObject::bind(__tmp_145.as_pointer()),
                InputIteratorTag,
            )
        }
    };
}
pub fn basic_string_swap_48(self_: LvalueRef<Vec<i8>>, other: LvalueRef<Vec<i8>>) {
    let self_ = self_.as_pointer();
    let other = other.as_pointer();
    swap(
        ((self_).clone()).bind_lvalue(),
        ((other).clone()).bind_lvalue(),
    );
}
pub fn basic_string_construct_46(
    __return: Ptr<Vec<i8>>,
    view: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
    _a1: LvalueRef<Const<CxxAllocator<i8>>>,
) {
    let view = view.const_cast();
    let _a1 = _a1.const_cast();
    __return.write({
        let mut __tmp_146 = {
            {
                std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                    (view).clone(),
                ))
            }
        };
        let mut __tmp_147 = {
            {
                std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                    (view).clone(),
                ))
            }
        };
        let mut __v = Vec::with_capacity((__tmp_147) + 1);
        (__tmp_146).with_slice(__tmp_147, |__s| __v.extend_from_slice(__s));
        __v.push(0);
        __v
    });
    return;
}
pub fn basic_string_operator_PlusEqual_47(
    self_: LvalueRef<Vec<i8>>,
    view: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
) -> LvalueRef<Vec<i8>> {
    let self_ = self_.as_pointer();
    let view = view.const_cast();
    return LvalueRef::bind({
        let mut __tmp_148 = {
            {
                std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                    (view).clone(),
                ))
            }
        };
        let mut __tmp_149 = {
            {
                std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                    (view).clone(),
                ))
            }
        };
        let __s = (__tmp_148).with_slice(__tmp_149, |__s| __s.to_vec());
        self_.with_mut(|__v: &mut Vec<i8>| __v.append_chars(&__s));
        (self_).clone()
    });
}
pub fn char_traits_eq_25(a: LvalueRef<Const<i8>>, b: LvalueRef<Const<i8>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { (a.read()) as i32 } == { (b.read()) as i32 };
}
pub fn char_traits_eq_28(a: LvalueRef<Const<u16>>, b: LvalueRef<Const<u16>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { (a.read()) as i32 } == { (b.read()) as i32 };
}
pub fn char_traits_eq_30(a: LvalueRef<Const<u32>>, b: LvalueRef<Const<u32>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { a.read() } == { b.read() };
}
pub fn char_traits_eq_33(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { a.read() } == { b.read() };
}
impl Swappable for std___cpp2rust_tree_iterator_std_filesystem_path__true_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_filesystem_path__true_
{
    type IndirectionResult = LvalueRef<Const<std_filesystem_path>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_filesystem_path>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_std_filesystem_path__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_std_filesystem_path__true_ {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Swappable for std___cpp2rust_hash_iterator_std_filesystem_path__true_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_hash_iterator_std_filesystem_path__true_
{
    type IndirectionResult = LvalueRef<Const<std_filesystem_path>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_filesystem_path>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_hash_iterator_std_filesystem_path__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_hash_iterator_std_filesystem_path__true_ {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_hash_std_filesystem_path_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_std_filesystem_path_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_filesystem_path {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write({ (*args.upgrade().deref()).clone() });
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_filesystem_path__true_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_filesystem_path__true_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_filesystem_path {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_filesystem_path::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Swappable for std_filesystem_path_iterator {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std_filesystem_path_iterator {
    type IndirectionResult = LvalueRef<Const<std_filesystem_path>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_filesystem_path>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std_filesystem_path_iterator {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_5(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std_filesystem_path_iterator {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        Self::operator_post_inc_6(LvalueRef::bind((a).clone()), __return.clone(), 0);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_tree_iterator_std_filesystem_path__true_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_hash_iterator_std_filesystem_path__true_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_filesystem_path_iterator {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write({ (*args.upgrade().deref()).clone() });
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_filesystem_path_iterator
{
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return
            .write({ operator_eq_49(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_filesystem_path_iterator
{
    type NotEqualResult = bool;
    fn not_equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return
            .write({ operator_ne_50(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_filesystem_path_iterator {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_filesystem_path_iterator::constructor_5(
            __return.clone(),
            RvalueRef::bind((args).clone()),
        );
    }
}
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
impl CopyAssignable
    for std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__
{
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::move_assign is never defined"
        )
    }
}
impl CopyAssignable
    for std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__
{
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::move_assign is never defined"
        )
    }
}
impl CopyAssignable
    for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
{
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::move_assign is never defined"
        )
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = __is_ratio_v_0.with(|_| ());
    let _ = __is_ratio_v_1.with(|_| ());
    let _ = __is_ratio_v_2.with(|_| ());
    let _ = in_place_index_6.with(|_| ());
    let _ = npos_31.with(|_| ());
    let _ = npos_34.with(|_| ());
    let _ = npos_36.with(|_| ());
    let _ = preferred_separator_38.with(|_| ());
}
