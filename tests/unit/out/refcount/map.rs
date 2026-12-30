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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___false__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___false__
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<(Value<i32>, Value<i32>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___true__
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<i32>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_,
}
impl
    std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false__
{
}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false__ { type DifferenceType = isize ; type ValueType = (Value<i16>, Value<u32>) ; type Pointer = Ptr< (Value<i16>, Value<u32>) > ; type Reference = LvalueRef<(Value<i16>, Value<u32>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true__ { type DifferenceType = isize ; type ValueType = (Value<i16>, Value<u32>) ; type Pointer = Ptr< (Value<i16>, Value<u32>) > ; type Reference = LvalueRef<Const<(Value<i16>, Value<u32>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false__ { type DifferenceType = isize ; type ValueType = (Value<(Value<i32>, Value<i64>)>, Value<f64>) ; type Pointer = Ptr< (Value<(Value<i32>, Value<i64>)>, Value<f64>) > ; type Reference = LvalueRef<(Value<(Value<i32>, Value<i64>)>, Value<f64>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___true__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___true__ { type DifferenceType = isize ; type ValueType = (Value<(Value<i32>, Value<i64>)>, Value<f64>) ; type Pointer = Ptr< (Value<(Value<i32>, Value<i64>)>, Value<f64>) > ; type Reference = LvalueRef<Const<(Value<(Value<i32>, Value<i64>)>, Value<f64>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__bool___false__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__bool___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__bool___false__
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<bool>);
    type Pointer = Ptr<(Value<i32>, Value<bool>)>;
    type Reference = LvalueRef<(Value<i32>, Value<bool>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__bool___true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__bool___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__bool___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__bool___true__
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<bool>);
    type Pointer = Ptr<(Value<i32>, Value<bool>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<bool>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Point___false__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Point___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Point___false__
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<Point>);
    type Pointer = Ptr<(Value<i32>, Value<Point>)>;
    type Reference = LvalueRef<(Value<i32>, Value<Point>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Point___true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__Point___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Point___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__Point___true__
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<Point>);
    type Pointer = Ptr<(Value<i32>, Value<Point>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<Point>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false__
{
    type DifferenceType = isize;
    type ValueType = (Value<Ptr<i32>>, Value<i32>);
    type Pointer = Ptr<(Value<Ptr<i32>>, Value<i32>)>;
    type Reference = LvalueRef<(Value<Ptr<i32>>, Value<i32>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___true__
{
    type DifferenceType = isize;
    type ValueType = (Value<Ptr<i32>>, Value<i32>);
    type Pointer = Ptr<(Value<Ptr<i32>>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<Ptr<i32>>, Value<i32>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_long__int___false__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_long__int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_long__int___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_long__int___false__
{
    type DifferenceType = isize;
    type ValueType = (Value<i64>, Value<i32>);
    type Pointer = Ptr<(Value<i64>, Value<i32>)>;
    type Reference = LvalueRef<(Value<i64>, Value<i32>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_long__int___true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_long__int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_long__int___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_long__int___true__
{
    type DifferenceType = isize;
    type ValueType = (Value<i64>, Value<i32>);
    type Pointer = Ptr<(Value<i64>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<i64>, Value<i32>)>>;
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
pub struct std_less_short_ {}
impl std_less_short_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i16>>,
        b: LvalueRef<Const<i16>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return ({ ((a.read()) as i32) } < { ((b.read()) as i32) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_less_std_pair_int__long__ {}
impl std_less_std_pair_int__long__ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<(Value<i32>, Value<i64>)>>,
        b: LvalueRef<Const<(Value<i32>, Value<i64>)>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return LessThanComparable::is_less(
            ((a).clone()).bind_lvalue_const(),
            ((b).clone()).bind_lvalue_const(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_less_int_ptr_ {}
impl std_less_int_ptr_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Ptr<i32>>>,
        b: LvalueRef<Const<Ptr<i32>>>,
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
pub struct std_less_long_ {}
impl std_less_long_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i64>>,
        b: LvalueRef<Const<i64>>,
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
pub struct std___cpp2rust_key_of_map_int__int_ {}
impl std___cpp2rust_key_of_map_int__int_ {
    pub fn key(value: LvalueRef<Const<(Value<i32>, Value<i32>)>>) -> LvalueRef<Const<i32>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_short__unsigned_int_ {}
impl std___cpp2rust_key_of_map_short__unsigned_int_ {
    pub fn key(value: LvalueRef<Const<(Value<i16>, Value<u32>)>>) -> LvalueRef<Const<i16>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_std_pair_int__long___double_ {}
impl std___cpp2rust_key_of_map_std_pair_int__long___double_ {
    pub fn key(
        value: LvalueRef<Const<(Value<(Value<i32>, Value<i64>)>, Value<f64>)>>,
    ) -> LvalueRef<Const<(Value<i32>, Value<i64>)>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_int__bool_ {}
impl std___cpp2rust_key_of_map_int__bool_ {
    pub fn key(value: LvalueRef<Const<(Value<i32>, Value<bool>)>>) -> LvalueRef<Const<i32>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_int__Point_ {}
impl std___cpp2rust_key_of_map_int__Point_ {
    pub fn key(value: LvalueRef<Const<(Value<i32>, Value<Point>)>>) -> LvalueRef<Const<i32>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_int_ptr__int_ {}
impl std___cpp2rust_key_of_map_int_ptr__int_ {
    pub fn key(
        value: LvalueRef<Const<(Value<Ptr<i32>>, Value<i32>)>>,
    ) -> LvalueRef<Const<Ptr<i32>>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_long__int_ {}
impl std___cpp2rust_key_of_map_long__int_ {
    pub fn key(value: LvalueRef<Const<(Value<i64>, Value<i32>)>>) -> LvalueRef<Const<i64>> {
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
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int__
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int__ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>::null() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int__ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int__ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int__ > { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > = other.with(|__s| __s . __node_ .clone()) ;
;
;
field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>::null() ) ;
this .with(|__s| __s . __node_ .clone()) .delete() ;
field!(this , __node_) .write( (node ).clone() ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int__ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); this .with(|__s| __s . __node_ .clone()) .delete() ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int__ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int__ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int__
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int__ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__>::null() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int__ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int__ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int__ > { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__ > = other.with(|__s| __s . __node_ .clone()) ;
;
;
field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__>::null() ) ;
this .with(|__s| __s . __node_ .clone()) .delete() ;
field!(this , __node_) .write( (node ).clone() ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int__ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); this .with(|__s| __s . __node_ .clone()) .delete() ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int__ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int__ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double__
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double__ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__>::null() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double__ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double__ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double__ > { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__ > = other.with(|__s| __s . __node_ .clone()) ;
;
;
field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__>::null() ) ;
this .with(|__s| __s . __node_ .clone()) .delete() ;
field!(this , __node_) .write( (node ).clone() ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double__ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); this .with(|__s| __s . __node_ .clone()) .delete() ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double__ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double__ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool__
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_int__bool__>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool__ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_int__bool__>::null() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool__ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool__ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool__ > { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__bool__ > = other.with(|__s| __s . __node_ .clone()) ;
;
;
field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_int__bool__>::null() ) ;
this .with(|__s| __s . __node_ .clone()) .delete() ;
field!(this , __node_) .write( (node ).clone() ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool__ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); this .with(|__s| __s . __node_ .clone()) .delete() ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool__ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool__ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_int__bool__>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point__
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_int__Point__>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point__ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_int__Point__>::null() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point__ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point__ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point__ > { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__Point__ > = other.with(|__s| __s . __node_ .clone()) ;
;
;
field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_int__Point__>::null() ) ;
this .with(|__s| __s . __node_ .clone()) .delete() ;
field!(this , __node_) .write( (node ).clone() ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point__ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); this .with(|__s| __s . __node_ .clone()) .delete() ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point__ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point__ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_int__Point__>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int__
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_int_ptrconst__int__>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int__ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_int_ptrconst__int__>::null() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int__ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int__ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int__ > { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_int_ptrconst__int__ > = other.with(|__s| __s . __node_ .clone()) ;
;
;
field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_int_ptrconst__int__>::null() ) ;
this .with(|__s| __s . __node_ .clone()) .delete() ;
field!(this , __node_) .write( (node ).clone() ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int__ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); this .with(|__s| __s . __node_ .clone()) .delete() ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int__ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int__ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_int_ptrconst__int__>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int__
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_long__int__>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int__ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_long__int__>::null() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int__ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int__ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int__ > { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_long__int__ > = other.with(|__s| __s . __node_ .clone()) ;
;
;
field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_long__int__>::null() ) ;
this .with(|__s| __s . __node_ .clone()) .delete() ;
field!(this , __node_) .write( (node ).clone() ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int__ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); this .with(|__s| __s . __node_ .clone()) .delete() ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int__ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int__ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_long__int__>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(24)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(8)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int__ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int__::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int__ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(24)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int___ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(8)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int__ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int___ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int___ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int__::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int___ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int___ { position : <std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_short__unsigned_int____std_pair_const_short__unsigned_int__ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(24)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double___ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(8)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double__ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double___ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double___ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double__::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double___ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double___ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double____std_pair_const_std_pair_int__long___double__ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(24)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__bool___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool___ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(8)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool__ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__bool___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool___ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__bool___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool___ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool__::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__bool___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool___ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__bool___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool___ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__bool____std_pair_const_int__bool__ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(24)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Point___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point___ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(8)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point__ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Point___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point___ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Point___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point___ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point__::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Point___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point___ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__Point___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point___ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__Point____std_pair_const_int__Point__ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(24)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int___ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(8)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int__ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int___ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int___ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int__::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int___ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int___ { position : <std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_int_ptrconst__int____std_pair_int_ptrconst__int__ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(24)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_long__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int___ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_long__int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(8)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int__ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_long__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int___ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_long__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int___ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int__::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_long__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int___ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_long__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int___ { position : <std___cpp2rust_tree_iterator_std_pair_const_long__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_long__int____std_pair_const_long__int__ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub fn constructor_1_1(this: Ptr<Self>, args: RvalueRef<(Value<i32>, Value<i32>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((field_ptr!(this, value)), (((args).clone()).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub fn constructor_1_2(this: Ptr<Self>, args_0: RvalueRef<i32>, args_1: RvalueRef<i32>) {
        let args_0 = args_0.as_pointer();
        let args_1 = args_1.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        field!(this, value).write((
            Rc::new(RefCell::new((args_0.read()))),
            Rc::new(RefCell::new((args_1.read()))),
        ));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub fn constructor_1_3(this: Ptr<Self>, args: LvalueRef<Const<(Value<i32>, Value<i32>)>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub fn constructor_2_4(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
    ) {
        let key = key.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(0_i32);
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub fn constructor_2_5(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped, key: RvalueRef<i32>) {
        let key = key.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(0_i32);
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub fn constructor_2_6(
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
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write((args.read()));
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub fn constructor_2_7(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
        args: RvalueRef<i32>,
    ) {
        let key = key.const_cast();
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write((args.read()));
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__int__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(28)]
    #[byte_size(8)]
    pub value: (Value<i32>, Value<i32>),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_int__int__ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__>,
    ) -> Ptr<std___cpp2rust_tree_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__int__> for std___cpp2rust_tree_link {
    fn downcast(
        __p: Ptr<std___cpp2rust_tree_link>,
    ) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(
                std___cpp2rust_tree_node_std_pair_const_int__int__,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<(Value<i16>, Value<u32>)>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__ {
    pub fn constructor_2_2(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped, key: RvalueRef<i16>) {
        let key = key.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(0_u32);
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(28)]
    #[byte_size(8)]
    pub value: (Value<i16>, Value<u32>),
}
impl Upcast<std___cpp2rust_tree_link>
    for std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__>,
    ) -> Ptr<std___cpp2rust_tree_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__>
    for std___cpp2rust_tree_link
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tree_link>,
    ) -> Ptr<std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__>(
                offset_of_field!(
                    std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__,
                    __base
                ),
            )
        })
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__ {
    pub fn constructor_1_1(
        this: Ptr<Self>,
        args: LvalueRef<Const<(Value<(Value<i32>, Value<i64>)>, Value<f64>)>>,
    ) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__ {
    pub fn constructor_2_2(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<(Value<i32>, Value<i64>)>>,
    ) {
        let key = key.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            Constructor::construct(
                ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())),
                (((key).clone()).bind_lvalue_const(),),
            );
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(0_f64);
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(56)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(24)]
    pub value: (Value<(Value<i32>, Value<i64>)>, Value<f64>),
}
impl Upcast<std___cpp2rust_tree_link>
    for std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__>,
    ) -> Ptr<std___cpp2rust_tree_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__>
    for std___cpp2rust_tree_link
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tree_link>,
    ) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__, __base)))
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__bool__ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<(Value<i32>, Value<bool>)>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__bool__ {
    pub fn constructor_2_2(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
    ) {
        let key = key.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(false);
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__bool__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(28)]
    #[byte_size(8)]
    pub value: (Value<i32>, Value<bool>),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_int__bool__ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tree_node_std_pair_const_int__bool__>,
    ) -> Ptr<std___cpp2rust_tree_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__bool__> for std___cpp2rust_tree_link {
    fn downcast(
        __p: Ptr<std___cpp2rust_tree_link>,
    ) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__bool__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__bool__>(
                offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__bool__, __base),
            )
        })
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Point__ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<(Value<i32>, Value<Point>)>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Point__ {
    pub fn constructor_2_2(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
        args_2: RvalueRef<i32>,
        args_3: RvalueRef<i32>,
    ) {
        let key = key.const_cast();
        let args_2 = args_2.as_pointer();
        let args_3 = args_3.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
            Point::constructor_2(
                (field_ptr!(this, value)).with(|__p| __p.1.as_pointer()),
                (args_2.read()),
                (args_3.read()),
            );
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Point__ {
    pub fn constructor_2_3(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped, key: RvalueRef<i32>) {
        let key = key.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(<Point>::default());
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__Point__ {
    pub fn constructor_2_4(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<i32>,
        args: RvalueRef<Point>,
    ) {
        let key = key.as_pointer();
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer()))
                .write((*args.upgrade().deref()));
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__Point__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(28)]
    #[byte_size(12)]
    pub value: (Value<i32>, Value<Point>),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_int__Point__ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tree_node_std_pair_const_int__Point__>,
    ) -> Ptr<std___cpp2rust_tree_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__Point__> for std___cpp2rust_tree_link {
    fn downcast(
        __p: Ptr<std___cpp2rust_tree_link>,
    ) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__Point__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__Point__>(
                offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__Point__, __base),
            )
        })
    }
}
impl std___cpp2rust_tree_node_std_pair_int_ptrconst__int__ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<(Value<Ptr<i32>>, Value<i32>)>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_int_ptrconst__int__ {
    pub fn constructor_2_2(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<Ptr<i32>>>,
    ) {
        let key = key.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(0_i32);
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_int_ptrconst__int__ {
    pub fn constructor_2_3(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<Ptr<i32>>,
    ) {
        let key = key.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(0_i32);
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(48)]
pub struct std___cpp2rust_tree_node_std_pair_int_ptrconst__int__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(16)]
    pub value: (Value<Ptr<i32>>, Value<i32>),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_int_ptrconst__int__ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tree_node_std_pair_int_ptrconst__int__>,
    ) -> Ptr<std___cpp2rust_tree_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_int_ptrconst__int__> for std___cpp2rust_tree_link {
    fn downcast(
        __p: Ptr<std___cpp2rust_tree_link>,
    ) -> Ptr<std___cpp2rust_tree_node_std_pair_int_ptrconst__int__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_int_ptrconst__int__>(
                offset_of_field!(
                    std___cpp2rust_tree_node_std_pair_int_ptrconst__int__,
                    __base
                ),
            )
        })
    }
}
impl std___cpp2rust_tree_node_std_pair_const_long__int__ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<(Value<i64>, Value<i32>)>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_long__int__ {
    pub fn constructor_2_2(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped, key: RvalueRef<i64>) {
        let key = key.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(0_i32);
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(48)]
pub struct std___cpp2rust_tree_node_std_pair_const_long__int__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(16)]
    pub value: (Value<i64>, Value<i32>),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_long__int__ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tree_node_std_pair_const_long__int__>,
    ) -> Ptr<std___cpp2rust_tree_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_long__int__> for std___cpp2rust_tree_link {
    fn downcast(
        __p: Ptr<std___cpp2rust_tree_link>,
    ) -> Ptr<std___cpp2rust_tree_node_std_pair_const_long__int__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_long__int__>(
                offset_of_field!(std___cpp2rust_tree_node_std_pair_const_long__int__, __base),
            )
        })
    }
}
pub fn __cpp2rust_tree_next_0(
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
pub fn __cpp2rust_tree_previous_1(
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
pub fn __cpp2rust_tree_replace_2(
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
pub fn __cpp2rust_tree_rotate_left_3(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.right.clone());
    field!(link, right).write(up.with(|__s| __s.left.clone()));
    if !((up.with(|__s| __s.left.clone())).is_null()) {
        field!(up.with(|__s| __s.left.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_2((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_4(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.left.clone());
    field!(link, left).write(up.with(|__s| __s.right.clone()));
    if !((up.with(|__s| __s.right.clone())).is_null()) {
        field!(up.with(|__s| __s.right.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_2((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_5(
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
                ({ __cpp2rust_tree_rotate_left_3((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_right_4((header).clone(), (grandparent).clone()) });
        } else {
            if ({ (link).clone() } == { parent.with(|__s| __s.left.clone()) }) {
                ({ __cpp2rust_tree_rotate_right_4((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_left_3((header).clone(), (grandparent).clone()) });
        }
    }
    field!(header.with(|__s| __s.parent.clone()), red).write(false);
}
pub fn __cpp2rust_tree_is_black_6(mut link: Ptr<std___cpp2rust_tree_link>) -> bool {
    return ((link).is_null()) || (!(link.with(|__s| __s.red)));
}
pub fn __cpp2rust_tree_erase_7(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    if ({ (link).clone() } == { header.with(|__s| __s.left.clone()) }) {
        let __rhs = if ({ header.with(|__s| __s.left.clone()) } == {
            header.with(|__s| __s.right.clone())
        }) {
            (header).clone()
        } else {
            ({ __cpp2rust_tree_next_0((link).clone()) })
        };
        field!(header, left).write(__rhs);
        if ({ header.with(|__s| __s.left.clone()) } == { (header).clone() }) {
            field!(header, right).write((header).clone());
        }
    } else if ({ (link).clone() } == { header.with(|__s| __s.right.clone()) }) {
        let __rhs = ({ __cpp2rust_tree_previous_1((link).clone()) });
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
        ({ __cpp2rust_tree_replace_2((header).clone(), (link).clone(), (child).clone()) });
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
            ({ __cpp2rust_tree_replace_2((header).clone(), (next).clone(), (child).clone()) });
            field!(next, right).write(link.with(|__s| __s.right.clone()));
            field!(next.with(|__s| __s.right.clone()), parent).write((next).clone());
        }
        ({ __cpp2rust_tree_replace_2((header).clone(), (link).clone(), (next).clone()) });
        field!(next, left).write(link.with(|__s| __s.left.clone()));
        field!(next.with(|__s| __s.left.clone()), parent).write((next).clone());
        field!(next, red).write(link.with(|__s| __s.red));
    }
    if !(was_black) {
        return;
    }
    'loop_: while ({ (child).clone() } != { header.with(|__s| __s.parent.clone()) })
        && ({ __cpp2rust_tree_is_black_6((child).clone()) })
    {
        if ({ (child).clone() } == { parent.with(|__s| __s.left.clone()) }) {
            let mut sibling: Ptr<std___cpp2rust_tree_link> = parent.with(|__s| __s.right.clone());
            if sibling.with(|__s| __s.red) {
                field!(sibling, red).write(false);
                field!(parent, red).write(true);
                ({ __cpp2rust_tree_rotate_left_3((header).clone(), (parent).clone()) });
                sibling = parent.with(|__s| __s.right.clone());
            }
            if ({ __cpp2rust_tree_is_black_6(sibling.with(|__s| __s.left.clone())) })
                && ({ __cpp2rust_tree_is_black_6(sibling.with(|__s| __s.right.clone())) })
            {
                field!(sibling, red).write(true);
                child = (parent).clone();
                parent = parent.with(|__s| __s.parent.clone());
                continue 'loop_;
            }
            if ({ __cpp2rust_tree_is_black_6(sibling.with(|__s| __s.right.clone())) }) {
                field!(sibling.with(|__s| __s.left.clone()), red).write(false);
                field!(sibling, red).write(true);
                ({ __cpp2rust_tree_rotate_right_4((header).clone(), (sibling).clone()) });
                sibling = parent.with(|__s| __s.right.clone());
            }
            field!(sibling, red).write(parent.with(|__s| __s.red));
            field!(parent, red).write(false);
            field!(sibling.with(|__s| __s.right.clone()), red).write(false);
            ({ __cpp2rust_tree_rotate_left_3((header).clone(), (parent).clone()) });
        } else {
            let mut sibling: Ptr<std___cpp2rust_tree_link> = parent.with(|__s| __s.left.clone());
            if sibling.with(|__s| __s.red) {
                field!(sibling, red).write(false);
                field!(parent, red).write(true);
                ({ __cpp2rust_tree_rotate_right_4((header).clone(), (parent).clone()) });
                sibling = parent.with(|__s| __s.left.clone());
            }
            if ({ __cpp2rust_tree_is_black_6(sibling.with(|__s| __s.left.clone())) })
                && ({ __cpp2rust_tree_is_black_6(sibling.with(|__s| __s.right.clone())) })
            {
                field!(sibling, red).write(true);
                child = (parent).clone();
                parent = parent.with(|__s| __s.parent.clone());
                continue 'loop_;
            }
            if ({ __cpp2rust_tree_is_black_6(sibling.with(|__s| __s.left.clone())) }) {
                field!(sibling.with(|__s| __s.right.clone()), red).write(false);
                field!(sibling, red).write(true);
                ({ __cpp2rust_tree_rotate_left_3((header).clone(), (sibling).clone()) });
                sibling = parent.with(|__s| __s.left.clone());
            }
            field!(sibling, red).write(parent.with(|__s| __s.red));
            field!(parent, red).write(false);
            field!(sibling.with(|__s| __s.left.clone()), red).write(false);
            ({ __cpp2rust_tree_rotate_right_4((header).clone(), (parent).clone()) });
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<i32>)> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<i32>, Value<i32>)> {
        let this = this.const_cast();
        return (field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_> {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_0(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ =
            (*this.upgrade().deref()).clone();
        let __rhs = ({ __cpp2rust_tree_next_0(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
    pub fn operator_dec_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_> {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_previous_1(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<(Value<i32>, Value<i32>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<(Value<i32>, Value<i32>)>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_> {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_0(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ =
            (*this.upgrade().deref()).clone();
        let __rhs = ({ __cpp2rust_tree_next_0(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<i32>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i16>, Value<u32>)> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__>(
                    offset_of_field!(
                        std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__,
                        __base
                    ),
                )
            }),
            value
        ));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<i16>, Value<u32>)> {
        let this = this.const_cast();
        return (field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__>(
                    offset_of_field!(
                        std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__,
                        __base
                    ),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_> {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_0(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ =
            (*this.upgrade().deref()).clone();
        let __rhs = ({ __cpp2rust_tree_next_0(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ {
    type DifferenceType = isize;
    type ValueType = (Value<i16>, Value<u32>);
    type Pointer = Ptr<(Value<i16>, Value<u32>)>;
    type Reference = LvalueRef<(Value<i16>, Value<u32>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<
            Const<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_>,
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_ {
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<(Value<i16>, Value<u32>)>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__>(
                    offset_of_field!(
                        std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__,
                        __base
                    ),
                )
            }),
            value
        ));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<i16>, Value<u32>)> {
        let this = this.const_cast();
        return (field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__>(
                    offset_of_field!(
                        std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__,
                        __base
                    ),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_> {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_0(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_ =
            (*this.upgrade().deref()).clone();
        let __rhs = ({ __cpp2rust_tree_next_0(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<i16>, Value<u32>);
    type Pointer = Ptr<(Value<i16>, Value<u32>)>;
    type Reference = LvalueRef<Const<(Value<i16>, Value<u32>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(Value<(Value<i32>, Value<i64>)>, Value<f64>)> {
        let this = this.const_cast();
        return LvalueRef ::bind ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__, __base))) , value) ) ;
    }
    pub fn operator_arrow(
        this: LvalueRef<Const<Self>>,
    ) -> Ptr<(Value<(Value<i32>, Value<i64>)>, Value<f64>)> {
        let this = this.const_cast();
        return ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__, __base))) , value) ) ;
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_>
    {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_0(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ {
        let this = this.as_pointer();
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ = (( * this .upgrade().deref() ) ).clone() ;
        let __rhs = ({ __cpp2rust_tree_next_0(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_
{
    type DifferenceType = isize;
    type ValueType = (Value<(Value<i32>, Value<i64>)>, Value<f64>);
    type Pointer = Ptr<(Value<(Value<i32>, Value<i64>)>, Value<f64>)>;
    type Reference = LvalueRef<(Value<(Value<i32>, Value<i64>)>, Value<f64>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___true_ {}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___true_
{
    type DifferenceType = isize;
    type ValueType = (Value<(Value<i32>, Value<i64>)>, Value<f64>);
    type Pointer = Ptr<(Value<(Value<i32>, Value<i64>)>, Value<f64>)>;
    type Reference = LvalueRef<Const<(Value<(Value<i32>, Value<i64>)>, Value<f64>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<bool>)> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__bool__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__bool__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<i32>, Value<bool>)> {
        let this = this.const_cast();
        return (field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__bool__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__bool__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_> {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_0(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ =
            (*this.upgrade().deref()).clone();
        let __rhs = ({ __cpp2rust_tree_next_0(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<bool>);
    type Pointer = Ptr<(Value<i32>, Value<bool>)>;
    type Reference = LvalueRef<(Value<i32>, Value<bool>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__bool___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__bool___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__bool___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<bool>);
    type Pointer = Ptr<(Value<i32>, Value<bool>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<bool>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<Point>)> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__Point__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__Point__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<i32>, Value<Point>)> {
        let this = this.const_cast();
        return (field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__Point__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__Point__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_> {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_0(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_ =
            (*this.upgrade().deref()).clone();
        let __rhs = ({ __cpp2rust_tree_next_0(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<Point>);
    type Pointer = Ptr<(Value<i32>, Value<Point>)>;
    type Reference = LvalueRef<(Value<i32>, Value<Point>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__Point___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__Point___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__Point___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<Point>);
    type Pointer = Ptr<(Value<i32>, Value<Point>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<Point>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(Value<Ptr<i32>>, Value<i32>)> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_int_ptrconst__int__>(
                    offset_of_field!(
                        std___cpp2rust_tree_node_std_pair_int_ptrconst__int__,
                        __base
                    ),
                )
            }),
            value
        ));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<Ptr<i32>>, Value<i32>)> {
        let this = this.const_cast();
        return (field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_int_ptrconst__int__>(
                    offset_of_field!(
                        std___cpp2rust_tree_node_std_pair_int_ptrconst__int__,
                        __base
                    ),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_> {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_0(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ =
            (*this.upgrade().deref()).clone();
        let __rhs = ({ __cpp2rust_tree_next_0(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ {
    type DifferenceType = isize;
    type ValueType = (Value<Ptr<i32>>, Value<i32>);
    type Pointer = Ptr<(Value<Ptr<i32>>, Value<i32>)>;
    type Reference = LvalueRef<(Value<Ptr<i32>>, Value<i32>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<Ptr<i32>>, Value<i32>);
    type Pointer = Ptr<(Value<Ptr<i32>>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<Ptr<i32>>, Value<i32>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_long__int___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_long__int___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i64>, Value<i32>)> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_long__int__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_pair_const_long__int__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<i64>, Value<i32>)> {
        let this = this.const_cast();
        return (field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_long__int__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_pair_const_long__int__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_long__int___false_> {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_0(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_long__int___false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_long__int___false_ =
            (*this.upgrade().deref()).clone();
        let __rhs = ({ __cpp2rust_tree_next_0(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_long__int___false_ {
    type DifferenceType = isize;
    type ValueType = (Value<i64>, Value<i32>);
    type Pointer = Ptr<(Value<i64>, Value<i32>)>;
    type Reference = LvalueRef<(Value<i64>, Value<i32>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_long__int___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_const_long__int___false_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_long__int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_long__int___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_long__int___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<i64>, Value<i32>);
    type Pointer = Ptr<(Value<i64>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<i64>, Value<i32>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_eq_8(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_eq_9(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_eq_10(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_eq_11(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_ne_12(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_ne_13(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_ne_14(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_ne_15(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_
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
impl std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_7(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_8(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_13 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_16 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return this .with(|__s| __s . size_ ) ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn erase_41 ( this: LvalueRef<Self> , mut position : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let mut next : Ptr< std___cpp2rust_tree_link > = ( { __cpp2rust_tree_next_0 ( (position . __link_ ).clone() , ) } ) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __detach ( LvalueRef::bind(this.clone()) , (position . __link_ ).clone() , ) } ) .delete() ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), (next ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn erase_42 ( this: LvalueRef<Self> , first : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , last : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let first : Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ >  = Rc::new(RefCell::new(first)) ;
let last : Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ >  = Rc::new(RefCell::new(last)) ;
if { temporary!(__tmp_0: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_1: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( ( { temporary!(__tmp_0 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: begin_13 ( LvalueRef::bind(this.clone()) , ) } ) ))); operator_eq_11 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( __tmp_0.as_pointer() ) , ) } ) ) && ( ( { temporary!(__tmp_1 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: end_16 ( LvalueRef::bind(this.clone()) , ) } ) ))); operator_eq_11 ( LvalueRef ::bind ( last .as_pointer() ) , LvalueRef ::bind ( __tmp_1.as_pointer() ) , ) } ) ) } { ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: clear ( LvalueRef::bind(this.clone()) , ) } ) ;
return ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: end_16 ( LvalueRef::bind(this.clone()) , ) } ) ;
} 'loop_: while ( { operator_ne_14 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( last .as_pointer() ) , ) } ) { { temporary!(__tmp_3: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_2: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));MoveAssignable::move_assign((first .as_pointer() ).bind_lvalue(), (temporary!(__tmp_2, std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(__tmp_2.as_pointer(), LvalueRef::bind(temporary!(__tmp_3 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: erase_41 ( LvalueRef::bind(this.clone()) , { ((*first.borrow()) ).clone()  } , ) } ) ))) )) )).bind_rvalue()).as_pointer() } ;
} return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), { (*last.borrow()) . __link_ .clone() } ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn erase_43 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> usize { let this = this.as_pointer(); let key = key.const_cast(); object!(range, ((Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>, Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>) ), |range| ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: equal_range_57 ( LvalueRef::bind(this.clone()) , range.clone() , LvalueRef ::bind ( (key ).clone() ) , ) } ) ); ;
;
let mut old_size : usize = this .with(|__s| __s . size_ ) ;
;
;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: erase_42 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind({ ((*range.borrow()) ).0 .as_pointer()  })) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind({ ((*range.borrow()) ).1 .as_pointer()  })) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ) } ) ;
return ( old_size ) . wrapping_sub ( this .with(|__s| __s . size_ ) ) ;
} pub fn find_49 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __find_73_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn lower_bound_53 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __lower_bound_71_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn upper_bound_55 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __upper_bound_72_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn equal_range_57 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>, Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>) > , key: LvalueRef<Const<i32 >>, ) { let this = this.as_pointer(); let key = key.const_cast(); __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: upper_bound_55 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) )))) ) ;
return ;
;
} pub fn __detach ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > { let this = this.as_pointer(); ( { __cpp2rust_tree_erase_7 ( this .with(|__s| __s . header_ .clone()) , (link ).clone() , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_dec (); }) ;
return (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base))) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base))) , value) ) , ) } ) ).const_cast() ) ;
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
left = ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_1 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_5 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
node .delete() ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_4: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_4, ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __insert_node ( LvalueRef::bind(this.clone()) , __tmp_4.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
(link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base))) .delete() ;
link = (left ).clone() ;
} } fn __copy ( mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = ({ let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init()); std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_3(__p.clone(), LvalueRef::bind(field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base))) , value) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_::__copy ( from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_::__copy ( other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} pub fn emplace_39_struct_std_pair_int__int_ ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>, Value<bool>) > , args: RvalueRef<(Value<i32>, Value<i32>) >, ) { let this = this.as_pointer(); let args = args.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __insert_node ( LvalueRef::bind(this.clone()) , __return.clone() , { let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init()); std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_1(__p.clone(), RvalueRef::bind((args ).clone() )) ;
__p } , ) } ) ;
return ;
;
} pub fn emplace_hint_40_int_int ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , args_1: RvalueRef<i32 >, args_2: RvalueRef<i32 >, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let args_1 = args_1.as_pointer(); let args_2 = args_2.as_pointer(); return ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __insert_hint ( LvalueRef::bind(this.clone()) , hint , { let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init()); std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_2(__p.clone(), RvalueRef::bind((args_1 ).clone() ), RvalueRef::bind((args_2 ).clone() )) ;
__p } , ) } ) ;
} fn __lower_bound_71_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} fn __upper_bound_72_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} fn __find_73_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __lower_bound_71_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
return if ( ({ (bound ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_::__key ( (bound ).clone() , ) } ) ).const_cast() ) , ) } ) ) { this .with(|__s| __s . header_ .clone()) } else { (bound ).clone() } ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: clear ( LvalueRef::bind(this.clone()) , ) } ) ;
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
pub struct std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_short_,
}
impl std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_short_ >::default() ); ( { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: __reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_7(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: __reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: __copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_8(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: __reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_13 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_16 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return this .with(|__s| __s . size_ ) ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: __destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: __reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn erase_41 ( this: LvalueRef<Self> , mut position : std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_ , ) -> std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ { let this = this.as_pointer(); let mut next : Ptr< std___cpp2rust_tree_link > = ( { __cpp2rust_tree_next_0 ( (position . __link_ ).clone() , ) } ) ;
;
;
( { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: __detach ( LvalueRef::bind(this.clone()) , (position . __link_ ).clone() , ) } ) .delete() ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_::constructor_2(__v.as_pointer(), (next ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn erase_42 ( this: LvalueRef<Self> , first : std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_ , last : std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_ , ) -> std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ { let this = this.as_pointer(); let first : Value<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_ >  = Rc::new(RefCell::new(first)) ;
let last : Value<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_ >  = Rc::new(RefCell::new(last)) ;
if { temporary!(__tmp_5: Value<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_6: Value<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( ( { temporary!(__tmp_5 = Rc::new(RefCell::new(( { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: begin_13 ( LvalueRef::bind(this.clone()) , ) } ) ))); operator_eq_10 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( __tmp_5.as_pointer() ) , ) } ) ) && ( ( { temporary!(__tmp_6 = Rc::new(RefCell::new(( { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: end_16 ( LvalueRef::bind(this.clone()) , ) } ) ))); operator_eq_10 ( LvalueRef ::bind ( last .as_pointer() ) , LvalueRef ::bind ( __tmp_6.as_pointer() ) , ) } ) ) } { ( { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: clear ( LvalueRef::bind(this.clone()) , ) } ) ;
return ( { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: end_16 ( LvalueRef::bind(this.clone()) , ) } ) ;
} 'loop_: while ( { operator_ne_15 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( last .as_pointer() ) , ) } ) { { temporary!(__tmp_8: Value<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_7: Value<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));MoveAssignable::move_assign((first .as_pointer() ).bind_lvalue(), (temporary!(__tmp_7, std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_::constructor_3_1(__tmp_7.as_pointer(), LvalueRef::bind(temporary!(__tmp_8 = Rc::new(RefCell::new(( { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: erase_41 ( LvalueRef::bind(this.clone()) , { ((*first.borrow()) ).clone()  } , ) } ) ))) )) )).bind_rvalue()).as_pointer() } ;
} return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_::constructor_2(__v.as_pointer(), { (*last.borrow()) . __link_ .clone() } ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn erase_43 ( this: LvalueRef<Self> , key: LvalueRef<Const<i16 >>, ) -> usize { let this = this.as_pointer(); let key = key.const_cast(); object!(range, ((Value<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_>, Value<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_>) ), |range| ( { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: equal_range_57 ( LvalueRef::bind(this.clone()) , range.clone() , LvalueRef ::bind ( (key ).clone() ) , ) } ) ); ;
;
let mut old_size : usize = this .with(|__s| __s . size_ ) ;
;
;
( { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: erase_42 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind({ ((*range.borrow()) ).0 .as_pointer()  })) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind({ ((*range.borrow()) ).1 .as_pointer()  })) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ) } ) ;
return ( old_size ) . wrapping_sub ( this .with(|__s| __s . size_ ) ) ;
} pub fn find_49 ( this: LvalueRef<Self> , key: LvalueRef<Const<i16 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: __find_73_short ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn lower_bound_53 ( this: LvalueRef<Self> , key: LvalueRef<Const<i16 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: __lower_bound_71_short ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn upper_bound_55 ( this: LvalueRef<Self> , key: LvalueRef<Const<i16 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: __upper_bound_72_short ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn equal_range_57 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_>, Value<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_>) > , key: LvalueRef<Const<i16 >>, ) { let this = this.as_pointer(); let key = key.const_cast(); __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: lower_bound_53 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((( { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: upper_bound_55 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) )))) ) ;
return ;
;
} pub fn __detach ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__ > { let this = this.as_pointer(); ( { __cpp2rust_tree_erase_7 ( this .with(|__s| __s . header_ .clone()) , (link ).clone() , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_dec (); }) ;
return (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__, __base))) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i16 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_short__unsigned_int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i16 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left = ( { std_less_short_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_1 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_short_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_short_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_short__unsigned_int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_5 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: __destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
(link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__, __base))) .delete() ;
link = (left ).clone() ;
} } fn __copy ( mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = ({ let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__  as ZeroInitialization>::zero_init()); std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__::constructor_1_1(__p.clone(), LvalueRef::bind(field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__, __base))) , value) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_::__copy ( from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_::__copy ( other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} fn __lower_bound_71_short ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i16 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_short_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} fn __upper_bound_72_short ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i16 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ( { std_less_short_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} fn __find_73_short ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i16 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: __lower_bound_71_short ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
return if ( ({ (bound ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_short_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_::__key ( (bound ).clone() , ) } ) ).const_cast() ) , ) } ) ) { this .with(|__s| __s . header_ .clone()) } else { (bound ).clone() } ;
} }
impl Destructible for std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: __destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
} }
impl CopyAssignable for std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: __copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ >, ) -> LvalueRef<std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: clear ( LvalueRef::bind(this.clone()) , ) } ) ;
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
pub struct std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_std_pair_int__long__,
}
impl std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_std_pair_int__long__ >::default() ); ( { std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ :: __reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_7(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ :: __reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ :: __copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_8(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ :: __reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return this .with(|__s| __s . size_ ) ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ :: __destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ :: __reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn lower_bound_53 ( this: LvalueRef<Self> , key: LvalueRef<Const<(Value<i32>, Value<i64>) >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ :: __lower_bound_71_struct_std_pair_int__long_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<(Value<i32>, Value<i64>) >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_pair_int__long___double_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<(Value<i32>, Value<i64>) >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left = ( { std_less_std_pair_int__long__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_1 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_std_pair_int__long__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_std_pair_int__long__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_pair_int__long___double_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_5 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ :: __destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
(link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__, __base))) .delete() ;
link = (left ).clone() ;
} } fn __copy ( mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = ({ let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__  as ZeroInitialization>::zero_init()); std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__::constructor_1_1(__p.clone(), LvalueRef::bind(field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__, __base))) , value) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_::__copy ( from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_::__copy ( other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} fn __lower_bound_71_struct_std_pair_int__long_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<(Value<i32>, Value<i64>) >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_std_pair_int__long__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ :: __destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
} }
impl CopyAssignable for std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ :: clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ :: __copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ :: clear ( LvalueRef::bind(this.clone()) , ) } ) ;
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
pub struct std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_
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
impl std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); ( { std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ :: __reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_7(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ :: __reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ :: __copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_8(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ :: __reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_13 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_16 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return this .with(|__s| __s . size_ ) ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ :: __destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ :: __reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn lower_bound_53 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ :: __lower_bound_71_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__bool_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__bool__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__bool__, __base))) , value) ) , ) } ) ).const_cast() ) ;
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
left = ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_1 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__bool__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__bool_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_5 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ :: __destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
(link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__bool__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__bool__, __base))) .delete() ;
link = (left ).clone() ;
} } fn __copy ( mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = ({ let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__bool__  as ZeroInitialization>::zero_init()); std___cpp2rust_tree_node_std_pair_const_int__bool__::constructor_1_1(__p.clone(), LvalueRef::bind(field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__bool__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__bool__, __base))) , value) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_::__copy ( from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_::__copy ( other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} fn __lower_bound_71_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ :: __destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ :: clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ :: __copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ :: clear ( LvalueRef::bind(this.clone()) , ) } ) ;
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
pub struct std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_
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
impl std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); ( { std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ :: __reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_7(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ :: __reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ :: __copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_8(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ :: __reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return this .with(|__s| __s . size_ ) ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ :: __destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ :: __reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn lower_bound_53 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ :: __lower_bound_71_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__Point_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__Point__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__Point__, __base))) , value) ) , ) } ) ).const_cast() ) ;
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
left = ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_1 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__Point__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__Point_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_5 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ :: __destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
(link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__Point__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__Point__, __base))) .delete() ;
link = (left ).clone() ;
} } fn __copy ( mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = ({ let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__Point__  as ZeroInitialization>::zero_init()); std___cpp2rust_tree_node_std_pair_const_int__Point__::constructor_1_1(__p.clone(), LvalueRef::bind(field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__Point__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__Point__, __base))) , value) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_::__copy ( from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_::__copy ( other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} fn __lower_bound_71_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ :: __destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ :: clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ :: __copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ :: clear ( LvalueRef::bind(this.clone()) , ) } ) ;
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
pub struct std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_int_ptr_,
}
impl std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ptr_ >::default() ); ( { std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ :: __reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_7(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ :: __reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ :: __copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_8(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ :: __reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return this .with(|__s| __s . size_ ) ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ :: __destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ :: __reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn lower_bound_53 ( this: LvalueRef<Self> , key: LvalueRef<Const<Ptr< i32 > >>, ) -> std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ :: __lower_bound_71_int_ptr ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<Ptr< i32 > >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int_ptr__int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_int_ptrconst__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_int_ptrconst__int__, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Ptr< i32 > >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left = ( { std_less_int_ptr_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_1 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_int_ptr_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_int_ptrconst__int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_int_ptr_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int_ptr__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_5 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ :: __destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
(link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_int_ptrconst__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_int_ptrconst__int__, __base))) .delete() ;
link = (left ).clone() ;
} } fn __copy ( mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = ({ let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_int_ptrconst__int__  as ZeroInitialization>::zero_init()); std___cpp2rust_tree_node_std_pair_int_ptrconst__int__::constructor_1_1(__p.clone(), LvalueRef::bind(field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_int_ptrconst__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_int_ptrconst__int__, __base))) , value) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_::__copy ( from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_::__copy ( other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} fn __lower_bound_71_int_ptr ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Ptr< i32 > >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_int_ptr_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ :: __destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
} }
impl CopyAssignable for std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ :: clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ :: __copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ >, ) -> LvalueRef<std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ :: clear ( LvalueRef::bind(this.clone()) , ) } ) ;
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
pub struct std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_long_,
}
impl std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_long_ >::default() ); ( { std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ :: __reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_7(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ :: __reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ :: __copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_8(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ :: __reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ :: __destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ :: __reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn lower_bound_53 ( this: LvalueRef<Self> , key: LvalueRef<Const<i64 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_long__int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_long__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_long__int___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ :: __lower_bound_71_long ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i64 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_long__int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_long__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_long__int__, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i64 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left = ( { std_less_long_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_1 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_long_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_long__int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_long__int___false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_long_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_long__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_5 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_long__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_long__int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ :: __destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
(link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_long__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_long__int__, __base))) .delete() ;
link = (left ).clone() ;
} } fn __copy ( mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = ({ let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_long__int__  as ZeroInitialization>::zero_init()); std___cpp2rust_tree_node_std_pair_const_long__int__::constructor_1_1(__p.clone(), LvalueRef::bind(field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_long__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_long__int__, __base))) , value) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_::__copy ( from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_::__copy ( other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} fn __lower_bound_71_long ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i64 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_long_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ :: __destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
} }
impl CopyAssignable for std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ :: clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ :: __copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ >, ) -> LvalueRef<std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ :: clear ( LvalueRef::bind(this.clone()) , ) } ) ;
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
pub struct std_map_int__int__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_int_,
}
impl std_map_int__int__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_> for std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ {  fn upcast(__p: Ptr< std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ > ) -> Ptr< std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___> for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ > ) -> Ptr< std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___>(offset_of_field!(std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___, __base))) } }
impl std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_::constructor_1(field_ptr!(this, __base)) ;
    }
    pub fn operator_index_3(this: LvalueRef<Self>, key: LvalueRef<Const<i32>>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        let key = key.const_cast();
        return LvalueRef::bind({
            temporary!(__tmp_10: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_9: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (( * ( { std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_9 = Rc::new(RefCell::new(((*((*temporary!(__tmp_10, ( { std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: try_emplace_8 ( LvalueRef::bind(this.clone()) , __tmp_10.as_pointer() , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer()
        });
    }
    pub fn operator_index_4(this: LvalueRef<Self>, key: RvalueRef<i32>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        let key = key.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_12: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_11: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (( * ( { std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_11 = Rc::new(RefCell::new(((*((*temporary!(__tmp_12, ( { std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: try_emplace_9 ( LvalueRef::bind(this.clone()) , __tmp_12.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer()
        });
    }
    pub fn at_5(this: LvalueRef<Self>, key: LvalueRef<Const<i32>>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        let key = key.const_cast();
        let position: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_> =
            Rc::new(RefCell::new(
                ({
                    std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: find_49 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
                }),
            ));
        if {
            temporary!(__tmp_13: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_13 = Rc::new(RefCell::new(
                        ({
                            std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: end_16 ( LvalueRef::bind(field_ptr!(this , __base) ) , )
                        })
                    ))
                );
                operator_eq_8(
                    LvalueRef::bind(position.as_pointer()),
                    LvalueRef::bind(__tmp_13.as_pointer()),
                )
            })
        } {
            std::process::abort();
        }
        return LvalueRef::bind(
            (*({
                std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_arrow(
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
            Const<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_::constructor_7(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_::constructor_8(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn emplace_7_int_int_0(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
            Value<bool>,
        )>,
        key: RvalueRef<i32>,
        value: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        let value = value.as_pointer();
        ({
            std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: __try_emplace_12_int_int ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (value ).clone() ) , )
        });
        return;
    }
    pub fn try_emplace_8_int(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<i32>>,
        args: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        let args = args.as_pointer();
        ({
            std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: __try_emplace_12_const_int_ref_int ( LvalueRef::bind(this.clone()) , __return.clone() , LvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (args ).clone() ) , )
        });
        return;
    }
    pub fn try_emplace_8(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<i32>>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        ({
            std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: __try_emplace_12_const_int_ref ( LvalueRef::bind(this.clone()) , __return.clone() , LvalueRef ::bind ( (key ).clone() ) , )
        });
        return;
    }
    pub fn try_emplace_9(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
            Value<bool>,
        )>,
        key: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        ({
            std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: __try_emplace_12_int ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , )
        });
        return;
    }
    fn __try_emplace_12_const_int_ref(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<i32>>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        let mut parent: Ptr<std___cpp2rust_tree_link> = ({
            std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        });
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
            return;
        }
        __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , { let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init()); std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_2_4(__p.clone(), <std___cpp2rust_mapped >::default() , LvalueRef::bind((key ).clone() )) ;
__p } , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
        return;
    }
    fn __try_emplace_12_int(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
            Value<bool>,
        )>,
        key: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        let mut parent: Ptr<std___cpp2rust_tree_link> = ({
            std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        });
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
            return;
        }
        __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , { let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init()); std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_2_5(__p.clone(), <std___cpp2rust_mapped >::default() , RvalueRef::bind((key ).clone() )) ;
__p } , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
        return;
    }
    fn __try_emplace_12_int_int(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
            Value<bool>,
        )>,
        key: RvalueRef<i32>,
        args: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        let args = args.as_pointer();
        let mut parent: Ptr<std___cpp2rust_tree_link> = ({
            std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        });
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
            return;
        }
        __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , { let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init()); std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_2_6(__p.clone(), <std___cpp2rust_mapped >::default() , RvalueRef::bind((key ).clone() ), RvalueRef::bind((args ).clone() )) ;
__p } , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
        return;
    }
    fn __try_emplace_12_const_int_ref_int(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<i32>>,
        args: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        let args = args.as_pointer();
        let mut parent: Ptr<std___cpp2rust_tree_link> = ({
            std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        });
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
            return;
        }
        __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: __attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , { let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init()); std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_2_7(__p.clone(), <std___cpp2rust_mapped >::default() , LvalueRef::bind((key ).clone() ), RvalueRef::bind((args ).clone() )) ;
__p } , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
        return;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_short__unsigned_int__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_short_,
}
impl std_map_short__unsigned_int__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ , }
impl Upcast<std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_> for std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ {  fn upcast(__p: Ptr< std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ > ) -> Ptr< std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___> for std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ > ) -> Ptr< std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___>(offset_of_field!(std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___, __base))) } }
impl std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_::constructor_1(field_ptr!(this, __base)) ;
} pub fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<i16 >, ) -> LvalueRef<u32 > { let this = this.as_pointer(); let key = key.as_pointer(); return LvalueRef ::bind ( { temporary!(__tmp_15: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_14: Value<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(( * ( { std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_14 = Rc::new(RefCell::new(((*((*temporary!(__tmp_15, ( { std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: try_emplace_9 ( LvalueRef::bind(this.clone()) , __tmp_15.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer() } ) ;
} pub fn at_5 ( this: LvalueRef<Self> , key: LvalueRef<Const<i16 >>, ) -> LvalueRef<u32 > { let this = this.as_pointer(); let key = key.const_cast(); let position : Value<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: find_49 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) )) ;
;
;
if { temporary!(__tmp_16: Value<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_16 = Rc::new(RefCell::new(( { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: end_16 ( LvalueRef::bind(field_ptr!(this , __base) ) , ) } ) ))); operator_eq_9 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_16.as_pointer() ) , ) } ) } { std::process::abort() ;
} return LvalueRef ::bind ( (( * ( { std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ :: operator_arrow ( LvalueRef::bind(position .as_pointer() ) , ) } ) .upgrade().deref() ) ).1 .as_pointer() ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_::constructor_7(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_::constructor_8(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub fn try_emplace_9 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_>, Value<bool>) > , key: RvalueRef<i16 >, ) { let this = this.as_pointer(); let key = key.as_pointer(); ( { std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: __try_emplace_12_short ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ;
return ;
;
} fn __try_emplace_12_short ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_>, Value<bool>) > , key: RvalueRef<i16 >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: __unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: lower_bound_53 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: __attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , { let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__  as ZeroInitialization>::zero_init()); std___cpp2rust_tree_node_std_pair_const_short__unsigned_int__::constructor_2_2(__p.clone(), <std___cpp2rust_mapped >::default() , RvalueRef::bind((key ).clone() )) ;
__p } , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_std_pair_int__long___double__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_std_pair_int__long__,
}
impl std_map_std_pair_int__long___double__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ , }
impl Upcast<std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_> for std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___ {  fn upcast(__p: Ptr< std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___ > ) -> Ptr< std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___> for std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ > ) -> Ptr< std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___>(offset_of_field!(std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___, __base))) } }
impl std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_::constructor_1(field_ptr!(this, __base)) ;
} pub fn operator_index_3 ( this: LvalueRef<Self> , key: LvalueRef<Const<(Value<i32>, Value<i64>) >>, ) -> LvalueRef<f64 > { let this = this.as_pointer(); let key = key.const_cast(); return LvalueRef ::bind ( { temporary!(__tmp_18: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_17: Value<std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(( * ( { std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_17 = Rc::new(RefCell::new(((*((*temporary!(__tmp_18, ( { std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___ :: try_emplace_8 ( LvalueRef::bind(this.clone()) , __tmp_18.as_pointer() , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer() } ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_::constructor_7(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_::constructor_8(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub fn try_emplace_8 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_>, Value<bool>) > , key: LvalueRef<Const<(Value<i32>, Value<i64>) >>, ) { let this = this.as_pointer(); let key = key.const_cast(); ( { std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___ :: __try_emplace_12_const_struct_std_pair_int__long__ref ( LvalueRef::bind(this.clone()) , __return.clone() , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
return ;
;
} fn __try_emplace_12_const_struct_std_pair_int__long__ref ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_>, Value<bool>) > , key: LvalueRef<Const<(Value<i32>, Value<i64>) >>, ) { let this = this.as_pointer(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ :: __unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ :: lower_bound_53 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ :: __attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , { let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__  as ZeroInitialization>::zero_init()); std___cpp2rust_tree_node_std_pair_const_std_pair_int__long___double__::constructor_2_2(__p.clone(), <std___cpp2rust_mapped >::default() , LvalueRef::bind((key ).clone() )) ;
__p } , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_int__bool__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_int_,
}
impl std_map_int__bool__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_> for std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___ {  fn upcast(__p: Ptr< std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___ > ) -> Ptr< std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___> for std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ > ) -> Ptr< std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___>(offset_of_field!(std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___, __base))) } }
impl std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_::constructor_1(field_ptr!(this, __base)) ;
    }
    pub fn operator_index_3(this: LvalueRef<Self>, key: LvalueRef<Const<i32>>) -> LvalueRef<bool> {
        let this = this.as_pointer();
        let key = key.const_cast();
        return LvalueRef::bind({
            temporary!(__tmp_20: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_19: Value<std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (( * ( { std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_19 = Rc::new(RefCell::new(((*((*temporary!(__tmp_20, ( { std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___ :: try_emplace_8 ( LvalueRef::bind(this.clone()) , __tmp_20.as_pointer() , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer()
        });
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_::constructor_7(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_::constructor_8(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn try_emplace_8(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<i32>>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        ({
            std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___ :: __try_emplace_12_const_int_ref ( LvalueRef::bind(this.clone()) , __return.clone() , LvalueRef ::bind ( (key ).clone() ) , )
        });
        return;
    }
    fn __try_emplace_12_const_int_ref(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<i32>>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        let mut parent: Ptr<std___cpp2rust_tree_link> = ({
            std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ :: __unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        });
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
            return;
        }
        __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ :: __attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , { let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__bool__  as ZeroInitialization>::zero_init()); std___cpp2rust_tree_node_std_pair_const_int__bool__::constructor_2_2(__p.clone(), <std___cpp2rust_mapped >::default() , LvalueRef::bind((key ).clone() )) ;
__p } , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
        return;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_int__Point__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_int_,
}
impl std_map_int__Point__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_> for std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___ {  fn upcast(__p: Ptr< std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___ > ) -> Ptr< std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___> for std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ > ) -> Ptr< std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___>(offset_of_field!(std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___, __base))) } }
impl std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_::constructor_1(field_ptr!(this, __base)) ;
    }
    pub fn operator_index_4(this: LvalueRef<Self>, key: RvalueRef<i32>) -> LvalueRef<Point> {
        let this = this.as_pointer();
        let key = key.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_22: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_21: Value<std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (( * ( { std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_21 = Rc::new(RefCell::new(((*((*temporary!(__tmp_22, ( { std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___ :: try_emplace_9 ( LvalueRef::bind(this.clone()) , __tmp_22.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer()
        });
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_::constructor_7(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_::constructor_8(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn emplace_7_int_ref_struct_Point_0(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<i32>,
        value: RvalueRef<Point>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        let value = value.as_pointer();
        ({
            std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___ :: __try_emplace_12_int_ref_struct_Point ( LvalueRef::bind(this.clone()) , __return.clone() , LvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (value ).clone() ) , )
        });
        return;
    }
    pub fn try_emplace_8_int_int(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<i32>>,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        ({
            std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___ :: __try_emplace_12_const_int_ref_int_int ( LvalueRef::bind(this.clone()) , __return.clone() , LvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , RvalueRef ::bind ( (args_2 ).clone() ) , )
        });
        return;
    }
    pub fn try_emplace_9(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_>,
            Value<bool>,
        )>,
        key: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        ({
            std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___ :: __try_emplace_12_int ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , )
        });
        return;
    }
    fn __try_emplace_12_const_int_ref_int_int(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<i32>>,
        args_1: RvalueRef<i32>,
        args_2: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        let mut parent: Ptr<std___cpp2rust_tree_link> = ({
            std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ :: __unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        });
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
            return;
        }
        __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ :: __attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , { let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__Point__  as ZeroInitialization>::zero_init()); std___cpp2rust_tree_node_std_pair_const_int__Point__::constructor_2_2(__p.clone(), <std___cpp2rust_mapped >::default() , LvalueRef::bind((key ).clone() ), RvalueRef::bind((args_1 ).clone() ), RvalueRef::bind((args_2 ).clone() )) ;
__p } , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
        return;
    }
    fn __try_emplace_12_int(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_>,
            Value<bool>,
        )>,
        key: RvalueRef<i32>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        let mut parent: Ptr<std___cpp2rust_tree_link> = ({
            std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ :: __unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        });
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
            return;
        }
        __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ :: __attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , { let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__Point__  as ZeroInitialization>::zero_init()); std___cpp2rust_tree_node_std_pair_const_int__Point__::constructor_2_3(__p.clone(), <std___cpp2rust_mapped >::default() , RvalueRef::bind((key ).clone() )) ;
__p } , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
        return;
    }
    fn __try_emplace_12_int_ref_struct_Point(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<i32>,
        args: RvalueRef<Point>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        let args = args.as_pointer();
        let mut parent: Ptr<std___cpp2rust_tree_link> = ({
            std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ :: __unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        });
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
            return;
        }
        __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ :: __attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , { let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__Point__  as ZeroInitialization>::zero_init()); std___cpp2rust_tree_node_std_pair_const_int__Point__::constructor_2_4(__p.clone(), <std___cpp2rust_mapped >::default() , LvalueRef::bind((key ).clone() ), RvalueRef::bind((args ).clone() )) ;
__p } , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
        return;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_int_ptr__int__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_int_ptr_,
}
impl std_map_int_ptr__int__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ , }
impl Upcast<std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_> for std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ {  fn upcast(__p: Ptr< std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ > ) -> Ptr< std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___> for std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ > ) -> Ptr< std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___>(offset_of_field!(std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___, __base))) } }
impl std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_::constructor_1(field_ptr!(this, __base)) ;
    }
    pub fn operator_index_3(
        this: LvalueRef<Self>,
        key: LvalueRef<Const<Ptr<i32>>>,
    ) -> LvalueRef<i32> {
        let this = this.as_pointer();
        let key = key.const_cast();
        return LvalueRef::bind({
            temporary!(__tmp_24: Value<(Value<std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_23: Value<std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (( * ( { std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_23 = Rc::new(RefCell::new(((*((*temporary!(__tmp_24, ( { std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ :: try_emplace_8 ( LvalueRef::bind(this.clone()) , __tmp_24.as_pointer() , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer()
        });
    }
    pub fn operator_index_4(this: LvalueRef<Self>, key: RvalueRef<Ptr<i32>>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        let key = key.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_26: Value<(Value<std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_25: Value<std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (( * ( { std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_25 = Rc::new(RefCell::new(((*((*temporary!(__tmp_26, ( { std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ :: try_emplace_9 ( LvalueRef::bind(this.clone()) , __tmp_26.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer()
        });
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ >>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_::constructor_7(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_::constructor_8(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn try_emplace_8(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<Ptr<i32>>>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        ({
            std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ :: __try_emplace_12_int_ptrconst_ref ( LvalueRef::bind(this.clone()) , __return.clone() , LvalueRef ::bind ( (key ).clone() ) , )
        });
        return;
    }
    pub fn try_emplace_9(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_>,
            Value<bool>,
        )>,
        key: RvalueRef<Ptr<i32>>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        ({
            std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ :: __try_emplace_12_int_ptr ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , )
        });
        return;
    }
    fn __try_emplace_12_int_ptrconst_ref(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<Ptr<i32>>>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        let mut parent: Ptr<std___cpp2rust_tree_link> = ({
            std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ :: __unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        });
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ :: lower_bound_53 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
            return;
        }
        __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ :: __attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , { let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_int_ptrconst__int__  as ZeroInitialization>::zero_init()); std___cpp2rust_tree_node_std_pair_int_ptrconst__int__::constructor_2_2(__p.clone(), <std___cpp2rust_mapped >::default() , LvalueRef::bind((key ).clone() )) ;
__p } , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
        return;
    }
    fn __try_emplace_12_int_ptr(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_>,
            Value<bool>,
        )>,
        key: RvalueRef<Ptr<i32>>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        let mut parent: Ptr<std___cpp2rust_tree_link> = ({
            std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ :: __unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        });
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ :: lower_bound_53 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
            return;
        }
        __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ :: __attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , { let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_int_ptrconst__int__  as ZeroInitialization>::zero_init()); std___cpp2rust_tree_node_std_pair_int_ptrconst__int__::constructor_2_3(__p.clone(), <std___cpp2rust_mapped >::default() , RvalueRef::bind((key ).clone() )) ;
__p } , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
        return;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_long__int__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_long_,
}
impl std_map_long__int__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ , }
impl Upcast<std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_> for std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ {  fn upcast(__p: Ptr< std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ > ) -> Ptr< std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___> for std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ > ) -> Ptr< std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___>(offset_of_field!(std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___, __base))) } }
impl std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_::constructor_1(field_ptr!(this, __base)) ;
    }
    pub fn operator_index_4(this: LvalueRef<Self>, key: RvalueRef<i64>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        let key = key.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_28: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_long__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_27: Value<std___cpp2rust_tree_iterator_std_pair_const_long__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (( * ( { std___cpp2rust_tree_iterator_std_pair_const_long__int___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_27 = Rc::new(RefCell::new(((*((*temporary!(__tmp_28, ( { std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ :: try_emplace_9 ( LvalueRef::bind(this.clone()) , __tmp_28.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer()
        });
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_::constructor_7(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_::constructor_8(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn try_emplace_9(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_long__int___false_>,
            Value<bool>,
        )>,
        key: RvalueRef<i64>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        ({
            std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ :: __try_emplace_12_long ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , )
        });
        return;
    }
    fn __try_emplace_12_long(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_long__int___false_>,
            Value<bool>,
        )>,
        key: RvalueRef<i64>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        let mut parent: Ptr<std___cpp2rust_tree_link> = ({
            std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ :: __unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        });
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ :: lower_bound_53 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
            return;
        }
        __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_long__std_pair_const_long__int___std___cpp2rust_key_of_map_long__int___std_less_long___true_ :: __attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , { let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_long__int__  as ZeroInitialization>::zero_init()); std___cpp2rust_tree_node_std_pair_const_long__int__::constructor_2_2(__p.clone(), <std___cpp2rust_mapped >::default() , RvalueRef::bind((key ).clone() )) ;
__p } , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
        return;
    }
}
pub fn foo_16(mut x: u32) {
    x = (x).wrapping_add(1_u32);
}
pub fn bar_17(x: LvalueRef<u32>) {
    let x = x.as_pointer();
    x.write((x.read()).wrapping_add(1_u32));
}
pub fn inc_18(x: LvalueRef<i32>) {
    let x = x.as_pointer();
    x.with_mut(|__v| __v.postfix_inc());
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Point {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
impl Point {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut x: i32, mut y: i32) {
        field!(this, x).write(x);
        field!(this, y).write(y);
    }
}
impl Default for Point {
    fn default() -> Self {
        { Point { x: 0, y: 0 } }
    }
}
pub fn map_scalar_keys_19() {
    object!(
        m,
        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_1()
    );
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < 5) {
            'for_body: {
                let __rhs = ((*i.borrow()) * (*i.borrow()));
                (( { std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(m .as_pointer() ) , LvalueRef ::bind ( i .as_pointer() ) , ) } ) ).as_pointer() .write( __rhs ) ;
            }
            (*i.borrow_mut()).prefix_inc();
        }
    }
    let key: Value<i32> = Rc::new(RefCell::new(3));
    {
        temporary!(__tmp_29: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!((( ( ((( { std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(m .as_pointer() ) , LvalueRef ::bind ( key .as_pointer() ) , ) } ) ).as_pointer().read()) == 9 ) ) && ( ( ((( { std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: at_5 ( LvalueRef::bind(m .as_pointer() ) , LvalueRef ::bind ( key .as_pointer() ) , ) } ) ).as_pointer().read()) == 9 ) ) && ( ( (*(( * ( { std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_29 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: find_49 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , LvalueRef ::bind ( key .as_pointer() ) , ) } ) )))) , ) } ) .upgrade().deref() ) ).1.borrow()) == 9 ) ) ))
    };
    {
        temporary!(__tmp_30: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_31: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((({
                std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: erase_43 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , LvalueRef ::bind ( key .as_pointer() ) , )
            }) == 1_usize)
                && ({
                    temporary!(
                        __tmp_30 = Rc::new(RefCell::new(
                            ({
                                std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: find_49 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , LvalueRef ::bind ( key .as_pointer() ) , )
                            })
                        ))
                    );
                    temporary!(
                        __tmp_31 = Rc::new(RefCell::new(
                            ({
                                std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: end_16 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , )
                            })
                        ))
                    );
                    operator_eq_8(
                        LvalueRef::bind(__tmp_30.as_pointer()),
                        LvalueRef::bind(__tmp_31.as_pointer()),
                    )
                }))
        )
    };
    {
        temporary!(__tmp_32: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (( { std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(m .as_pointer() ) , LvalueRef ::bind ( (( { temporary!(__tmp_32 = Rc::new(RefCell::new(2 ))); std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_32.as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) ).as_pointer() .write( 77 )
    };
    ({
        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::operator_index_3(
            LvalueRef::bind(m.as_pointer()),
            LvalueRef::bind(key.as_pointer()),
        )
    })
    .as_pointer()
    .with_mut(|__v| __v.postfix_inc());
    {
        temporary!(__tmp_33: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_34: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!((( ( ((( { temporary!(__tmp_33 = Rc::new(RefCell::new(4 ))); std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_33.as_pointer() ) , ) } ) ).as_pointer().read()) == 77 ) ) && ( ( ((( { temporary!(__tmp_34 = Rc::new(RefCell::new(3 ))); std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: at_5 ( LvalueRef::bind(m .as_pointer() ) , LvalueRef ::bind ( __tmp_34.as_pointer() ) , ) } ) ).as_pointer().read()) == 1 ) ) ))
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(m, std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___::constructor_1());
    {
        temporary!(__tmp_35: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (( { temporary!(__tmp_35 = Rc::new(RefCell::new(0_i16 ))); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_35.as_pointer() ) , ) } ) ).as_pointer() .write( 1_u32 )
    };
    {
        temporary!(__tmp_36: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (( { temporary!(__tmp_36 = Rc::new(RefCell::new(1_i16 ))); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_36.as_pointer() ) , ) } ) ).as_pointer() .write( 2_u32 )
    };
    {
        temporary!(__tmp_37: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (( { temporary!(__tmp_37 = Rc::new(RefCell::new(2_i16 ))); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_37.as_pointer() ) , ) } ) ).as_pointer() .write( 3_u32 )
    };
    assert!(
        (({
            std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: size ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , )
        }) == 3_usize)
    );
    {
        temporary!(__tmp_38: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!((( ((( { temporary!(__tmp_38 = Rc::new(RefCell::new(0_i16 ))); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_38.as_pointer() ) , ) } ) ).as_pointer().read()) == 1_u32 ) ))
    };
    {
        temporary!(__tmp_39: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!((( ((( { temporary!(__tmp_39 = Rc::new(RefCell::new(1_i16 ))); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_39.as_pointer() ) , ) } ) ).as_pointer().read()) == 2_u32 ) ))
    };
    {
        temporary!(__tmp_40: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!((( ((( { temporary!(__tmp_40 = Rc::new(RefCell::new(2_i16 ))); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_40.as_pointer() ) , ) } ) ).as_pointer().read()) == 3_u32 ) ))
    };
    let mut x: i32 = 4;
    {
        temporary!(__tmp_41: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (( { temporary!(__tmp_41 = Rc::new(RefCell::new(1_i16 ))); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_41.as_pointer() ) , ) } ) ).as_pointer() .write( ( x as u32 ) )
    };
    assert!(
        (({
            std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: size ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , )
        }) == 3_usize)
    );
    {
        temporary!(__tmp_42: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!((( ((( { temporary!(__tmp_42 = Rc::new(RefCell::new(0_i16 ))); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_42.as_pointer() ) , ) } ) ).as_pointer().read()) == 1_u32 ) ))
    };
    {
        temporary!(__tmp_43: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!((( ((( { temporary!(__tmp_43 = Rc::new(RefCell::new(1_i16 ))); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_43.as_pointer() ) , ) } ) ).as_pointer().read()) == 4_u32 ) ))
    };
    {
        temporary!(__tmp_44: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!((( ((( { temporary!(__tmp_44 = Rc::new(RefCell::new(2_i16 ))); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_44.as_pointer() ) , ) } ) ).as_pointer().read()) == 3_u32 ) ))
    };
    {
        temporary!(__tmp_45: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            foo_16 ( ((( { temporary!(__tmp_45 = Rc::new(RefCell::new(0_i16 ))); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_45.as_pointer() ) , ) } ) ).as_pointer().read()) , )
        })
    };
    {
        temporary!(__tmp_46: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!((( ((( { temporary!(__tmp_46 = Rc::new(RefCell::new(0_i16 ))); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_46.as_pointer() ) , ) } ) ).as_pointer().read()) == 1_u32 ) ))
    };
    {
        temporary!(__tmp_47: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            bar_17 ( LvalueRef ::bind ( (( { temporary!(__tmp_47 = Rc::new(RefCell::new(2_i16 ))); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_47.as_pointer() ) , ) } ) ).as_pointer() ) , )
        })
    };
    {
        temporary!(__tmp_48: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!((( ((( { temporary!(__tmp_48 = Rc::new(RefCell::new(2_i16 ))); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_48.as_pointer() ) , ) } ) ).as_pointer().read()) == 4_u32 ) ))
    };
    {
        temporary!(__tmp_49: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_50: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_51: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __rhs = ( ((( { temporary!(__tmp_49 = Rc::new(RefCell::new(0_i16 ))); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_49.as_pointer() ) , ) } ) ).as_pointer().read()) ) . wrapping_add ( ((( { temporary!(__tmp_50 = Rc::new(RefCell::new(2_i16 ))); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_50.as_pointer() ) , ) } ) ).as_pointer().read()) ) ;
        (( { temporary!(__tmp_51 = Rc::new(RefCell::new(0_i16 ))); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_51.as_pointer() ) , ) } ) ).as_pointer() .write( __rhs )
    };
    {
        temporary!(__tmp_52: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!((( ((( { temporary!(__tmp_52 = Rc::new(RefCell::new(0_i16 ))); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_52.as_pointer() ) , ) } ) ).as_pointer().read()) == 5_u32 ) ))
    };
    let end: Value<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_> =
        Rc::new(RefCell::new(
            ({
                std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: end_16 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , )
            }),
        ));
    let it: Value<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_> =
        Rc::new(RefCell::new({
            temporary!(__tmp_53: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_53 = Rc::new(RefCell::new(1_i16)));
                std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: find_49 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_53.as_pointer() ) , )
            })
        }));
    object!(
        const_it,
        (std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_),
        |const_it| {
            temporary!(__tmp_55: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_54: Value<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_::constructor_3_1(
                const_it.clone(),
                LvalueRef::bind(temporary!(
                    __tmp_54 = Rc::new(RefCell::new(
                        ({
                            temporary!(__tmp_55 = Rc::new(RefCell::new(10_i16)));
                            std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: find_49 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_55.as_pointer() ) , )
                        })
                    ))
                )),
            )
        }
    );
    let mut x1: u32 = if ({
        operator_eq_9(
            LvalueRef::bind(it.as_pointer()),
            LvalueRef::bind(end.as_pointer()),
        )
    }) {
        0_u32
    } else {
        (*(( * ( { std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ :: operator_arrow ( LvalueRef::bind(it .as_pointer() ) , ) } ) .upgrade().deref() ) ).1.borrow())
    };
    assert!((x1 == 4_u32));
    let mut x2: u32 = if ({
        operator_eq_10(
            LvalueRef::bind(const_it.as_pointer()),
            LvalueRef::bind(end.as_pointer()),
        )
    }) {
        0_u32
    } else {
        (*(*({
            std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_::operator_arrow(
                LvalueRef::bind(const_it.as_pointer()),
            )
        })
        .upgrade()
        .deref())
        .1
        .borrow())
    };
    assert!((x2 == 0_u32));
    let mut x3: u32 = if {
        temporary!(__tmp_56: Value<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_56 = Rc::new(RefCell::new(
                    ({
                        std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: end_16 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , )
                    })
                ))
            );
            operator_eq_9(
                LvalueRef::bind(it.as_pointer()),
                LvalueRef::bind(__tmp_56.as_pointer()),
            )
        })
    } {
        0_u32
    } else {
        (*(( * ( { std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ :: operator_arrow ( LvalueRef::bind(it .as_pointer() ) , ) } ) .upgrade().deref() ) ).1.borrow())
    };
    assert!((x3 == 4_u32));
    let mut x4: u32 = if {
        temporary!(__tmp_57: Value<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_57 = Rc::new(RefCell::new(
                    ({
                        std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: end_16 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , )
                    })
                ))
            );
            operator_eq_10(
                LvalueRef::bind(const_it.as_pointer()),
                LvalueRef::bind(__tmp_57.as_pointer()),
            )
        })
    } {
        0_u32
    } else {
        (*(*({
            std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_::operator_arrow(
                LvalueRef::bind(const_it.as_pointer()),
            )
        })
        .upgrade()
        .deref())
        .1
        .borrow())
    };
    assert!((x4 == 0_u32));
    {
        temporary!(__tmp_58: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (( { temporary!(__tmp_58 = Rc::new(RefCell::new(4_i16 ))); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_58.as_pointer() ) , ) } ) ).as_pointer() .write( 5_u32 )
    };
    let it4: Value<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_> =
        Rc::new(RefCell::new({
            temporary!(__tmp_59: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_59 = Rc::new(RefCell::new(4_i16)));
                std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: find_49 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_59.as_pointer() ) , )
            })
        }));
    let mut p: Ptr<u32> = ((*({
        std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_::operator_arrow(
            LvalueRef::bind(it4.as_pointer()),
        )
    })
    .upgrade()
    .deref())
    .1
    .as_pointer());
    let mut x5: u32 = (p.read());
    {
        temporary!(__tmp_60: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!((( ((( { temporary!(__tmp_60 = Rc::new(RefCell::new(4_i16 ))); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_60.as_pointer() ) , ) } ) ).as_pointer().read()) == 5_u32 ) ))
    };
    assert!(
        ({
            ( (*(( * ( { std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ :: operator_arrow ( LvalueRef::bind(it4 .as_pointer() ) , ) } ) .upgrade().deref() ) ).1.borrow()) == 5_u32 )
        })
    );
    assert!(((p.read()) == 5_u32));
    assert!((x5 == 5_u32));
    p.with_mut(|__v| {
        __v.prefix_inc();
    });
    {
        temporary!(__tmp_61: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!((( ((( { temporary!(__tmp_61 = Rc::new(RefCell::new(4_i16 ))); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_61.as_pointer() ) , ) } ) ).as_pointer().read()) == 6_u32 ) ))
    };
    assert!(
        ({
            ( (*(( * ( { std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ :: operator_arrow ( LvalueRef::bind(it4 .as_pointer() ) , ) } ) .upgrade().deref() ) ).1.borrow()) == 6_u32 )
        })
    );
    assert!(((p.read()) == 6_u32));
    assert!((x5 == 5_u32));
    object!(
        const_it4,
        (std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_),
        |const_it4| {
            temporary!(__tmp_63: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_62: Value<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_::constructor_3_1(
                const_it4.clone(),
                LvalueRef::bind(temporary!(
                    __tmp_62 = Rc::new(RefCell::new(
                        ({
                            temporary!(__tmp_63 = Rc::new(RefCell::new(4_i16)));
                            std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: find_49 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_63.as_pointer() ) , )
                        })
                    ))
                )),
            )
        }
    );
    assert!(
        ({
            ( (*(( (*(( { std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_ :: operator_deref ( LvalueRef::bind(const_it4 .as_pointer() ) , ) } ) ).const_cast().upgrade().deref()) ) ).1.borrow()) == 6_u32 )
        })
    );
    let r : Ptr< std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ > = m .as_pointer() ;
    assert!(
        (({
            std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: size ( LvalueRef::bind(field_ptr!(r , __base) ) , )
        }) == 4_usize)
    );
    {
        temporary!(__tmp_65: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_64: Value<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_66: Value<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(
                    __tmp_64 = Rc::new(RefCell::new(
                        ({
                            temporary!(__tmp_65 = Rc::new(RefCell::new(4_i16)));
                            std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: find_49 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_65.as_pointer() ) , )
                        })
                    ))
                );
                temporary!(
                    __tmp_66 = Rc::new(RefCell::new(
                        ({
                            std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: end_16 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , )
                        })
                    ))
                );
                operator_ne_12(
                    LvalueRef::bind(__tmp_64.as_pointer()),
                    LvalueRef::bind(__tmp_66.as_pointer()),
                )
            })
        )
    };
    ({
        std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: erase_41 ( LvalueRef::bind(field_ptr!(r , __base) ) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(it4 .as_pointer() )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , )
    });
    assert!(
        (({
            std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: size ( LvalueRef::bind(field_ptr!(r , __base) ) , )
        }) == 3_usize)
    );
    {
        temporary!(__tmp_68: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_67: Value<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_69: Value<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(
                    __tmp_67 = Rc::new(RefCell::new(
                        ({
                            temporary!(__tmp_68 = Rc::new(RefCell::new(4_i16)));
                            std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: find_49 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_68.as_pointer() ) , )
                        })
                    ))
                );
                temporary!(
                    __tmp_69 = Rc::new(RefCell::new(
                        ({
                            std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: end_16 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , )
                        })
                    ))
                );
                operator_eq_9(
                    LvalueRef::bind(__tmp_67.as_pointer()),
                    LvalueRef::bind(__tmp_69.as_pointer()),
                )
            })
        )
    };
    {
        temporary!(__tmp_70: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (( { temporary!(__tmp_70 = Rc::new(RefCell::new(7_i16 ))); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_70.as_pointer() ) , ) } ) ).as_pointer() .write( 7_u32 )
    };
    {
        temporary!(__tmp_71: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (( { temporary!(__tmp_71 = Rc::new(RefCell::new(8_i16 ))); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_71.as_pointer() ) , ) } ) ).as_pointer() .write( 8_u32 )
    };
    {
        temporary!(__tmp_72: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (( { temporary!(__tmp_72 = Rc::new(RefCell::new(9_i16 ))); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_72.as_pointer() ) , ) } ) ).as_pointer() .write( 9_u32 )
    };
    assert!(
        (({
            std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: size ( LvalueRef::bind(field_ptr!(r , __base) ) , )
        }) == 6_usize)
    );
    {
        temporary!(__tmp_73: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(__tmp_73 = Rc::new(RefCell::new(10_i16)));
                std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: erase_43 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_73.as_pointer() ) , )
            }) == 0_usize)
        )
    };
    let mut key9: i32 = 9;
    {
        temporary!(__tmp_74: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(__tmp_74 = Rc::new(RefCell::new((key9 as i16))));
                std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: erase_43 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_74.as_pointer() ) , )
            }) == 1_usize)
        )
    };
    assert!(
        (({
            std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: size ( LvalueRef::bind(field_ptr!(r , __base) ) , )
        }) == 5_usize)
    );
    object!(
        cit,
        (std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_),
        |cit| {
            temporary!(__tmp_76: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_75: Value<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_::constructor_3_1(
                cit.clone(),
                LvalueRef::bind(temporary!(
                    __tmp_75 = Rc::new(RefCell::new(
                        ({
                            temporary!(__tmp_76 = Rc::new(RefCell::new(7_i16)));
                            std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: find_49 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_76.as_pointer() ) , )
                        })
                    ))
                )),
            )
        }
    );
    let next: Value<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_> =
        Rc::new(RefCell::new(
            ({
                std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: erase_41 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , { ((*cit.borrow()) ).clone()  } , )
            }),
        ));
    {
        temporary!(__tmp_78: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_77: Value<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(
                    __tmp_77 = Rc::new(RefCell::new(
                        ({
                            temporary!(__tmp_78 = Rc::new(RefCell::new(8_i16)));
                            std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: find_49 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_78.as_pointer() ) , )
                        })
                    ))
                );
                operator_eq_9(
                    LvalueRef::bind(next.as_pointer()),
                    LvalueRef::bind(__tmp_77.as_pointer()),
                )
            })
        )
    };
    MoveAssignable::move_assign((next .as_pointer() ).bind_lvalue(), ((Rc::new(RefCell::new(( { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: erase_41 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(next .as_pointer() )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ) } ) ))).as_pointer()).bind_rvalue()).as_pointer() ;
    {
        temporary!(__tmp_79: Value<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(
                    __tmp_79 = Rc::new(RefCell::new(
                        ({
                            std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: end_16 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , )
                        })
                    ))
                );
                operator_eq_9(
                    LvalueRef::bind(next.as_pointer()),
                    LvalueRef::bind(__tmp_79.as_pointer()),
                )
            })
        )
    };
    assert!(
        (({
            std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: size ( LvalueRef::bind(field_ptr!(r , __base) ) , )
        }) == 3_usize)
    );
    {
        temporary!(__tmp_81: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_80: Value<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_82: Value<std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(
                    __tmp_80 = Rc::new(RefCell::new(
                        ({
                            temporary!(__tmp_81 = Rc::new(RefCell::new(8_i16)));
                            std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: find_49 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_81.as_pointer() ) , )
                        })
                    ))
                );
                temporary!(
                    __tmp_82 = Rc::new(RefCell::new(
                        ({
                            std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: end_16 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , )
                        })
                    ))
                );
                operator_eq_9(
                    LvalueRef::bind(__tmp_80.as_pointer()),
                    LvalueRef::bind(__tmp_82.as_pointer()),
                )
            })
        )
    };
    object!(other_map, std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___::constructor_1());
    assert!(
        (({
            std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ :: size ( LvalueRef::bind(field_ptr!(other_map .as_pointer() , __base) ) , )
        }) == 0_usize)
    );
    let key0: Value<(Value<i32>, Value<i64>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((1))),
        Rc::new(RefCell::new((1 as i64))),
    )));
    let mut value: f64 = 2_f64;
    (( { std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___ :: operator_index_3 ( LvalueRef::bind(other_map .as_pointer() ) , LvalueRef ::bind ( key0 .as_pointer() ) , ) } ) ).as_pointer() .write( value ) ;
    value = ((( { std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___ :: operator_index_3 ( LvalueRef::bind(other_map .as_pointer() ) , LvalueRef ::bind ( key0 .as_pointer() ) , ) } ) ).as_pointer().read()) ;
    assert!(
        (({
            std___cpp2rust_tree_std_pair_int__long___std_pair_const_std_pair_int__long___double___std___cpp2rust_key_of_map_std_pair_int__long___double___std_less_std_pair_int__long____true_ :: size ( LvalueRef::bind(field_ptr!(other_map .as_pointer() , __base) ) , )
        }) == 1_usize)
    );
    assert!((( ((( { std_map_std_pair_int__long___double__std_less_std_pair_int__long____std_allocator_std_pair_const_std_pair_int__long___double___ :: operator_index_3 ( LvalueRef::bind(other_map .as_pointer() ) , LvalueRef ::bind ( key0 .as_pointer() ) , ) } ) ).as_pointer().read()) == value ) ));
    assert!(
        (({
            std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: size ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , )
        }) == 3_usize)
    );
    let mut k: i32 = 0;
    {
        temporary!(__tmp_83: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!((( ((( { temporary!(__tmp_83 = Rc::new(RefCell::new(( k as i16 ) ))); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: at_5 ( LvalueRef::bind(m .as_pointer() ) , LvalueRef ::bind ( __tmp_83.as_pointer() ) , ) } ) ).as_pointer().read()) == 5_u32 ) ))
    };
    k.prefix_inc();
    {
        temporary!(__tmp_84: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!((( ((( { temporary!(__tmp_84 = Rc::new(RefCell::new(( k as i16 ) ))); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: at_5 ( LvalueRef::bind(m .as_pointer() ) , LvalueRef ::bind ( __tmp_84.as_pointer() ) , ) } ) ).as_pointer().read()) == 4_u32 ) ))
    };
    k.prefix_inc();
    {
        temporary!(__tmp_85: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!((( ((( { temporary!(__tmp_85 = Rc::new(RefCell::new(( k as i16 ) ))); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: at_5 ( LvalueRef::bind(m .as_pointer() ) , LvalueRef ::bind ( __tmp_85.as_pointer() ) , ) } ) ).as_pointer().read()) == 4_u32 ) ))
    };
    object!(
        m2,
        std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___::constructor_1(
        )
    );
    assert!(
        (({
            std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ :: size ( LvalueRef::bind(field_ptr!(m2 .as_pointer() , __base) ) , )
        }) == 0_usize)
    );
    object!(mut indexes, (CxxVector<i32>), |indexes| {
        CxxVector::construct((indexes), ())
    });
    {
        let mut i: u32 = 60_u32;
        'loop_: while (i > 30_u32) {
            'for_body: {
                CxxVector::push_back((&mut indexes), (i as i32));
            }
            i.prefix_dec();
        }
    }
    {
        let mut i: u32 = 100_u32;
        'loop_: while (i > 60_u32) {
            'for_body: {
                CxxVector::push_back((&mut indexes), (i as i32));
            }
            i.prefix_dec();
        }
    }
    {
        let mut i: u32 = 30_u32;
        'loop_: while (i > 0_u32) {
            'for_body: {
                CxxVector::push_back((&mut indexes), (i as i32));
            }
            i.prefix_dec();
        }
    }
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < (indexes).size()) {
            'for_body: {
                (( { std_map_int__bool__std_less_int___std_allocator_std_pair_const_int__bool___ :: operator_index_3 ( LvalueRef::bind(m2 .as_pointer() ) , LvalueRef ::bind ( (indexes ).element((( i as usize ) )) ) , ) } ) ).as_pointer() .write( ( ( i ) . wrapping_rem ( 2_u32 ) != 0 ) ) ;
            }
            i.prefix_inc();
        }
    }
    assert!(
        (({
            std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ :: size ( LvalueRef::bind(field_ptr!(m2 .as_pointer() , __base) ) , )
        }) == (indexes).size())
    );
    let mut last: i32 = -1_i32;
    {
        let __begin1: Value<std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_> =
            Rc::new(RefCell::new(
                ({
                    std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ :: begin_13 ( LvalueRef::bind(field_ptr!(m2 .as_pointer() , __base) ) , )
                }),
            ));
        let __end1: Value<std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_> = Rc::new(
            RefCell::new(
                ({
                    std___cpp2rust_tree_int__std_pair_const_int__bool___std___cpp2rust_key_of_map_int__bool___std_less_int___true_ :: end_16 ( LvalueRef::bind(field_ptr!(m2 .as_pointer() , __base) ) , )
                }),
            ),
        );
        'loop_: while ({
            operator_ne_13(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let pair: Ptr<(Value<i32>, Value<bool>)> = ({
                    std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_::operator_deref(
                        LvalueRef::bind(__begin1.as_pointer()),
                    )
                })
                .as_pointer();
                assert!(({ ({ (*(*pair.upgrade().deref()).0.borrow()) } > { last }) }));
                assert!(
                    ({
                        ({ ((*(*pair.upgrade().deref()).1.borrow()) as i32) } == {
                            ((*(*pair.upgrade().deref()).0.borrow()) % 2)
                        })
                    })
                );
                last = (*(*pair.upgrade().deref()).0.borrow());
            }
            std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_::operator_inc_6(
                LvalueRef::bind(__begin1.as_pointer()),
            );
        }
    }
    object!(
        m3,
        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_1()
    );
    object!(
        inserted,
        (
            (
                Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
                Value<bool>
            )
        ),
        |inserted| {
            temporary!(__tmp_86: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_87: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_86 = Rc::new(RefCell::new(1)));
                temporary!(__tmp_87 = Rc::new(RefCell::new(2)));
                std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: emplace_7_int_int_0 ( LvalueRef::bind(m3 .as_pointer() ) , inserted.clone() , RvalueRef ::bind ( __tmp_86.as_pointer() ) , RvalueRef ::bind ( __tmp_87.as_pointer() ) , )
            })
        }
    );
    assert!(({ ((*(*inserted.borrow()).1.borrow()) as bool) }));
    assert!(
        ({
            ((*(*({
                std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_arrow(
                    LvalueRef::bind({ (*inserted.borrow()).0.as_pointer() }),
                )
            })
            .upgrade()
            .deref())
            .1
            .borrow())
                == 2)
        })
    );
    object!(
        not_inserted,
        (
            (
                Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
                Value<bool>
            )
        ),
        |not_inserted| {
            temporary!(__tmp_88: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_89: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_88 = Rc::new(RefCell::new(1)));
                temporary!(__tmp_89 = Rc::new(RefCell::new(3)));
                std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: emplace_7_int_int_0 ( LvalueRef::bind(m3 .as_pointer() ) , not_inserted.clone() , RvalueRef ::bind ( __tmp_88.as_pointer() ) , RvalueRef ::bind ( __tmp_89.as_pointer() ) , )
            })
        }
    );
    assert!(({ !(*(*not_inserted.borrow()).1.borrow()) }));
    assert!(
        ({
            ((*(*({
                std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_arrow(
                    LvalueRef::bind({ (*not_inserted.borrow()).0.as_pointer() }),
                )
            })
            .upgrade()
            .deref())
            .1
            .borrow())
                == 2)
        })
    );
    {
        temporary!(__tmp_90: Value<(Value<i32>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(
                    __tmp_90 = Rc::new(RefCell::new((
                        Rc::new(RefCell::new((4))),
                        Rc::new(RefCell::new((5)))
                    )))
                );
                std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: emplace_39_struct_std_pair_int__int_ ( LvalueRef::bind(field_ptr!(m3 .as_pointer() , __base) ) , __v.as_pointer() , RvalueRef ::bind ( __tmp_90.as_pointer() ) , )
            });
        }
    };
    assert!(
        (({
            std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: size ( LvalueRef::bind(field_ptr!(m3 .as_pointer() , __base) ) , )
        }) == 2_usize)
    );
    {
        temporary!(__tmp_91: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!((( ((( { temporary!(__tmp_91 = Rc::new(RefCell::new(1 ))); std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_4 ( LvalueRef::bind(m3 .as_pointer() ) , RvalueRef ::bind ( __tmp_91.as_pointer() ) , ) } ) ).as_pointer().read()) == 2 ) ))
    };
    {
        temporary!(__tmp_92: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!((( ((( { temporary!(__tmp_92 = Rc::new(RefCell::new(4 ))); std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_4 ( LvalueRef::bind(m3 .as_pointer() ) , RvalueRef ::bind ( __tmp_92.as_pointer() ) , ) } ) ).as_pointer().read()) == 5 ) ))
    };
    let hinted: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_> = Rc::new(
        RefCell::new({
            temporary!(__tmp_93: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_94: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_95: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_93 = Rc::new(RefCell::new(6)));
                temporary!(__tmp_94 = Rc::new(RefCell::new(7)));
                std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: emplace_hint_40_int_int ( LvalueRef::bind(field_ptr!(m3 .as_pointer() , __base) ) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_95 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: end_16 ( LvalueRef::bind(field_ptr!(m3 .as_pointer() , __base) ) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , RvalueRef ::bind ( __tmp_93.as_pointer() ) , RvalueRef ::bind ( __tmp_94.as_pointer() ) , )
            })
        }),
    );
    assert!(
        ({
            ((*(*({
                std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_arrow(
                    LvalueRef::bind(hinted.as_pointer()),
                )
            })
            .upgrade()
            .deref())
            .1
            .borrow())
                == 7)
        })
    );
    let key1: Value<i32> = Rc::new(RefCell::new(1));
    object!(
        tried,
        (
            (
                Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
                Value<bool>
            )
        ),
        |tried| {
            temporary!(__tmp_96: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_96 = Rc::new(RefCell::new(9)));
                std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: try_emplace_8_int ( LvalueRef::bind(m3 .as_pointer() ) , tried.clone() , LvalueRef ::bind ( key1 .as_pointer() ) , RvalueRef ::bind ( __tmp_96.as_pointer() ) , )
            })
        }
    );
    assert!(({ !(*(*tried.borrow()).1.borrow()) }));
    assert!(
        ({
            ((*(*({
                std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_arrow(
                    LvalueRef::bind({ (*tried.borrow()).0.as_pointer() }),
                )
            })
            .upgrade()
            .deref())
            .1
            .borrow())
                == 2)
        })
    );
    let key8: Value<i32> = Rc::new(RefCell::new(8));
    object!(
        tried_new,
        (
            (
                Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>,
                Value<bool>
            )
        ),
        |tried_new| {
            temporary!(__tmp_97: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_97 = Rc::new(RefCell::new(9)));
                std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: try_emplace_8_int ( LvalueRef::bind(m3 .as_pointer() ) , tried_new.clone() , LvalueRef ::bind ( key8 .as_pointer() ) , RvalueRef ::bind ( __tmp_97.as_pointer() ) , )
            })
        }
    );
    assert!(({ ((*(*tried_new.borrow()).1.borrow()) as bool) }));
    {
        temporary!(__tmp_98: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!((( ((( { temporary!(__tmp_98 = Rc::new(RefCell::new(8 ))); std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ :: operator_index_4 ( LvalueRef::bind(m3 .as_pointer() ) , RvalueRef ::bind ( __tmp_98.as_pointer() ) , ) } ) ).as_pointer().read()) == 9 ) ))
    };
    assert!(
        (({
            std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: size ( LvalueRef::bind(field_ptr!(m3 .as_pointer() , __base) ) , )
        }) == 4_usize)
    );
    object!(points, std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___::constructor_1());
    object!(
        point_new,
        (
            (
                Value<std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_>,
                Value<bool>
            )
        ),
        |point_new| {
            temporary!(__tmp_99: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_100: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_99 = Rc::new(RefCell::new(3)));
                temporary!(__tmp_100 = Rc::new(RefCell::new(4)));
                std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___ :: try_emplace_8_int_int ( LvalueRef::bind(points .as_pointer() ) , point_new.clone() , LvalueRef ::bind ( key1 .as_pointer() ) , RvalueRef ::bind ( __tmp_99.as_pointer() ) , RvalueRef ::bind ( __tmp_100.as_pointer() ) , )
            })
        }
    );
    assert!(({ ((*(*point_new.borrow()).1.borrow()) as bool) }));
    {
        temporary!(__tmp_101: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!((( (( { temporary!(__tmp_101 = Rc::new(RefCell::new(1 ))); std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___ :: operator_index_4 ( LvalueRef::bind(points .as_pointer() ) , RvalueRef ::bind ( __tmp_101.as_pointer() ) , ) } ) ).as_pointer().with(|__s| __s . x ) == 3 ) ))
    };
    {
        temporary!(__tmp_102: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!((( (( { temporary!(__tmp_102 = Rc::new(RefCell::new(1 ))); std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___ :: operator_index_4 ( LvalueRef::bind(points .as_pointer() ) , RvalueRef ::bind ( __tmp_102.as_pointer() ) , ) } ) ).as_pointer().with(|__s| __s . y ) == 4 ) ))
    };
    {
        temporary!(__tmp_103: Value<Point > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_>,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(
                    __tmp_103,
                    Point::constructor_2(__tmp_103.as_pointer(), 5, 6)
                );
                std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___ :: emplace_7_int_ref_struct_Point_0 ( LvalueRef::bind(points .as_pointer() ) , __v.as_pointer() , LvalueRef ::bind ( key8 .as_pointer() ) , RvalueRef ::bind ( __tmp_103.as_pointer() ) , )
            });
        }
    };
    {
        temporary!(__tmp_104: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!((( (( { temporary!(__tmp_104 = Rc::new(RefCell::new(8 ))); std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___ :: operator_index_4 ( LvalueRef::bind(points .as_pointer() ) , RvalueRef ::bind ( __tmp_104.as_pointer() ) , ) } ) ).as_pointer().with(|__s| __s . x ) == 5 ) ))
    };
    {
        temporary!(__tmp_105: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!((( (( { temporary!(__tmp_105 = Rc::new(RefCell::new(8 ))); std_map_int__Point__std_less_int___std_allocator_std_pair_const_int__Point___ :: operator_index_4 ( LvalueRef::bind(points .as_pointer() ) , RvalueRef ::bind ( __tmp_105.as_pointer() ) , ) } ) ).as_pointer().with(|__s| __s . y ) == 6 ) ))
    };
    assert!(
        (({
            std___cpp2rust_tree_int__std_pair_const_int__Point___std___cpp2rust_key_of_map_int__Point___std_less_int___true_ :: size ( LvalueRef::bind(field_ptr!(points .as_pointer() , __base) ) , )
        }) == 2_usize)
    );
    let mi: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_> = Rc::new(
        RefCell::new(
            ({
                std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___true_ :: begin_13 ( LvalueRef::bind(field_ptr!(m3 .as_pointer() , __base) ) , )
            }),
        ),
    );
    let mr: Ptr<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_> = ({
        std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_inc_6(
            LvalueRef::bind(mi.as_pointer()),
        )
    })
    .as_pointer();
    assert!(
        ({
            ({ (mr).clone() } == { (mi.as_pointer()) })
                && ((*(*({
                    std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_arrow(
                        LvalueRef::bind(mi.as_pointer()),
                    )
                })
                .upgrade()
                .deref())
                .0
                .borrow())
                    == 4)
        })
    );
    let md: Ptr<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_> = ({
        std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_dec_8(
            LvalueRef::bind(mi.as_pointer()),
        )
    })
    .as_pointer();
    assert!(
        ({
            ({ (md).clone() } == { (mi.as_pointer()) })
                && ((*(*({
                    std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::operator_arrow(
                        LvalueRef::bind(mi.as_pointer()),
                    )
                })
                .upgrade()
                .deref())
                .0
                .borrow())
                    == 1)
        })
    );
    k = 0;
    let value_0: Ptr<u32> = {
        temporary!(__tmp_106: Value<i16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (( { temporary!(__tmp_106 = Rc::new(RefCell::new(( k as i16 ) ))); std_map_short__unsigned_int__std_less_short___std_allocator_std_pair_const_short__unsigned_int___ :: at_5 ( LvalueRef::bind(m .as_pointer() ) , LvalueRef ::bind ( __tmp_106.as_pointer() ) , ) } ) ).as_pointer()
    };
    assert!((( ( ( ( ( ( ( ( { std___cpp2rust_tree_short__std_pair_const_short__unsigned_int___std___cpp2rust_key_of_map_short__unsigned_int___std_less_short___true_ :: size ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , ) } ) ) . wrapping_add ( ( x1 as usize ) ) ) . wrapping_add ( ( x2 as usize ) ) ) . wrapping_add ( ( x3 as usize ) ) ) . wrapping_add ( ( x4 as usize ) ) ) . wrapping_add ( ( x5 as usize ) ) ) . wrapping_add ( ( (value_0.read()) as usize ) ) == 21_usize ) ));
    let pk1: Value<i32> = Rc::new(RefCell::new(0));
    let pk2: Value<i32> = Rc::new(RefCell::new(0));
    object!(ptr_counts, std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___::constructor_1());
    let ptr_key: Value<Ptr<i32>> = Rc::new(RefCell::new((pk1.as_pointer())));
    (( { std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ :: operator_index_3 ( LvalueRef::bind(ptr_counts .as_pointer() ) , LvalueRef ::bind ( ptr_key .as_pointer() ) , ) } ) ).as_pointer() .write( 1 ) ;
    (*ptr_key.borrow_mut()) = (pk2.as_pointer());
    (( { std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ :: operator_index_3 ( LvalueRef::bind(ptr_counts .as_pointer() ) , LvalueRef ::bind ( ptr_key .as_pointer() ) , ) } ) ).as_pointer() .write( 2 ) ;
    {
        (( { std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ :: operator_index_3 ( LvalueRef::bind(ptr_counts .as_pointer() ) , LvalueRef ::bind ( ptr_key .as_pointer() ) , ) } ) ).as_pointer().with_mut(|__v| *__v = *__v + 3 )
    };
    assert!(
        (({
            std___cpp2rust_tree_int_ptr__std_pair_int_ptrconst__int___std___cpp2rust_key_of_map_int_ptr__int___std_less_int_ptr___true_ :: size ( LvalueRef::bind(field_ptr!(ptr_counts .as_pointer() , __base) ) , )
        }) == 2_usize)
    );
    assert!((( ((( { std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ :: operator_index_3 ( LvalueRef::bind(ptr_counts .as_pointer() ) , LvalueRef ::bind ( ptr_key .as_pointer() ) , ) } ) ).as_pointer().read()) == 5 ) ));
    (*ptr_key.borrow_mut()) = (pk1.as_pointer());
    assert!((( ((( { std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ :: operator_index_3 ( LvalueRef::bind(ptr_counts .as_pointer() ) , LvalueRef ::bind ( ptr_key .as_pointer() ) , ) } ) ).as_pointer().read()) == 1 ) ));
    {
        temporary!(__tmp_107: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            (( { temporary!(__tmp_107 = Rc::new(RefCell::new(( pk2 .as_pointer() ) ))); std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ :: operator_index_4 ( LvalueRef::bind(ptr_counts .as_pointer() ) , RvalueRef ::bind ( __tmp_107.as_pointer() ) , ) } ) ).as_pointer().with_mut(|__v| *__v = *__v + 1 )
        }
    };
    {
        temporary!(__tmp_108: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!((( ((( { temporary!(__tmp_108 = Rc::new(RefCell::new(( pk2 .as_pointer() ) ))); std_map_int_ptr__int__std_less_int_ptr___std_allocator_std_pair_int_ptrconst__int___ :: operator_index_4 ( LvalueRef::bind(ptr_counts .as_pointer() ) , RvalueRef ::bind ( __tmp_108.as_pointer() ) , ) } ) ).as_pointer().read()) == 6 ) ))
    };
    assert!(({ ((*pk1.borrow()) == 0) && ((*pk2.borrow()) == 0) }));
    {
        object!(t, std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___::constructor_1());
        {
            temporary!(__tmp_109: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (( { temporary!(__tmp_109 = Rc::new(RefCell::new(1_i64 ))); std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ :: operator_index_4 ( LvalueRef::bind(t .as_pointer() ) , RvalueRef ::bind ( __tmp_109.as_pointer() ) , ) } ) ).as_pointer() .write( 5 )
        };
        {
            temporary!(__tmp_110: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                (( { temporary!(__tmp_110 = Rc::new(RefCell::new(2_i64 ))); std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ :: operator_index_4 ( LvalueRef::bind(t .as_pointer() ) , RvalueRef ::bind ( __tmp_110.as_pointer() ) , ) } ) ).as_pointer().with_mut(|__v| *__v = *__v + 3 )
            }
        };
        {
            temporary!(__tmp_111: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (( { temporary!(__tmp_111 = Rc::new(RefCell::new(3_i64 ))); std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ :: operator_index_4 ( LvalueRef::bind(t .as_pointer() ) , RvalueRef ::bind ( __tmp_111.as_pointer() ) , ) } ) ).as_pointer() .with_mut(|__v| __v. postfix_inc ())
        };
        let r: Ptr<i32> = {
            temporary!(__tmp_112: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (( { temporary!(__tmp_112 = Rc::new(RefCell::new(1_i64 ))); std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ :: operator_index_4 ( LvalueRef::bind(t .as_pointer() ) , RvalueRef ::bind ( __tmp_112.as_pointer() ) , ) } ) ).as_pointer()
        };
        r.write(6);
        let mut p: Ptr<i32> = {
            temporary!(__tmp_113: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ( (( { temporary!(__tmp_113 = Rc::new(RefCell::new(2_i64 ))); std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ :: operator_index_4 ( LvalueRef::bind(t .as_pointer() ) , RvalueRef ::bind ( __tmp_113.as_pointer() ) , ) } ) ).as_pointer() )
        };
        p.write(4);
        {
            temporary!(__tmp_114: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                inc_18 ( LvalueRef ::bind ( (( { temporary!(__tmp_114 = Rc::new(RefCell::new(3_i64 ))); std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ :: operator_index_4 ( LvalueRef::bind(t .as_pointer() ) , RvalueRef ::bind ( __tmp_114.as_pointer() ) , ) } ) ).as_pointer() ) , )
            })
        };
        {
            temporary!(__tmp_115: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_116: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            swap(((( { temporary!(__tmp_115 = Rc::new(RefCell::new(1_i64 ))); std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ :: operator_index_4 ( LvalueRef::bind(t .as_pointer() ) , RvalueRef ::bind ( __tmp_115.as_pointer() ) , ) } ) ).as_pointer() ).bind_lvalue(), ((( { temporary!(__tmp_116 = Rc::new(RefCell::new(2_i64 ))); std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ :: operator_index_4 ( LvalueRef::bind(t .as_pointer() ) , RvalueRef ::bind ( __tmp_116.as_pointer() ) , ) } ) ).as_pointer() ).bind_lvalue())
        };
        let mut x: i32 = {
            temporary!(__tmp_117: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_118: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ( ((( { temporary!(__tmp_117 = Rc::new(RefCell::new(1_i64 ))); std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ :: operator_index_4 ( LvalueRef::bind(t .as_pointer() ) , RvalueRef ::bind ( __tmp_117.as_pointer() ) , ) } ) ).as_pointer().read()) + ((( { temporary!(__tmp_118 = Rc::new(RefCell::new(2_i64 ))); std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ :: operator_index_4 ( LvalueRef::bind(t .as_pointer() ) , RvalueRef ::bind ( __tmp_118.as_pointer() ) , ) } ) ).as_pointer().read()) )
        };
        {
            temporary!(__tmp_119: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_120: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_121: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            assert!((( ( x == 10 ) ) && ( ( ((( { temporary!(__tmp_119 = Rc::new(RefCell::new(1_i64 ))); std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ :: operator_index_4 ( LvalueRef::bind(t .as_pointer() ) , RvalueRef ::bind ( __tmp_119.as_pointer() ) , ) } ) ).as_pointer().read()) == 4 ) ) && ( ( ((( { temporary!(__tmp_120 = Rc::new(RefCell::new(2_i64 ))); std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ :: operator_index_4 ( LvalueRef::bind(t .as_pointer() ) , RvalueRef ::bind ( __tmp_120.as_pointer() ) , ) } ) ).as_pointer().read()) == 6 ) ) && ( ( ((( { temporary!(__tmp_121 = Rc::new(RefCell::new(3_i64 ))); std_map_long__int__std_less_long___std_allocator_std_pair_const_long__int___ :: operator_index_4 ( LvalueRef::bind(t .as_pointer() ) , RvalueRef ::bind ( __tmp_121.as_pointer() ) , ) } ) ).as_pointer().read()) == 2 ) ) ))
        };
    }
    ({ map_scalar_keys_19() });
    return 0;
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    type IndirectionResult = LvalueRef<(Value<i32>, Value<i32>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<i32>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_
{
    type IndirectionResult = LvalueRef<(Value<i16>, Value<u32>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i16>, Value<u32>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Swappable
    for std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_
{
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_
{
    type IndirectionResult = LvalueRef<(Value<(Value<i32>, Value<i64>)>, Value<f64>)>;
    fn indirection(
        a: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(Value<(Value<i32>, Value<i64>)>, Value<f64>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_
{
    type IndirectionResult = LvalueRef<(Value<i32>, Value<bool>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<bool>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_
{
    type IndirectionResult = LvalueRef<(Value<i32>, Value<Point>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<Point>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_
{
    type IndirectionResult = LvalueRef<(Value<Ptr<i32>>, Value<i32>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<Ptr<i32>>, Value<i32>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_long__int___false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_long__int___false_
{
    type IndirectionResult = LvalueRef<(Value<i64>, Value<i32>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i64>, Value<i32>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_long__int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_long__int___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Point {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___true_
{
    type IndirectionResult = LvalueRef<Const<(Value<i32>, Value<i32>)>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<(Value<i32>, Value<i32>)>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___true_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___true_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_
{
    type IndirectionResult = LvalueRef<Const<(Value<i16>, Value<u32>)>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<(Value<i16>, Value<u32>)>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_long__int___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Point {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___true_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_pair_int__long___double___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__bool___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__Point___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_int_ptrconst__int___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_long__int___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___true_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_short__unsigned_int___true_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {}
