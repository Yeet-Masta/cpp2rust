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
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__D___false__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__D___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__D___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__D___false__
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<D>);
    type Pointer = Ptr<(Value<i32>, Value<D>)>;
    type Reference = LvalueRef<(Value<i32>, Value<D>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__D___true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__D___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__D___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__D___true__
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<D>);
    type Pointer = Ptr<(Value<i32>, Value<D>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<D>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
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
        return ({ (a.read()) } < { (b.read()) });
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
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<D>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
    args_3: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__D__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    {
        return {
            let __p = Ptr::alloc(
                <std___cpp2rust_tree_node_std_pair_const_int__D__ as ZeroInitialization>::zero_init(
                ),
            );
            std___cpp2rust_tree_node_std_pair_const_int__D__::constructor_2_1(
                __p.clone(),
                { (*args_1.upgrade().deref()) },
                RvalueRef::bind((args_2).clone()),
                RvalueRef::bind((args_3).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<D>)>>>,
    args: LvalueRef<Const<(Value<i32>, Value<D>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__D__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(
                <std___cpp2rust_tree_node_std_pair_const_int__D__ as ZeroInitialization>::zero_init(
                ),
            );
            std___cpp2rust_tree_node_std_pair_const_int__D__::constructor_1_2(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<D>)>>>,
    args: RvalueRef<(Value<i32>, Value<D>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__D__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(
                <std___cpp2rust_tree_node_std_pair_const_int__D__ as ZeroInitialization>::zero_init(
                ),
            );
            std___cpp2rust_tree_node_std_pair_const_int__D__::constructor_1_3(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_3(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<D>)>>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_int__D__>,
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
    __return: Ptr<CxxAllocator<(Value<i32>, Value<D>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<D>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_5(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<D>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<D>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_6(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<D>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<D>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_7(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<D>)>>,
    other: LvalueRef<CxxAllocator<(Value<i32>, Value<D>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_8(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<D>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<D>)>>>,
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
pub struct std___cpp2rust_key_of_map_int__D_ {}
impl std___cpp2rust_key_of_map_int__D_ {
    pub fn key(value: LvalueRef<Const<(Value<i32>, Value<D>)>>) -> LvalueRef<Const<i32>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__D____std_pair_const_int__D___std_allocator_std_pair_const_int__D___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_int__D__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<i32>, Value<D>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__D____std_pair_const_int__D___std_allocator_std_pair_const_int__D___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__D____std_pair_const_int__D___std_allocator_std_pair_const_int__D___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_int__D__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<i32>, Value<D>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__D____std_pair_const_int__D___std_allocator_std_pair_const_int__D___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__D__ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<i32>, Value<D>)> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__D____std_pair_const_int__D___std_allocator_std_pair_const_int__D___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__D____std_pair_const_int__D___std_allocator_std_pair_const_int__D___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__D____std_pair_const_int__D___std_allocator_std_pair_const_int__D___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__D____std_pair_const_int__D___std_allocator_std_pair_const_int__D___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__D____std_pair_const_int__D___std_allocator_std_pair_const_int__D___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__D____std_pair_const_int__D___std_allocator_std_pair_const_int__D___ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_3 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__D____std_pair_const_int__D___std_allocator_std_pair_const_int__D___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__D____std_pair_const_int__D___std_allocator_std_pair_const_int__D___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_int__D__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<i32>, Value<D>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__D___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__D____std_pair_const_int__D___std_allocator_std_pair_const_int__D____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_int__D___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__D____std_pair_const_int__D___std_allocator_std_pair_const_int__D___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__D___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__D____std_pair_const_int__D___std_allocator_std_pair_const_int__D____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__D___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__D____std_pair_const_int__D___std_allocator_std_pair_const_int__D____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__D____std_pair_const_int__D___std_allocator_std_pair_const_int__D___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, node)));
 } }); } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__D___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__D____std_pair_const_int__D___std_allocator_std_pair_const_int__D____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__D___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__D____std_pair_const_int__D___std_allocator_std_pair_const_int__D____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__D___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__D____std_pair_const_int__D___std_allocator_std_pair_const_int__D___ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_int__D__ {
    pub fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<Const<(Value<i32>, Value<D>)>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
            }
        });
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__D__ {
    pub fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<(Value<i32>, Value<D>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((field_ptr!(this, value)), (((args).clone()).bind_rvalue(),));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
            }
        });
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__D__ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<i32>,
        args: RvalueRef<i32>,
    ) {
        let key = key.as_pointer();
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
            D::constructor_1(
                (field_ptr!(this, value)).with(|__p| __p.1.as_pointer()),
                (args.read()),
            );
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(88)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__D__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(56)]
    pub value: (Value<i32>, Value<D>),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_int__D__ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tree_node_std_pair_const_int__D__>,
    ) -> Ptr<std___cpp2rust_tree_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__D__> for std___cpp2rust_tree_link {
    fn downcast(
        __p: Ptr<std___cpp2rust_tree_link>,
    ) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__D__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__D__>(offset_of_field!(
                std___cpp2rust_tree_node_std_pair_const_int__D__,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__D__ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_tree_node_std_pair_const_int__D__>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __base).write(((*_a0.upgrade().deref()).__base).clone());
        Constructor::construct(
            (field_ptr!(this, value)),
            ((field_ptr!(_a0, value)).bind_lvalue_const(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
            }
        });
    }
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_int__D__>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write(((*_a0.upgrade().deref()).__base).clone());
        Constructor::construct(
            (field_ptr!(this, value)),
            ((field_ptr!(_a0, value)).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
            }
        });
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__D___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__D___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<D>)> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__D__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__D__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<i32>, Value<D>)> {
        let this = this.const_cast();
        return (field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__D__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__D__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__D___false_> {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_9(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__D___false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__D___false_ =
            (*this.upgrade().deref()).clone();
        let __rhs = ({ __cpp2rust_tree_next_9(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__D___false_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<D>);
    type Pointer = Ptr<(Value<i32>, Value<D>)>;
    type Reference = LvalueRef<(Value<i32>, Value<D>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__D___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_const_int__D___false_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__D___true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__D___false_>>,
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__D___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__D___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__D___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<D>);
    type Pointer = Ptr<(Value<i32>, Value<D>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<D>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_ne_15(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__D___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__D___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_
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
    allocator_: CxxAllocator<(Value<i32>, Value<D>)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); ( { std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_4 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); ( { std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__D___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__D___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__D___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__D___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__D___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__D___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__D___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__D___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__D___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__lower_bound_79_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__D__ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_3 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_5 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_int__D___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_0: Value<std___cpp2rust_tree_iterator_std_pair_const_int__D___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_0 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_ne_15 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_0.as_pointer() ) , ) } ) } { 'for_body: { { temporary!(__tmp_1: Value<std___cpp2rust_tree_iterator_std_pair_const_int__D___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__D___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__D___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__new_75_struct_std_pair_const_int__struct_D_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_std_pair_const_int__D___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__D___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__D_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__D__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__D__, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left = ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_10 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__D__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__D___false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__D_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_14 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__D___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__D___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__D___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__D__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__D_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__D___false_ = ( { std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__D_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__D___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__D__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__D___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_2: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__D___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_2, ( { std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_2.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__D__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__D__, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__new_75_const_struct_std_pair_const_int__struct_D__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__D__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__D__, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} fn __new_75_struct_std___cpp2rust_mapped_int_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, args_2: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__D__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); let args_2 = args_2.as_pointer(); return ( { __cpp2rust_new_node_0 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , RvalueRef ::bind ( (args_2 ).clone() ) , ) } ) ;
} fn __new_75_const_struct_std_pair_const_int__struct_D__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<i32>, Value<D>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__D__ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_1 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_int__struct_D_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<D>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__D__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_2 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_8 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_6 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_7 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_int__D__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_int_,
}
impl std_map_int__D__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_int__D__std_less_int___std_allocator_std_pair_const_int__D___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_> for std_map_int__D__std_less_int___std_allocator_std_pair_const_int__D___ {  fn upcast(__p: Ptr< std_map_int__D__std_less_int___std_allocator_std_pair_const_int__D___ > ) -> Ptr< std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_int__D__std_less_int___std_allocator_std_pair_const_int__D___> for std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_ > ) -> Ptr< std_map_int__D__std_less_int___std_allocator_std_pair_const_int__D___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_int__D__std_less_int___std_allocator_std_pair_const_int__D___>(offset_of_field!(std_map_int__D__std_less_int___std_allocator_std_pair_const_int__D___, __base))) } }
impl std_map_int__D__std_less_int___std_allocator_std_pair_const_int__D___ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::constructor_1(field_ptr!(this, __base)) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std_map_int__D__std_less_int___std_allocator_std_pair_const_int__D___>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std_map_int__D__std_less_int___std_allocator_std_pair_const_int__D___>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn emplace_7_int_int_0(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__D___false_>,
            Value<bool>,
        )>,
        key: RvalueRef<i32>,
        value: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        let value = value.as_pointer();
        ({
            std_map_int__D__std_less_int___std_allocator_std_pair_const_int__D___::__try_emplace_12_int_int ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (value ).clone() ) , )
        });
        return;
    }
    fn __try_emplace_12_int_int(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__D___false_>,
            Value<bool>,
        )>,
        key: RvalueRef<i32>,
        args: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        let args = args.as_pointer();
        let mut parent: Ptr<std___cpp2rust_tree_link> = ({
            std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        });
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_3: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_3 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::__new_75_struct_std___cpp2rust_mapped_int_int ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_3.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
        return;
    }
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
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(32)]
pub struct A {
    #[offset(0)]
    #[byte_size(32)]
    pub n: Vec<i8>,
}
impl A {
    pub fn constructor_1(this: Ptr<Self>, n: LvalueRef<Const<Vec<i8>>>) {
        let n = n.const_cast();
        field!(this, n).write((*n.upgrade().deref()).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, n)));
            }
        });
        printf!(b"A(%s) ", (n.decay()));
    }
}
impl Destructible for A {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        printf!(b"~A(%s) ", (field_ref!(this, n).decay()));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, n)));
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(40)]
pub struct B {
    #[offset(0)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<A>,
    #[offset(8)]
    #[byte_size(32)]
    pub __vbase: VirtualBase<A>,
}
impl Upcast<A> for B {
    fn upcast(__p: Ptr<B>) -> Ptr<A> {
        (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
    }
}
impl B {
    pub fn constructor_1(this: Ptr<Self>, mut t: i32) {
        Self::constructor_1_base(this, true, t)
    }
    pub fn constructor_1_base(this: Ptr<Self>, __complete: bool, mut t: i32) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            {
                temporary!(__tmp_4: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                A::constructor_1(
                    this.clone().with(|__s| __s.__vbase_ptr.clone()),
                    LvalueRef::bind(temporary!(
                        __tmp_4 = Rc::new(RefCell::new({
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    )),
                )
            };
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
            }
        });
        printf!(b"B ");
        if (t == 1) {
            ::libcc2rs::throw(Ptr::alloc(1), "int", [("i", |__p| Box::new(__p))]);
        }
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<B>>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub fn constructor_3_base(this: Ptr<Self>, __complete: bool, _a0: LvalueRef<Const<B>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            (this.clone().with(|__s| __s.__vbase_ptr.clone()))
                .write((*_a0.with(|__s| __s.__vbase_ptr.clone()).upgrade().deref()).clone());
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
            }
        });
    }
}
impl Destructible for B {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        printf!(b"~B ");
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(40)]
pub struct C {
    #[offset(0)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<A>,
    #[offset(8)]
    #[byte_size(32)]
    pub __vbase: VirtualBase<A>,
}
impl Upcast<A> for C {
    fn upcast(__p: Ptr<C>) -> Ptr<A> {
        (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
    }
}
impl C {
    pub fn constructor_1(this: Ptr<Self>, mut t: i32) {
        Self::constructor_1_base(this, true, t)
    }
    pub fn constructor_1_base(this: Ptr<Self>, __complete: bool, mut t: i32) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            {
                temporary!(__tmp_5: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                A::constructor_1(
                    this.clone().with(|__s| __s.__vbase_ptr.clone()),
                    LvalueRef::bind(temporary!(
                        __tmp_5 = Rc::new(RefCell::new({
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"c")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    )),
                )
            };
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
            }
        });
        printf!(b"C ");
        if (t == 2) {
            ::libcc2rs::throw(Ptr::alloc(2), "int", [("i", |__p| Box::new(__p))]);
        }
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<C>>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub fn constructor_3_base(this: Ptr<Self>, __complete: bool, _a0: LvalueRef<Const<C>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            (this.clone().with(|__s| __s.__vbase_ptr.clone()))
                .write((*_a0.with(|__s| __s.__vbase_ptr.clone()).upgrade().deref()).clone());
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
            }
        });
    }
}
impl Destructible for C {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        printf!(b"~C ");
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(120)]
pub struct D {
    #[offset(0)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<A>,
    #[not_assigned]
    #[offset(8)]
    #[byte_size(32)]
    pub __vbase: VirtualBase<A>,
    #[offset(40)]
    #[byte_size(40)]
    pub __base: B,
    #[offset(80)]
    #[byte_size(40)]
    pub __base_1: C,
}
impl Upcast<A> for D {
    fn upcast(__p: Ptr<D>) -> Ptr<A> {
        (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
    }
}
impl Upcast<B> for D {
    fn upcast(__p: Ptr<D>) -> Ptr<B> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<D> for B {
    fn downcast(__p: Ptr<B>) -> Ptr<D> {
        (__p).map_non_null(|__p| __p.derived_ptr::<D>(offset_of_field!(D, __base)))
    }
}
impl Upcast<C> for D {
    fn upcast(__p: Ptr<D>) -> Ptr<C> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base_1))
    }
}
impl Downcast<D> for C {
    fn downcast(__p: Ptr<C>) -> Ptr<D> {
        (__p).map_non_null(|__p| __p.derived_ptr::<D>(offset_of_field!(D, __base_1)))
    }
}
impl D {
    pub fn constructor_1(this: Ptr<Self>, mut t: i32) {
        Self::constructor_1_base(this, true, t)
    }
    pub fn constructor_1_base(this: Ptr<Self>, __complete: bool, mut t: i32) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            {
                temporary!(__tmp_6: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                A::constructor_1(
                    this.clone().with(|__s| __s.__vbase_ptr.clone()),
                    LvalueRef::bind(temporary!(
                        __tmp_6 = Rc::new(RefCell::new({
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"d")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    )),
                )
            };
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
            }
        });
        (field_ptr!((field_ptr!(this, __base)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        B::constructor_1_base(field_ptr!(this, __base), false, t);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        (field_ptr!((field_ptr!(this, __base_1)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        C::constructor_1_base(field_ptr!(this, __base_1), false, t);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base_1)));
            }
        });
        printf!(b"D ");
        if (t == 3) {
            ::libcc2rs::throw(Ptr::alloc(3), "int", [("i", |__p| Box::new(__p))]);
        }
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<D>>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub fn constructor_3_base(this: Ptr<Self>, __complete: bool, _a0: LvalueRef<Const<D>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            (this.clone().with(|__s| __s.__vbase_ptr.clone()))
                .write((*_a0.with(|__s| __s.__vbase_ptr.clone()).upgrade().deref()).clone());
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
            }
        });
        (field_ptr!((field_ptr!(this, __base)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        B::constructor_3_base(
            field_ptr!(this, __base),
            false,
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        (field_ptr!((field_ptr!(this, __base_1)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        C::constructor_3_base(
            field_ptr!(this, __base_1),
            false,
            LvalueRef::bind(field_ptr!(_a0, __base_1)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base_1)));
            }
        });
    }
}
impl Destructible for D {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        printf!(b"~D ");
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base_1)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct E1 {
    #[offset(0)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<std_exception>,
    #[offset(8)]
    #[byte_size(8)]
    pub __vbase: VirtualBase<std_exception>,
}
impl E1 {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<E1>(c"2E1"),
        __cast: |__this, __type| {
            let __p = VirtualBase::<std_exception>::owner::<E1>(&(__this));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<E1>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<std_exception>::owner::<E1>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<std_exception>::owner::<E1>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            E1::what(LvalueRef::bind(VirtualBase::<std_exception>::owner::<E1>(
                &(__this.const_cast()),
            )))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<E1>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone())),
        ))
    }
}
impl Upcast<std_exception> for E1 {
    fn upcast(__p: Ptr<E1>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
    }
}
impl Polymorphic for E1 {
    fn dynamic_cast<__D: 'static>(__p: Ptr<E1>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl E1 {
    fn delete_virtual(__p: Ptr<E1>) {
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl E1 {
    fn destroy_virtual(this: LvalueRef<E1>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl E1 {
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"e1");
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<E1>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub fn constructor_2_base(this: Ptr<Self>, __complete: bool, _a0: LvalueRef<Const<E1>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            std_exception::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind(_a0.with(|__s| __s.__vbase_ptr.clone())),
            );
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
            }
        });
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&E1::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<E1>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub fn constructor_3_base(this: Ptr<Self>, __complete: bool, _a0: RvalueRef<E1>) {
        let _a0 = _a0.as_pointer();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            std_exception::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind({ (*_a0.upgrade().deref()).__vbase_ptr.clone() }),
            );
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
            }
        });
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&E1::__VTABLE_0));
    }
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
            std_exception::constructor_1(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
            }
        });
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&E1::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct E2 {
    #[offset(0)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<std_exception>,
    #[offset(8)]
    #[byte_size(8)]
    pub __vbase: VirtualBase<std_exception>,
}
impl E2 {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<E2>(c"2E2"),
        __cast: |__this, __type| {
            let __p = VirtualBase::<std_exception>::owner::<E2>(&(__this));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<E2>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<std_exception>::owner::<E2>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<std_exception>::owner::<E2>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_exception::what(LvalueRef::bind(
                (VirtualBase::<std_exception>::owner::<E2>(&(__this.const_cast())))
                    .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone())),
            ))
        },
    };
}
impl Upcast<std_exception> for E2 {
    fn upcast(__p: Ptr<E2>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
    }
}
impl Polymorphic for E2 {
    fn dynamic_cast<__D: 'static>(__p: Ptr<E2>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl E2 {
    fn delete_virtual(__p: Ptr<E2>) {
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl E2 {
    fn destroy_virtual(this: LvalueRef<E2>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl E2 {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<E2>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub fn constructor_2_base(this: Ptr<Self>, __complete: bool, _a0: LvalueRef<Const<E2>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            std_exception::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind(_a0.with(|__s| __s.__vbase_ptr.clone())),
            );
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
            }
        });
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&E2::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<E2>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub fn constructor_3_base(this: Ptr<Self>, __complete: bool, _a0: RvalueRef<E2>) {
        let _a0 = _a0.as_pointer();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            std_exception::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind({ (*_a0.upgrade().deref()).__vbase_ptr.clone() }),
            );
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
            }
        });
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&E2::__VTABLE_0));
    }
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
            std_exception::constructor_1(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
            }
        });
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&E2::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct E3 {
    #[offset(0)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<std_exception>,
    #[not_assigned]
    #[offset(8)]
    #[byte_size(8)]
    pub __vbase: VirtualBase<std_exception>,
    #[offset(16)]
    #[byte_size(16)]
    pub __base: E1,
    #[offset(32)]
    #[byte_size(16)]
    pub __base_1: E2,
    #[offset(48)]
    pub code: i32,
}
impl E3 {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<E3>(c"2E3"),
        __cast: |__this, __type| {
            let __p = VirtualBase::<std_exception>::owner::<E3>(&(__this));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<E3>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<E1>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<E2>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base_1)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<std_exception>::owner::<E3>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<std_exception>::owner::<E3>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            E1::what(LvalueRef::bind(
                (VirtualBase::<std_exception>::owner::<E3>(&(__this.const_cast())))
                    .map_non_null(|__p| field_ptr!(__p, __base)),
            ))
        },
    };
}
impl Upcast<std_exception> for E3 {
    fn upcast(__p: Ptr<E3>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
    }
}
impl Upcast<E1> for E3 {
    fn upcast(__p: Ptr<E3>) -> Ptr<E1> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<E3> for E1 {
    fn downcast(__p: Ptr<E1>) -> Ptr<E3> {
        (__p).map_non_null(|__p| __p.derived_ptr::<E3>(offset_of_field!(E3, __base)))
    }
}
impl Upcast<E2> for E3 {
    fn upcast(__p: Ptr<E3>) -> Ptr<E2> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base_1))
    }
}
impl Downcast<E3> for E2 {
    fn downcast(__p: Ptr<E2>) -> Ptr<E3> {
        (__p).map_non_null(|__p| __p.derived_ptr::<E3>(offset_of_field!(E3, __base_1)))
    }
}
impl Polymorphic for E3 {
    fn dynamic_cast<__D: 'static>(__p: Ptr<E3>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl E3 {
    fn delete_virtual(__p: Ptr<E3>) {
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl E3 {
    fn destroy_virtual(this: LvalueRef<E3>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl E3 {
    pub fn constructor_1(this: Ptr<Self>, mut c: i32) {
        Self::constructor_1_base(this, true, c)
    }
    pub fn constructor_1_base(this: Ptr<Self>, __complete: bool, mut c: i32) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            std_exception::constructor_1(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
            }
        });
        (field_ptr!((field_ptr!(this, __base)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        E1::constructor_1_base(field_ptr!(this, __base), false);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        (field_ptr!((field_ptr!(this, __base_1)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        E2::constructor_1_base(field_ptr!(this, __base_1), false);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base_1)));
            }
        });
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&E3::__VTABLE_0));
        field!(this, code).write(c);
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<E3>>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub fn constructor_3_base(this: Ptr<Self>, __complete: bool, _a0: LvalueRef<Const<E3>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            std_exception::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind(_a0.with(|__s| __s.__vbase_ptr.clone())),
            );
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
            }
        });
        (field_ptr!((field_ptr!(this, __base)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        E1::constructor_2_base(
            field_ptr!(this, __base),
            false,
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        (field_ptr!((field_ptr!(this, __base_1)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        E2::constructor_2_base(
            field_ptr!(this, __base_1),
            false,
            LvalueRef::bind(field_ptr!(_a0, __base_1)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base_1)));
            }
        });
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&E3::__VTABLE_0));
        field!(this, code).write(_a0.with(|__s| __s.code));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<E3>) {
        Self::constructor_4_base(this, true, _a0)
    }
    pub fn constructor_4_base(this: Ptr<Self>, __complete: bool, _a0: RvalueRef<E3>) {
        let _a0 = _a0.as_pointer();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            std_exception::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind({ (*_a0.upgrade().deref()).__vbase_ptr.clone() }),
            );
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
            }
        });
        (field_ptr!((field_ptr!(this, __base)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        E1::constructor_3_base(
            field_ptr!(this, __base),
            false,
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        (field_ptr!((field_ptr!(this, __base_1)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        E2::constructor_3_base(
            field_ptr!(this, __base_1),
            false,
            RvalueRef::bind(field_ptr!(_a0, __base_1)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base_1)));
            }
        });
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr).write(VPtr::new(&E3::__VTABLE_0));
        field!(this, code).write({ (*_a0.upgrade().deref()).code });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct Base_int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Base_int__VTable>,
    #[offset(8)]
    pub v: i32,
}
pub struct Base_int__VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Base_int_>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Base_int_>),
    pub __destroy: fn(Ptr<Base_int_>),
    pub get: fn(LvalueRef<Const<Base_int_>>) -> i32,
}
impl Base_int_ {
    const __VTABLE_0: Base_int__VTable = Base_int__VTable {
        __type: TypeInfo::of::<Base_int_>(c"4BaseIiE"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Base_int_>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = __this;
            __p.delete();
        },
        __destroy: |__this| {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        get: |__this| Base_int_::get(LvalueRef::bind(__this.const_cast())),
    };
    pub fn get_virtual(this: LvalueRef<Const<Base_int_>>) -> i32 {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().get;
        __f(this)
    }
}
impl Polymorphic for Base_int_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Base_int_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Base_int_ {
    fn delete_virtual(__p: Ptr<Base_int_>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Base_int_ {
    fn destroy_virtual(this: LvalueRef<Base_int_>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Base_int_ {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, __vptr).write(VPtr::new(&Base_int_::__VTABLE_0));
        field!(this, v).write(v);
    }
    pub fn get(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return this.with(|__s| __s.v);
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<Base_int_>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Base_int_::__VTABLE_0));
        field!(this, v).write(_a0.with(|__s| __s.v));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct Base_double_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Base_double__VTable>,
    #[offset(8)]
    pub v: f64,
}
pub struct Base_double__VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Base_double_>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Base_double_>),
    pub __destroy: fn(Ptr<Base_double_>),
    pub get: fn(LvalueRef<Const<Base_double_>>) -> f64,
}
impl Base_double_ {
    const __VTABLE_0: Base_double__VTable = Base_double__VTable {
        __type: TypeInfo::of::<Base_double_>(c"4BaseIdE"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Base_double_>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = __this;
            __p.delete();
        },
        __destroy: |__this| {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        get: |__this| Base_double_::get(LvalueRef::bind(__this.const_cast())),
    };
    pub fn get_virtual(this: LvalueRef<Const<Base_double_>>) -> f64 {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().get;
        __f(this)
    }
}
impl Polymorphic for Base_double_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Base_double_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Base_double_ {
    fn delete_virtual(__p: Ptr<Base_double_>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Base_double_ {
    fn destroy_virtual(this: LvalueRef<Base_double_>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Base_double_ {
    pub fn constructor_1(this: Ptr<Self>, mut v: f64) {
        field!(this, __vptr).write(VPtr::new(&Base_double_::__VTABLE_0));
        field!(this, v).write(v);
    }
    pub fn get(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.const_cast();
        return this.with(|__s| __s.v);
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<Base_double_>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Base_double_::__VTABLE_0));
        field!(this, v).write(_a0.with(|__s| __s.v));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct L_int_ {
    #[offset(0)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<Base_int_>,
    #[offset(8)]
    #[byte_size(16)]
    pub __vbase: VirtualBase<Base_int_>,
}
impl L_int_ {
    const __VTABLE_0: Base_int__VTable = Base_int__VTable {
        __type: TypeInfo::of::<L_int_>(c"1LIiE"),
        __cast: |__this, __type| {
            let __p = VirtualBase::<Base_int_>::owner::<L_int_>(&(__this));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<L_int_>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Base_int_>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<Base_int_>::owner::<L_int_>(&(__this));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<Base_int_>::owner::<L_int_>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        get: |__this| {
            Base_int_::get(LvalueRef::bind(
                (VirtualBase::<Base_int_>::owner::<L_int_>(&(__this.const_cast())))
                    .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone())),
            ))
        },
    };
}
impl Upcast<Base_int_> for L_int_ {
    fn upcast(__p: Ptr<L_int_>) -> Ptr<Base_int_> {
        (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
    }
}
impl Polymorphic for L_int_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<L_int_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl L_int_ {
    fn delete_virtual(__p: Ptr<L_int_>) {
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl L_int_ {
    fn destroy_virtual(this: LvalueRef<L_int_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl L_int_ {
    pub fn l(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return (this.with(|__s| __s.__vbase_ptr.clone()).with(|__s| __s.v)
            + ({
                Base_int_::get_virtual(LvalueRef::bind(this.with(|__s| __s.__vbase_ptr.clone())))
            }));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<L_int_>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub fn constructor_2_base(this: Ptr<Self>, __complete: bool, _a0: LvalueRef<Const<L_int_>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            Base_int_::constructor_3(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind(_a0.with(|__s| __s.__vbase_ptr.clone())),
            );
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr)
            .write(VPtr::new(&L_int_::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<L_int_>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub fn constructor_3_base(this: Ptr<Self>, __complete: bool, _a0: RvalueRef<L_int_>) {
        let _a0 = _a0.as_pointer();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            Base_int_::constructor_3(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind({ (*_a0.upgrade().deref()).__vbase_ptr.clone() }),
            );
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr)
            .write(VPtr::new(&L_int_::__VTABLE_0));
    }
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
            Base_int_::constructor_1(this.clone().with(|__s| __s.__vbase_ptr.clone()), 0_i32);
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr)
            .write(VPtr::new(&L_int_::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct L_double_ {
    #[offset(0)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<Base_double_>,
    #[offset(8)]
    #[byte_size(16)]
    pub __vbase: VirtualBase<Base_double_>,
}
impl L_double_ {
    const __VTABLE_0: Base_double__VTable = Base_double__VTable {
        __type: TypeInfo::of::<L_double_>(c"1LIdE"),
        __cast: |__this, __type| {
            let __p = VirtualBase::<Base_double_>::owner::<L_double_>(&(__this));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<L_double_>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Base_double_>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<Base_double_>::owner::<L_double_>(&(__this));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<Base_double_>::owner::<L_double_>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        get: |__this| {
            Base_double_::get(LvalueRef::bind(
                (VirtualBase::<Base_double_>::owner::<L_double_>(&(__this.const_cast())))
                    .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone())),
            ))
        },
    };
}
impl Upcast<Base_double_> for L_double_ {
    fn upcast(__p: Ptr<L_double_>) -> Ptr<Base_double_> {
        (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
    }
}
impl Polymorphic for L_double_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<L_double_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl L_double_ {
    fn delete_virtual(__p: Ptr<L_double_>) {
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl L_double_ {
    fn destroy_virtual(this: LvalueRef<L_double_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl L_double_ {
    pub fn l(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.const_cast();
        return (this.with(|__s| __s.__vbase_ptr.clone()).with(|__s| __s.v)
            + ({
                Base_double_::get_virtual(LvalueRef::bind(this.with(|__s| __s.__vbase_ptr.clone())))
            }));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<L_double_>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub fn constructor_2_base(this: Ptr<Self>, __complete: bool, _a0: LvalueRef<Const<L_double_>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            Base_double_::constructor_3(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind(_a0.with(|__s| __s.__vbase_ptr.clone())),
            );
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr)
            .write(VPtr::new(&L_double_::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<L_double_>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub fn constructor_3_base(this: Ptr<Self>, __complete: bool, _a0: RvalueRef<L_double_>) {
        let _a0 = _a0.as_pointer();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            Base_double_::constructor_3(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind({ (*_a0.upgrade().deref()).__vbase_ptr.clone() }),
            );
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr)
            .write(VPtr::new(&L_double_::__VTABLE_0));
    }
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
            Base_double_::constructor_1(this.clone().with(|__s| __s.__vbase_ptr.clone()), 0_f64);
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr)
            .write(VPtr::new(&L_double_::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct R_int_ {
    #[offset(0)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<Base_int_>,
    #[offset(8)]
    #[byte_size(16)]
    pub __vbase: VirtualBase<Base_int_>,
}
impl R_int_ {
    const __VTABLE_0: Base_int__VTable = Base_int__VTable {
        __type: TypeInfo::of::<R_int_>(c"1RIiE"),
        __cast: |__this, __type| {
            let __p = VirtualBase::<Base_int_>::owner::<R_int_>(&(__this));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<R_int_>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Base_int_>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<Base_int_>::owner::<R_int_>(&(__this));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<Base_int_>::owner::<R_int_>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        get: |__this| {
            R_int_::get(LvalueRef::bind(VirtualBase::<Base_int_>::owner::<R_int_>(
                &(__this.const_cast()),
            )))
        },
    };
    pub fn get_virtual(this: LvalueRef<Const<R_int_>>) -> i32 {
        Base_int_::get_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone())),
        ))
    }
}
impl Upcast<Base_int_> for R_int_ {
    fn upcast(__p: Ptr<R_int_>) -> Ptr<Base_int_> {
        (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
    }
}
impl Polymorphic for R_int_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<R_int_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl R_int_ {
    fn delete_virtual(__p: Ptr<R_int_>) {
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl R_int_ {
    fn destroy_virtual(this: LvalueRef<R_int_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl R_int_ {
    pub fn get(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return (this.with(|__s| __s.__vbase_ptr.clone()).with(|__s| __s.v) * 3);
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<R_int_>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub fn constructor_2_base(this: Ptr<Self>, __complete: bool, _a0: LvalueRef<Const<R_int_>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            Base_int_::constructor_3(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind(_a0.with(|__s| __s.__vbase_ptr.clone())),
            );
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr)
            .write(VPtr::new(&R_int_::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<R_int_>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub fn constructor_3_base(this: Ptr<Self>, __complete: bool, _a0: RvalueRef<R_int_>) {
        let _a0 = _a0.as_pointer();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            Base_int_::constructor_3(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind({ (*_a0.upgrade().deref()).__vbase_ptr.clone() }),
            );
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr)
            .write(VPtr::new(&R_int_::__VTABLE_0));
    }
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
            Base_int_::constructor_1(this.clone().with(|__s| __s.__vbase_ptr.clone()), 0_i32);
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr)
            .write(VPtr::new(&R_int_::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct R_double_ {
    #[offset(0)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<Base_double_>,
    #[offset(8)]
    #[byte_size(16)]
    pub __vbase: VirtualBase<Base_double_>,
}
impl R_double_ {
    const __VTABLE_0: Base_double__VTable = Base_double__VTable {
        __type: TypeInfo::of::<R_double_>(c"1RIdE"),
        __cast: |__this, __type| {
            let __p = VirtualBase::<Base_double_>::owner::<R_double_>(&(__this));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<R_double_>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Base_double_>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<Base_double_>::owner::<R_double_>(&(__this));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<Base_double_>::owner::<R_double_>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        get: |__this| {
            R_double_::get(LvalueRef::bind(VirtualBase::<Base_double_>::owner::<
                R_double_,
            >(&(__this.const_cast()))))
        },
    };
    pub fn get_virtual(this: LvalueRef<Const<R_double_>>) -> f64 {
        Base_double_::get_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone())),
        ))
    }
}
impl Upcast<Base_double_> for R_double_ {
    fn upcast(__p: Ptr<R_double_>) -> Ptr<Base_double_> {
        (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
    }
}
impl Polymorphic for R_double_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<R_double_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl R_double_ {
    fn delete_virtual(__p: Ptr<R_double_>) {
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl R_double_ {
    fn destroy_virtual(this: LvalueRef<R_double_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl R_double_ {
    pub fn get(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.const_cast();
        return (this.with(|__s| __s.__vbase_ptr.clone()).with(|__s| __s.v) * 3_f64);
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<R_double_>>) {
        Self::constructor_2_base(this, true, _a0)
    }
    pub fn constructor_2_base(this: Ptr<Self>, __complete: bool, _a0: LvalueRef<Const<R_double_>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            Base_double_::constructor_3(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind(_a0.with(|__s| __s.__vbase_ptr.clone())),
            );
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr)
            .write(VPtr::new(&R_double_::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<R_double_>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub fn constructor_3_base(this: Ptr<Self>, __complete: bool, _a0: RvalueRef<R_double_>) {
        let _a0 = _a0.as_pointer();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            Base_double_::constructor_3(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind({ (*_a0.upgrade().deref()).__vbase_ptr.clone() }),
            );
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr)
            .write(VPtr::new(&R_double_::__VTABLE_0));
    }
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
            Base_double_::constructor_1(this.clone().with(|__s| __s.__vbase_ptr.clone()), 0_f64);
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr)
            .write(VPtr::new(&R_double_::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(72)]
pub struct LR_int_ {
    #[offset(0)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<Base_int_>,
    #[not_assigned]
    #[offset(8)]
    #[byte_size(16)]
    pub __vbase: VirtualBase<Base_int_>,
    #[offset(24)]
    #[byte_size(24)]
    pub __base: L_int_,
    #[offset(48)]
    #[byte_size(24)]
    pub __base_1: R_int_,
}
impl LR_int_ {
    const __VTABLE_0: Base_int__VTable = Base_int__VTable {
        __type: TypeInfo::of::<LR_int_>(c"2LRIiE"),
        __cast: |__this, __type| {
            let __p = VirtualBase::<Base_int_>::owner::<LR_int_>(&(__this));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<LR_int_>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Base_int_>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<L_int_>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<R_int_>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base_1)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<Base_int_>::owner::<LR_int_>(&(__this));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<Base_int_>::owner::<LR_int_>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        get: |__this| {
            R_int_::get(LvalueRef::bind(
                (VirtualBase::<Base_int_>::owner::<LR_int_>(&(__this.const_cast())))
                    .map_non_null(|__p| field_ptr!(__p, __base_1)),
            ))
        },
    };
}
impl Upcast<Base_int_> for LR_int_ {
    fn upcast(__p: Ptr<LR_int_>) -> Ptr<Base_int_> {
        (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
    }
}
impl Upcast<L_int_> for LR_int_ {
    fn upcast(__p: Ptr<LR_int_>) -> Ptr<L_int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<LR_int_> for L_int_ {
    fn downcast(__p: Ptr<L_int_>) -> Ptr<LR_int_> {
        (__p).map_non_null(|__p| __p.derived_ptr::<LR_int_>(offset_of_field!(LR_int_, __base)))
    }
}
impl Upcast<R_int_> for LR_int_ {
    fn upcast(__p: Ptr<LR_int_>) -> Ptr<R_int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base_1))
    }
}
impl Downcast<LR_int_> for R_int_ {
    fn downcast(__p: Ptr<R_int_>) -> Ptr<LR_int_> {
        (__p).map_non_null(|__p| __p.derived_ptr::<LR_int_>(offset_of_field!(LR_int_, __base_1)))
    }
}
impl Polymorphic for LR_int_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<LR_int_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl LR_int_ {
    fn delete_virtual(__p: Ptr<LR_int_>) {
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl LR_int_ {
    fn destroy_virtual(this: LvalueRef<LR_int_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl LR_int_ {
    pub fn constructor_1(this: Ptr<Self>, mut t: i32) {
        Self::constructor_1_base(this, true, t)
    }
    pub fn constructor_1_base(this: Ptr<Self>, __complete: bool, mut t: i32) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            Base_int_::constructor_1(this.clone().with(|__s| __s.__vbase_ptr.clone()), t);
        }
        (field_ptr!((field_ptr!(this, __base)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        L_int_::constructor_1_base(field_ptr!(this, __base), false);
        (field_ptr!((field_ptr!(this, __base_1)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        R_int_::constructor_1_base(field_ptr!(this, __base_1), false);
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr)
            .write(VPtr::new(&LR_int_::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<LR_int_>>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub fn constructor_3_base(this: Ptr<Self>, __complete: bool, _a0: LvalueRef<Const<LR_int_>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            Base_int_::constructor_3(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind(_a0.with(|__s| __s.__vbase_ptr.clone())),
            );
        }
        (field_ptr!((field_ptr!(this, __base)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        L_int_::constructor_2_base(
            field_ptr!(this, __base),
            false,
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        (field_ptr!((field_ptr!(this, __base_1)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        R_int_::constructor_2_base(
            field_ptr!(this, __base_1),
            false,
            LvalueRef::bind(field_ptr!(_a0, __base_1)),
        );
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr)
            .write(VPtr::new(&LR_int_::__VTABLE_0));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<LR_int_>) {
        Self::constructor_4_base(this, true, _a0)
    }
    pub fn constructor_4_base(this: Ptr<Self>, __complete: bool, _a0: RvalueRef<LR_int_>) {
        let _a0 = _a0.as_pointer();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            Base_int_::constructor_3(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind({ (*_a0.upgrade().deref()).__vbase_ptr.clone() }),
            );
        }
        (field_ptr!((field_ptr!(this, __base)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        L_int_::constructor_3_base(
            field_ptr!(this, __base),
            false,
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        (field_ptr!((field_ptr!(this, __base_1)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        R_int_::constructor_3_base(
            field_ptr!(this, __base_1),
            false,
            RvalueRef::bind(field_ptr!(_a0, __base_1)),
        );
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr)
            .write(VPtr::new(&LR_int_::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(72)]
pub struct LR_double_ {
    #[offset(0)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<Base_double_>,
    #[not_assigned]
    #[offset(8)]
    #[byte_size(16)]
    pub __vbase: VirtualBase<Base_double_>,
    #[offset(24)]
    #[byte_size(24)]
    pub __base: L_double_,
    #[offset(48)]
    #[byte_size(24)]
    pub __base_1: R_double_,
}
impl LR_double_ {
    const __VTABLE_0: Base_double__VTable = Base_double__VTable {
        __type: TypeInfo::of::<LR_double_>(c"2LRIdE"),
        __cast: |__this, __type| {
            let __p = VirtualBase::<Base_double_>::owner::<LR_double_>(&(__this));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<LR_double_>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Base_double_>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<L_double_>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<R_double_>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base_1)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<Base_double_>::owner::<LR_double_>(&(__this));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<Base_double_>::owner::<LR_double_>(&(__this));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        get: |__this| {
            R_double_::get(LvalueRef::bind(
                (VirtualBase::<Base_double_>::owner::<LR_double_>(&(__this.const_cast())))
                    .map_non_null(|__p| field_ptr!(__p, __base_1)),
            ))
        },
    };
}
impl Upcast<Base_double_> for LR_double_ {
    fn upcast(__p: Ptr<LR_double_>) -> Ptr<Base_double_> {
        (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
    }
}
impl Upcast<L_double_> for LR_double_ {
    fn upcast(__p: Ptr<LR_double_>) -> Ptr<L_double_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<LR_double_> for L_double_ {
    fn downcast(__p: Ptr<L_double_>) -> Ptr<LR_double_> {
        (__p)
            .map_non_null(|__p| __p.derived_ptr::<LR_double_>(offset_of_field!(LR_double_, __base)))
    }
}
impl Upcast<R_double_> for LR_double_ {
    fn upcast(__p: Ptr<LR_double_>) -> Ptr<R_double_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base_1))
    }
}
impl Downcast<LR_double_> for R_double_ {
    fn downcast(__p: Ptr<R_double_>) -> Ptr<LR_double_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<LR_double_>(offset_of_field!(LR_double_, __base_1))
        })
    }
}
impl Polymorphic for LR_double_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<LR_double_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl LR_double_ {
    fn delete_virtual(__p: Ptr<LR_double_>) {
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl LR_double_ {
    fn destroy_virtual(this: LvalueRef<LR_double_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl LR_double_ {
    pub fn constructor_1(this: Ptr<Self>, mut t: f64) {
        Self::constructor_1_base(this, true, t)
    }
    pub fn constructor_1_base(this: Ptr<Self>, __complete: bool, mut t: f64) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            Base_double_::constructor_1(this.clone().with(|__s| __s.__vbase_ptr.clone()), t);
        }
        (field_ptr!((field_ptr!(this, __base)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        L_double_::constructor_1_base(field_ptr!(this, __base), false);
        (field_ptr!((field_ptr!(this, __base_1)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        R_double_::constructor_1_base(field_ptr!(this, __base_1), false);
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr)
            .write(VPtr::new(&LR_double_::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<LR_double_>>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub fn constructor_3_base(
        this: Ptr<Self>,
        __complete: bool,
        _a0: LvalueRef<Const<LR_double_>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            Base_double_::constructor_3(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind(_a0.with(|__s| __s.__vbase_ptr.clone())),
            );
        }
        (field_ptr!((field_ptr!(this, __base)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        L_double_::constructor_2_base(
            field_ptr!(this, __base),
            false,
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        (field_ptr!((field_ptr!(this, __base_1)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        R_double_::constructor_2_base(
            field_ptr!(this, __base_1),
            false,
            LvalueRef::bind(field_ptr!(_a0, __base_1)),
        );
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr)
            .write(VPtr::new(&LR_double_::__VTABLE_0));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<LR_double_>) {
        Self::constructor_4_base(this, true, _a0)
    }
    pub fn constructor_4_base(this: Ptr<Self>, __complete: bool, _a0: RvalueRef<LR_double_>) {
        let _a0 = _a0.as_pointer();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            Base_double_::constructor_3(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind({ (*_a0.upgrade().deref()).__vbase_ptr.clone() }),
            );
        }
        (field_ptr!((field_ptr!(this, __base)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        L_double_::constructor_3_base(
            field_ptr!(this, __base),
            false,
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        (field_ptr!((field_ptr!(this, __base_1)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        R_double_::constructor_3_base(
            field_ptr!(this, __base_1),
            false,
            RvalueRef::bind(field_ptr!(_a0, __base_1)),
        );
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(this.with(|__s| __s.__vbase_ptr.clone()), __vptr)
            .write(VPtr::new(&LR_double_::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct Del {
    #[offset(0)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<A>,
    #[offset(8)]
    #[byte_size(32)]
    pub __vbase: VirtualBase<A>,
    #[offset(40)]
    pub k: i32,
}
impl Upcast<A> for Del {
    fn upcast(__p: Ptr<Del>) -> Ptr<A> {
        (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
    }
}
impl Del {
    pub fn constructor_1(this: Ptr<Self>, mut k: i32, s: ParameterObject<Vec<i8>>) {
        Self::constructor_1_base(this, true, k, s)
    }
    pub fn constructor_1_base(
        this: Ptr<Self>,
        __complete: bool,
        mut k: i32,
        s: ParameterObject<Vec<i8>>,
    ) {
        let s = s.as_pointer();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            A::constructor_1(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
                LvalueRef::bind((s).clone()),
            );
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
            }
        });
        field!(this, k).write(k);
    }
    pub fn constructor_2(this: Ptr<Self>) {
        Self::constructor_2_base(this, true)
    }
    pub fn constructor_2_base(this: Ptr<Self>, __complete: bool) {
        {
            temporary!(__tmp_7: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            Del::constructor_1_base(
                this.clone(),
                __complete,
                7,
                ParameterObject::bind(temporary!(
                    __tmp_7 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"del")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
    }
    pub fn constructor_3(this: Ptr<Self>, mut s: Ptr<i8>) {
        Self::constructor_3_base(this, true, s)
    }
    pub fn constructor_3_base(this: Ptr<Self>, __complete: bool, mut s: Ptr<i8>) {
        {
            temporary!(__tmp_8: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            Del::constructor_1_base(
                this.clone(),
                __complete,
                8,
                ParameterObject::bind(temporary!(
                    __tmp_8 = Rc::new(RefCell::new({
                        let mut __tmp2 = ({
                            let mut __bytes = (s).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        });
                        __tmp2.pop();
                        (Ptr::<i8>::from_string_literal(b"!"))
                            .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                        __tmp2.push(0);
                        __tmp2
                    }))
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: LvalueRef<Const<Del>>) {
        Self::constructor_5_base(this, true, _a0)
    }
    pub fn constructor_5_base(this: Ptr<Self>, __complete: bool, _a0: LvalueRef<Const<Del>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            (this.clone().with(|__s| __s.__vbase_ptr.clone()))
                .write((*_a0.with(|__s| __s.__vbase_ptr.clone()).upgrade().deref()).clone());
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
            }
        });
        field!(this, k).write(_a0.with(|__s| __s.k));
    }
    pub fn constructor_6(this: Ptr<Self>, _a0: RvalueRef<Del>) {
        Self::constructor_6_base(this, true, _a0)
    }
    pub fn constructor_6_base(this: Ptr<Self>, __complete: bool, _a0: RvalueRef<Del>) {
        let _a0 = _a0.as_pointer();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            (this.clone().with(|__s| __s.__vbase_ptr.clone())).write(
                (*{ (*_a0.upgrade().deref()).__vbase_ptr.clone() }
                    .upgrade()
                    .deref())
                .clone(),
            );
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
            }
        });
        field!(this, k).write({ (*_a0.upgrade().deref()).k });
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(88)]
pub struct Del2 {
    #[offset(0)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<A>,
    #[not_assigned]
    #[offset(8)]
    #[byte_size(32)]
    pub __vbase: VirtualBase<A>,
    #[offset(40)]
    #[byte_size(48)]
    pub __base: Del,
}
impl Upcast<A> for Del2 {
    fn upcast(__p: Ptr<Del2>) -> Ptr<A> {
        (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
    }
}
impl Upcast<Del> for Del2 {
    fn upcast(__p: Ptr<Del2>) -> Ptr<Del> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Del2> for Del {
    fn downcast(__p: Ptr<Del>) -> Ptr<Del2> {
        (__p).map_non_null(|__p| __p.derived_ptr::<Del2>(offset_of_field!(Del2, __base)))
    }
}
impl Del2 {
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
            {
                temporary!(__tmp_9: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                A::constructor_1(
                    this.clone().with(|__s| __s.__vbase_ptr.clone()),
                    LvalueRef::bind(temporary!(
                        __tmp_9 = Rc::new(RefCell::new({
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"two")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    )),
                )
            };
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
            }
        });
        (field_ptr!((field_ptr!(this, __base)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        Del::constructor_3_base(
            field_ptr!(this, __base),
            false,
            Ptr::<i8>::from_string_literal(b"x"),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<Del2>>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub fn constructor_3_base(this: Ptr<Self>, __complete: bool, _a0: LvalueRef<Const<Del2>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            (this.clone().with(|__s| __s.__vbase_ptr.clone()))
                .write((*_a0.with(|__s| __s.__vbase_ptr.clone()).upgrade().deref()).clone());
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
            }
        });
        (field_ptr!((field_ptr!(this, __base)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        Del::constructor_5_base(
            field_ptr!(this, __base),
            false,
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<Del2>) {
        Self::constructor_4_base(this, true, _a0)
    }
    pub fn constructor_4_base(this: Ptr<Self>, __complete: bool, _a0: RvalueRef<Del2>) {
        let _a0 = _a0.as_pointer();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            (this.clone().with(|__s| __s.__vbase_ptr.clone())).write(
                (*{ (*_a0.upgrade().deref()).__vbase_ptr.clone() }
                    .upgrade()
                    .deref())
                .clone(),
            );
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
            }
        });
        (field_ptr!((field_ptr!(this, __base)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        Del::constructor_6_base(
            field_ptr!(this, __base),
            false,
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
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
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct Priv {
    #[offset(0)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<A>,
    #[offset(8)]
    #[byte_size(32)]
    pub __vbase: VirtualBase<A>,
}
impl Upcast<A> for Priv {
    fn upcast(__p: Ptr<Priv>) -> Ptr<A> {
        (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
    }
}
impl Priv {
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
            {
                temporary!(__tmp_10: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                A::constructor_1(
                    this.clone().with(|__s| __s.__vbase_ptr.clone()),
                    LvalueRef::bind(temporary!(
                        __tmp_10 = Rc::new(RefCell::new({
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"p")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    )),
                )
            };
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
            }
        });
    }
    pub fn name(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<i8>>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            field_ref!(this.with(|__s| __s.__vbase_ptr.clone()), n).as_pointer(),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<Priv>>) {
        Self::constructor_3_base(this, true, _a0)
    }
    pub fn constructor_3_base(this: Ptr<Self>, __complete: bool, _a0: LvalueRef<Const<Priv>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            (this.clone().with(|__s| __s.__vbase_ptr.clone()))
                .write((*_a0.with(|__s| __s.__vbase_ptr.clone()).upgrade().deref()).clone());
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
            }
        });
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<Priv>) {
        Self::constructor_4_base(this, true, _a0)
    }
    pub fn constructor_4_base(this: Ptr<Self>, __complete: bool, _a0: RvalueRef<Priv>) {
        let _a0 = _a0.as_pointer();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            (this.clone().with(|__s| __s.__vbase_ptr.clone())).write(
                (*{ (*_a0.upgrade().deref()).__vbase_ptr.clone() }
                    .upgrade()
                    .deref())
                .clone(),
            );
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
            }
        });
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        let mut t: i32 = 0;
        'loop_: while (t < 4) {
            'for_body: {
                match ::libcc2rs::catch::<()>(&["i"], || {
                    object!(d, D::constructor_1(t));
                    printf!(b"ok ");
                    ::libcc2rs::Flow::Next
                }) {
                    Ok(::libcc2rs::Flow::Next) => {}
                    Err(__caught) => {
                        if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                            let mut e: i32 = (__thrown.read());
                            printf!(b"caught%d", e);
                        } else {
                            unreachable!()
                        }
                    }
                    _ => unreachable!(),
                };
                printf!(b"\n");
            }
            t.postfix_inc();
        }
    }
    match ::libcc2rs::catch::<()>(&["St9exception"], || {
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<E3 as ZeroInitialization>::zero_init());
                E3::constructor_1(__p.clone(), 5);
                __p
            },
            "E3",
            [
                ("2E3", |__p| Box::new(__p)),
                ("2E1", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                }),
                ("2E2", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base_1)))
                }),
                ("St9exception", |__p| {
                    Box::new((__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone())))
                }),
                ("St9exception", |__p| {
                    Box::new((__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone())))
                }),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                let e: Ptr<std_exception> = (__thrown).clone();
                printf!(
                    b"%s\n",
                    ({ std_exception::what_virtual(LvalueRef::bind((e).clone()),) })
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["2E2"], || {
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<E3 as ZeroInitialization>::zero_init());
                E3::constructor_1(__p.clone(), 6);
                __p
            },
            "E3",
            [
                ("2E3", |__p| Box::new(__p)),
                ("2E1", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                }),
                ("2E2", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base_1)))
                }),
                ("St9exception", |__p| {
                    Box::new((__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone())))
                }),
                ("St9exception", |__p| {
                    Box::new((__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone())))
                }),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<E2>>("2E2") {
                let e: Ptr<E2> = (__thrown).clone();
                printf!(
                    b"%s\n",
                    ({
                        std_exception::what_virtual(LvalueRef::bind(
                            e.with(|__s| __s.__vbase_ptr.clone()),
                        ))
                    })
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    object!(x, LR_int_::constructor_1(4));
    let bx: Ptr<Base_int_> = { (*x.borrow()).__vbase_ptr.clone() };
    printf!(
        b"%d %d\n",
        ({ L_int_::l(LvalueRef::bind(field_ptr!(x.as_pointer(), __base)),) }),
        ({ Base_int_::get_virtual(LvalueRef::bind((bx).clone()),) })
    );
    object!(y, LR_double_::constructor_1(1.5_f64));
    printf!(
        b"%g\n",
        ({ L_double_::l(LvalueRef::bind(field_ptr!(y.as_pointer(), __base)),) })
    );
    object!(a, Del::constructor_2());
    object!(b, Del::constructor_3(Ptr::<i8>::from_string_literal(b"q")));
    object!(c, Del2::constructor_1());
    printf!(
        b"\n%s %d %s %d %s %d\n",
        (field_ref!({ (*a.borrow()).__vbase_ptr.clone() }, n).decay()),
        { (*a.borrow()).k },
        (field_ref!({ (*b.borrow()).__vbase_ptr.clone() }, n).decay()),
        { (*b.borrow()).k },
        (field_ref!({ (*c.borrow()).__vbase_ptr.clone() }, n).decay()),
        { (*c.borrow()).__base.k }
    );
    object!(p, Priv::constructor_1());
    printf!(
        b"%s\n",
        (({ Priv::name(LvalueRef::bind(p.as_pointer()),) })
            .const_cast()
            .decay())
    );
    object!(
        m,
        std_map_int__D__std_less_int___std_allocator_std_pair_const_int__D___::constructor_1()
    );
    {
        temporary!(__tmp_11: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_12: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<std___cpp2rust_tree_iterator_std_pair_const_int__D___false_>,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(__tmp_11 = Rc::new(RefCell::new(1)));
                temporary!(__tmp_12 = Rc::new(RefCell::new(0)));
                std_map_int__D__std_less_int___std_allocator_std_pair_const_int__D___::emplace_7_int_int_0 ( LvalueRef::bind(m .as_pointer() ) , __v.as_pointer() , RvalueRef ::bind ( __tmp_11.as_pointer() ) , RvalueRef ::bind ( __tmp_12.as_pointer() ) , )
            });
        }
    };
    {
        temporary!(__tmp_13: Value<std___cpp2rust_tree_iterator_std_pair_const_int__D___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!( b"%s\n" , (field_ref!(( { std___cpp2rust_tree_iterator_std_pair_const_int__D___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_13 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__D___std___cpp2rust_key_of_map_int__D___std_less_int___std_allocator_std_pair_const_int__D____true_::begin_18 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , ) } ) )))) , ) } ) .with(|__s| (*(__s ).1.borrow()) . __vbase_ptr .clone()) , n).decay() ) )
    };
    let arr: Value<Box<[D]>> = Rc::new(RefCell::new(
        (0..2).map(|_| ZeroInitialization::zero_init()).collect(),
    ));
    {
        let mut _elements = ::libcc2rs::ElementsGuard::new({
            let __first = arr.as_pointer().decay().offset(0);
            move |__i| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__first.offset(__i)));
            }
        });
        D::constructor_1(arr.as_pointer().decay().offset(0), 0);
        _elements.constructed();
        D::constructor_1(arr.as_pointer().decay().offset(1), 0);
        _elements.constructed();
    };
    let _dtor_arr = DestroyGuard::new(&arr);
    {
        let __s = (Ptr::<i8>::from_string_literal(b"z")).to_c_bytes();
        field!({ (*arr.borrow())[(1) as usize].__vbase_ptr.clone() }, n)
            .with_mut(|__v: &mut Vec<i8>| __v.replace_chars(0, usize::MAX, &__s));
    };
    {
        let __begin1: Value<Ptr<D>> = Rc::new(RefCell::new(arr.decay()));
        let __end1: Value<Ptr<D>> = Rc::new(RefCell::new(arr.decay().offset((2_i64) as isize)));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let d: Ptr<D> = (*__begin1.borrow()).clone();
            let r: Ptr<A> = d.with(|__s| __s.__vbase_ptr.clone());
            printf!(b"%s ", (field_ref!(r, n).decay()));
        }
    }
    printf!(b"\n");
    let mut mp: DataMemberPointer = DataMemberPointer::from_offset(offset_of_field!(A, n) as isize);
    printf!(
        b"%s\n",
        ((({ (*a.borrow()).__vbase_ptr.clone() }).member::<Vec<i8>>(mp)).decay())
    );
    0
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__D___false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__D___false_
{
    type IndirectionResult = LvalueRef<(Value<i32>, Value<D>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<D>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__D___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__D___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for D {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        D::constructor_3(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for D {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        D::constructor_3(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__D___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__D___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
