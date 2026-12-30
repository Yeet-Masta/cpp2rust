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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__char___false__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__char___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__char___false__
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i8>);
    type Pointer = Ptr<(Value<i32>, Value<i8>)>;
    type Reference = LvalueRef<(Value<i32>, Value<i8>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__char___true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__char___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__char___true__
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i8>);
    type Pointer = Ptr<(Value<i32>, Value<i8>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<i8>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ { pub  fn constructor_2(this: Ptr<Self>, mut base: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ , ) { field!(this, base_).write((base ).clone() ); } pub fn base ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = this.const_cast(); return this .with(|__s| __s . base_ .clone()) ;
} pub fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> Ptr< (Value<Vec<i8>>, Value<i32>) > { let this = this.const_cast(); let position : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(this .with(|__s| __s . base_ .clone()) )) ;
;
;
std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_dec_8 ( LvalueRef::bind(position .as_pointer() ) , ) ;
return ((( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) ;
} pub fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ > { let this = this.as_pointer(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_dec_8 ( LvalueRef::bind(field_ptr!(this , base_) ) , ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<i32>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<i32>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<i32>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true__ { pub  fn constructor_2(this: Ptr<Self>, mut base: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ , ) { field!(this, base_).write((base ).clone() ); } pub fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> Ptr< (Value<Vec<i8>>, Value<i32>) > { let this = this.const_cast(); let position : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ > = Rc::new(RefCell::new(this .with(|__s| __s . base_ .clone()) )) ;
;
;
std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ :: operator_dec_8 ( LvalueRef::bind(position .as_pointer() ) , ) ;
return ((( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).const_cast() ) ;
} }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true__ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<i32>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<i32>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub fn operator_ne_0(
    a: LvalueRef<Const<std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ >>,
    b: LvalueRef<Const<std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_0: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_0 = Rc::new(RefCell::new(
                    ({
                        std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ :: base ( LvalueRef::bind((a ).clone()) , )
                    })
                ))
            );
            temporary!(
                __tmp_1 = Rc::new(RefCell::new(
                    ({
                        std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ :: base ( LvalueRef::bind((b ).clone()) , )
                    })
                ))
            );
            operator_ne_1(
                LvalueRef::bind(__tmp_0.as_pointer()),
                LvalueRef::bind(__tmp_1.as_pointer()),
            )
        })
    };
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
pub struct std___cpp2rust_key_of_map_int__char_ {}
impl std___cpp2rust_key_of_map_int__char_ {
    pub fn key(value: LvalueRef<Const<(Value<i32>, Value<i8>)>>) -> LvalueRef<Const<i32>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char___int_ {}
impl std___cpp2rust_key_of_map_std_basic_string_char___int_ {
    pub fn key(value: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>)>>) -> LvalueRef<Const<Vec<i8>>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_mapped {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char__
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_int__char__>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char__ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_int__char__>::null() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char__ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char__ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char__ > { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__char__ > = other.with(|__s| __s . __node_ .clone()) ;
;
;
field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_int__char__>::null() ) ;
this .with(|__s| __s . __node_ .clone()) .delete() ;
field!(this , __node_) .write( (node ).clone() ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char__ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); this .with(|__s| __s . __node_ .clone()) .delete() ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char__ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char__ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_int__char__>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int__
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int__ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>::null() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int__ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int__ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int__ > { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ > = other.with(|__s| __s . __node_ .clone()) ;
;
;
field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>::null() ) ;
{ let __p = this .with(|__s| __s . __node_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
field!(this , __node_) .write( (node ).clone() ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int__ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); { let __p = this .with(|__s| __s . __node_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int__ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int__ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(24)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__char___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(8)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char__ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__char___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__char___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char__::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__char___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__char___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char__ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(24)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(8)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int__ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int__::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int__ >::default() , } } } }
pub fn __cpp2rust_equal_2(
    a: LvalueRef<
        Const<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___>,
    >,
    b: LvalueRef<
        Const<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    let i: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___true_> = Rc::new(
        RefCell::new(
            ({
                std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: begin_14 ( LvalueRef::bind(field_ptr!(a , __base) ) , )
            }),
        ),
    );
    let j: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___true_> = Rc::new(
        RefCell::new(
            ({
                std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: begin_14 ( LvalueRef::bind(field_ptr!(b , __base) ) , )
            }),
        ),
    );
    'loop_: while {
        temporary!(__tmp_2: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_2 = Rc::new(RefCell::new(
                    ({
                        std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: end_17 ( LvalueRef::bind(field_ptr!(a , __base) ) , )
                    })
                ))
            );
            operator_ne_3(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_2.as_pointer()),
            )
        }) && ({
            temporary!(
                __tmp_3 = Rc::new(RefCell::new(
                    ({
                        std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: end_17 ( LvalueRef::bind(field_ptr!(b , __base) ) , )
                    })
                ))
            );
            operator_ne_3(
                LvalueRef::bind(j.as_pointer()),
                LvalueRef::bind(__tmp_3.as_pointer()),
            )
        })
    } {
        if !(Cpp17EqualityComparable::is_equal(
            (({
                std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::operator_deref(
                    LvalueRef::bind(i.as_pointer()),
                )
            })
            .const_cast())
            .bind_lvalue_const(),
            (({
                std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::operator_deref(
                    LvalueRef::bind(j.as_pointer()),
                )
            })
            .const_cast())
            .bind_lvalue_const(),
        )) {
            return false;
        }
        std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::operator_inc_6(
            LvalueRef::bind(i.as_pointer()),
        );
        std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::operator_inc_6(
            LvalueRef::bind(j.as_pointer()),
        );
    }
    return {
        temporary!(__tmp_4: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_4 = Rc::new(RefCell::new(
                    ({
                        std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: end_17 ( LvalueRef::bind(field_ptr!(a , __base) ) , )
                    })
                ))
            );
            operator_eq_4(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_4.as_pointer()),
            )
        }) && ({
            temporary!(
                __tmp_5 = Rc::new(RefCell::new(
                    ({
                        std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: end_17 ( LvalueRef::bind(field_ptr!(b , __base) ) , )
                    })
                ))
            );
            operator_eq_4(
                LvalueRef::bind(j.as_pointer()),
                LvalueRef::bind(__tmp_5.as_pointer()),
            )
        })
    };
}
pub fn __cpp2rust_less_5(
    a: LvalueRef<
        Const<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___>,
    >,
    b: LvalueRef<
        Const<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    let i: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___true_> = Rc::new(
        RefCell::new(
            ({
                std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: begin_14 ( LvalueRef::bind(field_ptr!(a , __base) ) , )
            }),
        ),
    );
    let j: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___true_> = Rc::new(
        RefCell::new(
            ({
                std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: begin_14 ( LvalueRef::bind(field_ptr!(b , __base) ) , )
            }),
        ),
    );
    'loop_: while {
        temporary!(__tmp_6: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_6 = Rc::new(RefCell::new(
                    ({
                        std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: end_17 ( LvalueRef::bind(field_ptr!(a , __base) ) , )
                    })
                ))
            );
            operator_ne_3(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_6.as_pointer()),
            )
        }) && ({
            temporary!(
                __tmp_7 = Rc::new(RefCell::new(
                    ({
                        std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: end_17 ( LvalueRef::bind(field_ptr!(b , __base) ) , )
                    })
                ))
            );
            operator_ne_3(
                LvalueRef::bind(j.as_pointer()),
                LvalueRef::bind(__tmp_7.as_pointer()),
            )
        })
    } {
        if LessThanComparable::is_less(
            (({
                std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::operator_deref(
                    LvalueRef::bind(i.as_pointer()),
                )
            })
            .const_cast())
            .bind_lvalue_const(),
            (({
                std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::operator_deref(
                    LvalueRef::bind(j.as_pointer()),
                )
            })
            .const_cast())
            .bind_lvalue_const(),
        ) {
            return true;
        }
        if LessThanComparable::is_less(
            (({
                std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::operator_deref(
                    LvalueRef::bind(j.as_pointer()),
                )
            })
            .const_cast())
            .bind_lvalue_const(),
            (({
                std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::operator_deref(
                    LvalueRef::bind(i.as_pointer()),
                )
            })
            .const_cast())
            .bind_lvalue_const(),
        ) {
            return false;
        }
        std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::operator_inc_6(
            LvalueRef::bind(i.as_pointer()),
        );
        std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::operator_inc_6(
            LvalueRef::bind(j.as_pointer()),
        );
    }
    return {
        temporary!(__tmp_8: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_8 = Rc::new(RefCell::new(
                    ({
                        std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: end_17 ( LvalueRef::bind(field_ptr!(a , __base) ) , )
                    })
                ))
            );
            operator_eq_4(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_8.as_pointer()),
            )
        }) && ({
            temporary!(
                __tmp_9 = Rc::new(RefCell::new(
                    ({
                        std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: end_17 ( LvalueRef::bind(field_ptr!(b , __base) ) , )
                    })
                ))
            );
            operator_ne_3(
                LvalueRef::bind(j.as_pointer()),
                LvalueRef::bind(__tmp_9.as_pointer()),
            )
        })
    };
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
impl std___cpp2rust_tree_node_std_pair_const_int__char__ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<(Value<i32>, Value<i8>)>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__char__ {
    pub fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<(Value<i32>, Value<i8>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__char__ {
    pub fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<(Value<i32>, Value<i8>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((field_ptr!(this, value)), (((args).clone()).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__char__ {
    pub fn constructor_1_4(this: Ptr<Self>, args: RvalueRef<(Value<i32>, Value<i8>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((field_ptr!(this, value)), (((args).clone()).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__char__ {
    pub fn constructor_1_5(this: Ptr<Self>, args: LvalueRef<(Value<i32>, Value<i8>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__char__ {
    pub fn constructor_2_6(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<i32>,
        args: RvalueRef<i8>,
    ) {
        let key = key.as_pointer();
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write((args.read()));
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__char__ {
    pub fn constructor_2_7(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped, key: RvalueRef<i32>) {
        let key = key.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(0_i8);
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__char__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(28)]
    #[byte_size(8)]
    pub value: (Value<i32>, Value<i8>),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_int__char__ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tree_node_std_pair_const_int__char__>,
    ) -> Ptr<std___cpp2rust_tree_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__char__> for std___cpp2rust_tree_link {
    fn downcast(
        __p: Ptr<std___cpp2rust_tree_link>,
    ) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__char__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__char__>(
                offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__char__, __base),
            )
        })
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>)>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    pub fn constructor_2_2(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<Vec<i8>>,
    ) {
        let key = key.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer()))
                .write(key.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(0_i32);
        };
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(72)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(40)]
    pub value: (Value<Vec<i8>>, Value<i32>),
}
impl Upcast<std___cpp2rust_tree_link>
    for std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>,
    ) -> Ptr<std___cpp2rust_tree_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>
    for std___cpp2rust_tree_link
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tree_link>,
    ) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__, __base)))
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write(((*_a0.upgrade().deref()).__base).clone());
        Constructor::construct(
            (field_ptr!(this, value)),
            ((field_ptr!(_a0, value)).bind_rvalue(),),
        );
    }
}
pub fn __cpp2rust_tree_next_6(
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
pub fn __cpp2rust_tree_previous_7(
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
pub fn __cpp2rust_tree_replace_8(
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
pub fn __cpp2rust_tree_rotate_left_9(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.right.clone());
    field!(link, right).write(up.with(|__s| __s.left.clone()));
    if !((up.with(|__s| __s.left.clone())).is_null()) {
        field!(up.with(|__s| __s.left.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_8((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_10(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.left.clone());
    field!(link, left).write(up.with(|__s| __s.right.clone()));
    if !((up.with(|__s| __s.right.clone())).is_null()) {
        field!(up.with(|__s| __s.right.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_8((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_11(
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
                ({ __cpp2rust_tree_rotate_left_9((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_right_10((header).clone(), (grandparent).clone()) });
        } else {
            if ({ (link).clone() } == { parent.with(|__s| __s.left.clone()) }) {
                ({ __cpp2rust_tree_rotate_right_10((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_left_9((header).clone(), (grandparent).clone()) });
        }
    }
    field!(header.with(|__s| __s.parent.clone()), red).write(false);
}
pub fn __cpp2rust_tree_is_black_12(mut link: Ptr<std___cpp2rust_tree_link>) -> bool {
    return ((link).is_null()) || (!(link.with(|__s| __s.red)));
}
pub fn __cpp2rust_tree_erase_13(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    if ({ (link).clone() } == { header.with(|__s| __s.left.clone()) }) {
        let __rhs = if ({ header.with(|__s| __s.left.clone()) } == {
            header.with(|__s| __s.right.clone())
        }) {
            (header).clone()
        } else {
            ({ __cpp2rust_tree_next_6((link).clone()) })
        };
        field!(header, left).write(__rhs);
        if ({ header.with(|__s| __s.left.clone()) } == { (header).clone() }) {
            field!(header, right).write((header).clone());
        }
    } else if ({ (link).clone() } == { header.with(|__s| __s.right.clone()) }) {
        let __rhs = ({ __cpp2rust_tree_previous_7((link).clone()) });
        field!(header, right).write(__rhs);
    }
    let mut child: Ptr<std___cpp2rust_tree_link> = Ptr::<std___cpp2rust_tree_link>::null();
    let mut parent: Ptr<std___cpp2rust_tree_link> = Ptr::<std___cpp2rust_tree_link>::null();
    let mut was_black: bool = false;
    if ((link.with(|__s| __s.left.clone())).is_null())
        || ((link.with(|__s| __s.right.clone())).is_null())
    {
        child = if !((link.with(|__s| __s.left.clone())).is_null()) {
            link.with(|__s| __s.left.clone())
        } else {
            link.with(|__s| __s.right.clone())
        };
        parent = link.with(|__s| __s.parent.clone());
        was_black = !(link.with(|__s| __s.red));
        ({ __cpp2rust_tree_replace_8((header).clone(), (link).clone(), (child).clone()) });
    } else {
        let mut next: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.right.clone());
        'loop_: while !((next.with(|__s| __s.left.clone())).is_null()) {
            next = next.with(|__s| __s.left.clone());
        }
        child = next.with(|__s| __s.right.clone());
        was_black = !(next.with(|__s| __s.red));
        if ({ next.with(|__s| __s.parent.clone()) } == { (link).clone() }) {
            parent = (next).clone();
        } else {
            parent = next.with(|__s| __s.parent.clone());
            ({ __cpp2rust_tree_replace_8((header).clone(), (next).clone(), (child).clone()) });
            field!(next, right).write(link.with(|__s| __s.right.clone()));
            field!(next.with(|__s| __s.right.clone()), parent).write((next).clone());
        }
        ({ __cpp2rust_tree_replace_8((header).clone(), (link).clone(), (next).clone()) });
        field!(next, left).write(link.with(|__s| __s.left.clone()));
        field!(next.with(|__s| __s.left.clone()), parent).write((next).clone());
        field!(next, red).write(link.with(|__s| __s.red));
    }
    if !(was_black) {
        return;
    }
    'loop_: while ({ (child).clone() } != { header.with(|__s| __s.parent.clone()) })
        && ({ __cpp2rust_tree_is_black_12((child).clone()) })
    {
        if ({ (child).clone() } == { parent.with(|__s| __s.left.clone()) }) {
            let mut sibling: Ptr<std___cpp2rust_tree_link> = parent.with(|__s| __s.right.clone());
            if sibling.with(|__s| __s.red) {
                field!(sibling, red).write(false);
                field!(parent, red).write(true);
                ({ __cpp2rust_tree_rotate_left_9((header).clone(), (parent).clone()) });
                sibling = parent.with(|__s| __s.right.clone());
            }
            if ({ __cpp2rust_tree_is_black_12(sibling.with(|__s| __s.left.clone())) })
                && ({ __cpp2rust_tree_is_black_12(sibling.with(|__s| __s.right.clone())) })
            {
                field!(sibling, red).write(true);
                child = (parent).clone();
                parent = parent.with(|__s| __s.parent.clone());
                continue 'loop_;
            }
            if ({ __cpp2rust_tree_is_black_12(sibling.with(|__s| __s.right.clone())) }) {
                field!(sibling.with(|__s| __s.left.clone()), red).write(false);
                field!(sibling, red).write(true);
                ({ __cpp2rust_tree_rotate_right_10((header).clone(), (sibling).clone()) });
                sibling = parent.with(|__s| __s.right.clone());
            }
            field!(sibling, red).write(parent.with(|__s| __s.red));
            field!(parent, red).write(false);
            field!(sibling.with(|__s| __s.right.clone()), red).write(false);
            ({ __cpp2rust_tree_rotate_left_9((header).clone(), (parent).clone()) });
        } else {
            let mut sibling: Ptr<std___cpp2rust_tree_link> = parent.with(|__s| __s.left.clone());
            if sibling.with(|__s| __s.red) {
                field!(sibling, red).write(false);
                field!(parent, red).write(true);
                ({ __cpp2rust_tree_rotate_right_10((header).clone(), (parent).clone()) });
                sibling = parent.with(|__s| __s.left.clone());
            }
            if ({ __cpp2rust_tree_is_black_12(sibling.with(|__s| __s.left.clone())) })
                && ({ __cpp2rust_tree_is_black_12(sibling.with(|__s| __s.right.clone())) })
            {
                field!(sibling, red).write(true);
                child = (parent).clone();
                parent = parent.with(|__s| __s.parent.clone());
                continue 'loop_;
            }
            if ({ __cpp2rust_tree_is_black_12(sibling.with(|__s| __s.left.clone())) }) {
                field!(sibling.with(|__s| __s.right.clone()), red).write(false);
                field!(sibling, red).write(true);
                ({ __cpp2rust_tree_rotate_left_9((header).clone(), (sibling).clone()) });
                sibling = parent.with(|__s| __s.left.clone());
            }
            field!(sibling, red).write(parent.with(|__s| __s.red));
            field!(parent, red).write(false);
            field!(sibling.with(|__s| __s.left.clone()), red).write(false);
            ({ __cpp2rust_tree_rotate_right_10((header).clone(), (parent).clone()) });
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<i8>)> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__char__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__char__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<i32>, Value<i8>)> {
        let this = this.const_cast();
        return (field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__char__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__char__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_> {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_6(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ =
            (*this.upgrade().deref()).clone();
        let __rhs = ({ __cpp2rust_tree_next_6(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i8>);
    type Pointer = Ptr<(Value<i32>, Value<i8>)>;
    type Reference = LvalueRef<(Value<i32>, Value<i8>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_>>,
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<(Value<i32>, Value<i8>)>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__char__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__char__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<i32>, Value<i8>)> {
        let this = this.const_cast();
        return (field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__char__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__char__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__char___true_> {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_6(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ =
            (*this.upgrade().deref()).clone();
        let __rhs = ({ __cpp2rust_tree_next_6(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i8>);
    type Pointer = Ptr<(Value<i32>, Value<i8>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<i8>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<Vec<i8>>, Value<i32>)> {
        let this = this.const_cast();
        return LvalueRef ::bind ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__, __base))) , value) ) ;
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<Vec<i8>>, Value<i32>)> {
        let this = this.const_cast();
        return ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__, __base))) , value) ) ;
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>
    {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_6(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ {
        let this = this.as_pointer();
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ = (( * this .upgrade().deref() ) ).clone() ;
        let __rhs = ({ __cpp2rust_tree_next_6(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
    pub fn operator_dec_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>
    {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_previous_7(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    type DifferenceType = isize;
    type ValueType = (Value<Vec<i8>>, Value<i32>);
    type Pointer = Ptr<(Value<Vec<i8>>, Value<i32>)>;
    type Reference = LvalueRef<(Value<Vec<i8>>, Value<i32>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<
            Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>,
        >,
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<(Value<Vec<i8>>, Value<i32>)>> {
        let this = this.const_cast();
        return LvalueRef ::bind ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__, __base))) , value) ) ;
    }
    pub fn operator_dec_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_>
    {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_previous_7(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_
{
    type DifferenceType = isize;
    type ValueType = (Value<Vec<i8>>, Value<i32>);
    type Pointer = Ptr<(Value<Vec<i8>>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<i32>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_eq_4(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__char___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__char___true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_eq_14(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_eq_15(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__char___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_ne_3(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__char___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__char___true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_ne_16(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_ne_1(
    a: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
impl std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ { pub  fn constructor_3_1(this: Ptr<Self>, mut first: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ , mut last: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ , ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); ( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: insert_37_class_std___cpp2rust_tree_iterator_struct_std_pair_const_int__char___false__0 ( LvalueRef::bind(this.clone()) , (first ).clone() , (last ).clone() , ) } ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_int_,
}
impl std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); ( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_5(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<(Value<i32>, Value<i8>)> >, ) { let values = values.as_pointer(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); ( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: insert_37_const_struct_std_pair_const_int__char__ptr_0 ( LvalueRef::bind(this.clone()) , ({ ((*values.upgrade().deref()) ).begin() }) , ({ ((*values.upgrade().deref()) ).end() }) , ) } ) ;
} pub  fn constructor_7(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_8(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn operator_assign_12 ( this: LvalueRef<Self> , values : ParameterObject<CxxInitializerList<(Value<i32>, Value<i8>)> > , ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ > { let values = values.as_pointer(); let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: clear ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: insert_37_const_struct_std_pair_const_int__char__ptr_0 ( LvalueRef::bind(this.clone()) , ({ ((*values.upgrade().deref()) ).begin() }) , ({ ((*values.upgrade().deref()) ).end() }) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn begin_13 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__char___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn begin_14 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ { let this = this.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_16 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__char___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_17 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ { let this = this.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn empty ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return ( this .with(|__s| __s . size_ ) == 0_usize ) ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return this .with(|__s| __s . size_ ) ;
} pub fn key_comp ( this: LvalueRef<Const<Self>> , ) -> std_less_int_ { let this = this.const_cast(); return this .with(|__s| __s . compare_ ) ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , compare_) ).bind_lvalue(), (field_ptr!(other , compare_) ).bind_lvalue()) ;
} pub fn insert_33 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_>, Value<bool>) > , value: RvalueRef<(Value<i32>, Value<i8>) >, ) { let this = this.as_pointer(); let value = value.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__char_::key ( LvalueRef ::bind ( (value ).clone() ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__char_::key ( LvalueRef ::bind ( (value ).clone() ) , ) } ) ).const_cast() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , { let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__char__  as ZeroInitialization>::zero_init()); std___cpp2rust_tree_node_std_pair_const_int__char__::constructor_1_3(__p.clone(), RvalueRef::bind((value ).clone() )) ;
__p } , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn insert_36 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ , value: RvalueRef<(Value<i32>, Value<i8>) >, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ { let this = this.as_pointer(); let value = value.as_pointer(); return ( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __insert_hint ( LvalueRef::bind(this.clone()) , hint , { let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__char__  as ZeroInitialization>::zero_init()); std___cpp2rust_tree_node_std_pair_const_int__char__::constructor_1_3(__p.clone(), RvalueRef::bind((value ).clone() )) ;
__p } , ) } ) ;
} pub fn insert_38 ( this: LvalueRef<Self> , values : ParameterObject<CxxInitializerList<(Value<i32>, Value<i8>)> > , ) { let values = values.as_pointer(); let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: insert_37_const_struct_std_pair_const_int__char__ptr_0 ( LvalueRef::bind(this.clone()) , ({ ((*values.upgrade().deref()) ).begin() }) , ({ ((*values.upgrade().deref()) ).end() }) , ) } ) ;
} pub fn erase_41 ( this: LvalueRef<Self> , mut position : std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ { let this = this.as_pointer(); let mut next : Ptr< std___cpp2rust_tree_link > = ( { __cpp2rust_tree_next_6 ( (position . __link_ ).clone() , ) } ) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __detach ( LvalueRef::bind(this.clone()) , (position . __link_ ).clone() , ) } ) .delete() ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__char___false_::constructor_2(__v.as_pointer(), (next ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn erase_42 ( this: LvalueRef<Self> , first : std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ , last : std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ { let this = this.as_pointer(); let first : Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ >  = Rc::new(RefCell::new(first)) ;
let last : Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ >  = Rc::new(RefCell::new(last)) ;
if { temporary!(__tmp_10: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_11: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( ( { temporary!(__tmp_10 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: begin_13 ( LvalueRef::bind(this.clone()) , ) } ) ))); operator_eq_15 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( __tmp_10.as_pointer() ) , ) } ) ) && ( ( { temporary!(__tmp_11 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: end_16 ( LvalueRef::bind(this.clone()) , ) } ) ))); operator_eq_15 ( LvalueRef ::bind ( last .as_pointer() ) , LvalueRef ::bind ( __tmp_11.as_pointer() ) , ) } ) ) } { ( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: clear ( LvalueRef::bind(this.clone()) , ) } ) ;
return ( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: end_16 ( LvalueRef::bind(this.clone()) , ) } ) ;
} 'loop_: while ( { operator_ne_3 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( last .as_pointer() ) , ) } ) { { temporary!(__tmp_13: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_12: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));MoveAssignable::move_assign((first .as_pointer() ).bind_lvalue(), (temporary!(__tmp_12, std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::constructor_3_1(__tmp_12.as_pointer(), LvalueRef::bind(temporary!(__tmp_13 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: erase_41 ( LvalueRef::bind(this.clone()) , { ((*first.borrow()) ).clone()  } , ) } ) ))) )) )).bind_rvalue()).as_pointer() } ;
} return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__char___false_::constructor_2(__v.as_pointer(), { (*last.borrow()) . __link_ .clone() } ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn find_49 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__char___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __find_73_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn count ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> usize { let this = this.const_cast(); let key = key.const_cast(); return ( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __count_74_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
} pub fn lower_bound_53 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__char___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __lower_bound_71_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn lower_bound_54 ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ { let this = this.const_cast(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __lower_bound_71_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn upper_bound_55 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__char___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __upper_bound_72_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn upper_bound_56 ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ { let this = this.const_cast(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __upper_bound_72_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn equal_range_57 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_>, Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_>) > , key: LvalueRef<Const<i32 >>, ) { let this = this.as_pointer(); let key = key.const_cast(); __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: upper_bound_55 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) )))) ) ;
return ;
;
} pub fn __detach ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__char__ > { let this = this.as_pointer(); ( { __cpp2rust_tree_erase_13 ( this .with(|__s| __s . header_ .clone()) , (link ).clone() , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_dec (); }) ;
return (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__char__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__char__, __base))) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__char_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__char__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__char__, __base))) , value) ) , ) } ) ).const_cast() ) ;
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
left = ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_7 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__char__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__char_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_11 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__char___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__char__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__char_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = ( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__char_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
node .delete() ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__char__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_14: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_14, ( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __insert_node ( LvalueRef::bind(this.clone()) , __tmp_14.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
(link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__char__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__char__, __base))) .delete() ;
link = (left ).clone() ;
} } fn __copy ( mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = ({ let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__char__  as ZeroInitialization>::zero_init()); std___cpp2rust_tree_node_std_pair_const_int__char__::constructor_1_1(__p.clone(), LvalueRef::bind(field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__char__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__char__, __base))) , value) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_::__copy ( from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_::__copy ( other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} pub fn insert_34_struct_std_pair_const_int__char__ref_0 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_>, Value<bool>) > , value: LvalueRef<(Value<i32>, Value<i8>) >, ) { let this = this.as_pointer(); let value = value.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __insert_node ( LvalueRef::bind(this.clone()) , __return.clone() , { let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__char__  as ZeroInitialization>::zero_init()); std___cpp2rust_tree_node_std_pair_const_int__char__::constructor_1_2(__p.clone(), LvalueRef::bind((value ).clone() )) ;
__p } , ) } ) ;
return ;
;
} pub fn insert_34_struct_std_pair_int__char__0 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_>, Value<bool>) > , value: RvalueRef<(Value<i32>, Value<i8>) >, ) { let this = this.as_pointer(); let value = value.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __insert_node ( LvalueRef::bind(this.clone()) , __return.clone() , { let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__char__  as ZeroInitialization>::zero_init()); std___cpp2rust_tree_node_std_pair_const_int__char__::constructor_1_4(__p.clone(), RvalueRef::bind((value ).clone() )) ;
__p } , ) } ) ;
return ;
;
} pub fn insert_37_class_std___cpp2rust_tree_iterator_struct_std_pair_const_int__char___false__0 ( this: LvalueRef<Self> , first : std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ , last : std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ , ) { let this = this.as_pointer(); let first : Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ >  = Rc::new(RefCell::new(first)) ;
let last : Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ >  = Rc::new(RefCell::new(last)) ;
'loop_: while ( { operator_ne_16 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( last .as_pointer() ) , ) } ) { { temporary!(__tmp_15: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_15 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: end_16 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , { let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__char__  as ZeroInitialization>::zero_init()); std___cpp2rust_tree_node_std_pair_const_int__char__::constructor_1_2(__p.clone(), LvalueRef::bind((( { std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , ) } ) ).as_pointer() )) ;
__p } , ) } ) } ;
std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ :: operator_inc_6 ( LvalueRef::bind(first .as_pointer() ) , ) ;
} } pub fn insert_37_class___gnu_cxx___normal_iterator_struct_std_pair_int__char__ptr__class_std_vector_struct_std_pair_int__char______0 ( this: LvalueRef<Self> , first : ParameterObject<RandomAccessIterator<(Value<i32>, Value<i8>)> > , last : ParameterObject<RandomAccessIterator<(Value<i32>, Value<i8>)> > , ) { let first = first.as_pointer(); let last = last.as_pointer(); let this = this.as_pointer(); 'loop_: while NotEqualComparable::is_not_equal(((first ).clone()).bind_lvalue_const(), ((last ).clone()).bind_lvalue_const()) { { temporary!(__tmp_16: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_16 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: end_16 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , { let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__char__  as ZeroInitialization>::zero_init()); std___cpp2rust_tree_node_std_pair_const_int__char__::constructor_1_5(__p.clone(), LvalueRef::bind((Indirection::indirection(((first ).clone()).bind_lvalue_const())).as_pointer() )) ;
__p } , ) } ) } ;
PrefixIncrement::prefix_increment(((first ).clone()).bind_lvalue()).as_pointer() ;
} } pub fn insert_37_const_struct_std_pair_const_int__char__ptr_0 ( this: LvalueRef<Self> , mut first : Ptr< (Value<i32>, Value<i8>) > , mut last : Ptr< (Value<i32>, Value<i8>) > , ) { let this = this.as_pointer(); 'loop_: while ({ (first ).clone() } != { (last ).clone() }) { { temporary!(__tmp_17: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_17 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: end_16 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , { let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__char__  as ZeroInitialization>::zero_init()); std___cpp2rust_tree_node_std_pair_const_int__char__::constructor_1_1(__p.clone(), LvalueRef::bind((first ).clone() )) ;
__p } , ) } ) } ;
first . prefix_inc () ;
} } fn __lower_bound_71_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} fn __upper_bound_72_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} fn __find_73_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __lower_bound_71_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
return if ( ({ (bound ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_::__key ( (bound ).clone() , ) } ) ).const_cast() ) , ) } ) ) { this .with(|__s| __s . header_ .clone()) } else { (bound ).clone() } ;
} fn __count_74_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> usize { let this = this.const_cast(); let key = key.const_cast(); let mut last : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __upper_bound_72_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
let mut count : usize = 0_usize ;
;
;
{ let mut link : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __lower_bound_71_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
'loop_: while ({ (link ).clone() } != { (last ).clone() }) { 'for_body: { count . prefix_inc () ;
} link = ( { __cpp2rust_tree_next_6 ( (link ).clone() , ) } ) ;
} } return count ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: clear ( LvalueRef::bind(this.clone()) , ) } ) ;
let mut header : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
field!(this , header_) .write( other.with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
field!(other, header_) .write( (header ).clone() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_std_basic_string_char__,
}
impl std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ { pub  fn constructor_5(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<(Value<Vec<i8>>, Value<i32>)> >, ) { let values = values.as_pointer(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_std_basic_string_char__ >::default() ); ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: __reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: insert_37_const_struct_std_pair_const_class_std_basic_string_char___int__ptr_0 ( LvalueRef::bind(this.clone()) , ({ ((*values.upgrade().deref()) ).begin() }) , ({ ((*values.upgrade().deref()) ).end() }) , ) } ) ;
} pub  fn constructor_7(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: __reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: __copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_8(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: __reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_13 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_16 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_17 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ { let this = this.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn rbegin_19 ( this: LvalueRef<Self> , ) -> std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ { let this = this.as_pointer(); return { let __v: Value<std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: end_16 ( LvalueRef::bind(this.clone()) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn crbegin ( this: LvalueRef<Const<Self>> , ) -> std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true__ { let this = this.const_cast(); return { let __v: Value<std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true__::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: end_17 ( LvalueRef::bind(this.clone()) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn rend_22 ( this: LvalueRef<Self> , ) -> std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ { let this = this.as_pointer(); return { let __v: Value<std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: begin_13 ( LvalueRef::bind(this.clone()) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: __destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: __reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn lower_bound_53 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: __lower_bound_71_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<Vec<i8> >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__, __base))) , value) ) , ) } ) ).const_cast() ) ;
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
left = ( { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_7 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_11 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: __unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ = ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: lower_bound_53 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
{ let __p = node ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: __attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_18: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_18, ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: __insert_node ( LvalueRef::bind(this.clone()) , __tmp_18.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: __destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
{ let __p = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__, __base))) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
link = (left ).clone() ;
} } fn __copy ( mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = ({ let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__  as ZeroInitialization>::zero_init()); std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__::constructor_1_1(__p.clone(), LvalueRef::bind(field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__, __base))) , value) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_::__copy ( from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_::__copy ( other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} pub fn insert_37_const_struct_std_pair_const_class_std_basic_string_char___int__ptr_0 ( this: LvalueRef<Self> , mut first : Ptr< (Value<Vec<i8>>, Value<i32>) > , mut last : Ptr< (Value<Vec<i8>>, Value<i32>) > , ) { let this = this.as_pointer(); 'loop_: while ({ (first ).clone() } != { (last ).clone() }) { { temporary!(__tmp_19: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: __insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_19 = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: end_16 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , { let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__  as ZeroInitialization>::zero_init()); std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__::constructor_1_1(__p.clone(), LvalueRef::bind((first ).clone() )) ;
__p } , ) } ) } ;
first . prefix_inc () ;
} } fn __lower_bound_71_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: __destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: __copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: clear ( LvalueRef::bind(this.clone()) , ) } ) ;
let mut header : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
field!(this , header_) .write( other.with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
field!(other, header_) .write( (header ).clone() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_int__char__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_int_,
}
impl std_map_int__char__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_> for std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___ {  fn upcast(__p: Ptr< std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___ > ) -> Ptr< std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___> for std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ > ) -> Ptr< std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___>(offset_of_field!(std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___, __base))) } }
impl std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_::constructor_1(field_ptr!(this, __base)) ;
    }
    pub fn operator_index_4(this: LvalueRef<Self>, key: RvalueRef<i32>) -> LvalueRef<i8> {
        let this = this.as_pointer();
        let key = key.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_21: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_20: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (( * ( { std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_20 = Rc::new(RefCell::new(((*((*temporary!(__tmp_21, ( { std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___ :: try_emplace_9 ( LvalueRef::bind(this.clone()) , __tmp_21.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer()
        });
    }
    pub fn at_5(this: LvalueRef<Self>, key: LvalueRef<Const<i32>>) -> LvalueRef<i8> {
        let this = this.as_pointer();
        let key = key.const_cast();
        let position: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_> =
            Rc::new(RefCell::new(
                ({
                    std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: find_49 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
                }),
            ));
        if {
            temporary!(__tmp_22: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_22 = Rc::new(RefCell::new(
                        ({
                            std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: end_16 ( LvalueRef::bind(field_ptr!(this , __base) ) , )
                        })
                    ))
                );
                operator_eq_14(
                    LvalueRef::bind(position.as_pointer()),
                    LvalueRef::bind(__tmp_22.as_pointer()),
                )
            })
        } {
            std::process::abort();
        }
        return LvalueRef::bind(
            (*({
                std___cpp2rust_tree_iterator_std_pair_const_int__char___false_::operator_arrow(
                    LvalueRef::bind(position.as_pointer()),
                )
            })
            .upgrade()
            .deref())
            .1
            .as_pointer(),
        );
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_::constructor_7(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_::constructor_8(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_9(
        this: Ptr<Self>,
        __a0: ParameterObject<CxxInitializerList<(Value<i32>, Value<i8>)>>,
    ) {
        let __a0 = __a0.as_pointer();
        {
            temporary!(__tmp_23: Value<CxxInitializerList<(Value<i32>, Value<i8>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_::constructor_5(field_ptr!(this, __base), ParameterObject::bind(temporary!(__tmp_23 = Rc::new(RefCell::new(((*__a0.upgrade().deref()) ).clone() )))) )
        };
    }
    pub fn constructor_7(
        this: Ptr<Self>,
        mut __a0: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_,
        mut __a1: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_,
    ) {
        std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_::constructor_3_1(field_ptr!(this, __base), (__a0 ).clone() , (__a1 ).clone() ) ;
    }
    pub fn emplace_7_int_char_0(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_>,
            Value<bool>,
        )>,
        key: RvalueRef<i32>,
        value: RvalueRef<i8>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        let value = value.as_pointer();
        ({
            std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___ :: __try_emplace_12_int_char ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (value ).clone() ) , )
        });
        return;
    }
    pub fn try_emplace_9_char(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_>,
            Value<bool>,
        )>,
        key: RvalueRef<i32>,
        args: RvalueRef<i8>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        let args = args.as_pointer();
        ({
            std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___ :: __try_emplace_12_int_char ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (args ).clone() ) , )
        });
        return;
    }
    pub fn try_emplace_9(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_>,
            Value<bool>,
        )>,
        key: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        ({
            std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___ :: __try_emplace_12_int ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , )
        });
        return;
    }
    pub fn insert_or_assign_11_char(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_>,
            Value<bool>,
        )>,
        key: RvalueRef<i32>,
        value: RvalueRef<i8>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        let value = value.as_pointer();
        let position: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_> =
            Rc::new(RefCell::new(
                ({
                    std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: find_49 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
                }),
            ));
        if {
            temporary!(__tmp_24: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_24 = Rc::new(RefCell::new(
                        ({
                            std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: end_16 ( LvalueRef::bind(field_ptr!(this , __base) ) , )
                        })
                    ))
                );
                operator_ne_16(
                    LvalueRef::bind(position.as_pointer()),
                    LvalueRef::bind(__tmp_24.as_pointer()),
                )
            })
        } {
            (*(*({
                std___cpp2rust_tree_iterator_std_pair_const_int__char___false_::operator_arrow(
                    LvalueRef::bind(position.as_pointer()),
                )
            })
            .upgrade()
            .deref())
            .1
            .borrow_mut()) = (value.read());
            __return.write((
                Rc::new(RefCell::new(({ (*position.borrow()).clone() }))),
                Rc::new(RefCell::new((false))),
            ));
            return;
        }
        ({
            std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___ :: emplace_7_int_char_0 ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (value ).clone() ) , )
        });
        return;
    }
    fn __try_emplace_12_int_char(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_>,
            Value<bool>,
        )>,
        key: RvalueRef<i32>,
        args: RvalueRef<i8>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        let args = args.as_pointer();
        let mut parent: Ptr<std___cpp2rust_tree_link> = ({
            std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        });
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
            return;
        }
        __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , { let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__char__  as ZeroInitialization>::zero_init()); std___cpp2rust_tree_node_std_pair_const_int__char__::constructor_2_6(__p.clone(), <std___cpp2rust_mapped >::default() , RvalueRef::bind((key ).clone() ), RvalueRef::bind((args ).clone() )) ;
__p } , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
        return;
    }
    fn __try_emplace_12_int(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_>,
            Value<bool>,
        )>,
        key: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        let mut parent: Ptr<std___cpp2rust_tree_link> = ({
            std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        });
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
            return;
        }
        __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: __attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , { let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__char__  as ZeroInitialization>::zero_init()); std___cpp2rust_tree_node_std_pair_const_int__char__::constructor_2_7(__p.clone(), <std___cpp2rust_mapped >::default() , RvalueRef::bind((key ).clone() )) ;
__p } , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
        return;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_std_basic_string_char___int__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_std_basic_string_char__,
}
impl std_map_std_basic_string_char___int__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ , }
impl Upcast<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_> for std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ {  fn upcast(__p: Ptr< std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ > ) -> Ptr< std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___> for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ > ) -> Ptr< std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___>(offset_of_field!(std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___, __base))) } }
impl std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ { pub fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<Vec<i8> >, ) -> LvalueRef<i32 > { let this = this.as_pointer(); let key = key.as_pointer(); return LvalueRef ::bind ( { temporary!(__tmp_26: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_25: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(( * ( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_25 = Rc::new(RefCell::new(((*((*temporary!(__tmp_26, ( { std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ :: try_emplace_9 ( LvalueRef::bind(this.clone()) , __tmp_26.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer() } ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_::constructor_7(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_::constructor_8(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_9(this: Ptr<Self>, __a0: ParameterObject<CxxInitializerList<(Value<Vec<i8>>, Value<i32>)> >, ) { let __a0 = __a0.as_pointer(); { temporary!(__tmp_27: Value<CxxInitializerList<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_::constructor_5(field_ptr!(this, __base), ParameterObject::bind(temporary!(__tmp_27 = Rc::new(RefCell::new(((*__a0.upgrade().deref()) ).clone() )))) ) } ;
} pub fn try_emplace_9 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>, Value<bool>) > , key: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let key = key.as_pointer(); ( { std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ :: __try_emplace_12_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ;
return ;
;
} fn __try_emplace_12_class_std_basic_string_char_ ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>, Value<bool>) > , key: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: __unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: lower_bound_53 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: __attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , { let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__  as ZeroInitialization>::zero_init()); std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__::constructor_2_2(__p.clone(), <std___cpp2rust_mapped >::default() , RvalueRef::bind((key ).clone() )) ;
__p } , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} }
pub fn operator_eq_17(
    a: LvalueRef<
        Const<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___>,
    >,
    b: LvalueRef<
        Const<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        ({
            std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: size ( LvalueRef::bind(field_ptr!(a , __base) ) , )
        })
    } == {
        ({
            std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: size ( LvalueRef::bind(field_ptr!(b , __base) ) , )
        })
    }) && ({
        __cpp2rust_equal_2(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    });
}
pub fn operator_ne_18(
    a: LvalueRef<
        Const<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___>,
    >,
    b: LvalueRef<
        Const<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return !({ operator_eq_17(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
}
pub fn operator_lt_19(
    a: LvalueRef<
        Const<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___>,
    >,
    b: LvalueRef<
        Const<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ __cpp2rust_less_5(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
}
pub fn operator_gt_20(
    a: LvalueRef<
        Const<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___>,
    >,
    b: LvalueRef<
        Const<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ __cpp2rust_less_5(LvalueRef::bind((b).clone()), LvalueRef::bind((a).clone())) });
}
pub fn operator_le_21(
    a: LvalueRef<
        Const<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___>,
    >,
    b: LvalueRef<
        Const<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return !({ __cpp2rust_less_5(LvalueRef::bind((b).clone()), LvalueRef::bind((a).clone())) });
}
pub fn text_22(
    __return: Ptr<Vec<i8>>,
    m: LvalueRef<
        Const<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___>,
    >,
) {
    let m = m.const_cast();
    let out: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_out = DestroyGuard::new(&out);
    {
        let __begin1: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___true_> =
            Rc::new(RefCell::new(
                ({
                    std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: begin_14 ( LvalueRef::bind(field_ptr!(m , __base) ) , )
                }),
            ));
        let __end1: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___true_> = Rc::new(
            RefCell::new(
                ({
                    std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: end_17 ( LvalueRef::bind(field_ptr!(m , __base) ) , )
                }),
            ),
        );
        'loop_: while ({
            operator_ne_3(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let entry: Ptr<(Value<i32>, Value<i8>)> = ({
                    std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::operator_deref(
                        LvalueRef::bind(__begin1.as_pointer()),
                    )
                })
                .const_cast();
                {
                    let mut __tmp_28 = {
                        (((('0' as i8) as i32) + (*(*entry.upgrade().deref()).0.borrow())) as i8)
                    };
                    (*out.borrow_mut()).append_chars(&[(__tmp_28)]);
                };
                {
                    let mut __tmp_29 = { (*(*entry.upgrade().deref()).1.borrow()) };
                    (*out.borrow_mut()).append_chars(&[(__tmp_29)]);
                };
            }
            std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::operator_inc_6(
                LvalueRef::bind(__begin1.as_pointer()),
            );
        }
    }
    __return.write((*out.borrow_mut()).take_chars());
    return;
}
pub fn construct_23() {
    object!(
        list,
        (std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___),
        |list| {
            temporary!(__tmp_31: Value<Box<[ (Value<i32>, Value<i8>) ]> > = Rc::new(RefCell::new((0..4).map(|_| ZeroInitialization::zero_init()).collect())));
            temporary!(__tmp_30: Value<CxxInitializerList<(Value<i32>, Value<i8>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___::constructor_9(list.clone(), ParameterObject::bind(temporary!(__tmp_30 = Rc::new(RefCell::new(CxxInitializerList::new((temporary!(__tmp_31 = Rc::new(RefCell::new(Box::<[_]>::from( [ (Rc::new(RefCell::new((3 ))), Rc::new(RefCell::new((( 'c' as i8 ) )))) , (Rc::new(RefCell::new((1 ))), Rc::new(RefCell::new((( 'a' as i8 ) )))) , (Rc::new(RefCell::new((2 ))), Rc::new(RefCell::new((( 'b' as i8 ) )))) , (Rc::new(RefCell::new((1 ))), Rc::new(RefCell::new((( 'z' as i8 ) )))) , ] ) ))).decay() ), 4) )))) )
        }
    );
    {
        temporary!(__tmp_33: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (match (temporary!(
                __tmp_33,
                ({ text_22(__tmp_33.as_pointer(), LvalueRef::bind(list.as_pointer()),) })
            ),)
            {
                (__tmp_32,) => {
                    (Ptr::<i8>::from_string_literal(b"1a2b3c")).with_c_str(|__s| {
                        (*__tmp_32.upgrade().deref())
                            [..(*__tmp_32.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    })
                }
            })
        )
    };
    object!(
        range,
        (std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___),
        |range| {
            temporary!(__tmp_34: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___::constructor_7(range.clone(), ( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: begin_13 ( LvalueRef::bind(field_ptr!(list .as_pointer() , __base) ) , ) } ) , ( { temporary!(__tmp_34 = Rc::new(RefCell::new(3 ))); std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: find_49 ( LvalueRef::bind(field_ptr!(list .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_34.as_pointer() ) , ) } ) )
        }
    );
    {
        temporary!(__tmp_36: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (match (temporary!(
                __tmp_36,
                ({ text_22(__tmp_36.as_pointer(), LvalueRef::bind(range.as_pointer()),) })
            ),)
            {
                (__tmp_35,) => {
                    (Ptr::<i8>::from_string_literal(b"1a2b")).with_c_str(|__s| {
                        (*__tmp_35.upgrade().deref())
                            [..(*__tmp_35.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    })
                }
            })
        )
    };
    {
        temporary!(__tmp_38: Value<Box<[ (Value<i32>, Value<i8>) ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_37: Value<CxxInitializerList<(Value<i32>, Value<i8>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_37 = Rc::new(RefCell::new(CxxInitializerList::new(
                    (temporary!(
                        __tmp_38 = Rc::new(RefCell::new(Box::<[_]>::from([(
                            Rc::new(RefCell::new((4))),
                            Rc::new(RefCell::new(('d' as i8)))
                        ),])))
                    )
                    .decay()),
                    1
                )))
            );
            std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: operator_assign_12 ( LvalueRef::bind(field_ptr!(range .as_pointer() , __base) ) , ParameterObject::bind(__tmp_37.as_pointer()) , )
        })
    };
    {
        temporary!(__tmp_40: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (match (temporary!(
                __tmp_40,
                ({ text_22(__tmp_40.as_pointer(), LvalueRef::bind(range.as_pointer()),) })
            ),)
            {
                (__tmp_39,) => {
                    (Ptr::<i8>::from_string_literal(b"4d")).with_c_str(|__s| {
                        (*__tmp_39.upgrade().deref())
                            [..(*__tmp_39.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    })
                }
            })
        )
    };
}
pub fn insert_24() {
    object!(
        m,
        std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___::constructor_1(
        )
    );
    assert!(
        ({
            std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: empty ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , )
        })
    );
    let value: Value<(Value<i32>, Value<i8>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((1))),
        Rc::new(RefCell::new(('a' as i8))),
    )));
    {
        temporary!(__tmp_41: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_43: Value<(Value<i32>, Value<i8>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_42: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!((( (*((*temporary!(__tmp_41, ( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: insert_34_struct_std_pair_const_int__char__ref_0 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , __tmp_41.as_pointer() , LvalueRef ::bind ( value .as_pointer() ) , ) } ) ) .upgrade().deref()) ).1.borrow()) ) && ( ! ( (*((*temporary!(__tmp_42, ( { temporary!(__tmp_43 = Rc::new(RefCell::new((Rc::new(RefCell::new((1 ))), Rc::new(RefCell::new((( 'b' as i8 ) )))) ))); std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: insert_33 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , __tmp_42.as_pointer() , RvalueRef ::bind ( __tmp_43.as_pointer() ) , ) } ) ) .upgrade().deref()) ).1.borrow()) ) ) ))
    };
    {
        temporary!(__tmp_44: Value<(Value<i32>, Value<i8>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_>,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(
                    __tmp_44 = Rc::new(RefCell::new((
                        Rc::new(RefCell::new((5))),
                        Rc::new(RefCell::new(('e' as i8)))
                    )))
                );
                std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: insert_34_struct_std_pair_int__char__0 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , __v.as_pointer() , RvalueRef ::bind ( __tmp_44.as_pointer() ) , )
            });
        }
    };
    {
        temporary!(__tmp_46: Value<(Value<i32>, Value<i8>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_47: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_45: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!((( (*(( * ( { std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_45 = Rc::new(RefCell::new(( { temporary!(__tmp_46 = Rc::new(RefCell::new((Rc::new(RefCell::new((7 ))), Rc::new(RefCell::new((( 'g' as i8 ) )))) ))); std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: insert_36 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_47 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: end_16 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , RvalueRef ::bind ( __tmp_46.as_pointer() ) , ) } ) )))) , ) } ) .upgrade().deref() ) ).0.borrow()) == 7 ) ))
    };
    object!(mut more, (CxxVector<(Value<i32>, Value<i8>)>), |more| {
        CxxVector::construct(
            (more),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([
                    (
                        Rc::new(RefCell::new((2))),
                        Rc::new(RefCell::new(('b' as i8))),
                    ),
                    (
                        Rc::new(RefCell::new((5))),
                        Rc::new(RefCell::new(('z' as i8))),
                    ),
                ]))))
                .decay()),
                2,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    {
        temporary!(__tmp_48: Value<RandomAccessIterator<(Value<i32>, Value<i8>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_49: Value<RandomAccessIterator<(Value<i32>, Value<i8>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_48 = Rc::new(RefCell::new((more).begin())));
            temporary!(__tmp_49 = Rc::new(RefCell::new((more).end())));
            std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: insert_37_class___gnu_cxx___normal_iterator_struct_std_pair_int__char__ptr__class_std_vector_struct_std_pair_int__char______0 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , ParameterObject::bind(__tmp_48.as_pointer()) , ParameterObject::bind(__tmp_49.as_pointer()) , )
        })
    };
    {
        temporary!(__tmp_51: Value<Box<[ (Value<i32>, Value<i8>) ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_50: Value<CxxInitializerList<(Value<i32>, Value<i8>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_50 = Rc::new(RefCell::new(CxxInitializerList::new(
                    (temporary!(
                        __tmp_51 = Rc::new(RefCell::new(Box::<[_]>::from([
                            (
                                Rc::new(RefCell::new((3))),
                                Rc::new(RefCell::new(('c' as i8)))
                            ),
                            (
                                Rc::new(RefCell::new((4))),
                                Rc::new(RefCell::new(('d' as i8)))
                            ),
                        ])))
                    )
                    .decay()),
                    2
                )))
            );
            std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: insert_38 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , ParameterObject::bind(__tmp_50.as_pointer()) , )
        })
    };
    {
        temporary!(__tmp_53: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (match (temporary!(
                __tmp_53,
                ({ text_22(__tmp_53.as_pointer(), LvalueRef::bind(m.as_pointer()),) })
            ),)
            {
                (__tmp_52,) => {
                    (Ptr::<i8>::from_string_literal(b"1a2b3c4d5e7g")).with_c_str(|__s| {
                        (*__tmp_52.upgrade().deref())
                            [..(*__tmp_52.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    })
                }
            })
        )
    };
    {
        temporary!(__tmp_55: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_56: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_54: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_57: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!((( ! ( (*((*temporary!(__tmp_54, ( { temporary!(__tmp_55 = Rc::new(RefCell::new(1 ))); temporary!(__tmp_56 = Rc::new(RefCell::new(( 'A' as i8 ) ))); std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___ :: insert_or_assign_11_char ( LvalueRef::bind(m .as_pointer() ) , __tmp_54.as_pointer() , RvalueRef ::bind ( __tmp_55.as_pointer() ) , RvalueRef ::bind ( __tmp_56.as_pointer() ) , ) } ) ) .upgrade().deref()) ).1.borrow()) ) ) && ( ( ( ((( { temporary!(__tmp_57 = Rc::new(RefCell::new(1 ))); std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___ :: at_5 ( LvalueRef::bind(m .as_pointer() ) , LvalueRef ::bind ( __tmp_57.as_pointer() ) , ) } ) ).as_pointer().read()) as i32 ) == ( ( 'A' as i8 ) as i32 ) ) ) ))
    };
    {
        temporary!(__tmp_59: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_60: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_58: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_62: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_63: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_61: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!((( (*((*temporary!(__tmp_58, ( { temporary!(__tmp_59 = Rc::new(RefCell::new(6 ))); temporary!(__tmp_60 = Rc::new(RefCell::new(( 'f' as i8 ) ))); std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___ :: insert_or_assign_11_char ( LvalueRef::bind(m .as_pointer() ) , __tmp_58.as_pointer() , RvalueRef ::bind ( __tmp_59.as_pointer() ) , RvalueRef ::bind ( __tmp_60.as_pointer() ) , ) } ) ) .upgrade().deref()) ).1.borrow()) ) && ( ! ( (*((*temporary!(__tmp_61, ( { temporary!(__tmp_62 = Rc::new(RefCell::new(6 ))); temporary!(__tmp_63 = Rc::new(RefCell::new(( 'x' as i8 ) ))); std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___ :: try_emplace_9_char ( LvalueRef::bind(m .as_pointer() ) , __tmp_61.as_pointer() , RvalueRef ::bind ( __tmp_62.as_pointer() ) , RvalueRef ::bind ( __tmp_63.as_pointer() ) , ) } ) ) .upgrade().deref()) ).1.borrow()) ) ) ))
    };
}
pub fn lookup_25() {
    object!(
        m,
        (std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___),
        |m| {
            temporary!(__tmp_65: Value<Box<[ (Value<i32>, Value<i8>) ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
            temporary!(__tmp_64: Value<CxxInitializerList<(Value<i32>, Value<i8>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___::constructor_9(m.clone(), ParameterObject::bind(temporary!(__tmp_64 = Rc::new(RefCell::new(CxxInitializerList::new((temporary!(__tmp_65 = Rc::new(RefCell::new(Box::<[_]>::from( [ (Rc::new(RefCell::new((1 ))), Rc::new(RefCell::new((( 'a' as i8 ) )))) , (Rc::new(RefCell::new((3 ))), Rc::new(RefCell::new((( 'c' as i8 ) )))) , (Rc::new(RefCell::new((5 ))), Rc::new(RefCell::new((( 'e' as i8 ) )))) , ] ) ))).decay() ), 3) )))) )
        }
    );
    let constant: Ptr<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___> =
        m.as_pointer();
    {
        temporary!(__tmp_66: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_67: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((({
                temporary!(__tmp_66 = Rc::new(RefCell::new(3)));
                std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: count ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_66.as_pointer() ) , )
            }) == 1_usize)
                && (({
                    temporary!(__tmp_67 = Rc::new(RefCell::new(4)));
                    std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: count ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_67.as_pointer() ) , )
                }) == 0_usize))
        )
    };
    {
        temporary!(__tmp_69: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_68: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_71: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_70: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!((( ( (*(( * ( { std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_68 = Rc::new(RefCell::new(( { temporary!(__tmp_69 = Rc::new(RefCell::new(3 ))); std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_69.as_pointer() ) , ) } ) )))) , ) } ) .upgrade().deref() ) ).0.borrow()) == 3 ) ) && ( ( (*(( * ( { std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_70 = Rc::new(RefCell::new(( { temporary!(__tmp_71 = Rc::new(RefCell::new(3 ))); std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: upper_bound_55 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_71.as_pointer() ) , ) } ) )))) , ) } ) .upgrade().deref() ) ).0.borrow()) == 5 ) ) ))
    };
    {
        temporary!(__tmp_73: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_72: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!((( (*(( * ( { std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_72 = Rc::new(RefCell::new(( { temporary!(__tmp_73 = Rc::new(RefCell::new(4 ))); std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: lower_bound_54 ( LvalueRef::bind(field_ptr!(constant , __base) ) , LvalueRef ::bind ( __tmp_73.as_pointer() ) , ) } ) )))) , ) } ) .upgrade().deref() ) ).0.borrow()) == 5 ) ))
    };
    {
        temporary!(__tmp_75: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_74: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_76: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(
                    __tmp_74 = Rc::new(RefCell::new(
                        ({
                            temporary!(__tmp_75 = Rc::new(RefCell::new(5)));
                            std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: upper_bound_56 ( LvalueRef::bind(field_ptr!(constant , __base) ) , LvalueRef ::bind ( __tmp_75.as_pointer() ) , )
                        })
                    ))
                );
                temporary!(
                    __tmp_76 = Rc::new(RefCell::new(
                        ({
                            std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: end_17 ( LvalueRef::bind(field_ptr!(constant , __base) ) , )
                        })
                    ))
                );
                operator_eq_4(
                    LvalueRef::bind(__tmp_74.as_pointer()),
                    LvalueRef::bind(__tmp_76.as_pointer()),
                )
            })
        )
    };
    object!(
        range,
        (
            (
                Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_>,
                Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_>
            )
        ),
        |range| {
            temporary!(__tmp_77: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_77 = Rc::new(RefCell::new(3)));
                std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: equal_range_57 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , range.clone() , LvalueRef ::bind ( __tmp_77.as_pointer() ) , )
            })
        }
    );
    assert!(
        (({
            distance_26({ (*(*range.borrow()).0.borrow()).clone() }, {
                (*(*range.borrow()).1.borrow()).clone()
            })
        }) == 1_isize)
    );
    (*(*({
        std___cpp2rust_tree_iterator_std_pair_const_int__char___false_::operator_arrow(
            LvalueRef::bind({ (*range.borrow()).0.as_pointer() }),
        )
    })
    .upgrade()
    .deref())
    .1
    .borrow_mut()) = ('C' as i8);
    {
        temporary!(__tmp_78: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_79: Value<std_less_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_80: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_81: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!((( ( ( ((( { temporary!(__tmp_78 = Rc::new(RefCell::new(3 ))); std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_78.as_pointer() ) , ) } ) ).as_pointer().read()) as i32 ) == ( ( 'C' as i8 ) as i32 ) ) ) && ( ( { let __object = temporary!(__tmp_79 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: key_comp ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , ) } ) ))); temporary!(__tmp_80 = Rc::new(RefCell::new(1 ))); temporary!(__tmp_81 = Rc::new(RefCell::new(2 ))); std_less_int_ :: operator_call ( LvalueRef::bind(__object) , LvalueRef ::bind ( __tmp_80.as_pointer() ) , LvalueRef ::bind ( __tmp_81.as_pointer() ) , ) } ) ) ))
    };
}
pub fn erase_27() {
    object!(
        m,
        (std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___),
        |m| {
            temporary!(__tmp_83: Value<Box<[ (Value<i32>, Value<i8>) ]> > = Rc::new(RefCell::new((0..4).map(|_| ZeroInitialization::zero_init()).collect())));
            temporary!(__tmp_82: Value<CxxInitializerList<(Value<i32>, Value<i8>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___::constructor_9(m.clone(), ParameterObject::bind(temporary!(__tmp_82 = Rc::new(RefCell::new(CxxInitializerList::new((temporary!(__tmp_83 = Rc::new(RefCell::new(Box::<[_]>::from( [ (Rc::new(RefCell::new((1 ))), Rc::new(RefCell::new((( 'a' as i8 ) )))) , (Rc::new(RefCell::new((2 ))), Rc::new(RefCell::new((( 'b' as i8 ) )))) , (Rc::new(RefCell::new((3 ))), Rc::new(RefCell::new((( 'c' as i8 ) )))) , (Rc::new(RefCell::new((4 ))), Rc::new(RefCell::new((( 'd' as i8 ) )))) , ] ) ))).decay() ), 4) )))) )
        }
    );
    {
        temporary!(__tmp_85: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_87: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_86: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_84: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_89: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!((( ( (*(( * ( { std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_84 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: erase_42 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_85 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: begin_13 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_86 = Rc::new(RefCell::new(( { temporary!(__tmp_87 = Rc::new(RefCell::new(3 ))); std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: find_49 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_87.as_pointer() ) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ) } ) )))) , ) } ) .upgrade().deref() ) ).0.borrow()) == 3 ) ) && ( match (temporary!(__tmp_89, ( { text_22 ( __tmp_89.as_pointer() , LvalueRef ::bind ( m .as_pointer() ) , ) } ) ),) { (__tmp_88,) => { (Ptr::<i8 >::from_string_literal(b"3c4d" ) ).with_c_str(|__s| ((*__tmp_88.upgrade().deref()) )[..((*__tmp_88.upgrade().deref()) ).len().saturating_sub(1)] == *__s) } } ) ))
    };
    object!(
        other,
        (std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___),
        |other| {
            temporary!(__tmp_91: Value<Box<[ (Value<i32>, Value<i8>) ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
            temporary!(__tmp_90: Value<CxxInitializerList<(Value<i32>, Value<i8>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___::constructor_9(other.clone(), ParameterObject::bind(temporary!(__tmp_90 = Rc::new(RefCell::new(CxxInitializerList::new((temporary!(__tmp_91 = Rc::new(RefCell::new(Box::<[_]>::from( [ (Rc::new(RefCell::new((9 ))), Rc::new(RefCell::new((( 'i' as i8 ) )))) , ] ) ))).decay() ), 1) )))) )
        }
    );
    ({
        std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: swap ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , LvalueRef ::bind ( field_ptr!(other .as_pointer() , __base) ) , )
    });
    {
        temporary!(__tmp_93: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_95: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((match (temporary!(
                __tmp_93,
                ({ text_22(__tmp_93.as_pointer(), LvalueRef::bind(m.as_pointer()),) })
            ),)
            {
                (__tmp_92,) => {
                    (Ptr::<i8>::from_string_literal(b"9i")).with_c_str(|__s| {
                        (*__tmp_92.upgrade().deref())
                            [..(*__tmp_92.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    })
                }
            }) && (match (temporary!(
                __tmp_95,
                ({ text_22(__tmp_95.as_pointer(), LvalueRef::bind(other.as_pointer()),) })
            ),)
            {
                (__tmp_94,) => {
                    (Ptr::<i8>::from_string_literal(b"3c4d")).with_c_str(|__s| {
                        (*__tmp_94.upgrade().deref())
                            [..(*__tmp_94.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    })
                }
            }))
        )
    };
    ({
        std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: clear ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , )
    });
    {
        temporary!(__tmp_96: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_97: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: empty ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , )
            }) && ({
                temporary!(
                    __tmp_96 = Rc::new(RefCell::new(
                        ({
                            std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: begin_13 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , )
                        })
                    ))
                );
                temporary!(
                    __tmp_97 = Rc::new(RefCell::new(
                        ({
                            std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___true_ :: end_16 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , )
                        })
                    ))
                );
                operator_eq_14(
                    LvalueRef::bind(__tmp_96.as_pointer()),
                    LvalueRef::bind(__tmp_97.as_pointer()),
                )
            }))
        )
    };
}
pub fn compare_28() {
    object!(
        a,
        (std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___),
        |a| {
            temporary!(__tmp_99: Value<Box<[ (Value<i32>, Value<i8>) ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
            temporary!(__tmp_98: Value<CxxInitializerList<(Value<i32>, Value<i8>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___::constructor_9(a.clone(), ParameterObject::bind(temporary!(__tmp_98 = Rc::new(RefCell::new(CxxInitializerList::new((temporary!(__tmp_99 = Rc::new(RefCell::new(Box::<[_]>::from( [ (Rc::new(RefCell::new((1 ))), Rc::new(RefCell::new((( 'a' as i8 ) )))) , (Rc::new(RefCell::new((2 ))), Rc::new(RefCell::new((( 'b' as i8 ) )))) , ] ) ))).decay() ), 2) )))) )
        }
    );
    object!(
        b,
        std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___::constructor_3(
            LvalueRef::bind(a.as_pointer())
        )
    );
    assert!(
        (({
            operator_eq_17(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(b.as_pointer()),
            )
        }) && (!({
            operator_ne_18(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(b.as_pointer()),
            )
        })) && ({
            operator_le_21(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(b.as_pointer()),
            )
        }))
    );
    {
        temporary!(__tmp_100: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (( { temporary!(__tmp_100 = Rc::new(RefCell::new(2 ))); std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___ :: operator_index_4 ( LvalueRef::bind(b .as_pointer() ) , RvalueRef ::bind ( __tmp_100.as_pointer() ) , ) } ) ).as_pointer() .write( ( 'c' as i8 ) )
    };
    assert!(
        (({
            operator_ne_18(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(b.as_pointer()),
            )
        }) && ({
            operator_lt_19(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(b.as_pointer()),
            )
        }) && ({
            operator_gt_20(
                LvalueRef::bind(b.as_pointer()),
                LvalueRef::bind(a.as_pointer()),
            )
        }))
    );
}
pub fn reverse_29() {
    object!(m, (std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ ), |m| { temporary!(__tmp_102: Value<Box<[ (Value<Vec<i8>>, Value<i32>) ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));temporary!(__tmp_101: Value<CxxInitializerList<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___::constructor_9(m.clone(), ParameterObject::bind(temporary!(__tmp_101 = Rc::new(RefCell::new(CxxInitializerList::new((temporary!(__tmp_102 = Rc::new(RefCell::new(Box::<[_]>::from( [ (Rc::new(RefCell::new(({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"a" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))), Rc::new(RefCell::new((1 )))) , (Rc::new(RefCell::new(({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"b" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))), Rc::new(RefCell::new((2 )))) , (Rc::new(RefCell::new(({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"c" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))), Rc::new(RefCell::new((3 )))) , ] ) ))).decay() ), 3) )))) )  });
    let keys: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_keys = DestroyGuard::new(&keys);
    {
        let it : Value<std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: rbegin_19 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , ) } ) )) ;
        'loop_: while {
            temporary!(__tmp_103: Value<std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_103 = Rc::new(RefCell::new(
                        ({
                            std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: rend_22 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , )
                        })
                    ))
                );
                operator_ne_0(
                    LvalueRef::bind(it.as_pointer()),
                    LvalueRef::bind(__tmp_103.as_pointer()),
                )
            })
        } {
            'for_body: {
                {
                    let mut __tmp_104 = {
                        ((*(( * ( { std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ :: operator_arrow ( LvalueRef::bind(it .as_pointer() ) , ) } ) .upgrade().deref() ) ).0.borrow()) ).clone()
                    };
                    (*keys.borrow_mut()).append_chars((__tmp_104).chars());
                };
                (*(( * ( { std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ :: operator_arrow ( LvalueRef::bind(it .as_pointer() ) , ) } ) .upgrade().deref() ) ).1.borrow_mut()) *= 2 ;
            }
            std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ :: operator_inc_8 ( LvalueRef::bind(it .as_pointer() ) , ) ;
        }
    }
    {
        temporary!(__tmp_105: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_106: Value<std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!((( (Ptr::<i8 >::from_string_literal(b"cba" ) ).with_c_str(|__s| ((*keys.borrow()) )[..((*keys.borrow()) ).len().saturating_sub(1)] == *__s) ) && ( ( ((( { temporary!(__tmp_105 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"c" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_105.as_pointer() ) , ) } ) ).as_pointer().read()) == 6 ) ) && ( ( (*(( * ( { std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true__ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_106 = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____true_ :: crbegin ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , ) } ) )))) , ) } ) .upgrade().deref() ) ).1.borrow()) == 6 ) ) ))
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ construct_23() });
    ({ insert_24() });
    ({ lookup_25() });
    ({ erase_27() });
    ({ compare_28() });
    ({ reverse_29() });
    return 0;
}
pub fn distance_between_30(
    first: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_,
    last: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_,
    _a2: InputIteratorTag,
) -> isize {
    let first: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_> =
        Rc::new(RefCell::new(first));
    let last: Value<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_> =
        Rc::new(RefCell::new(last));
    let _a2: Value<InputIteratorTag> = Rc::new(RefCell::new(_a2));
    let mut n: isize = 0_isize;
    'loop_: while ({
        operator_ne_16(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    }) {
        'for_body: {
            n.prefix_inc();
        }
        std___cpp2rust_tree_iterator_std_pair_const_int__char___false_::operator_inc_6(
            LvalueRef::bind(first.as_pointer()),
        );
    }
    return n;
}
pub fn distance_26(
    mut first: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_,
    mut last: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_,
) -> isize {
    return ({ distance_between_30(first, last, InputIteratorTag) });
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__char___false_
{
    type IndirectionResult = LvalueRef<(Value<i32>, Value<i8>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<i8>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__char___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__char___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Swappable
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    type IndirectionResult = LvalueRef<(Value<Vec<i8>>, Value<i32>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<Vec<i8>>, Value<i32>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_less_int_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__char___true_
{
    type IndirectionResult = LvalueRef<Const<(Value<i32>, Value<i8>)>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<(Value<i32>, Value<i8>)>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__char___true_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__char___true_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__char___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__char___true_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__char___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__char___true_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {}
