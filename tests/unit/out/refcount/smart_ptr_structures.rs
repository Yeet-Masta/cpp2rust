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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false__ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<std_shared_ptr_P_>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<std_shared_ptr_P_>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<std_shared_ptr_P_>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____true__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____true__ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<std_shared_ptr_P_>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<std_shared_ptr_P_>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<std_shared_ptr_P_>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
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
impl Polymorphic for std_exception {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_exception>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_less_std_basic_string_char__ {}
impl std_less_std_basic_string_char__ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<i8>>>,
        b: LvalueRef<Const<Vec<i8>>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return (*a.upgrade().deref())
            .compare_chars((*b.upgrade().deref()).chars())
            .is_lt();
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
pub fn __cpp2rust_new_node_0(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<std_shared_ptr_P_>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<Vec<i8>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___::constructor_2_1(__p.clone(), { (*args_1.upgrade().deref())  }, RvalueRef::bind((args_2 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<std_shared_ptr_P_>)>>>,
    args: LvalueRef<Const<(Value<Vec<i8>>, Value<std_shared_ptr_P_>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___::constructor_1_2(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<std_shared_ptr_P_>)>>>,
    args: RvalueRef<(Value<Vec<i8>>, Value<std_shared_ptr_P_>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___::constructor_1_3(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_3(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<std_shared_ptr_P_>)>>>,
    mut object: Ptr<
        std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___,
    >,
) {
    let allocator = allocator.const_cast();
    {
        {
            let __p = object;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
pub fn __cpp2rust_copied_4(
    __return: Ptr<CxxAllocator<(Value<Vec<i8>>, Value<std_shared_ptr_P_>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<std_shared_ptr_P_>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_5(
    a: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<std_shared_ptr_P_>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<std_shared_ptr_P_>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_6(
    a: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<std_shared_ptr_P_>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<std_shared_ptr_P_>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_7(
    allocator: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<std_shared_ptr_P_>)>>,
    other: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<std_shared_ptr_P_>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_8(
    allocator: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<std_shared_ptr_P_>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<std_shared_ptr_P_>)>>>,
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
pub struct std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P__ {}
impl std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P__ {
    pub fn key(
        value: LvalueRef<Const<(Value<Vec<i8>>, Value<std_shared_ptr_P_>)>>,
    ) -> LvalueRef<Const<Vec<i8>>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P_____std_pair_const_std_basic_string_char___std_shared_ptr_P____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_:
        Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<Vec<i8>>, Value<std_shared_ptr_P_>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P_____std_pair_const_std_basic_string_char___std_shared_ptr_P____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P_____std_pair_const_std_basic_string_char___std_shared_ptr_P____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<std_shared_ptr_P_>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P_____std_pair_const_std_basic_string_char___std_shared_ptr_P____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<Vec<i8>>, Value<std_shared_ptr_P_>)> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P_____std_pair_const_std_basic_string_char___std_shared_ptr_P____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P_____std_pair_const_std_basic_string_char___std_shared_ptr_P____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P_____std_pair_const_std_basic_string_char___std_shared_ptr_P____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P_____std_pair_const_std_basic_string_char___std_shared_ptr_P____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P_____std_pair_const_std_basic_string_char___std_shared_ptr_P____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P_____std_pair_const_std_basic_string_char___std_shared_ptr_P____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_3 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P_____std_pair_const_std_basic_string_char___std_shared_ptr_P____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P_____std_pair_const_std_basic_string_char___std_shared_ptr_P____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<std_shared_ptr_P_>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P_____std_pair_const_std_basic_string_char___std_shared_ptr_P____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P_____std_pair_const_std_basic_string_char___std_shared_ptr_P____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P_____std_pair_const_std_basic_string_char___std_shared_ptr_P____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P_____std_pair_const_std_basic_string_char___std_shared_ptr_P____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P_____std_pair_const_std_basic_string_char___std_shared_ptr_P____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P_____std_pair_const_std_basic_string_char___std_shared_ptr_P____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P_____std_pair_const_std_basic_string_char___std_shared_ptr_P____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P_____std_pair_const_std_basic_string_char___std_shared_ptr_P____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___ {
    pub fn constructor_1_2(
        this: Ptr<Self>,
        args: LvalueRef<Const<(Value<Vec<i8>>, Value<std_shared_ptr_P_>)>>,
    ) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___ {
    pub fn constructor_1_3(
        this: Ptr<Self>,
        args: RvalueRef<(Value<Vec<i8>>, Value<std_shared_ptr_P_>)>,
    ) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((field_ptr!(this, value)), (((args).clone()).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<Vec<i8>>,
    ) {
        let key = key.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer()))
                .write(key.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer()))
                .write(<std_shared_ptr_P_>::default());
        };
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(80)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(48)]
    pub value: (Value<Vec<i8>>, Value<std_shared_ptr_P_>),
}
impl Upcast<std___cpp2rust_tree_link>
    for std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___
{
    fn upcast(
        __p: Ptr<
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___,
        >,
    ) -> Ptr<std___cpp2rust_tree_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___>
    for std___cpp2rust_tree_link
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tree_link>,
    ) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___>
    {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___, __base)))
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<
                std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___,
            >,
        >,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __base).write(((*_a0.upgrade().deref()).__base).clone());
        Constructor::construct(
            (field_ptr!(this, value)),
            ((field_ptr!(_a0, value)).bind_lvalue_const(),),
        );
    }
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write(((*_a0.upgrade().deref()).__base).clone());
        Constructor::construct(
            (field_ptr!(this, value)),
            ((field_ptr!(_a0, value)).bind_rvalue(),),
        );
    }
}
pub fn __cpp2rust_tree_next_9(
    mut link: Ptr<std___cpp2rust_tree_link>,
) -> Ptr<std___cpp2rust_tree_link> {
    if !((link.with(|__s| __s.right.clone())).is_null()) {
        link = link.with(|__s| __s.right.clone());
        'loop_: while !((link.with(|__s| __s.left.clone())).is_null()) {
            link = link.with(|__s| __s.left.clone());
        }
        return link;
    }
    let mut parent: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.parent.clone());
    'loop_: while ({ (link).clone() } == { parent.with(|__s| __s.right.clone()) }) {
        link = (parent).clone();
        parent = parent.with(|__s| __s.parent.clone());
    }
    return if ({ link.with(|__s| __s.right.clone()) } != { (parent).clone() }) {
        (parent).clone()
    } else {
        (link).clone()
    };
}
pub fn __cpp2rust_tree_previous_10(
    mut link: Ptr<std___cpp2rust_tree_link>,
) -> Ptr<std___cpp2rust_tree_link> {
    if (link.with(|__s| __s.red))
        && (((link.with(|__s| __s.parent.clone())).is_null())
            || ({
                link.with(|__s| __s.parent.clone())
                    .with(|__s| __s.parent.clone())
            } == { (link).clone() }))
    {
        return link.with(|__s| __s.right.clone());
    }
    if !((link.with(|__s| __s.left.clone())).is_null()) {
        link = link.with(|__s| __s.left.clone());
        'loop_: while !((link.with(|__s| __s.right.clone())).is_null()) {
            link = link.with(|__s| __s.right.clone());
        }
        return link;
    }
    let mut parent: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.parent.clone());
    'loop_: while ({ (link).clone() } == { parent.with(|__s| __s.left.clone()) }) {
        link = (parent).clone();
        parent = parent.with(|__s| __s.parent.clone());
    }
    return parent;
}
pub fn __cpp2rust_tree_replace_11(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut from: Ptr<std___cpp2rust_tree_link>,
    mut to: Ptr<std___cpp2rust_tree_link>,
) {
    let mut parent: Ptr<std___cpp2rust_tree_link> = from.with(|__s| __s.parent.clone());
    if ({ (parent).clone() } == { (header).clone() }) {
        field!(header, parent).write((to).clone());
    } else if ({ (from).clone() } == { parent.with(|__s| __s.left.clone()) }) {
        field!(parent, left).write((to).clone());
    } else {
        field!(parent, right).write((to).clone());
    }
    if !((to).is_null()) {
        field!(to, parent).write((parent).clone());
    }
}
pub fn __cpp2rust_tree_rotate_left_12(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.right.clone());
    field!(link, right).write(up.with(|__s| __s.left.clone()));
    if !((up.with(|__s| __s.left.clone())).is_null()) {
        field!(up.with(|__s| __s.left.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_11((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_13(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.left.clone());
    field!(link, left).write(up.with(|__s| __s.right.clone()));
    if !((up.with(|__s| __s.right.clone())).is_null()) {
        field!(up.with(|__s| __s.right.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_11((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_14(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut parent: Ptr<std___cpp2rust_tree_link>,
    mut left: bool,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    field!(link, parent).write((parent).clone());
    field!(link, left).write(Ptr::<std___cpp2rust_tree_link>::null());
    field!(link, right).write(Ptr::<std___cpp2rust_tree_link>::null());
    field!(link, red).write(true);
    if ({ (parent).clone() } == { (header).clone() }) {
        field!(header, parent).write((link).clone());
        field!(header, left).write((link).clone());
        field!(header, right).write((link).clone());
    } else if left {
        field!(parent, left).write((link).clone());
        if ({ (parent).clone() } == { header.with(|__s| __s.left.clone()) }) {
            field!(header, left).write((link).clone());
        }
    } else {
        field!(parent, right).write((link).clone());
        if ({ (parent).clone() } == { header.with(|__s| __s.right.clone()) }) {
            field!(header, right).write((link).clone());
        }
    }
    'loop_: while ({ (link).clone() } != { header.with(|__s| __s.parent.clone()) })
        && (link.with(|__s| __s.parent.clone()).with(|__s| __s.red))
    {
        parent = link.with(|__s| __s.parent.clone());
        let mut grandparent: Ptr<std___cpp2rust_tree_link> = parent.with(|__s| __s.parent.clone());
        let mut parent_left: bool =
            ({ (parent).clone() } == { grandparent.with(|__s| __s.left.clone()) });
        let mut uncle: Ptr<std___cpp2rust_tree_link> = if parent_left {
            grandparent.with(|__s| __s.right.clone())
        } else {
            grandparent.with(|__s| __s.left.clone())
        };
        if (!((uncle).is_null())) && (uncle.with(|__s| __s.red)) {
            field!(parent, red).write(false);
            field!(uncle, red).write(false);
            field!(grandparent, red).write(true);
            link = (grandparent).clone();
            continue 'loop_;
        }
        if parent_left {
            if ({ (link).clone() } == { parent.with(|__s| __s.right.clone()) }) {
                ({ __cpp2rust_tree_rotate_left_12((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_right_13((header).clone(), (grandparent).clone()) });
        } else {
            if ({ (link).clone() } == { parent.with(|__s| __s.left.clone()) }) {
                ({ __cpp2rust_tree_rotate_right_13((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_left_12((header).clone(), (grandparent).clone()) });
        }
    }
    field!(header.with(|__s| __s.parent.clone()), red).write(false);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl
    std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_
{
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(Value<Vec<i8>>, Value<std_shared_ptr_P_>)> {
        let this = this.const_cast();
        return LvalueRef ::bind ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___, __base))) , value) ) ;
    }
    pub fn operator_arrow(
        this: LvalueRef<Const<Self>>,
    ) -> Ptr<(Value<Vec<i8>>, Value<std_shared_ptr_P_>)> {
        let this = this.const_cast();
        return ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___, __base))) , value) ) ;
    }    pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ >{
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_9(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }    pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_{
        let this = this.as_pointer();
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ = (( * this .upgrade().deref() ) ).clone() ;
        let __rhs = ({ __cpp2rust_tree_next_9(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<std_shared_ptr_P_>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<std_shared_ptr_P_>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<std_shared_ptr_P_>) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ { fn default() -> Self { { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ { __link_ : Ptr::<std___cpp2rust_tree_link>::null() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ >>,
    ) {
        let other = other.const_cast();
        field!(this, __link_).write(other.with(|__s| __s.__link_.clone()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____true_ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<std_shared_ptr_P_>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<std_shared_ptr_P_>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<std_shared_ptr_P_>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub fn operator_ne_15(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_std_basic_string_char__,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<Vec<i8>>, Value<std_shared_ptr_P_>)>,
}
impl std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_std_basic_string_char__ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_4 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return this .with(|__s| __s . size_ ) ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__lower_bound_79_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_3 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_5 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_0: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_0 = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_ne_15 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_0.as_pointer() ) , ) } ) } { 'for_body: { { temporary!(__tmp_1: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__new_75_struct_std_pair_const_class_std_basic_string_char___class_std_shared_ptr_struct_P___ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<Vec<i8> >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P__::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left = ( { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_10 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_14 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ = ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ { let this = this.as_pointer(); { return { temporary!(__tmp_2: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_2, ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_2.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__new_75_const_struct_std_pair_const_class_std_basic_string_char___class_std_shared_ptr_struct_P____ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} fn __new_75_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<Vec<i8> >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return ( { __cpp2rust_new_node_0 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ;
} fn __new_75_const_struct_std_pair_const_class_std_basic_string_char___class_std_shared_ptr_struct_P____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<Vec<i8>>, Value<std_shared_ptr_P_>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_1 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_class_std_basic_string_char___class_std_shared_ptr_struct_P___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<Vec<i8>>, Value<std_shared_ptr_P_>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_shared_ptr_P___ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_2 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_8 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_6 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_7 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_std_basic_string_char___std_shared_ptr_P___value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_std_basic_string_char__,
}
impl std_map_std_basic_string_char___std_shared_ptr_P___value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_std_basic_string_char___std_shared_ptr_P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ , }
impl Upcast<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_> for std_map_std_basic_string_char___std_shared_ptr_P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ {  fn upcast(__p: Ptr< std_map_std_basic_string_char___std_shared_ptr_P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ > ) -> Ptr< std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_std_basic_string_char___std_shared_ptr_P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____> for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_ > ) -> Ptr< std_map_std_basic_string_char___std_shared_ptr_P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_std_basic_string_char___std_shared_ptr_P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____>(offset_of_field!(std_map_std_basic_string_char___std_shared_ptr_P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____, __base))) } }
impl std_map_std_basic_string_char___std_shared_ptr_P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::constructor_1(field_ptr!(this, __base)) ;
} pub fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<Vec<i8> >, ) -> LvalueRef<std_shared_ptr_P_ > { let this = this.as_pointer(); let key = key.as_pointer(); return LvalueRef ::bind ( { temporary!(__tmp_4: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_3: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(( * ( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_3 = Rc::new(RefCell::new(((*((*temporary!(__tmp_4, ( { std_map_std_basic_string_char___std_shared_ptr_P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____::try_emplace_9 ( LvalueRef::bind(this.clone()) , __tmp_4.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer() } ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_std_basic_string_char___std_shared_ptr_P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_std_basic_string_char___std_shared_ptr_P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub fn try_emplace_9 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_>, Value<bool>) > , key: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let key = key.as_pointer(); ( { std_map_std_basic_string_char___std_shared_ptr_P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____::__try_emplace_12_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ;
return ;
;
} fn __try_emplace_12_class_std_basic_string_char_ ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_>, Value<bool>) > , key: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_5: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_5 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::__new_75_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_5.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
return ;
;
} }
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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_W_I_ {}
impl std_default_delete_W_I_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<W_I>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((4usize > 0_usize), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_T_ {}
impl std_default_delete_T_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<T>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((24usize > 0_usize), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_L_ {}
impl std_default_delete_L_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<L>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((16usize > 0_usize), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
impl std___unique_ptr_data_W_I_ptr__std_default_delete_W_I___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<W_I>,
        _a1: LvalueRef<std___unique_ptr_data_W_I_ptr__std_default_delete_W_I___true_>,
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
pub struct std___unique_ptr_data_W_I_ptr__std_default_delete_W_I___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<W_I>,
}
impl std___unique_ptr_data_W_I_ptr__std_default_delete_W_I___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<W_I>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<W_I>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_W_I_> =
            Rc::new(RefCell::new(<std_default_delete_W_I_>::default()));
        std_default_delete_W_I_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
}
impl std___unique_ptr_data_T_ptr__std_default_delete_T___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<T>,
        _a1: LvalueRef<std___unique_ptr_data_T_ptr__std_default_delete_T___true_>,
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
pub struct std___unique_ptr_data_T_ptr__std_default_delete_T___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<T>,
}
impl std___unique_ptr_data_T_ptr__std_default_delete_T___true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<T>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<T>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_T_> =
            Rc::new(RefCell::new(<std_default_delete_T_>::default()));
        std_default_delete_T_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
    pub fn __reset(this: LvalueRef<Self>, mut p: Ptr<T>) {
        let this = this.as_pointer();
        let mut old: Ptr<T> = this.with(|__s| __s.pointer_.clone());
        field!(this, pointer_).write((p).clone());
        if !((old).is_null()) {
            ({
                std___unique_ptr_data_T_ptr__std_default_delete_T___true_::__destroy(
                    LvalueRef::bind(this.clone()),
                    (old).clone(),
                )
            });
        }
    }
    pub fn __assign_8_struct_T_ptr_struct_std_default_delete_struct_T__1(
        this: LvalueRef<Self>,
        mut p: Ptr<T>,
        _a1: LvalueRef<std___unique_ptr_data_T_ptr__std_default_delete_T___true_>,
    ) {
        let this = this.as_pointer();
        let _a1 = _a1.as_pointer();
        ({
            std___unique_ptr_data_T_ptr__std_default_delete_T___true_::__reset(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        });
    }
}
impl Default for std___unique_ptr_data_T_ptr__std_default_delete_T___true_ {
    fn default() -> Self {
        {
            std___unique_ptr_data_T_ptr__std_default_delete_T___true_ {
                pointer_: Ptr::<T>::null(),
            }
        }
    }
}
impl std___unique_ptr_data_L_ptr__std_default_delete_L___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<L>,
        _a1: LvalueRef<std___unique_ptr_data_L_ptr__std_default_delete_L___true_>,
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
pub struct std___unique_ptr_data_L_ptr__std_default_delete_L___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<L>,
}
impl std___unique_ptr_data_L_ptr__std_default_delete_L___true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<L>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<L>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_L_> =
            Rc::new(RefCell::new(<std_default_delete_L_>::default()));
        std_default_delete_L_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
    pub fn __reset(this: LvalueRef<Self>, mut p: Ptr<L>) {
        let this = this.as_pointer();
        let mut old: Ptr<L> = this.with(|__s| __s.pointer_.clone());
        field!(this, pointer_).write((p).clone());
        if !((old).is_null()) {
            ({
                std___unique_ptr_data_L_ptr__std_default_delete_L___true_::__destroy(
                    LvalueRef::bind(this.clone()),
                    (old).clone(),
                )
            });
        }
    }
    pub fn __assign_8_struct_L_ptr_struct_std_default_delete_struct_L__1(
        this: LvalueRef<Self>,
        mut p: Ptr<L>,
        _a1: LvalueRef<std___unique_ptr_data_L_ptr__std_default_delete_L___true_>,
    ) {
        let this = this.as_pointer();
        let _a1 = _a1.as_pointer();
        ({
            std___unique_ptr_data_L_ptr__std_default_delete_L___true_::__reset(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        });
    }
}
impl Default for std___unique_ptr_data_L_ptr__std_default_delete_L___true_ {
    fn default() -> Self {
        {
            std___unique_ptr_data_L_ptr__std_default_delete_L___true_ {
                pointer_: Ptr::<L>::null(),
            }
        }
    }
}
impl std_unique_ptr_W_I__std_default_delete_W_I__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<W_I>) {
        std___unique_ptr_data_W_I_ptr__std_default_delete_W_I___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_W_I__std_default_delete_W_I__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_W_I_ptr__std_default_delete_W_I___true_,
}
impl std_unique_ptr_W_I__std_default_delete_W_I__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_W_I__std_default_delete_W_I__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_W_I_ptr__std_default_delete_W_I___true_::constructor_4_1(
            field_ptr!(this, data_),
            ({
                std_unique_ptr_W_I__std_default_delete_W_I__::release(LvalueRef::bind(
                    (other).clone(),
                ))
            }),
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<W_I> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.pointer_.clone());
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((this.with(|__s| __s.data_.pointer_.clone())).is_null());
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<W_I> {
        let this = this.as_pointer();
        let mut p: Ptr<W_I> = this.with(|__s| __s.data_.pointer_.clone());
        field!(field!(this, data_), pointer_).write(Ptr::<W_I>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_W_I__std_default_delete_W_I__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_W_I_ptr__std_default_delete_W_I___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<W_I>::null());
    }
}
impl std_unique_ptr_T__std_default_delete_T__ {
    pub fn constructor_1_1(this: Ptr<Self>) {
        field!(this, data_)
            .write(<std___unique_ptr_data_T_ptr__std_default_delete_T___true_>::default());
    }
}
impl std_unique_ptr_T__std_default_delete_T__ {
    pub fn constructor_3_2(this: Ptr<Self>, mut p: Ptr<T>) {
        std___unique_ptr_data_T_ptr__std_default_delete_T___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_T__std_default_delete_T__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_T_ptr__std_default_delete_T___true_,
}
impl std_unique_ptr_T__std_default_delete_T__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_T__std_default_delete_T__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_T_ptr__std_default_delete_T___true_::constructor_4_1(
            field_ptr!(this, data_),
            ({
                std_unique_ptr_T__std_default_delete_T__::release(LvalueRef::bind((other).clone()))
            }),
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<T> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.pointer_.clone());
    }
    pub fn get(this: LvalueRef<Const<Self>>) -> Ptr<T> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.pointer_.clone());
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((this.with(|__s| __s.data_.pointer_.clone())).is_null());
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<T> {
        let this = this.as_pointer();
        let mut p: Ptr<T> = this.with(|__s| __s.data_.pointer_.clone());
        field!(field!(this, data_), pointer_).write(Ptr::<T>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_T__std_default_delete_T__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_T_ptr__std_default_delete_T___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<T>::null());
    }
}
impl MoveAssignable for std_unique_ptr_T__std_default_delete_T__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_T__std_default_delete_T__>,
    ) -> LvalueRef<std_unique_ptr_T__std_default_delete_T__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        ({
            std___unique_ptr_data_T_ptr__std_default_delete_T___true_::__assign_8_struct_T_ptr_struct_std_default_delete_struct_T__1 ( LvalueRef::bind(field_ptr!(this , data_) ) , ( { std_unique_ptr_T__std_default_delete_T__::release ( LvalueRef::bind((other ).clone()) , ) } ) , LvalueRef ::bind ( field_ptr!(other , data_) ) , )
        });
        return LvalueRef::bind((this).clone());
    }
}
impl std_unique_ptr_L__std_default_delete_L__ {
    pub fn constructor_1_1(this: Ptr<Self>) {
        field!(this, data_)
            .write(<std___unique_ptr_data_L_ptr__std_default_delete_L___true_>::default());
    }
}
impl std_unique_ptr_L__std_default_delete_L__ {
    pub fn constructor_3_2(this: Ptr<Self>, mut p: Ptr<L>) {
        std___unique_ptr_data_L_ptr__std_default_delete_L___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_L__std_default_delete_L__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_L_ptr__std_default_delete_L___true_,
}
impl std_unique_ptr_L__std_default_delete_L__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_L__std_default_delete_L__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_L_ptr__std_default_delete_L___true_::constructor_4_1(
            field_ptr!(this, data_),
            ({
                std_unique_ptr_L__std_default_delete_L__::release(LvalueRef::bind((other).clone()))
            }),
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<L> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.pointer_.clone());
    }
    pub fn get(this: LvalueRef<Const<Self>>) -> Ptr<L> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.pointer_.clone());
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<L> {
        let this = this.as_pointer();
        let mut p: Ptr<L> = this.with(|__s| __s.data_.pointer_.clone());
        field!(field!(this, data_), pointer_).write(Ptr::<L>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_L__std_default_delete_L__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_L_ptr__std_default_delete_L___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<L>::null());
    }
}
impl MoveAssignable for std_unique_ptr_L__std_default_delete_L__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_L__std_default_delete_L__>,
    ) -> LvalueRef<std_unique_ptr_L__std_default_delete_L__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        ({
            std___unique_ptr_data_L_ptr__std_default_delete_L___true_::__assign_8_struct_L_ptr_struct_std_default_delete_struct_L__1 ( LvalueRef::bind(field_ptr!(this , data_) ) , ( { std_unique_ptr_L__std_default_delete_L__::release ( LvalueRef::bind((other ).clone()) , ) } ) , LvalueRef ::bind ( field_ptr!(other , data_) ) , )
        });
        return LvalueRef::bind((this).clone());
    }
}
pub fn make_unique_16(
    __return: Ptr<std_unique_ptr_T__std_default_delete_T__>,
    args: LvalueRef<i32>,
) {
    let args = args.as_pointer();
    std_unique_ptr_T__std_default_delete_T__::constructor_3_2(__return.clone(), {
        let __p = Ptr::alloc(<T as ZeroInitialization>::zero_init());
        T::constructor_1(__p.clone(), (args.read()));
        __p
    });
    return;
}
pub fn make_unique_17(__return: Ptr<std_unique_ptr_L__std_default_delete_L__>) {
    std_unique_ptr_L__std_default_delete_L__::constructor_3_2(__return.clone(), {
        let __p = Ptr::alloc(<L as ZeroInitialization>::zero_init());
        L::constructor_1(__p.clone());
        __p
    });
    return;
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
impl std_shared_ptr_Obs_ {
    pub fn constructor_13_1(this: Ptr<Self>, other: LvalueRef<Const<std_weak_ptr_Obs_>>) {
        let other = other.const_cast();
        field!(this, pointer_).write(other.with(|__s| __s.pointer_.clone()));
        field!(this, block_).write(other.with(|__s| __s.block_.clone()));
        if ({ std_weak_ptr_Obs_::expired(LvalueRef::bind((other).clone())) }) {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_bad_weak_ptr as ZeroInitialization>::zero_init());
                    std_bad_weak_ptr::constructor_1(__p.clone());
                    __p
                },
                "bad_weak_ptr",
                [
                    ("St12bad_weak_ptr", |__p| Box::new(__p)),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                ],
            );
        }
        ({ std___control_block::acquire(this.with(|__s| __s.block_.clone())) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_Obs_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<Obs>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_Obs_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Obs> {
        let this = this.const_cast();
        return this.with(|__s| __s.pointer_.clone());
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((this.with(|__s| __s.pointer_.clone())).is_null());
    }
}
impl Destructible for std_shared_ptr_Obs_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std___control_block::release(this.with(|__s| __s.block_.clone())) });
    }
}
impl Default for std_shared_ptr_Obs_ {
    fn default() -> Self {
        {
            std_shared_ptr_Obs_ {
                pointer_: Ptr::<Obs>::null(),
                block_: Ptr::<std___control_block>::null(),
            }
        }
    }
}
impl std_shared_ptr_std_basic_string_char__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Vec<i8>>) {
        field!(this, pointer_).write((p).clone());
        field!(this, block_).write(
            ({
                std_shared_ptr_std_basic_string_char__::__new_block_39_class_std_basic_string_char_(
                    (p).clone(),
                    FalseType,
                )
            }),
        );
        ({
            std_shared_ptr_std_basic_string_char__::__share_this_43_class_std_basic_string_char_(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_std_basic_string_char__ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<Vec<i8>>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_std_basic_string_char__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut _a0: AnyPtr) {
        field!(this, pointer_).write(Ptr::<Vec<i8>>::null());
        field!(this, block_).write(Ptr::<std___control_block>::null());
    }
    pub fn constructor_9(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_shared_ptr_std_basic_string_char__>>,
    ) {
        let other = other.const_cast();
        field!(this, pointer_).write(other.with(|__s| __s.pointer_.clone()));
        field!(this, block_).write(other.with(|__s| __s.block_.clone()));
        ({ std___control_block::acquire(this.with(|__s| __s.block_.clone())) });
    }
    pub fn constructor_11(
        this: Ptr<Self>,
        other: RvalueRef<std_shared_ptr_std_basic_string_char__>,
    ) {
        let other = other.as_pointer();
        field!(this, pointer_).write(other.with(|__s| __s.pointer_.clone()));
        field!(this, block_).write(other.with(|__s| __s.block_.clone()));
        field!(other, pointer_).write(Ptr::<Vec<i8>>::null());
        field!(other, block_).write(Ptr::<std___control_block>::null());
    }
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_shared_ptr_std_basic_string_char__>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        swap(
            (field_ptr!(this, pointer_)).bind_lvalue(),
            (field_ptr!(other, pointer_)).bind_lvalue(),
        );
        swap(
            (field_ptr!(this, block_)).bind_lvalue(),
            (field_ptr!(other, block_)).bind_lvalue(),
        );
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Vec<i8>> {
        let this = this.const_cast();
        return this.with(|__s| __s.pointer_.clone());
    }
    pub fn use_count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return if (this.with(|__s| __s.block_.clone())).is_null() {
            0_i64
        } else {
            this.with(|__s| __s.block_.clone()).with(|__s| __s.uses)
        };
    }
    fn __new_block_39_class_std_basic_string_char_(
        mut p: Ptr<Vec<i8>>,
        _a1: FalseType,
    ) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!((32usize > 0_usize), "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return ( ({ let __p = Ptr::alloc(<std___pointer_block_std_basic_string_char__  as ZeroInitialization>::zero_init()); std___pointer_block_std_basic_string_char__::constructor_1(__p.clone(), (p ).clone() ) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                {
                    let __p = p;
                    if !__p.is_null() {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                        __p.delete();
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    fn __share_42_class_std_basic_string_char__struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<Vec<i8>>,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_43_class_std_basic_string_char_(this: LvalueRef<Self>, mut p: Ptr<Vec<i8>>) {
        let this = this.as_pointer();
        ({
            std_shared_ptr_std_basic_string_char__::__share_42_class_std_basic_string_char__struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this.clone()) , (p ).clone() , FalseType , 0_i64 , )
        });
    }
}
impl Destructible for std_shared_ptr_std_basic_string_char__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std___control_block::release(this.with(|__s| __s.block_.clone())) });
    }
}
impl CopyAssignable for std_shared_ptr_std_basic_string_char__ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_std_basic_string_char__>>,
    ) -> LvalueRef<std_shared_ptr_std_basic_string_char__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            temporary!(__tmp_6: Value<std_shared_ptr_std_basic_string_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_shared_ptr_std_basic_string_char__::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_6,
                        std_shared_ptr_std_basic_string_char__::constructor_9(
                            __tmp_6.as_pointer(),
                            LvalueRef::bind((other).clone())
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            })
        };
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_shared_ptr_std_basic_string_char__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_std_basic_string_char__>,
    ) -> LvalueRef<std_shared_ptr_std_basic_string_char__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            temporary!(__tmp_7: Value<std_shared_ptr_std_basic_string_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_shared_ptr_std_basic_string_char__::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_7,
                        std_shared_ptr_std_basic_string_char__::constructor_11(
                            __tmp_7.as_pointer(),
                            RvalueRef::bind((other).clone())
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            })
        };
        return LvalueRef::bind((this).clone());
    }
}
impl Default for std_shared_ptr_std_basic_string_char__ {
    fn default() -> Self {
        {
            std_shared_ptr_std_basic_string_char__ {
                pointer_: Ptr::<Vec<i8>>::null(),
                block_: Ptr::<std___control_block>::null(),
            }
        }
    }
}
impl std_shared_ptr_P_ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<P>) {
        field!(this, pointer_).write((p).clone());
        field!(this, block_)
            .write(({ std_shared_ptr_P_::__new_block_39_struct_P((p).clone(), FalseType) }));
        ({
            std_shared_ptr_P_::__share_this_43_struct_P(LvalueRef::bind(this.clone()), (p).clone())
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_P_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<P>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_P_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut _a0: AnyPtr) {
        field!(this, pointer_).write(Ptr::<P>::null());
        field!(this, block_).write(Ptr::<std___control_block>::null());
    }
    pub fn constructor_9(this: Ptr<Self>, other: LvalueRef<Const<std_shared_ptr_P_>>) {
        let other = other.const_cast();
        field!(this, pointer_).write(other.with(|__s| __s.pointer_.clone()));
        field!(this, block_).write(other.with(|__s| __s.block_.clone()));
        ({ std___control_block::acquire(this.with(|__s| __s.block_.clone())) });
    }
    pub fn constructor_11(this: Ptr<Self>, other: RvalueRef<std_shared_ptr_P_>) {
        let other = other.as_pointer();
        field!(this, pointer_).write(other.with(|__s| __s.pointer_.clone()));
        field!(this, block_).write(other.with(|__s| __s.block_.clone()));
        field!(other, pointer_).write(Ptr::<P>::null());
        field!(other, block_).write(Ptr::<std___control_block>::null());
    }
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_shared_ptr_P_>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        swap(
            (field_ptr!(this, pointer_)).bind_lvalue(),
            (field_ptr!(other, pointer_)).bind_lvalue(),
        );
        swap(
            (field_ptr!(this, block_)).bind_lvalue(),
            (field_ptr!(other, block_)).bind_lvalue(),
        );
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<P> {
        let this = this.const_cast();
        return this.with(|__s| __s.pointer_.clone());
    }
    fn __new_block_39_struct_P(mut p: Ptr<P>, _a1: FalseType) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!((48usize > 0_usize), "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return(
                ({
                    let __p =
                        Ptr::alloc(<std___pointer_block_P_ as ZeroInitialization>::zero_init());
                    std___pointer_block_P_::constructor_1(__p.clone(), (p).clone());
                    __p
                })
                .map_non_null(|__p| field_ptr!(__p, __base)),
            );
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                {
                    let __p = (p).clone();
                    if !__p.is_null() {
                        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
                        let __f = __p.with(|__s| __s.__vptr).get().__delete;
                        __f(__p);
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    fn __share_42_struct_P_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<P>,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_43_struct_P(this: LvalueRef<Self>, mut p: Ptr<P>) {
        let this = this.as_pointer();
        ({
            std_shared_ptr_P_::__share_42_struct_P_struct_std_integral_constant__Bool__false_(
                LvalueRef::bind(this.clone()),
                (p).clone(),
                FalseType,
                0_i64,
            )
        });
    }
}
impl Destructible for std_shared_ptr_P_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std___control_block::release(this.with(|__s| __s.block_.clone())) });
    }
}
impl MoveAssignable for std_shared_ptr_P_ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_P_>,
    ) -> LvalueRef<std_shared_ptr_P_> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            temporary!(__tmp_8: Value<std_shared_ptr_P_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_shared_ptr_P_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_8,
                        std_shared_ptr_P_::constructor_11(
                            __tmp_8.as_pointer(),
                            RvalueRef::bind((other).clone())
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            })
        };
        return LvalueRef::bind((this).clone());
    }
}
impl Default for std_shared_ptr_P_ {
    fn default() -> Self {
        {
            std_shared_ptr_P_ {
                pointer_: Ptr::<P>::null(),
                block_: Ptr::<std___control_block>::null(),
            }
        }
    }
}
impl std_weak_ptr_Obs_ {
    pub fn constructor_4_1(this: Ptr<Self>, other: LvalueRef<Const<std_shared_ptr_P_>>) {
        let other = other.const_cast();
        field!(this, pointer_).write(
            (other.with(|__s| __s.pointer_.clone())).map_non_null(|__p| field_ptr!(__p, __base)),
        );
        field!(this, block_).write(other.with(|__s| __s.block_.clone()));
        ({ std___control_block::acquire_weak(this.with(|__s| __s.block_.clone())) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_weak_ptr_Obs_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<Obs>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_weak_ptr_Obs_ {
    pub fn constructor_2(this: Ptr<Self>, other: LvalueRef<Const<std_weak_ptr_Obs_>>) {
        let other = other.const_cast();
        field!(this, pointer_).write(other.with(|__s| __s.pointer_.clone()));
        field!(this, block_).write(other.with(|__s| __s.block_.clone()));
        ({ std___control_block::acquire_weak(this.with(|__s| __s.block_.clone())) });
    }
    pub fn constructor_5(this: Ptr<Self>, other: RvalueRef<std_weak_ptr_Obs_>) {
        let other = other.as_pointer();
        field!(this, pointer_).write(other.with(|__s| __s.pointer_.clone()));
        field!(this, block_).write(other.with(|__s| __s.block_.clone()));
        field!(other, pointer_).write(Ptr::<Obs>::null());
        field!(other, block_).write(Ptr::<std___control_block>::null());
    }
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_weak_ptr_Obs_>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        swap(
            (field_ptr!(this, pointer_)).bind_lvalue(),
            (field_ptr!(other, pointer_)).bind_lvalue(),
        );
        swap(
            (field_ptr!(this, block_)).bind_lvalue(),
            (field_ptr!(other, block_)).bind_lvalue(),
        );
    }
    pub fn use_count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return if (this.with(|__s| __s.block_.clone())).is_null() {
            0_i64
        } else {
            this.with(|__s| __s.block_.clone()).with(|__s| __s.uses)
        };
    }
    pub fn expired(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (({ std_weak_ptr_Obs_::use_count(LvalueRef::bind(this.clone())) }) == 0_i64);
    }
    pub fn lock(this: LvalueRef<Const<Self>>, __return: Ptr<std_shared_ptr_Obs_>) {
        let this = this.const_cast();
        if ({ std_weak_ptr_Obs_::expired(LvalueRef::bind(this.clone())) }) {
            (__return.clone()).write(<std_shared_ptr_Obs_>::default());
        } else {
            std_shared_ptr_Obs_::constructor_13_1(
                __return.clone(),
                LvalueRef::bind((this).clone()),
            );
        };
        return;
    }
}
impl Destructible for std_weak_ptr_Obs_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std___control_block::release_weak(this.with(|__s| __s.block_.clone())) });
    }
}
impl CopyAssignable for std_weak_ptr_Obs_ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_weak_ptr_Obs_>>,
    ) -> LvalueRef<std_weak_ptr_Obs_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            temporary!(__tmp_9: Value<std_weak_ptr_Obs_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_weak_ptr_Obs_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_9,
                        std_weak_ptr_Obs_::constructor_2(
                            __tmp_9.as_pointer(),
                            LvalueRef::bind((other).clone())
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            })
        };
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct std_bad_weak_ptr {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
}
impl std_bad_weak_ptr {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_weak_ptr>(c"St12bad_weak_ptr"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_bad_weak_ptr>(offset_of_field!(std_bad_weak_ptr, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_weak_ptr>() {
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
            let __p = (__this)
                .derived_ptr::<std_bad_weak_ptr>(offset_of_field!(std_bad_weak_ptr, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_bad_weak_ptr>(offset_of_field!(std_bad_weak_ptr, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_bad_weak_ptr::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_bad_weak_ptr>(offset_of_field!(std_bad_weak_ptr, __base)),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_bad_weak_ptr>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std_exception> for std_bad_weak_ptr {
    fn upcast(__p: Ptr<std_bad_weak_ptr>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_bad_weak_ptr> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_bad_weak_ptr> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_bad_weak_ptr>(offset_of_field!(std_bad_weak_ptr, __base))
        })
    }
}
impl Polymorphic for std_bad_weak_ptr {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_bad_weak_ptr>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std_bad_weak_ptr {
    fn delete_virtual(__p: Ptr<std_bad_weak_ptr>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_weak_ptr {
    fn destroy_virtual(this: LvalueRef<std_bad_weak_ptr>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_bad_weak_ptr {
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"bad_weak_ptr");
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_bad_weak_ptr>>) {
        let _a0 = _a0.const_cast();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_weak_ptr::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_weak_ptr>) {
        let _a0 = _a0.as_pointer();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_weak_ptr::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_weak_ptr::__VTABLE_0));
    }
}
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(24)]
pub struct std___control_block {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___control_block_VTable>,
    #[offset(8)]
    pub uses: i64,
    #[offset(16)]
    pub weak_uses: i64,
}
pub struct std___control_block_VTable {
    pub __type: TypeInfo,
    pub __cast:
        fn(Ptr<std___control_block>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___control_block>),
    pub __destroy: fn(Ptr<std___control_block>),
    pub dispose: fn(LvalueRef<std___control_block>),
    pub deleter: fn(LvalueRef<std___control_block>, LvalueRef<Const<std_type_info>>) -> AnyPtr,
}
impl std___control_block {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___control_block>(c"St15__control_block"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        dispose: |__this| pure_virtual_call(),
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(this: LvalueRef<std___control_block>) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().dispose;
        __f(this)
    }
    pub fn deleter_virtual(
        this: LvalueRef<std___control_block>,
        __a0: LvalueRef<Const<std_type_info>>,
    ) -> AnyPtr {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().deleter;
        __f(this, __a0)
    }
}
impl Polymorphic for std___control_block {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___control_block>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___control_block {
    fn delete_virtual(__p: Ptr<std___control_block>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___control_block {
    fn destroy_virtual(this: LvalueRef<std___control_block>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___control_block {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
        field!(this, uses).write(1_i64);
        field!(this, weak_uses).write(1_i64);
    }
    pub fn deleter(this: LvalueRef<Self>, _a0: LvalueRef<Const<std_type_info>>) -> AnyPtr {
        let this = this.as_pointer();
        let _a0 = _a0.const_cast();
        return AnyPtr::default();
    }
    pub fn acquire(mut block: Ptr<std___control_block>) {
        if !((block).is_null()) {
            field!(block, uses).write((block.with(|__s| __s.uses) + 1_i64));
        }
    }
    pub fn release(mut block: Ptr<std___control_block>) {
        if !((block).is_null()) {
            field!(block, uses).write((block.with(|__s| __s.uses) - 1_i64));
            if (block.with(|__s| __s.uses) == 0_i64) {
                ({ std___control_block::dispose_virtual(LvalueRef::bind((block).clone())) });
                ({ std___control_block::release_weak((block).clone()) });
            }
        }
    }
    pub fn acquire_weak(mut block: Ptr<std___control_block>) {
        if !((block).is_null()) {
            field!(block, weak_uses).write((block.with(|__s| __s.weak_uses) + 1_i64));
        }
    }
    pub fn release_weak(mut block: Ptr<std___control_block>) {
        if !((block).is_null()) {
            field!(block, weak_uses).write((block.with(|__s| __s.weak_uses) - 1_i64));
            if (block.with(|__s| __s.weak_uses) == 0_i64) {
                {
                    let __p = (block).clone();
                    if !__p.is_null() {
                        let __p = __p.clone();
                        let __f = __p.with(|__s| __s.__vptr).get().__delete;
                        __f(__p);
                    }
                };
            }
        }
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___control_block>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
        field!(this, uses).write(_a0.with(|__s| __s.uses));
        field!(this, weak_uses).write(_a0.with(|__s| __s.weak_uses));
    }
}
impl Destructible for std___control_block {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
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
#[byte_size(32)]
pub struct std___pointer_block_P_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<P>,
}
impl std___pointer_block_P_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_P_>(c"St15__pointer_blockI1PE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___pointer_block_P_>(offset_of_field!(
                std___pointer_block_P_,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_P_>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_P_>(offset_of_field!(
                std___pointer_block_P_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_P_>(offset_of_field!(
                std___pointer_block_P_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___pointer_block_P_::dispose(LvalueRef::bind(
                (__this.as_pointer()).derived_ptr::<std___pointer_block_P_>(offset_of_field!(
                    std___pointer_block_P_,
                    __base
                )),
            ))
        },
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(this: LvalueRef<std___pointer_block_P_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___control_block> for std___pointer_block_P_ {
    fn upcast(__p: Ptr<std___pointer_block_P_>) -> Ptr<std___control_block> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___pointer_block_P_> for std___control_block {
    fn downcast(__p: Ptr<std___control_block>) -> Ptr<std___pointer_block_P_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___pointer_block_P_>(offset_of_field!(
                std___pointer_block_P_,
                __base
            ))
        })
    }
}
impl Polymorphic for std___pointer_block_P_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___pointer_block_P_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___pointer_block_P_ {
    fn delete_virtual(__p: Ptr<std___pointer_block_P_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_P_ {
    fn destroy_virtual(this: LvalueRef<std___pointer_block_P_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_P_ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<P>) {
        std___control_block::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_P_::__VTABLE_0));
        field!(this, pointer_).write((p).clone());
    }
    pub fn dispose(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = this.with(|__s| __s.pointer_.clone());
            if !__p.is_null() {
                let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___pointer_block_P_>>) {
        let _a0 = _a0.const_cast();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_P_::__VTABLE_0));
        field!(this, pointer_).write(_a0.with(|__s| __s.pointer_.clone()));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___pointer_block_P_>) {
        let _a0 = _a0.as_pointer();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_P_::__VTABLE_0));
        field!(this, pointer_).write({ (*_a0.upgrade().deref()).pointer_.clone() });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std___pointer_block_std_basic_string_char__ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<Vec<i8>>,
}
impl std___pointer_block_std_basic_string_char__ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_std_basic_string_char__>(
            c"St15__pointer_blockINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEE",
        ),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___pointer_block_std_basic_string_char__>(
                offset_of_field!(std___pointer_block_std_basic_string_char__, __base),
            );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_std_basic_string_char__>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_std_basic_string_char__>(
                offset_of_field!(std___pointer_block_std_basic_string_char__, __base),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_std_basic_string_char__>(
                offset_of_field!(std___pointer_block_std_basic_string_char__, __base),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___pointer_block_std_basic_string_char__::dispose(LvalueRef::bind(
                (__this.as_pointer()).derived_ptr::<std___pointer_block_std_basic_string_char__>(
                    offset_of_field!(std___pointer_block_std_basic_string_char__, __base),
                ),
            ))
        },
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(this: LvalueRef<std___pointer_block_std_basic_string_char__>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___control_block> for std___pointer_block_std_basic_string_char__ {
    fn upcast(__p: Ptr<std___pointer_block_std_basic_string_char__>) -> Ptr<std___control_block> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___pointer_block_std_basic_string_char__> for std___control_block {
    fn downcast(__p: Ptr<std___control_block>) -> Ptr<std___pointer_block_std_basic_string_char__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___pointer_block_std_basic_string_char__>(offset_of_field!(
                std___pointer_block_std_basic_string_char__,
                __base
            ))
        })
    }
}
impl Polymorphic for std___pointer_block_std_basic_string_char__ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___pointer_block_std_basic_string_char__>,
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
impl std___pointer_block_std_basic_string_char__ {
    fn delete_virtual(__p: Ptr<std___pointer_block_std_basic_string_char__>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_std_basic_string_char__ {
    fn destroy_virtual(this: LvalueRef<std___pointer_block_std_basic_string_char__>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_std_basic_string_char__ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<Vec<i8>>) {
        std___control_block::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std_basic_string_char__::__VTABLE_0,
        ));
        field!(this, pointer_).write((p).clone());
    }
    pub fn dispose(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = this.with(|__s| __s.pointer_.clone());
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___pointer_block_std_basic_string_char__>>,
    ) {
        let _a0 = _a0.const_cast();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std_basic_string_char__::__VTABLE_0,
        ));
        field!(this, pointer_).write(_a0.with(|__s| __s.pointer_.clone()));
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___pointer_block_std_basic_string_char__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std_basic_string_char__::__VTABLE_0,
        ));
        field!(this, pointer_).write({ (*_a0.upgrade().deref()).pointer_.clone() });
    }
}
impl std_shared_ptr_Obs_ {}
impl std_shared_ptr_std_basic_string_char__ {}
impl std_shared_ptr_P_ {}
impl std_weak_ptr_Obs_ {}
pub fn make_shared_18(__return: Ptr<std_shared_ptr_P_>, args: Ptr<i8>) {
    let mut p: Ptr<P> = {
        let __p = Ptr::alloc(<P as ZeroInitialization>::zero_init());
        {
            temporary!(__tmp_10: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            P::constructor_1(
                __p.clone(),
                ParameterObject::bind(temporary!(
                    __tmp_10 = Rc::new(RefCell::new({
                        let mut __bytes = (args).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
            )
        };
        __p
    };
    std_shared_ptr_P_::constructor_3_1(__return.clone(), (p).clone());
    return;
}
pub fn make_shared_19(__return: Ptr<std_shared_ptr_std_basic_string_char__>, args: Ptr<i8>) {
    let mut p: Ptr<Vec<i8>> = Ptr::alloc({
        let mut __bytes = (args).to_c_bytes();
        __bytes.push(0);
        __bytes
    });
    std_shared_ptr_std_basic_string_char__::constructor_3_1(__return.clone(), (p).clone());
    return;
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(8)]
pub struct W {
    #[offset(0)]
    #[byte_size(8)]
    p: std_unique_ptr_W_I__std_default_delete_W_I__,
}
impl W {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        std_unique_ptr_W_I__std_default_delete_W_I__::constructor_3_1(
            field_ptr!(this, p),
            Ptr::alloc(W_I { v: v }),
        );
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: RvalueRef<W>) {
        let _a0 = _a0.as_pointer();
        std_unique_ptr_W_I__std_default_delete_W_I__::constructor_6(
            field_ptr!(this, p),
            RvalueRef::bind(field_ptr!(_a0, p)),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
struct W_I {
    #[offset(0)]
    pub v: i32,
}
impl Destructible for W_I {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        printf!(b"~I%d ", this.with(|__s| __s.v));
    }
}
impl W {}
impl Destructible for W {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, p)));
    }
}
impl W {}
impl W {
    pub fn get(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return if ({
            std_unique_ptr_W_I__std_default_delete_W_I__::to_bool(LvalueRef::bind(field_ptr!(
                this, p
            )))
        }) {
            ({
                std_unique_ptr_W_I__std_default_delete_W_I__::operator_arrow(LvalueRef::bind(
                    field_ptr!(this, p),
                ))
            })
            .with(|__s| __s.v)
        } else {
            -1_i32
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(24)]
pub struct T {
    #[offset(0)]
    pub k: i32,
    #[offset(8)]
    #[byte_size(8)]
    pub l: std_unique_ptr_T__std_default_delete_T__,
    #[offset(16)]
    #[byte_size(8)]
    pub r: std_unique_ptr_T__std_default_delete_T__,
}
impl T {
    pub fn constructor_1(this: Ptr<Self>, mut k: i32) {
        field!(this, k).write(k);
        std_unique_ptr_T__std_default_delete_T__::constructor_1_1(field_ptr!(this, l));
        std_unique_ptr_T__std_default_delete_T__::constructor_1_1(field_ptr!(this, r));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<T>) {
        let _a0 = _a0.as_pointer();
        field!(this, k).write({ (*_a0.upgrade().deref()).k });
        std_unique_ptr_T__std_default_delete_T__::constructor_6(
            field_ptr!(this, l),
            RvalueRef::bind(field_ptr!(_a0, l)),
        );
        std_unique_ptr_T__std_default_delete_T__::constructor_6(
            field_ptr!(this, r),
            RvalueRef::bind(field_ptr!(_a0, r)),
        );
    }
}
pub fn ins_20(t: LvalueRef<std_unique_ptr_T__std_default_delete_T__>, k: i32) {
    let t = t.as_pointer();
    let k: Value<i32> = Rc::new(RefCell::new(k));
    if !({ std_unique_ptr_T__std_default_delete_T__::to_bool(LvalueRef::bind((t).clone())) }) {
        {
            temporary!(__tmp_11: Value<std_unique_ptr_T__std_default_delete_T__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_11,
                    ({ make_unique_16(__tmp_11.as_pointer(), LvalueRef::bind(k.as_pointer()),) })
                );
                assign!(t = RvalueRef(__tmp_11))
            })
        };
    } else if ({ (*k.borrow()) } < {
        ({ std_unique_ptr_T__std_default_delete_T__::operator_arrow(LvalueRef::bind((t).clone())) })
            .with(|__s| __s.k)
    }) {
        ({
            ins_20(
                LvalueRef::bind(field_ptr!(
                    ({
                        std_unique_ptr_T__std_default_delete_T__::operator_arrow(LvalueRef::bind(
                            (t).clone(),
                        ))
                    }),
                    l
                )),
                { (*k.borrow()) },
            )
        });
    } else {
        ({
            ins_20(
                LvalueRef::bind(field_ptr!(
                    ({
                        std_unique_ptr_T__std_default_delete_T__::operator_arrow(LvalueRef::bind(
                            (t).clone(),
                        ))
                    }),
                    r
                )),
                { (*k.borrow()) },
            )
        });
    }
}
pub fn sum_21(mut t: Ptr<T>) -> i32 {
    return if !(t).is_null() {
        ({
            ({ t.with(|__s| __s.k) } + {
                ({
                    sum_21(
                        ({
                            std_unique_ptr_T__std_default_delete_T__::get(LvalueRef::bind(
                                field_ptr!(t, l),
                            ))
                        }),
                    )
                })
            })
        } + {
            ({
                sum_21(
                    ({
                        std_unique_ptr_T__std_default_delete_T__::get(LvalueRef::bind(field_ptr!(
                            t, r
                        )))
                    }),
                )
            })
        })
    } else {
        0
    };
}
pub fn walk_22(t: LvalueRef<Const<std_unique_ptr_T__std_default_delete_T__>>) {
    let t = t.const_cast();
    if ({ std_unique_ptr_T__std_default_delete_T__::to_bool(LvalueRef::bind((t).clone())) }) {
        ({
            walk_22(LvalueRef::bind(field_ptr!(
                ({
                    std_unique_ptr_T__std_default_delete_T__::operator_arrow(LvalueRef::bind(
                        (t).clone(),
                    ))
                }),
                l
            )))
        });
        printf!(
            b"%d ",
            ({
                std_unique_ptr_T__std_default_delete_T__::operator_arrow(LvalueRef::bind(
                    (t).clone(),
                ))
            })
            .with(|__s| __s.k)
        );
        ({
            walk_22(LvalueRef::bind(field_ptr!(
                ({
                    std_unique_ptr_T__std_default_delete_T__::operator_arrow(LvalueRef::bind(
                        (t).clone(),
                    ))
                }),
                r
            )))
        });
    }
}
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct Obs {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Obs_VTable>,
}
pub struct Obs_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Obs>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Obs>),
    pub __destroy: fn(Ptr<Obs>),
    pub on: fn(LvalueRef<Obs>, i32),
}
impl Obs {
    const __VTABLE_0: Obs_VTable = Obs_VTable {
        __type: TypeInfo::of::<Obs>(c"3Obs"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Obs>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        on: |__this, __a0| pure_virtual_call(),
    };
    pub fn on_virtual(this: LvalueRef<Obs>, __a0: i32) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().on;
        __f(this, __a0)
    }
}
impl Polymorphic for Obs {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Obs>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Obs {
    fn delete_virtual(__p: Ptr<Obs>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Obs {
    fn destroy_virtual(this: LvalueRef<Obs>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Obs {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Obs>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Obs::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&Obs::__VTABLE_0));
    }
}
impl Destructible for Obs {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&Obs::__VTABLE_0));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct Sub {
    #[offset(0)]
    #[byte_size(24)]
    pub o: CxxVector<std_weak_ptr_Obs_>,
}
impl Sub {
    pub fn fire(this: LvalueRef<Self>, mut x: i32) {
        let this = this.as_pointer();
        {
            let __begin1: Value<RandomAccessIterator<std_weak_ptr_Obs_>> =
                Rc::new(RefCell::new(((*this.upgrade().deref()).o).begin()));
            let __end1: Value<RandomAccessIterator<std_weak_ptr_Obs_>> =
                Rc::new(RefCell::new(((*this.upgrade().deref()).o).end()));
            'loop_: for _ in Iterator::new(
                (__begin1.as_pointer()).bind_lvalue(),
                (__end1.as_pointer()).bind_lvalue_const(),
            ) {
                let w: Ptr<std_weak_ptr_Obs_> =
                    (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                        .as_pointer();
                {
                    object!(s, (std_shared_ptr_Obs_), |s| ({
                        std_weak_ptr_Obs_::lock(LvalueRef::bind((w).clone()), s.clone())
                    }));
                    if ({ std_shared_ptr_Obs_::to_bool(LvalueRef::bind(s.as_pointer())) }) {
                        ({
                            Obs::on_virtual(
                                LvalueRef::bind(
                                    ({
                                        std_shared_ptr_Obs_::operator_arrow(LvalueRef::bind(
                                            s.as_pointer(),
                                        ))
                                    }),
                                ),
                                x,
                            )
                        });
                    } else {
                        printf!(b"gone ");
                    }
                }
            }
        }
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Sub>>) {
        let _a0 = _a0.const_cast();
        CxxVector::construct(
            (field_ptr!(this, o)),
            ((field_ptr!(_a0, o)).bind_lvalue_const(),),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Sub>) {
        let _a0 = _a0.as_pointer();
        CxxVector::construct((field_ptr!(this, o)), ((field_ptr!(_a0, o)).bind_rvalue(),));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        CxxVector::construct((field_ptr!(this, o)), ());
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(48)]
pub struct P {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: Obs,
    #[offset(8)]
    #[byte_size(32)]
    pub n: Vec<i8>,
    #[offset(40)]
    pub t: i32,
}
impl P {
    const __VTABLE_0: Obs_VTable = Obs_VTable {
        __type: TypeInfo::of::<P>(c"1P"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<P>(offset_of_field!(P, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<P>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Obs>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<P>(offset_of_field!(P, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<P>(offset_of_field!(P, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        on: |__this, __a0| {
            P::on(
                LvalueRef::bind(
                    (__this.as_pointer()).derived_ptr::<P>(offset_of_field!(P, __base)),
                ),
                __a0,
            )
        },
    };
    pub fn on_virtual(this: LvalueRef<P>, __a0: i32) {
        Obs::on_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl Upcast<Obs> for P {
    fn upcast(__p: Ptr<P>) -> Ptr<Obs> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<P> for Obs {
    fn downcast(__p: Ptr<Obs>) -> Ptr<P> {
        (__p).map_non_null(|__p| __p.derived_ptr::<P>(offset_of_field!(P, __base)))
    }
}
impl Polymorphic for P {
    fn dynamic_cast<__D: 'static>(__p: Ptr<P>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl P {
    fn delete_virtual(__p: Ptr<P>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl P {
    fn destroy_virtual(this: LvalueRef<P>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl P {
    pub fn constructor_1(this: Ptr<Self>, n: ParameterObject<Vec<i8>>) {
        let n = n.as_pointer();
        Obs::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&P::__VTABLE_0));
        field!(this, n).write((*n.upgrade().deref()).clone());
        field!(this, t).write(0);
    }
    pub fn on(this: LvalueRef<Self>, mut x: i32) {
        let this = this.as_pointer();
        {
            field!(this, t).with_mut(|__v| *__v = *__v + x)
        };
        printf!(
            b"%s%d ",
            (field_ref!(this, n).decay()),
            this.with(|__s| __s.t)
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<P>>) {
        let _a0 = _a0.const_cast();
        Obs::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&P::__VTABLE_0));
        field!(this, n).write(((*_a0.upgrade().deref()).n).clone());
        field!(this, t).write(_a0.with(|__s| __s.t));
    }
}
impl Destructible for P {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(&P::__VTABLE_0));
        printf!(b"~P%s ", (field_ref!(this, n).decay()));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, n)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(16)]
pub struct L {
    #[offset(0)]
    pub v: i32,
    #[offset(8)]
    #[byte_size(8)]
    pub next: std_unique_ptr_L__std_default_delete_L__,
}
impl L {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<L>) {
        let _a0 = _a0.as_pointer();
        field!(this, v).write({ (*_a0.upgrade().deref()).v });
        std_unique_ptr_L__std_default_delete_L__::constructor_6(
            field_ptr!(this, next),
            RvalueRef::bind(field_ptr!(_a0, next)),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, v).write(0_i32);
        std_unique_ptr_L__std_default_delete_L__::constructor_1_1(field_ptr!(this, next));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct S {
    #[offset(0)]
    #[byte_size(16)]
    pub s: std_shared_ptr_std_basic_string_char__,
    #[offset(16)]
    pub n: i32,
}
impl S {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<S>>) {
        let _a0 = _a0.const_cast();
        std_shared_ptr_std_basic_string_char__::constructor_9(
            field_ptr!(this, s),
            LvalueRef::bind(field_ptr!(_a0, s)),
        );
        field!(this, n).write(_a0.with(|__s| __s.n));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<S>) {
        let _a0 = _a0.as_pointer();
        std_shared_ptr_std_basic_string_char__::constructor_11(
            field_ptr!(this, s),
            RvalueRef::bind(field_ptr!(_a0, s)),
        );
        field!(this, n).write({ (*_a0.upgrade().deref()).n });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for S {
    fn default() -> Self {
        {
            S {
                s: <std_shared_ptr_std_basic_string_char__>::default(),
                n: 0_i32,
            }
        }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        object!(a, W::constructor_1(3));
        object!(b, W::constructor_2(RvalueRef::bind(a.as_pointer())));
        printf!(
            b"%d %d ",
            ({ W::get(LvalueRef::bind(a.as_pointer()),) }),
            ({ W::get(LvalueRef::bind(b.as_pointer()),) })
        );
    }
    printf!(b"\n");
    {
        object!(
            t,
            std_unique_ptr_T__std_default_delete_T__::constructor_1_1()
        );
        {
            temporary!(__tmp_13: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..5).map(|_| ZeroInitialization::zero_init()).collect())));
            temporary!(__tmp_12: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            let __range1: Ptr<CxxInitializerList<i32>> = temporary!(
                __tmp_12 = Rc::new(RefCell::new(CxxInitializerList::new(
                    (temporary!(
                        __tmp_13 = Rc::new(RefCell::new(Box::<[_]>::from([5, 2, 8, 1, 9,])))
                    )
                    .decay()),
                    5
                )))
            );
            let __begin1: Value<Ptr<i32>> =
                Rc::new(RefCell::new(({ (*__range1.upgrade().deref()).begin() })));
            let __end1: Value<Ptr<i32>> =
                Rc::new(RefCell::new(({ (*__range1.upgrade().deref()).end() })));
            'loop_: for _ in Iterator::new(
                (__begin1.as_pointer()).bind_lvalue(),
                (__end1.as_pointer()).bind_lvalue_const(),
            ) {
                let mut k: i32 = ((*__begin1.borrow()).read());
                ({ ins_20(LvalueRef::bind(t.as_pointer()), k) });
            }
        }
        ({ walk_22(LvalueRef::bind(t.as_pointer())) });
        printf!(
            b"%d ",
            ({
                sum_21(
                    ({
                        std_unique_ptr_T__std_default_delete_T__::get(LvalueRef::bind(
                            t.as_pointer(),
                        ))
                    }),
                )
            })
        );
        object!(
            x,
            std_unique_ptr_T__std_default_delete_T__::constructor_6(RvalueRef::bind(field_ptr!(
                ({
                    std_unique_ptr_T__std_default_delete_T__::operator_arrow(LvalueRef::bind(
                        t.as_pointer(),
                    ))
                }),
                l
            )))
        );
        printf!(
            b"%d",
            ({
                sum_21(
                    ({
                        std_unique_ptr_T__std_default_delete_T__::get(LvalueRef::bind(
                            t.as_pointer(),
                        ))
                    }),
                )
            })
        );
    }
    printf!(b"\n");
    {
        object!(s, Sub::constructor_1());
        object!(a, (std_shared_ptr_P_), |a| ({
            make_shared_18(a.clone(), Ptr::<i8>::from_string_literal(b"a"))
        }));
        {
            temporary!(__tmp_14: Value<std_weak_ptr_Obs_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            CxxVector::push_back(
                (field_ptr!(s.as_pointer(), o)).bind_lvalue(),
                (temporary!(
                    __tmp_14,
                    std_weak_ptr_Obs_::constructor_4_1(
                        __tmp_14.as_pointer(),
                        LvalueRef::bind(a.as_pointer())
                    )
                ))
                .bind_rvalue(),
            )
        };
        {
            object!(b, (std_shared_ptr_P_), |b| ({
                make_shared_18(b.clone(), Ptr::<i8>::from_string_literal(b"b"))
            }));
            {
                temporary!(__tmp_15: Value<std_weak_ptr_Obs_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                CxxVector::push_back(
                    (field_ptr!(s.as_pointer(), o)).bind_lvalue(),
                    (temporary!(
                        __tmp_15,
                        std_weak_ptr_Obs_::constructor_4_1(
                            __tmp_15.as_pointer(),
                            LvalueRef::bind(b.as_pointer())
                        )
                    ))
                    .bind_rvalue(),
                )
            };
            ({ Sub::fire(LvalueRef::bind(s.as_pointer()), 1) });
        }
        ({ Sub::fire(LvalueRef::bind(s.as_pointer()), 2) });
    }
    printf!(b"\n");
    {
        object!(
            h,
            std_unique_ptr_L__std_default_delete_L__::constructor_1_1()
        );
        {
            let mut i: i32 = 0;
            'loop_: while (i < 3) {
                'for_body: {
                    object!(n, (std_unique_ptr_L__std_default_delete_L__), |n| ({
                        make_unique_17(n.clone())
                    }));
                    field!(
                        ({
                            std_unique_ptr_L__std_default_delete_L__::operator_arrow(
                                LvalueRef::bind(n.as_pointer()),
                            )
                        }),
                        v
                    )
                    .write(i);
                    assign!(
                        *field_ptr!(
                            ({
                                std_unique_ptr_L__std_default_delete_L__::operator_arrow(
                                    LvalueRef::bind(n.as_pointer()),
                                )
                            }),
                            next
                        ) = RvalueRef(h)
                    );
                    assign!(h = RvalueRef(n));
                }
                i.postfix_inc();
            }
        }
        {
            let mut p: Ptr<L> = ({
                std_unique_ptr_L__std_default_delete_L__::get(LvalueRef::bind(h.as_pointer()))
            });
            'loop_: while !(p).is_null() {
                'for_body: {
                    printf!(b"%d ", p.with(|__s| __s.v));
                }
                p = ({
                    std_unique_ptr_L__std_default_delete_L__::get(LvalueRef::bind(field_ptr!(
                        p, next
                    )))
                });
            }
        }
        assign!(
            h = RvalueRef(*field_ptr!(
                ({
                    std_unique_ptr_L__std_default_delete_L__::operator_arrow(LvalueRef::bind(
                        h.as_pointer(),
                    ))
                }),
                next
            ))
        );
        printf!(
            b"%d",
            ({
                std_unique_ptr_L__std_default_delete_L__::operator_arrow(LvalueRef::bind(
                    h.as_pointer(),
                ))
            })
            .with(|__s| __s.v)
        );
    }
    printf!(b"\n");
    {
        object!(a, (S), |a| {
            ({
                make_shared_19(
                    field_ptr!(a.clone(), s),
                    Ptr::<i8>::from_string_literal(b"hi"),
                )
            });
            (field_ptr!(a.clone(), n)).write(1);
        });
        object!(b, S::constructor_2(LvalueRef::bind(a.as_pointer())));
        {
            let mut __tmp_16 = {
                ({
                    std_shared_ptr_std_basic_string_char__::operator_arrow(LvalueRef::bind(
                        field_ptr!(b.as_pointer(), s),
                    ))
                })
            };
            let __s = (Ptr::<i8>::from_string_literal(b"!")).to_c_bytes();
            __tmp_16.with_mut(|__v: &mut Vec<i8>| __v.append_chars(&__s));
        };
        printf!(
            b"%s %ld ",
            (({
                std_shared_ptr_std_basic_string_char__::operator_arrow(LvalueRef::bind(field_ptr!(
                    a.as_pointer(),
                    s
                )))
            })
            .decay()),
            ({
                std_shared_ptr_std_basic_string_char__::use_count(LvalueRef::bind(field_ptr!(
                    a.as_pointer(),
                    s
                )))
            })
        );
        {
            temporary!(__tmp_17: Value<S > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_17, {
                    std_shared_ptr_std_basic_string_char__::constructor_2(
                        field_ptr!(__tmp_17.as_pointer(), s),
                        Ptr::<()>::null().to_any(),
                    );
                    (field_ptr!(__tmp_17.as_pointer(), n)).write(2);
                });
                assign!(b = RvalueRef(__tmp_17))
            })
        };
        printf!(
            b"%ld",
            ({
                std_shared_ptr_std_basic_string_char__::use_count(LvalueRef::bind(field_ptr!(
                    a.as_pointer(),
                    s
                )))
            })
        );
    }
    printf!(b"\n");
    {
        object!(m, std_map_std_basic_string_char___std_shared_ptr_P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____::constructor_1());
        {
            temporary!(__tmp_18: Value<std_shared_ptr_P_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_19: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_18,
                    ({
                        make_shared_18(__tmp_18.as_pointer(), Ptr::<i8>::from_string_literal(b"x"))
                    })
                );
                assign!(*(( { temporary!(__tmp_19 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"x" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); std_map_std_basic_string_char___std_shared_ptr_P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_19.as_pointer() ) , ) } ) ).as_pointer()  = RvalueRef(__tmp_18))
            })
        };
        {
            temporary!(__tmp_20: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                P::on_virtual(
                    LvalueRef::bind(
                        ({
                            std_shared_ptr_P_ :: operator_arrow ( LvalueRef::bind((( { temporary!(__tmp_20 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"x" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); std_map_std_basic_string_char___std_shared_ptr_P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_20.as_pointer() ) , ) } ) ).as_pointer() ) , )
                        }),
                    ),
                    4,
                )
            })
        };
        {
            temporary!(__tmp_21: Value<std_shared_ptr_P_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_22: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_21,
                    std_shared_ptr_P_::constructor_2(
                        __tmp_21.as_pointer(),
                        Ptr::<()>::null().to_any()
                    )
                );
                assign!(*(( { temporary!(__tmp_22 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"x" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); std_map_std_basic_string_char___std_shared_ptr_P___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P____ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_22.as_pointer() ) , ) } ) ).as_pointer()  = RvalueRef(__tmp_21))
            })
        };
        printf!(
            b"%zu",
            ({
                std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_shared_ptr_P____std___cpp2rust_key_of_map_std_basic_string_char___std_shared_ptr_P____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_shared_ptr_P_____true_::size ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , )
            })
        );
    }
    printf!(b"\n");
    0
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ { type IndirectionResult = LvalueRef<(Value<Vec<i8>>, Value<std_shared_ptr_P_>) >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Value<Vec<i8>>, Value<std_shared_ptr_P_>) > { let a = a.const_cast(); LvalueRef ::bind ( (( { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (( { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write ( ( { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) } ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for std_shared_ptr_P_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        std_shared_ptr_P_::constructor_9(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_shared_ptr_P_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_shared_ptr_P_::constructor_11(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for std_weak_ptr_Obs_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        std_weak_ptr_Obs_::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_weak_ptr_Obs_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_weak_ptr_Obs_::constructor_5(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_shared_ptr_P____false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl CopyAssignable for std_shared_ptr_Obs_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_Obs_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_Obs_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_Obs_::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_P_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_P_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_W_I__std_default_delete_W_I__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_W_I__std_default_delete_W_I__::move_assign is never defined")
    }
}
impl MoveAssignable for std_weak_ptr_Obs_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_weak_ptr_Obs_::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {}
