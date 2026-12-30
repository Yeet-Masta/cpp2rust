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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false__
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<u32>);
    type Pointer = Ptr<(Value<i32>, Value<u32>)>;
    type Reference = LvalueRef<(Value<i32>, Value<u32>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___true__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___true__
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<u32>);
    type Pointer = Ptr<(Value<i32>, Value<u32>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<u32>)>>;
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
pub struct std___cpp2rust_key_of_map_int__unsigned_int_ {}
impl std___cpp2rust_key_of_map_int__unsigned_int_ {
    pub fn key(value: LvalueRef<Const<(Value<i32>, Value<u32>)>>) -> LvalueRef<Const<i32>> {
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
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int__
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int__ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__>::null() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int__ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int__ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int__ > { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ > = other.with(|__s| __s . __node_ .clone()) ;
;
;
field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__>::null() ) ;
this .with(|__s| __s . __node_ .clone()) .delete() ;
field!(this , __node_) .write( (node ).clone() ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int__ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); this .with(|__s| __s . __node_ .clone()) .delete() ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int__ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int__ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(24)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(8)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int__ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int__::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int___ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__unsigned_int____std_pair_const_int__unsigned_int__ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<(Value<i32>, Value<u32>)>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ {
    pub fn constructor_2_2(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
    ) {
        let key = key.const_cast();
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
pub struct std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(28)]
    #[byte_size(8)]
    pub value: (Value<i32>, Value<u32>),
}
impl Upcast<std___cpp2rust_tree_link>
    for std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__>,
    ) -> Ptr<std___cpp2rust_tree_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__>
    for std___cpp2rust_tree_link
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tree_link>,
    ) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__>(
                offset_of_field!(
                    std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__,
                    __base
                ),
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<u32>)> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__>(
                    offset_of_field!(
                        std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__,
                        __base
                    ),
                )
            }),
            value
        ));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<i32>, Value<u32>)> {
        let this = this.const_cast();
        return (field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__>(
                    offset_of_field!(
                        std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__,
                        __base
                    ),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_> {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_0(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ =
            (*this.upgrade().deref()).clone();
        let __rhs = ({ __cpp2rust_tree_next_0(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<u32>);
    type Pointer = Ptr<(Value<i32>, Value<u32>)>;
    type Reference = LvalueRef<(Value<i32>, Value<u32>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ {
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<u32>);
    type Pointer = Ptr<(Value<i32>, Value<u32>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<u32>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_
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
impl std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); ( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ :: __reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_7(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ :: __reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ :: __copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_8(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ :: __reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ :: __destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ :: __reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn lower_bound_53 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ :: __lower_bound_71_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__unsigned_int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__, __base))) , value) ) , ) } ) ).const_cast() ) ;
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
left = ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_1 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__unsigned_int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_5 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ :: __destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
(link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__, __base))) .delete() ;
link = (left ).clone() ;
} } fn __copy ( mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = ({ let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__  as ZeroInitialization>::zero_init()); std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__::constructor_1_1(__p.clone(), LvalueRef::bind(field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__, __base))) , value) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_::__copy ( from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_::__copy ( other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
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
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ :: __destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ :: clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ :: __copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ :: clear ( LvalueRef::bind(this.clone()) , ) } ) ;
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
pub struct std_map_int__unsigned_int__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_int_,
}
impl std_map_int__unsigned_int__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_> for std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ {  fn upcast(__p: Ptr< std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ > ) -> Ptr< std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___> for std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ > ) -> Ptr< std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___>(offset_of_field!(std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___, __base))) } }
impl std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_::constructor_1(field_ptr!(this, __base)) ;
    }
    pub fn operator_index_3(this: LvalueRef<Self>, key: LvalueRef<Const<i32>>) -> LvalueRef<u32> {
        let this = this.as_pointer();
        let key = key.const_cast();
        return LvalueRef::bind({
            temporary!(__tmp_1: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_0: Value<std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (( * ( { std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_0 = Rc::new(RefCell::new(((*((*temporary!(__tmp_1, ( { std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ :: try_emplace_8 ( LvalueRef::bind(this.clone()) , __tmp_1.as_pointer() , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer()
        });
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ >>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_::constructor_7(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_::constructor_8(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn try_emplace_8(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<i32>>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        ({
            std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ :: __try_emplace_12_const_int_ref ( LvalueRef::bind(this.clone()) , __return.clone() , LvalueRef ::bind ( (key ).clone() ) , )
        });
        return;
    }
    fn __try_emplace_12_const_int_ref(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_>,
            Value<bool>,
        )>,
        key: LvalueRef<Const<i32>>,
    ) {
        let this = this.as_pointer();
        let key = key.const_cast();
        let mut parent: Ptr<std___cpp2rust_tree_link> = ({
            std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ :: __unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        });
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ :: lower_bound_53 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
            return;
        }
        __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__std_pair_const_int__unsigned_int___std___cpp2rust_key_of_map_int__unsigned_int___std_less_int___true_ :: __attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , { let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__  as ZeroInitialization>::zero_init()); std___cpp2rust_tree_node_std_pair_const_int__unsigned_int__::constructor_2_2(__p.clone(), <std___cpp2rust_mapped >::default() , LvalueRef::bind((key ).clone() )) ;
__p } , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
        return;
    }
}
pub fn test_6() {
    let mut a: [u32; 3] = [10_u32, 20_u32, 30_u32];
    let mut i: i32 = 0;
    {
        match ({ 5_u32 }, &mut (a[(i.postfix_inc()) as usize])) {
            (__tmp_2, __tmp_3) => {
                (*__tmp_3) = (*__tmp_3).wrapping_add(__tmp_2);
            }
        }
    };
    printf!(
        b"void %d %d %d\n",
        i,
        (a[(0) as usize] as i32),
        (a[(1) as usize] as i32)
    );
    i = 0;
    let mut sum: u32 = ({
        match ({ 2_u32 }, &mut (a[(i.postfix_inc()) as usize])) {
            (__tmp_4, __tmp_5) => {
                (*__tmp_5) = (*__tmp_5).wrapping_add(__tmp_4);
                (*__tmp_5)
            }
        }
    });
    printf!(
        b"compound %d %d %d %d\n",
        i,
        (sum as i32),
        (a[(0) as usize] as i32),
        (a[(1) as usize] as i32)
    );
    i = 0;
    let mut assigned: u32 = ({
        match ({ 99_u32 }, &mut (a[(i.postfix_inc()) as usize])) {
            (__tmp_6, __tmp_7) => {
                (*__tmp_7) = __tmp_6;
                (*__tmp_7)
            }
        }
    });
    printf!(
        b"simple %d %d %d %d\n",
        i,
        (assigned as i32),
        (a[(0) as usize] as i32),
        (a[(1) as usize] as i32)
    );
    let mut plain: u32 = 10_u32;
    plain = { (plain).wrapping_add(5_u32) };
    let mut plain_result: u32 = ({
        plain = { (plain).wrapping_add(2_u32) };
        plain
    });
    printf!(b"plain %d %d\n", (plain_result as i32), (plain as i32));
    i = 0;
    {
        let __tmp_8 = {
            i = 1;
            5_u32
        };
        a[(i) as usize] = { a[(i) as usize].wrapping_add(__tmp_8) }
    };
    printf!(
        b"rhs target %d %d %d\n",
        i,
        (a[(0) as usize] as i32),
        (a[(1) as usize] as i32)
    );
    a[(0) as usize] = 0_u32;
    let mut selected: u32 = ({
        match ({ 1_u32 }, &mut (a[(a[(0) as usize]) as usize])) {
            (__tmp_9, __tmp_10) => {
                (*__tmp_10) = (*__tmp_10).wrapping_add(__tmp_9);
                (*__tmp_10)
            }
        }
    });
    printf!(
        b"self compound %d %d %d\n",
        (selected as i32),
        (a[(0) as usize] as i32),
        (a[(1) as usize] as i32)
    );
    a[(0) as usize] = 0_u32;
    selected = ({
        match ({ 1_u32 }, &mut (a[(a[(0) as usize]) as usize])) {
            (__tmp_11, __tmp_12) => {
                (*__tmp_12) = __tmp_11;
                (*__tmp_12)
            }
        }
    });
    printf!(
        b"self simple %d %d %d\n",
        (selected as i32),
        (a[(0) as usize] as i32),
        (a[(1) as usize] as i32)
    );
}
pub fn test_7() {
    let mut a: [i16; 3] = [10_i16, 20_i16, 30_i16];
    let mut i: i32 = 0;
    {
        match ({ 5 }, &mut (a[(i.postfix_inc()) as usize])) {
            (__tmp_13, __tmp_14) => {
                (*__tmp_14) = (((*__tmp_14) as i32) + __tmp_13) as i16;
            }
        }
    };
    printf!(
        b"void %d %d %d\n",
        i,
        (a[(0) as usize] as i32),
        (a[(1) as usize] as i32)
    );
    i = 0;
    let mut sum: i16 = ({
        match ({ 2 }, &mut (a[(i.postfix_inc()) as usize])) {
            (__tmp_15, __tmp_16) => {
                (*__tmp_16) = (((*__tmp_16) as i32) + __tmp_15) as i16;
                (*__tmp_16)
            }
        }
    });
    printf!(
        b"compound %d %d %d %d\n",
        i,
        (sum as i32),
        (a[(0) as usize] as i32),
        (a[(1) as usize] as i32)
    );
    i = 0;
    let mut assigned: i16 = ({
        match ({ 99_i16 }, &mut (a[(i.postfix_inc()) as usize])) {
            (__tmp_17, __tmp_18) => {
                (*__tmp_18) = __tmp_17;
                (*__tmp_18)
            }
        }
    });
    printf!(
        b"simple %d %d %d %d\n",
        i,
        (assigned as i32),
        (a[(0) as usize] as i32),
        (a[(1) as usize] as i32)
    );
    let mut plain: i16 = 10_i16;
    plain = { ((plain as i32) + 5) as i16 };
    let mut plain_result: i16 = ({
        plain = { ((plain as i32) + 2) as i16 };
        plain
    });
    printf!(b"plain %d %d\n", (plain_result as i32), (plain as i32));
    i = 0;
    {
        let __tmp_19 = ({
            i = 1;
            5_i16
        } as i32);
        a[(i) as usize] = { ((a[(i) as usize] as i32) + __tmp_19) as i16 }
    };
    printf!(
        b"rhs target %d %d %d\n",
        i,
        (a[(0) as usize] as i32),
        (a[(1) as usize] as i32)
    );
    a[(0) as usize] = 0_i16;
    let mut selected: i16 = ({
        match ({ 1 }, &mut (a[(a[(0) as usize]) as usize])) {
            (__tmp_20, __tmp_21) => {
                (*__tmp_21) = (((*__tmp_21) as i32) + __tmp_20) as i16;
                (*__tmp_21)
            }
        }
    });
    printf!(
        b"self compound %d %d %d\n",
        (selected as i32),
        (a[(0) as usize] as i32),
        (a[(1) as usize] as i32)
    );
    a[(0) as usize] = 0_i16;
    selected = ({
        match ({ 1_i16 }, &mut (a[(a[(0) as usize]) as usize])) {
            (__tmp_22, __tmp_23) => {
                (*__tmp_23) = __tmp_22;
                (*__tmp_23)
            }
        }
    });
    printf!(
        b"self simple %d %d %d\n",
        (selected as i32),
        (a[(0) as usize] as i32),
        (a[(1) as usize] as i32)
    );
}
pub fn test_8() {
    let mut a: [i32; 3] = [10, 20, 30];
    let mut i: i32 = 0;
    a[(i.postfix_inc()) as usize] += 5;
    printf!(b"void %d %d %d\n", i, a[(0) as usize], a[(1) as usize]);
    i = 0;
    let mut sum: i32 = ({
        match ({ 2 }, &mut (a[(i.postfix_inc()) as usize])) {
            (__tmp_24, __tmp_25) => {
                (*__tmp_25) = (*__tmp_25) + __tmp_24;
                (*__tmp_25)
            }
        }
    });
    printf!(
        b"compound %d %d %d %d\n",
        i,
        sum,
        a[(0) as usize],
        a[(1) as usize]
    );
    i = 0;
    let mut assigned: i32 = ({
        match ({ 99 }, &mut (a[(i.postfix_inc()) as usize])) {
            (__tmp_26, __tmp_27) => {
                (*__tmp_27) = __tmp_26;
                (*__tmp_27)
            }
        }
    });
    printf!(
        b"simple %d %d %d %d\n",
        i,
        assigned,
        a[(0) as usize],
        a[(1) as usize]
    );
    let mut plain: i32 = 10;
    plain += 5;
    let mut plain_result: i32 = ({
        plain += 2;
        plain
    });
    printf!(b"plain %d %d\n", plain_result, plain);
    i = 0;
    let __rhs = {
        i = 1;
        5
    };
    a[(i) as usize] += __rhs;
    printf!(
        b"rhs target %d %d %d\n",
        i,
        a[(0) as usize],
        a[(1) as usize]
    );
    a[(0) as usize] = 0;
    let mut selected: i32 = ({
        match ({ 1 }, &mut (a[(a[(0) as usize]) as usize])) {
            (__tmp_28, __tmp_29) => {
                (*__tmp_29) = (*__tmp_29) + __tmp_28;
                (*__tmp_29)
            }
        }
    });
    printf!(
        b"self compound %d %d %d\n",
        selected,
        a[(0) as usize],
        a[(1) as usize]
    );
    a[(0) as usize] = 0;
    selected = ({
        match ({ 1 }, &mut (a[(a[(0) as usize]) as usize])) {
            (__tmp_30, __tmp_31) => {
                (*__tmp_31) = __tmp_30;
                (*__tmp_31)
            }
        }
    });
    printf!(
        b"self simple %d %d %d\n",
        selected,
        a[(0) as usize],
        a[(1) as usize]
    );
}
pub fn test_comma_9() {
    let x: Value<u32> = Rc::new(RefCell::new(10_u32));
    let mut i: i32 = 0;
    {
        match ({ 5_u32 }, {
            {
                i.prefix_inc();
                x.as_pointer()
            }
        }) {
            (__tmp_32, __tmp_33) => __tmp_33.with_mut(|__tmp_33| {
                (*__tmp_33) = (*__tmp_33).wrapping_add(__tmp_32);
            }),
        }
    };
    printf!(b"direct void %d %d\n", i, ((*x.borrow()) as i32));
    let mut result: u32 = ({
        match ({ 2_u32 }, {
            {
                i.prefix_inc();
                x.as_pointer()
            }
        }) {
            (__tmp_34, __tmp_35) => __tmp_35.with_mut(|__tmp_35| {
                (*__tmp_35) = (*__tmp_35).wrapping_add(__tmp_34);
                (*__tmp_35)
            }),
        }
    });
    printf!(
        b"direct compound %d %d %d\n",
        i,
        (result as i32),
        ((*x.borrow()) as i32)
    );
    result = ({
        match ({ 99_u32 }, {
            {
                i.prefix_inc();
                x.as_pointer()
            }
        }) {
            (__tmp_36, __tmp_37) => __tmp_37.with_mut(|__tmp_37| {
                (*__tmp_37) = __tmp_36;
                (*__tmp_37)
            }),
        }
    });
    printf!(
        b"direct simple %d %d %d\n",
        i,
        (result as i32),
        ((*x.borrow()) as i32)
    );
    let mut p: Ptr<u32> = (x.as_pointer());
    {
        match ({ 5_u32 }, {
            {
                i.prefix_inc();
                (p).clone()
            }
        }) {
            (__tmp_38, __tmp_39) => __tmp_39.with_mut(|__tmp_39| {
                (*__tmp_39) = (*__tmp_39).wrapping_add(__tmp_38);
            }),
        }
    };
    printf!(b"indirect void %d %d\n", i, ((p.read()) as i32));
    result = ({
        match ({ 2_u32 }, {
            {
                i.prefix_inc();
                (p).clone()
            }
        }) {
            (__tmp_40, __tmp_41) => __tmp_41.with_mut(|__tmp_41| {
                (*__tmp_41) = (*__tmp_41).wrapping_add(__tmp_40);
                (*__tmp_41)
            }),
        }
    });
    printf!(
        b"indirect compound %d %d %d\n",
        i,
        (result as i32),
        ((p.read()) as i32)
    );
    result = ({
        match ({ 99_u32 }, {
            {
                i.prefix_inc();
                (p).clone()
            }
        }) {
            (__tmp_42, __tmp_43) => __tmp_43.with_mut(|__tmp_43| {
                (*__tmp_43) = __tmp_42;
                (*__tmp_43)
            }),
        }
    });
    printf!(
        b"indirect simple %d %d %d\n",
        i,
        (result as i32),
        ((p.read()) as i32)
    );
}
pub fn test_comma_10() {
    let x: Value<i16> = Rc::new(RefCell::new(10_i16));
    let mut i: i32 = 0;
    {
        match ({ 5 }, {
            {
                i.prefix_inc();
                x.as_pointer()
            }
        }) {
            (__tmp_44, __tmp_45) => __tmp_45.with_mut(|__tmp_45| {
                (*__tmp_45) = (((*__tmp_45) as i32) + __tmp_44) as i16;
            }),
        }
    };
    printf!(b"direct void %d %d\n", i, ((*x.borrow()) as i32));
    let mut result: i16 = ({
        match ({ 2 }, {
            {
                i.prefix_inc();
                x.as_pointer()
            }
        }) {
            (__tmp_46, __tmp_47) => __tmp_47.with_mut(|__tmp_47| {
                (*__tmp_47) = (((*__tmp_47) as i32) + __tmp_46) as i16;
                (*__tmp_47)
            }),
        }
    });
    printf!(
        b"direct compound %d %d %d\n",
        i,
        (result as i32),
        ((*x.borrow()) as i32)
    );
    result = ({
        match ({ 99_i16 }, {
            {
                i.prefix_inc();
                x.as_pointer()
            }
        }) {
            (__tmp_48, __tmp_49) => __tmp_49.with_mut(|__tmp_49| {
                (*__tmp_49) = __tmp_48;
                (*__tmp_49)
            }),
        }
    });
    printf!(
        b"direct simple %d %d %d\n",
        i,
        (result as i32),
        ((*x.borrow()) as i32)
    );
    let mut p: Ptr<i16> = (x.as_pointer());
    {
        match ({ 5 }, {
            {
                i.prefix_inc();
                (p).clone()
            }
        }) {
            (__tmp_50, __tmp_51) => __tmp_51.with_mut(|__tmp_51| {
                (*__tmp_51) = (((*__tmp_51) as i32) + __tmp_50) as i16;
            }),
        }
    };
    printf!(b"indirect void %d %d\n", i, ((p.read()) as i32));
    result = ({
        match ({ 2 }, {
            {
                i.prefix_inc();
                (p).clone()
            }
        }) {
            (__tmp_52, __tmp_53) => __tmp_53.with_mut(|__tmp_53| {
                (*__tmp_53) = (((*__tmp_53) as i32) + __tmp_52) as i16;
                (*__tmp_53)
            }),
        }
    });
    printf!(
        b"indirect compound %d %d %d\n",
        i,
        (result as i32),
        ((p.read()) as i32)
    );
    result = ({
        match ({ 99_i16 }, {
            {
                i.prefix_inc();
                (p).clone()
            }
        }) {
            (__tmp_54, __tmp_55) => __tmp_55.with_mut(|__tmp_55| {
                (*__tmp_55) = __tmp_54;
                (*__tmp_55)
            }),
        }
    });
    printf!(
        b"indirect simple %d %d %d\n",
        i,
        (result as i32),
        ((p.read()) as i32)
    );
}
pub fn test_reference_members_11() {
    let index: Value<u32> = Rc::new(RefCell::new(0_u32));
    let other: Value<u32> = Rc::new(RefCell::new(77_u32));
    let mut a: [Slot_12; 2] = [
        Slot_12 {
            value: index.as_pointer(),
        },
        Slot_12 {
            value: other.as_pointer(),
        },
    ];
    {
        let __place = &a[(*index.borrow()) as usize].value;
        __place.write({ (a[(*index.borrow()) as usize].value.read()).wrapping_add(1_u32) })
    };
    printf!(
        b"reference void %d %d\n",
        ((*index.borrow()) as i32),
        ((*other.borrow()) as i32)
    );
    (*index.borrow_mut()) = 0_u32;
    let mut result: u32 = ({
        match ({ 1_u32 }, { (a[(*index.borrow()) as usize].value).clone() }) {
            (__tmp_56, __tmp_57) => __tmp_57.with_mut(|__tmp_57| {
                (*__tmp_57) = (*__tmp_57).wrapping_add(__tmp_56);
                (*__tmp_57)
            }),
        }
    });
    printf!(
        b"reference compound %d %d %d\n",
        ((*index.borrow()) as i32),
        ((*other.borrow()) as i32),
        (result as i32)
    );
    (*index.borrow_mut()) = 0_u32;
    result = ({
        match ({ 1_u32 }, { (a[(*index.borrow()) as usize].value).clone() }) {
            (__tmp_58, __tmp_59) => __tmp_59.with_mut(|__tmp_59| {
                (*__tmp_59) = __tmp_58;
                (*__tmp_59)
            }),
        }
    });
    printf!(
        b"reference simple %d %d %d\n",
        ((*index.borrow()) as i32),
        ((*other.borrow()) as i32),
        (result as i32)
    );
    (*index.borrow_mut()) = 0_u32;
    result = ({
        match ({ 1_u32 }, {
            (a[((*index.borrow_mut()).postfix_inc()) as usize].value).clone()
        }) {
            (__tmp_60, __tmp_61) => __tmp_61.with_mut(|__tmp_61| {
                (*__tmp_61) = (*__tmp_61).wrapping_add(__tmp_60);
                (*__tmp_61)
            }),
        }
    });
    printf!(
        b"reference effect %d %d %d\n",
        ((*index.borrow()) as i32),
        ((*other.borrow()) as i32),
        (result as i32)
    );
    (*index.borrow_mut()) = 0_u32;
    result = ({
        match (
            {
                {
                    (*index.borrow_mut()) = 1_u32;
                    2_u32
                }
            },
            { (a[(*index.borrow()) as usize].value).clone() },
        ) {
            (__tmp_62, __tmp_63) => __tmp_63.with_mut(|__tmp_63| {
                (*__tmp_63) = (*__tmp_63).wrapping_add(__tmp_62);
                (*__tmp_63)
            }),
        }
    });
    printf!(
        b"reference rhs %d %d %d\n",
        ((*index.borrow()) as i32),
        ((*other.borrow()) as i32),
        (result as i32)
    );
    (*index.borrow_mut()) = 0_u32;
    {
        let __place = &a[(*index.borrow()) as usize].value;
        __place.write(1_u32)
    };
    printf!(
        b"reference void simple %d %d\n",
        ((*index.borrow()) as i32),
        ((*other.borrow()) as i32)
    );
}
pub fn test_reference_members_13() {
    let index: Value<i16> = Rc::new(RefCell::new(0_i16));
    let other: Value<i16> = Rc::new(RefCell::new(77_i16));
    let mut a: [Slot_14; 2] = [
        Slot_14 {
            value: index.as_pointer(),
        },
        Slot_14 {
            value: other.as_pointer(),
        },
    ];
    {
        let __place = &a[(*index.borrow()) as usize].value;
        __place.write({ (((a[(*index.borrow()) as usize].value.read()) as i32) + 1) as i16 })
    };
    printf!(
        b"reference void %d %d\n",
        ((*index.borrow()) as i32),
        ((*other.borrow()) as i32)
    );
    (*index.borrow_mut()) = 0_i16;
    let mut result: i16 = ({
        match ({ 1 }, { (a[(*index.borrow()) as usize].value).clone() }) {
            (__tmp_64, __tmp_65) => __tmp_65.with_mut(|__tmp_65| {
                (*__tmp_65) = (((*__tmp_65) as i32) + __tmp_64) as i16;
                (*__tmp_65)
            }),
        }
    });
    printf!(
        b"reference compound %d %d %d\n",
        ((*index.borrow()) as i32),
        ((*other.borrow()) as i32),
        (result as i32)
    );
    (*index.borrow_mut()) = 0_i16;
    result = ({
        match ({ 1_i16 }, { (a[(*index.borrow()) as usize].value).clone() }) {
            (__tmp_66, __tmp_67) => __tmp_67.with_mut(|__tmp_67| {
                (*__tmp_67) = __tmp_66;
                (*__tmp_67)
            }),
        }
    });
    printf!(
        b"reference simple %d %d %d\n",
        ((*index.borrow()) as i32),
        ((*other.borrow()) as i32),
        (result as i32)
    );
    (*index.borrow_mut()) = 0_i16;
    result = ({
        match ({ 1 }, {
            (a[((*index.borrow_mut()).postfix_inc()) as usize].value).clone()
        }) {
            (__tmp_68, __tmp_69) => __tmp_69.with_mut(|__tmp_69| {
                (*__tmp_69) = (((*__tmp_69) as i32) + __tmp_68) as i16;
                (*__tmp_69)
            }),
        }
    });
    printf!(
        b"reference effect %d %d %d\n",
        ((*index.borrow()) as i32),
        ((*other.borrow()) as i32),
        (result as i32)
    );
    (*index.borrow_mut()) = 0_i16;
    result = ({
        match (
            {
                ({
                    (*index.borrow_mut()) = 1_i16;
                    2_i16
                } as i32)
            },
            { (a[(*index.borrow()) as usize].value).clone() },
        ) {
            (__tmp_70, __tmp_71) => __tmp_71.with_mut(|__tmp_71| {
                (*__tmp_71) = (((*__tmp_71) as i32) + __tmp_70) as i16;
                (*__tmp_71)
            }),
        }
    });
    printf!(
        b"reference rhs %d %d %d\n",
        ((*index.borrow()) as i32),
        ((*other.borrow()) as i32),
        (result as i32)
    );
    (*index.borrow_mut()) = 0_i16;
    {
        let __place = &a[(*index.borrow()) as usize].value;
        __place.write(1_i16)
    };
    printf!(
        b"reference void simple %d %d\n",
        ((*index.borrow()) as i32),
        ((*other.borrow()) as i32)
    );
}
pub fn test_reference_members_15() {
    let index: Value<i32> = Rc::new(RefCell::new(0));
    let other: Value<i32> = Rc::new(RefCell::new(77));
    let mut a: [Slot_16; 2] = [
        Slot_16 {
            value: index.as_pointer(),
        },
        Slot_16 {
            value: other.as_pointer(),
        },
    ];
    {
        let __place = &a[(*index.borrow()) as usize].value;
        __place.with_mut(|__v| *__v = *__v + 1)
    };
    printf!(
        b"reference void %d %d\n",
        (*index.borrow()),
        (*other.borrow())
    );
    (*index.borrow_mut()) = 0;
    let mut result: i32 = ({
        match ({ 1 }, { (a[(*index.borrow()) as usize].value).clone() }) {
            (__tmp_72, __tmp_73) => __tmp_73.with_mut(|__tmp_73| {
                (*__tmp_73) = (*__tmp_73) + __tmp_72;
                (*__tmp_73)
            }),
        }
    });
    printf!(
        b"reference compound %d %d %d\n",
        (*index.borrow()),
        (*other.borrow()),
        result
    );
    (*index.borrow_mut()) = 0;
    result = ({
        match ({ 1 }, { (a[(*index.borrow()) as usize].value).clone() }) {
            (__tmp_74, __tmp_75) => __tmp_75.with_mut(|__tmp_75| {
                (*__tmp_75) = __tmp_74;
                (*__tmp_75)
            }),
        }
    });
    printf!(
        b"reference simple %d %d %d\n",
        (*index.borrow()),
        (*other.borrow()),
        result
    );
    (*index.borrow_mut()) = 0;
    result = ({
        match ({ 1 }, {
            (a[((*index.borrow_mut()).postfix_inc()) as usize].value).clone()
        }) {
            (__tmp_76, __tmp_77) => __tmp_77.with_mut(|__tmp_77| {
                (*__tmp_77) = (*__tmp_77) + __tmp_76;
                (*__tmp_77)
            }),
        }
    });
    printf!(
        b"reference effect %d %d %d\n",
        (*index.borrow()),
        (*other.borrow()),
        result
    );
    (*index.borrow_mut()) = 0;
    result = ({
        match (
            {
                {
                    (*index.borrow_mut()) = 1;
                    2
                }
            },
            { (a[(*index.borrow()) as usize].value).clone() },
        ) {
            (__tmp_78, __tmp_79) => __tmp_79.with_mut(|__tmp_79| {
                (*__tmp_79) = (*__tmp_79) + __tmp_78;
                (*__tmp_79)
            }),
        }
    });
    printf!(
        b"reference rhs %d %d %d\n",
        (*index.borrow()),
        (*other.borrow()),
        result
    );
    (*index.borrow_mut()) = 0;
    {
        let __place = &a[(*index.borrow()) as usize].value;
        __place.write(1)
    };
    printf!(
        b"reference void simple %d %d\n",
        (*index.borrow()),
        (*other.borrow())
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Slot_12 {
    #[offset(0)]
    #[byte_size(8)]
    pub value: Ptr<u32>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Slot_14 {
    #[offset(0)]
    #[byte_size(8)]
    pub value: Ptr<i16>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Slot_16 {
    #[offset(0)]
    #[byte_size(8)]
    pub value: Ptr<i32>,
}
pub fn test_pointer_elements_17() {
    let index: Value<i32> = Rc::new(RefCell::new(0));
    let mut ptrs: [Ptr<i32>; 2] = [(index.as_pointer()), (index.as_pointer())];
    {
        let __place = &ptrs[(*index.borrow()) as usize];
        __place.write(1)
    };
    {
        let __place = &ptrs[(*index.borrow()) as usize];
        __place.with_mut(|__v| *__v = *__v - 1)
    };
    let mut result: i32 = ({
        match ({ 1 }, { (ptrs[(*index.borrow()) as usize]).clone() }) {
            (__tmp_80, __tmp_81) => __tmp_81.with_mut(|__tmp_81| {
                (*__tmp_81) = __tmp_80;
                (*__tmp_81)
            }),
        }
    });
    printf!(b"pointer elements %d %d\n", (*index.borrow()), result);
    let mut self_: Ptr<i32> = (index.as_pointer());
    {
        let __place = elem!(self_, ((*index.borrow()) - 1));
        __place.write(0)
    };
    {
        let __place = elem!(self_, (*index.borrow()));
        __place.with_mut(|__v| *__v = *__v + 2)
    };
    let holder: Value<Holder_18> = Rc::new(RefCell::new(Holder_18 {
        p: (index.as_pointer()),
    }));
    let mut h: Ptr<Holder_18> = (holder.as_pointer());
    {
        let __place = elem!(h.with(|__s| __s.p.clone()), ((*index.borrow()) - 2));
        __place.write(3)
    };
    printf!(b"pointer offsets %d\n", (*index.borrow()));
    {
        let __place = &ptrs[((*index.borrow()) - 3) as usize];
        __place.with_mut(|__v| {
            __v.prefix_inc();
        })
    };
    {
        let __place = &ptrs[((*index.borrow()) - 4) as usize];
        __place.with_mut(|__v| __v.postfix_inc())
    };
    {
        let __place = elem!(self_, ((*index.borrow()) - 5));
        __place.with_mut(|__v| __v.postfix_dec())
    };
    let mut value: i32 = {
        let __place = elem!(self_, ((*index.borrow()) - 4));
        __place.with_mut(|__v| __v.prefix_inc().clone())
    };
    printf!(b"pointer increments %d %d\n", (*index.borrow()), value);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Holder_18 {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Ptr<i32>,
}
pub fn test_reference_pointer_19() {
    let p: Value<Ptr<Node_20>> = Rc::new(RefCell::new(Ptr::<Node_20>::null()));
    let q: Value<Ptr<Node_20>> = Rc::new(RefCell::new(Ptr::<Node_20>::null()));
    let first: Value<Node_20> = Rc::new(RefCell::new(Node_20 {
        link: p.as_pointer(),
    }));
    let second: Value<Node_20> = Rc::new(RefCell::new(Node_20 {
        link: q.as_pointer(),
    }));
    (*p.borrow_mut()) = (first.as_pointer());
    (*q.borrow_mut()) = (first.as_pointer());
    let mut result: Ptr<Node_20> = ({
        match ({ (second.as_pointer()) }, {
            ((*p.borrow()).with(|__s| __s.link.clone())).clone()
        }) {
            (__tmp_82, __tmp_83) => __tmp_83.with_mut(|__tmp_83| {
                (*__tmp_83) = __tmp_82;
                (*__tmp_83).clone()
            }),
        }
    });
    printf!(
        b"reference pointer %d %d\n",
        (({ (*p.borrow()).clone() } == { (second.as_pointer()) }) as i32),
        (({ (result).clone() } == { (second.as_pointer()) }) as i32)
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Node_20 {
    #[offset(0)]
    #[byte_size(8)]
    pub link: Ptr<Ptr<Node_20>>,
}
pub fn test_reference_subfields_21() {
    let index: Value<Index_22> = Rc::new(RefCell::new(Index_22 { value: 0_u32 }));
    let other: Value<Index_22> = Rc::new(RefCell::new(Index_22 { value: 77_u32 }));
    let mut a: [Slot_23; 2] = [
        Slot_23 {
            ref_: index.as_pointer(),
        },
        Slot_23 {
            ref_: other.as_pointer(),
        },
    ];
    let mut result: u32 = ({
        match ({ 1_u32 }, {
            field_ptr!(a[({ (*index.borrow()).value }) as usize].ref_, value)
        }) {
            (__tmp_84, __tmp_85) => __tmp_85.with_mut(|__tmp_85| {
                (*__tmp_85) = (*__tmp_85).wrapping_add(__tmp_84);
                (*__tmp_85)
            }),
        }
    });
    printf!(
        b"reference subfield compound %d %d %d\n",
        (result as i32),
        ({ (*index.borrow()).value } as i32),
        ({ (*other.borrow()).value } as i32)
    );
    (*index.borrow_mut()).value = 0_u32;
    result = ({
        match ({ 1_u32 }, {
            field_ptr!(a[({ (*index.borrow()).value }) as usize].ref_, value)
        }) {
            (__tmp_86, __tmp_87) => __tmp_87.with_mut(|__tmp_87| {
                (*__tmp_87) = __tmp_86;
                (*__tmp_87)
            }),
        }
    });
    printf!(
        b"reference subfield simple %d %d %d\n",
        (result as i32),
        ({ (*index.borrow()).value } as i32),
        ({ (*other.borrow()).value } as i32)
    );
}
pub fn test_reference_subfields_24() {
    let index: Value<Index_25> = Rc::new(RefCell::new(Index_25 { value: 0_i16 }));
    let other: Value<Index_25> = Rc::new(RefCell::new(Index_25 { value: 77_i16 }));
    let mut a: [Slot_26; 2] = [
        Slot_26 {
            ref_: index.as_pointer(),
        },
        Slot_26 {
            ref_: other.as_pointer(),
        },
    ];
    let mut result: i16 = ({
        match ({ 1 }, {
            field_ptr!(a[({ (*index.borrow()).value }) as usize].ref_, value)
        }) {
            (__tmp_88, __tmp_89) => __tmp_89.with_mut(|__tmp_89| {
                (*__tmp_89) = (((*__tmp_89) as i32) + __tmp_88) as i16;
                (*__tmp_89)
            }),
        }
    });
    printf!(
        b"reference subfield compound %d %d %d\n",
        (result as i32),
        ({ (*index.borrow()).value } as i32),
        ({ (*other.borrow()).value } as i32)
    );
    (*index.borrow_mut()).value = 0_i16;
    result = ({
        match ({ 1_i16 }, {
            field_ptr!(a[({ (*index.borrow()).value }) as usize].ref_, value)
        }) {
            (__tmp_90, __tmp_91) => __tmp_91.with_mut(|__tmp_91| {
                (*__tmp_91) = __tmp_90;
                (*__tmp_91)
            }),
        }
    });
    printf!(
        b"reference subfield simple %d %d %d\n",
        (result as i32),
        ({ (*index.borrow()).value } as i32),
        ({ (*other.borrow()).value } as i32)
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Index_22 {
    #[offset(0)]
    pub value: u32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Slot_23 {
    #[offset(0)]
    #[byte_size(8)]
    pub ref_: Ptr<Index_22>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(2)]
pub struct Index_25 {
    #[offset(0)]
    pub value: i16,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Slot_26 {
    #[offset(0)]
    #[byte_size(8)]
    pub ref_: Ptr<Index_25>,
}
pub fn test_captured_alias_27() {
    let x: Value<i16> = Rc::new(RefCell::new(10_i16));
    let p: Value<Ptr<i16>> = Rc::new(RefCell::new((x.as_pointer())));
    let f: Value<FnPtr<fn() -> i16>> = Rc::new(RefCell::new(lambda!(
        {
            let x: Ptr<i16> = x.as_pointer();
            let p: Ptr<Ptr<i16>> = p.as_pointer();
        },
        || -> i16 {
            return ({
                let __tmp_92 = {
                    (p.read()).write((-1_i32 as i16));
                    0.5_f64
                };
                x.write({ (((x.read()) as f64) + __tmp_92) as i16 });
                (x.read())
            });
        }
    )));
    let mut result: i32 = (({ (*f.borrow()).call() }) as i32);
    printf!(
        b"captured outer alias %d %d\n",
        result,
        ((*x.borrow()) as i32)
    );
}
thread_local!(
    pub static global_28: Value<i32> = Rc::new(RefCell::new(10));
);
pub fn observe_global_29(mut assigned: i32) -> i32 {
    return (assigned + global_28.with(|rc| *rc.borrow()));
}
pub fn observe_30(mut assigned: i32, mut stored: Ptr<i32>) -> i32 {
    return ({ assigned } + { (stored.read()) });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct GlobalRecord_Inner {
    #[offset(0)]
    pub value: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct GlobalRecord {
    #[offset(0)]
    #[byte_size(4)]
    pub inner: GlobalRecord_Inner,
}
thread_local!(
    pub static global_record_31: Value<GlobalRecord> = Rc::new(RefCell::new(GlobalRecord {
        inner: GlobalRecord_Inner { value: 10 },
    }));
);
pub fn observe_record_32(mut assigned: i32) -> i32 {
    return (assigned + { global_record_31.with(|rc| *rc.borrow()).inner.value });
}
thread_local!(
    pub static targets_33: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([10, 20])));
);
thread_local!(
    pub static cursor_34: Value<Ptr<i32>> = Rc::new(RefCell::new(targets_33.with(|v| v.decay())));
);
pub fn test_borrows_35() {
    printf!(
        b"%d\n",
        ({
            observe_global_29({
                global_28.with(|rc| *rc.borrow_mut() = 99);
                global_28.with(|rc| *rc.borrow())
            })
        })
    );
    printf!(
        b"%d\n",
        ({
            observe_global_29({
                global_28.with(|rc| *rc.borrow_mut() += 5);
                global_28.with(|rc| *rc.borrow())
            })
        })
    );
    printf!(
        b"%d\n",
        ({
            observe_global_29({
                let __rhs = ({ observe_30(0, (global_28.with(|v| v.as_pointer()))) });
                global_28.with(|rc| *rc.borrow_mut() = __rhs);
                global_28.with(|rc| *rc.borrow())
            })
        })
    );
    let mut assigned: i32 = (({
        let __tmp_93 = {
            promoted_36.with(|rc| *rc.borrow_mut() = (-1_i32 as i16));
            0.5_f64
        };
        promoted_36.with(|rc| {
            *rc.borrow_mut() = { ((promoted_36.with(|rc| *rc.borrow()) as f64) + __tmp_93) as i16 }
        });
        promoted_36.with(|rc| *rc.borrow())
    }) as i32);
    printf!(
        b"%d %d\n",
        assigned,
        (promoted_36.with(|rc| *rc.borrow()) as i32)
    );
    let aliased: Value<i16> = Rc::new(RefCell::new(10_i16));
    let mut alias: Ptr<i16> = (aliased.as_pointer());
    assigned = (({
        let __tmp_94 = {
            alias.write((-1_i32 as i16));
            0.5_f64
        };
        (*aliased.borrow_mut()) = { (((*aliased.borrow()) as f64) + __tmp_94) as i16 };
        (*aliased.borrow())
    }) as i32);
    printf!(b"%d %d\n", assigned, ((*aliased.borrow()) as i32));
    let mut enabled: bool = ({
        let __tmp_95 = {
            ({ observe_30(0, (global_28.with(|v| v.as_pointer()))) });
            0.5_f64
        };
        flag_37.with(|rc| {
            *rc.borrow_mut() =
                { ((flag_37.with(|rc| *rc.borrow()) as u8 as f64) + __tmp_95) != 0.0 }
        });
        flag_37.with(|rc| *rc.borrow())
    });
    printf!(
        b"%d %d\n",
        (enabled as i32),
        (flag_37.with(|rc| *rc.borrow()) as i32)
    );
    printf!(
        b"%d\n",
        ({
            observe_record_32({
                {
                    (*global_record_31.with(Value::clone).borrow_mut())
                        .inner
                        .value = 99;
                    { global_record_31.with(|rc| *rc.borrow()).inner.value }
                }
            })
        })
    );
    let mut shifted: Ptr<i32> = ({
        let __tmp_96 = {
            cursor_34
                .with(|rc| *rc.borrow_mut() = targets_33.with(|v| v.decay()).offset((1) as isize));
            1
        };
        cursor_34.with(|rc| {
            *rc.borrow_mut() =
                { (*cursor_34.with(Value::clone).borrow()).offset(-(__tmp_96 as isize)) }
        });
        (*cursor_34.with(Value::clone).borrow()).clone()
    });
    printf!(
        b"%d %d\n",
        (({ (*cursor_34.with(Value::clone).borrow()).clone() } == {
            targets_33.with(|v| v.decay())
        }) as i32),
        (({ (shifted).clone() } == { (*cursor_34.with(Value::clone).borrow()).clone() }) as i32)
    );
    let local: Value<i32> = Rc::new(RefCell::new(10));
    printf!(
        b"%d\n",
        ({
            observe_30(
                {
                    {
                        (*local.borrow_mut()) = 99;
                        (*local.borrow())
                    }
                },
                (local.as_pointer()),
            )
        })
    );
    printf!(
        b"%d\n",
        ({
            observe_30(
                {
                    {
                        (*local.borrow_mut()) += 5;
                        (*local.borrow())
                    }
                },
                (local.as_pointer()),
            )
        })
    );
    let record: Value<Record_38> = Rc::new(RefCell::new(Record_38 { value: 10 }));
    printf!(
        b"%d\n",
        ({
            observe_30(
                {
                    {
                        (*record.borrow_mut()).value = 99;
                        { (*record.borrow()).value }
                    }
                },
                (field_ptr!(record.as_pointer(), value)),
            )
        })
    );
    printf!(
        b"%d\n",
        ({
            observe_30(
                {
                    {
                        (*record.borrow_mut()).value += 5;
                        { (*record.borrow()).value }
                    }
                },
                (field_ptr!(record.as_pointer(), value)),
            )
        })
    );
    let first: Value<Link_39> = <Value<Link_39>>::default();
    *first.borrow_mut() = Link_39 {
        next: (first.as_pointer()),
    };
    let second: Value<Link_39> = Rc::new(RefCell::new(Link_39 {
        next: (first.as_pointer()),
    }));
    let selector: Ptr<Ptr<Link_39>> = field_ptr!(first.as_pointer(), next);
    let mut selected: Ptr<Link_39> = ({
        match ({ (second.as_pointer()) }, {
            field_ptr!((selector.read()), next)
        }) {
            (__tmp_97, __tmp_98) => __tmp_98.with_mut(|__tmp_98| {
                (*__tmp_98) = __tmp_97;
                (*__tmp_98).clone()
            }),
        }
    });
    printf!(
        b"%d %d\n",
        (({ (selected).clone() } == { (second.as_pointer()) }) as i32),
        (({ { (*first.borrow()).next.clone() } } == { (second.as_pointer()) }) as i32)
    );
    object!(mut values, (CxxVector<i32>), |values| CxxVector::construct(
        (values),
        ((1_usize), (10))
    ));
    printf!(
        b"%d\n",
        ({
            observe_30(
                {
                    match ({ 99 }, { (values).element((0_usize)) }) {
                        (__tmp_99, __tmp_100) => __tmp_100.with_mut(|__tmp_100| {
                            (*__tmp_100) = __tmp_99;
                            (*__tmp_100)
                        }),
                    }
                },
                ((values).element((0_usize))),
            )
        })
    );
    printf!(
        b"%d\n",
        ({
            observe_30(
                {
                    match ({ 5 }, { (values).element((0_usize)) }) {
                        (__tmp_101, __tmp_102) => __tmp_102.with_mut(|__tmp_102| {
                            (*__tmp_102) = (*__tmp_102) + __tmp_101;
                            (*__tmp_102)
                        }),
                    }
                },
                ((values).element((0_usize))),
            )
        })
    );
}
thread_local!(
    static promoted_36: Value<i16> = Rc::new(RefCell::new(10_i16));
);
thread_local!(
    static flag_37: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Record_38 {
    #[offset(0)]
    pub value: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Link_39 {
    #[offset(0)]
    #[byte_size(8)]
    pub next: Ptr<Link_39>,
}
thread_local!(
    pub static selected_values_40: Value<Box<[u32]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([0_u32, 20_u32, 30_u32])));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct IndexedBinding {}
impl IndexedBinding {
    pub fn get_1_0(this: LvalueRef<Self>) -> LvalueRef<u32> {
        let this = this.as_pointer();
        return LvalueRef::bind(selected_values_40.with(|v| v.decay()).offset(
            ({
                let __idx0 = (0) as usize;
                selected_values_40.with(|rc| rc.borrow()[__idx0])
            }),
        ));
    }
}
pub fn test_binding_41() {
    let owner: Value<IndexedBinding> = Rc::new(RefCell::new(<IndexedBinding>::default()));
    let __decomp_42: Ptr<IndexedBinding> = owner.as_pointer();
    let value: Ptr<u32> =
        ({ IndexedBinding::get_1_0(LvalueRef::bind((__decomp_42).clone())) }).as_pointer();
    let mut result: u32 = ({
        match ({ 1_u32 }, {
            ({ IndexedBinding::get_1_0(LvalueRef::bind((__decomp_42).clone())) }).as_pointer()
        }) {
            (__tmp_103, __tmp_104) => __tmp_104.with_mut(|__tmp_104| {
                (*__tmp_104) = (*__tmp_104).wrapping_add(__tmp_103);
                (*__tmp_104)
            }),
        }
    });
    printf!(
        b"binding compound %u %u\n",
        result,
        ({
            let __idx0 = (0) as usize;
            selected_values_40.with(|rc| rc.borrow()[__idx0])
        })
    );
}
thread_local!(
    pub static initializer_target_43: Value<u32> = Rc::new(RefCell::new(10_u32));
);
pub fn mutate_initializer_44() -> u32 {
    initializer_target_43.with(|rc| *rc.borrow_mut() = 20_u32);
    return 1_u32;
}
thread_local!(
    pub static initializer_result_45: Value<u32> = Rc::new(RefCell::new(
        ({
            let __tmp_105 = ({ mutate_initializer_44() });
            {
                let __rhs = {
                    initializer_target_43
                        .with(|rc| *rc.borrow())
                        .wrapping_add(__tmp_105)
                };
                initializer_target_43.with(|rc| *rc.borrow_mut() = __rhs)
            };
            initializer_target_43.with(|rc| *rc.borrow())
        }),
    ));
);
pub fn test_alias_scopes_46(parameter: i16) {
    let parameter: Value<i16> = Rc::new(RefCell::new(parameter));
    let mut p: Ptr<i16> = (parameter.as_pointer());
    let mut result: i16 = ({
        let __tmp_106 = {
            p.write((-1_i32 as i16));
            0.5_f64
        };
        (*parameter.borrow_mut()) = { (((*parameter.borrow()) as f64) + __tmp_106) as i16 };
        (*parameter.borrow())
    });
    printf!(
        b"parameter %d %d\n",
        (result as i32),
        ((*parameter.borrow()) as i32)
    );
    let local: Value<i16> = Rc::new(RefCell::new(10_i16));
    let mutate: Value<FnPtr<fn() -> f64>> = Rc::new(RefCell::new(lambda!(
        {
            let local: Ptr<i16> = local.as_pointer();
        },
        || -> f64 {
            local.write((-1_i32 as i16));
            return 0.5_f64;
        }
    )));
    result = ({
        let __tmp_107 = ({ (*mutate.borrow()).call() });
        (*local.borrow_mut()) = { (((*local.borrow()) as f64) + __tmp_107) as i16 };
        (*local.borrow())
    });
    printf!(
        b"capture %d %d\n",
        (result as i32),
        ((*local.borrow()) as i32)
    );
    printf!(
        b"initializer %u %u\n",
        initializer_result_45.with(|rc| *rc.borrow()),
        initializer_target_43.with(|rc| *rc.borrow())
    );
}
pub fn test_boxed_array_47() {
    let a: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([0_u32, 20_u32, 30_u32])));
    let mut p: Ptr<u32> = a.decay();
    let mut i: i32 = 0;
    let mut result: u32 = ({
        match ({ 1_u32 }, {
            a.decay().offset((*a.borrow())[(i.postfix_inc()) as usize])
        }) {
            (__tmp_108, __tmp_109) => __tmp_109.with_mut(|__tmp_109| {
                (*__tmp_109) = (*__tmp_109).wrapping_add(__tmp_108);
                (*__tmp_109)
            }),
        }
    });
    printf!(
        b"boxed compound %d %d %d %d\n",
        i,
        (result as i32),
        ((*a.borrow())[(0) as usize] as i32),
        ((p.read()) as i32)
    );
    (*a.borrow_mut())[(0) as usize] = 0_u32;
    i = 0;
    result = ({
        match ({ 1_u32 }, {
            a.decay().offset((*a.borrow())[(i.postfix_inc()) as usize])
        }) {
            (__tmp_110, __tmp_111) => __tmp_111.with_mut(|__tmp_111| {
                (*__tmp_111) = __tmp_110;
                (*__tmp_111)
            }),
        }
    });
    printf!(
        b"boxed simple %d %d %d %d\n",
        i,
        (result as i32),
        ((*a.borrow())[(0) as usize] as i32),
        ((p.read()) as i32)
    );
    result = ({
        match ({ 1_u32 }, {
            saved_48.with(|v| v.decay()).offset(
                ({
                    let __idx0 = (0) as usize;
                    saved_48.with(|rc| rc.borrow()[__idx0])
                }),
            )
        }) {
            (__tmp_112, __tmp_113) => __tmp_113.with_mut(|__tmp_113| {
                (*__tmp_113) = (*__tmp_113).wrapping_add(__tmp_112);
                (*__tmp_113)
            }),
        }
    });
    printf!(
        b"static array %d %d\n",
        (result as i32),
        (({
            let __idx0 = (0) as usize;
            saved_48.with(|rc| rc.borrow()[__idx0])
        }) as i32)
    );
}
pub fn test_boxed_array_49() {
    let a: Value<Box<[i16]>> = Rc::new(RefCell::new(Box::<[_]>::from([0_i16, 20_i16, 30_i16])));
    let mut p: Ptr<i16> = a.decay();
    let mut i: i32 = 0;
    let mut result: i16 = ({
        match ({ 1 }, {
            a.decay().offset((*a.borrow())[(i.postfix_inc()) as usize])
        }) {
            (__tmp_114, __tmp_115) => __tmp_115.with_mut(|__tmp_115| {
                (*__tmp_115) = (((*__tmp_115) as i32) + __tmp_114) as i16;
                (*__tmp_115)
            }),
        }
    });
    printf!(
        b"boxed compound %d %d %d %d\n",
        i,
        (result as i32),
        ((*a.borrow())[(0) as usize] as i32),
        ((p.read()) as i32)
    );
    (*a.borrow_mut())[(0) as usize] = 0_i16;
    i = 0;
    result = ({
        match ({ 1_i16 }, {
            a.decay().offset((*a.borrow())[(i.postfix_inc()) as usize])
        }) {
            (__tmp_116, __tmp_117) => __tmp_117.with_mut(|__tmp_117| {
                (*__tmp_117) = __tmp_116;
                (*__tmp_117)
            }),
        }
    });
    printf!(
        b"boxed simple %d %d %d %d\n",
        i,
        (result as i32),
        ((*a.borrow())[(0) as usize] as i32),
        ((p.read()) as i32)
    );
    result = ({
        match ({ 1 }, {
            saved_50.with(|v| v.decay()).offset(
                ({
                    let __idx0 = (0) as usize;
                    saved_50.with(|rc| rc.borrow()[__idx0])
                }),
            )
        }) {
            (__tmp_118, __tmp_119) => __tmp_119.with_mut(|__tmp_119| {
                (*__tmp_119) = (((*__tmp_119) as i32) + __tmp_118) as i16;
                (*__tmp_119)
            }),
        }
    });
    printf!(
        b"static array %d %d\n",
        (result as i32),
        (({
            let __idx0 = (0) as usize;
            saved_50.with(|rc| rc.borrow()[__idx0])
        }) as i32)
    );
}
thread_local!(
    static saved_48: Value<Box<[u32]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([0_u32, 20_u32, 30_u32])));
);
thread_local!(
    static saved_50: Value<Box<[i16]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([0_i16, 20_i16, 30_i16])));
);
thread_local!(
    pub static global_array_51: Value<Box<[u32]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([0_u32, 20_u32, 30_u32])));
);
thread_local!(
    pub static global_rows_52: Value<Box<[Box<[u32]>]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([
            Box::<[_]>::from([0_u32, 10_u32]),
            Box::<[_]>::from([20_u32, 30_u32]),
        ])));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(12)]
pub struct IndexedMember {
    #[offset(0)]
    pub key: i32,
    #[offset(4)]
    pub value: u32,
    #[offset(8)]
    pub promoted: i16,
}
thread_local!(
    pub static global_members_53: Value<Box<[IndexedMember]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([
            IndexedMember {
                key: 0,
                value: 10_u32,
                promoted: 10_i16,
            },
            IndexedMember {
                key: 1,
                value: 20_u32,
                promoted: 20_i16,
            },
        ])));
);
pub fn test_local_members_54() {
    let a: Value<Box<[IndexedMember]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        IndexedMember {
            key: 0,
            value: 10_u32,
            promoted: 10_i16,
        },
        IndexedMember {
            key: 1,
            value: 20_u32,
            promoted: 20_i16,
        },
    ])));
    let mut p: Ptr<IndexedMember> = a.decay();
    let mut i: i32 = 0;
    let mut result: u32 = ({
        match ({ 1_u32 }, {
            field_ptr!(
                a.decay()
                    .offset({ (*a.borrow())[(i.postfix_inc()) as usize].key }),
                value
            )
        }) {
            (__tmp_120, __tmp_121) => __tmp_121.with_mut(|__tmp_121| {
                (*__tmp_121) = (*__tmp_121).wrapping_add(__tmp_120);
                (*__tmp_121)
            }),
        }
    });
    printf!(
        b"member unsigned %d %u %u %u\n",
        i,
        result,
        { (*a.borrow())[(0) as usize].value },
        { (*a.borrow())[(1) as usize].value }
    );
    i = 0;
    {
        match ({ 1 }, {
            field_ptr!(
                a.decay()
                    .offset({ (*a.borrow())[(i.postfix_inc()) as usize].key }),
                promoted
            )
        }) {
            (__tmp_122, __tmp_123) => __tmp_123.with_mut(|__tmp_123| {
                (*__tmp_123) = (((*__tmp_123) as i32) + __tmp_122) as i16;
            }),
        }
    };
    printf!(
        b"member promoted %d %d %d\n",
        i,
        ({ (*a.borrow())[(0) as usize].promoted } as i32),
        ({ (*a.borrow())[(1) as usize].promoted } as i32)
    );
    i = 0;
    result = ({
        match ({ 99_u32 }, {
            field_ptr!(
                a.decay()
                    .offset({ (*a.borrow())[(i.postfix_inc()) as usize].key }),
                value
            )
        }) {
            (__tmp_124, __tmp_125) => __tmp_125.with_mut(|__tmp_125| {
                (*__tmp_125) = __tmp_124;
                (*__tmp_125)
            }),
        }
    });
    printf!(
        b"member simple %d %u %u %u\n",
        i,
        result,
        { (*a.borrow())[(0) as usize].value },
        { (*a.borrow())[(1) as usize].value }
    );
    printf!(b"member alias %u\n", p.with(|__s| __s.value));
}
pub fn test_global_members_55() {
    let mut i: i32 = 0;
    let mut result: u32 = ({
        match ({ 1_u32 }, {
            field_ptr!(
                global_members_53.with(|v| v.decay()).offset({
                    ({
                        let __idx0 = (i.postfix_inc()) as usize;
                        global_members_53.with(|rc| rc.borrow()[__idx0])
                    })
                    .key
                }),
                value
            )
        }) {
            (__tmp_126, __tmp_127) => __tmp_127.with_mut(|__tmp_127| {
                (*__tmp_127) = (*__tmp_127).wrapping_add(__tmp_126);
                (*__tmp_127)
            }),
        }
    });
    printf!(
        b"member unsigned %d %u %u %u\n",
        i,
        result,
        {
            ({
                let __idx0 = (0) as usize;
                global_members_53.with(|rc| rc.borrow()[__idx0])
            })
            .value
        },
        {
            ({
                let __idx0 = (1) as usize;
                global_members_53.with(|rc| rc.borrow()[__idx0])
            })
            .value
        }
    );
    i = 0;
    {
        match ({ 1 }, {
            field_ptr!(
                global_members_53.with(|v| v.decay()).offset({
                    ({
                        let __idx0 = (i.postfix_inc()) as usize;
                        global_members_53.with(|rc| rc.borrow()[__idx0])
                    })
                    .key
                }),
                promoted
            )
        }) {
            (__tmp_128, __tmp_129) => __tmp_129.with_mut(|__tmp_129| {
                (*__tmp_129) = (((*__tmp_129) as i32) + __tmp_128) as i16;
            }),
        }
    };
    printf!(
        b"member promoted %d %d %d\n",
        i,
        ({
            ({
                let __idx0 = (0) as usize;
                global_members_53.with(|rc| rc.borrow()[__idx0])
            })
            .promoted
        } as i32),
        ({
            ({
                let __idx0 = (1) as usize;
                global_members_53.with(|rc| rc.borrow()[__idx0])
            })
            .promoted
        } as i32)
    );
    i = 0;
    result = ({
        match ({ 99_u32 }, {
            field_ptr!(
                global_members_53.with(|v| v.decay()).offset({
                    ({
                        let __idx0 = (i.postfix_inc()) as usize;
                        global_members_53.with(|rc| rc.borrow()[__idx0])
                    })
                    .key
                }),
                value
            )
        }) {
            (__tmp_130, __tmp_131) => __tmp_131.with_mut(|__tmp_131| {
                (*__tmp_131) = __tmp_130;
                (*__tmp_131)
            }),
        }
    });
    printf!(
        b"member simple %d %u %u %u\n",
        i,
        result,
        {
            ({
                let __idx0 = (0) as usize;
                global_members_53.with(|rc| rc.borrow()[__idx0])
            })
            .value
        },
        {
            ({
                let __idx0 = (1) as usize;
                global_members_53.with(|rc| rc.borrow()[__idx0])
            })
            .value
        }
    );
}
pub fn test_static_members_56() {
    let mut i: i32 = 0;
    let mut result: u32 = ({
        match ({ 1_u32 }, {
            field_ptr!(
                a_57.with(|v| v.decay()).offset({
                    ({
                        let __idx0 = (i.postfix_inc()) as usize;
                        a_57.with(|rc| rc.borrow()[__idx0])
                    })
                    .key
                }),
                value
            )
        }) {
            (__tmp_132, __tmp_133) => __tmp_133.with_mut(|__tmp_133| {
                (*__tmp_133) = (*__tmp_133).wrapping_add(__tmp_132);
                (*__tmp_133)
            }),
        }
    });
    printf!(
        b"member unsigned %d %u %u %u\n",
        i,
        result,
        {
            ({
                let __idx0 = (0) as usize;
                a_57.with(|rc| rc.borrow()[__idx0])
            })
            .value
        },
        {
            ({
                let __idx0 = (1) as usize;
                a_57.with(|rc| rc.borrow()[__idx0])
            })
            .value
        }
    );
    i = 0;
    {
        match ({ 1 }, {
            field_ptr!(
                a_57.with(|v| v.decay()).offset({
                    ({
                        let __idx0 = (i.postfix_inc()) as usize;
                        a_57.with(|rc| rc.borrow()[__idx0])
                    })
                    .key
                }),
                promoted
            )
        }) {
            (__tmp_134, __tmp_135) => __tmp_135.with_mut(|__tmp_135| {
                (*__tmp_135) = (((*__tmp_135) as i32) + __tmp_134) as i16;
            }),
        }
    };
    printf!(
        b"member promoted %d %d %d\n",
        i,
        ({
            ({
                let __idx0 = (0) as usize;
                a_57.with(|rc| rc.borrow()[__idx0])
            })
            .promoted
        } as i32),
        ({
            ({
                let __idx0 = (1) as usize;
                a_57.with(|rc| rc.borrow()[__idx0])
            })
            .promoted
        } as i32)
    );
    i = 0;
    result = ({
        match ({ 99_u32 }, {
            field_ptr!(
                a_57.with(|v| v.decay()).offset({
                    ({
                        let __idx0 = (i.postfix_inc()) as usize;
                        a_57.with(|rc| rc.borrow()[__idx0])
                    })
                    .key
                }),
                value
            )
        }) {
            (__tmp_136, __tmp_137) => __tmp_137.with_mut(|__tmp_137| {
                (*__tmp_137) = __tmp_136;
                (*__tmp_137)
            }),
        }
    });
    printf!(
        b"member simple %d %u %u %u\n",
        i,
        result,
        {
            ({
                let __idx0 = (0) as usize;
                a_57.with(|rc| rc.borrow()[__idx0])
            })
            .value
        },
        {
            ({
                let __idx0 = (1) as usize;
                a_57.with(|rc| rc.borrow()[__idx0])
            })
            .value
        }
    );
}
thread_local!(
    static a_57: Value<Box<[IndexedMember]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        IndexedMember {
            key: 0,
            value: 10_u32,
            promoted: 10_i16,
        },
        IndexedMember {
            key: 1,
            value: 20_u32,
            promoted: 20_i16,
        },
    ])));
);
thread_local!(
    pub static scoped_values_58: Value<Box<[u32]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([10_u32, 20_u32])));
);
thread_local!(
    pub static scoped_pointers_59: Value<Box<[Ptr<u32>]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([
            scoped_values_58.with(|v| v.decay())
        ])));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct PointerSelector {
    #[offset(0)]
    #[byte_size(8)]
    pub ptr: Ptr<u32>,
}
thread_local!(
    pub static scoped_record_60: Value<PointerSelector> = Rc::new(RefCell::new(PointerSelector {
        ptr: scoped_values_58.with(|v| v.decay()),
    }));
);
pub fn test_scoped_pointer_selectors_61() {
    let mut i: i32 = 0;
    let mut j: i32 = 1;
    let mut a: u32 = ({
        elem!(
            ({
                let __idx0 = (i) as usize;
                scoped_pointers_59.with(|rc| rc.borrow()[__idx0].clone())
            }),
            j
        )
        .write(3_u32);
        (elem!(
            ({
                let __idx0 = (i) as usize;
                scoped_pointers_59.with(|rc| rc.borrow()[__idx0].clone())
            }),
            j
        )
        .read())
    });
    let mut b: u32 = ({
        elem!(
            ({
                let __idx0 = (i) as usize;
                saved_62.with(|rc| rc.borrow()[__idx0].clone())
            }),
            j
        )
        .write(4_u32);
        (elem!(
            ({
                let __idx0 = (i) as usize;
                saved_62.with(|rc| rc.borrow()[__idx0].clone())
            }),
            j
        )
        .read())
    });
    let mut c: u32 = ({
        elem!(
            { (*scoped_record_60.with(Value::clone).borrow()).ptr.clone() },
            j
        )
        .write(5_u32);
        (elem!(
            { (*scoped_record_60.with(Value::clone).borrow()).ptr.clone() },
            j
        )
        .read())
    });
    let mut d: u32 = ({
        elem!(
            { (*saved_record_63.with(Value::clone).borrow()).ptr.clone() },
            j
        )
        .write(6_u32);
        (elem!(
            { (*saved_record_63.with(Value::clone).borrow()).ptr.clone() },
            j
        )
        .read())
    });
    printf!(
        b"scoped pointers %u %u %u %u %u\n",
        a,
        b,
        c,
        d,
        ({
            let __idx0 = (j) as usize;
            scoped_values_58.with(|rc| rc.borrow()[__idx0])
        })
    );
}
thread_local!(
    static saved_62: Value<Box<[Ptr<u32>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        scoped_values_58.with(|v| v.decay()),
    ])));
);
thread_local!(
    static saved_record_63: Value<PointerSelector> = Rc::new(RefCell::new(PointerSelector {
        ptr: scoped_values_58.with(|v| v.decay()),
    }));
);
pub fn test_stable_containers_64() {
    let k: Value<i32> = Rc::new(RefCell::new(1));
    let mut key: u8 = 3_u8;
    object!(mut buf, (CxxVector<u8>), |buf| CxxVector::construct(
        (buf),
        ((2_usize), (10_u8))
    ));
    {
        match ({ (key as i32) }, {
            (buf).element(({ ((*k.borrow()) as usize) }))
        }) {
            (__tmp_138, __tmp_139) => __tmp_139.with_mut(|__tmp_139| {
                (*__tmp_139) = (((*__tmp_139) as i32) ^ __tmp_138) as u8;
            }),
        }
    };
    let a: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[u32]>::from(([10_u32, 20_u32]))));
    (*a.borrow_mut())[((*k.borrow()) as usize)] =
        { ({ (*a.borrow())[((*k.borrow()) as usize)] }).wrapping_add((1_u32 as u32)) };
    let s: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"ab")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_s = DestroyGuard::new(&s);
    (*s.borrow_mut())[((*k.borrow()) as usize)] =
        { (({ (*s.borrow())[((*k.borrow()) as usize)] } as i32) + 1) as i8 };
    object!(owner, (Counts_65), |owner| {
        CxxVector::construct(
            (field_ptr!(owner.clone(), counts)),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([10_u32, 20_u32])))).decay()),
                2,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        );
    });
    {
        match ({ 1_u32 }, {
            ({ ((*owner.borrow()).counts).element(({ ((*k.borrow()) as usize) })) })
        }) {
            (__tmp_140, __tmp_141) => __tmp_141.with_mut(|__tmp_141| {
                (*__tmp_141) = (*__tmp_141).wrapping_add(__tmp_140);
            }),
        }
    };
    object!(mut v, (CxxVector<i32>), |v| CxxVector::construct(
        (v),
        ((2_usize), (10))
    ));
    object!(vector_values, (CxxVector<u32>), |vector_values| {
        CxxVector::construct((vector_values.clone()), ((2_usize), (10_u32)))
    });
    let vr: Ptr<CxxVector<u32>> = vector_values.as_pointer();
    {
        match ({ 1_u32 }, {
            ({ (*vr.upgrade().deref()).element(({ ((*k.borrow()) as usize) })) })
        }) {
            (__tmp_142, __tmp_143) => __tmp_143.with_mut(|__tmp_143| {
                (*__tmp_143) = (*__tmp_143).wrapping_add(__tmp_142);
            }),
        }
    };
    object!(mut ps, (CxxVector<Pair_66>), |ps| CxxVector::construct(
        (ps),
        ((2_usize), (Pair_66 { u: 10_u32, f: 20 }))
    ));
    {
        match ({ 1_u32 }, {
            field_ptr!((ps).element(({ ((*k.borrow()) as usize) })), u)
        }) {
            (__tmp_144, __tmp_145) => __tmp_145.with_mut(|__tmp_145| {
                (*__tmp_145) = (*__tmp_145).wrapping_add(__tmp_144);
            }),
        }
    };
    let mut compound: i32 = ({
        match ({ 1 }, { (v).element(({ ((*k.borrow()) as usize) })) }) {
            (__tmp_146, __tmp_147) => __tmp_147.with_mut(|__tmp_147| {
                (*__tmp_147) = (*__tmp_147) + __tmp_146;
                (*__tmp_147)
            }),
        }
    });
    let mut simple: i32 = ({
        match ({ 2 }, { (v).element(({ ((*k.borrow()) as usize) })) }) {
            (__tmp_148, __tmp_149) => __tmp_149.with_mut(|__tmp_149| {
                (*__tmp_149) = __tmp_148;
                (*__tmp_149)
            }),
        }
    });
    let mut member: i32 = ({
        match ({ 4 }, {
            field_ptr!((ps).element(({ ((*k.borrow()) as usize) })), f)
        }) {
            (__tmp_150, __tmp_151) => __tmp_151.with_mut(|__tmp_151| {
                (*__tmp_151) = __tmp_150;
                (*__tmp_151)
            }),
        }
    });
    object!(mut g, (CxxVector<CxxVector<i32>>), |g| {
        temporary!(__tmp_152: Value<CxxVector<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::construct(
            (g),
            (
                (2_usize),
                (temporary!(
                    __tmp_152,
                    CxxVector::construct((__tmp_152.as_pointer()), ((2_usize), (10)))
                ))
                .bind_lvalue_const(),
            ),
        )
    });
    let mut nested: i32 = ({
        match ({ 5 }, {
            ({
                (*(g)
                    .element(({ ((*k.borrow()) as usize) }))
                    .upgrade()
                    .deref())
                .element(({ ((*k.borrow()) as usize) }))
            })
        }) {
            (__tmp_153, __tmp_154) => __tmp_154.with_mut(|__tmp_154| {
                (*__tmp_154) = __tmp_153;
                (*__tmp_154)
            }),
        }
    });
    let row: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([10_u32, 20_u32])));
    let pointers: Value<Box<[Ptr<u32>]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([row.decay(), row.decay()])));
    let mut rows: Ptr<Ptr<u32>> = pointers.decay();
    let mut i: i32 = 0;
    let mut j: i32 = 1;
    let mut indirect: u32 = ({
        elem!((elem!(rows, i).read()), j).write(3_u32);
        (elem!((elem!(rows, i).read()), j).read())
    });
    printf!(
        b"containers %u %u %d %u %u %u %d %d %d %d %u\n",
        (((buf).element(({ ((*k.borrow()) as usize) })).read()) as u32),
        { (*a.borrow())[((*k.borrow()) as usize)] },
        ({ (*s.borrow())[((*k.borrow()) as usize)] } as i32),
        (({ ((*owner.borrow()).counts).element(({ ((*k.borrow()) as usize) })) }).read()),
        (({ (*vr.upgrade().deref()).element(({ ((*k.borrow()) as usize) })) }).read()),
        (ps).element(({ ((*k.borrow()) as usize) }))
            .with(|__s| __s.u),
        compound,
        simple,
        member,
        nested,
        indirect
    );
    let it: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v).begin()));
    let mut iterator_value: u32 = (({
        match ({ 1_u32 }, {
            (Indirection::indirection((it.as_pointer()).bind_lvalue_const())).as_pointer()
        }) {
            (__tmp_155, __tmp_156) => __tmp_156.with_mut(|__tmp_156| {
                (*__tmp_156) = (((*__tmp_156) as u32).wrapping_add(__tmp_155)) as i32;
                (*__tmp_156)
            }),
        }
    }) as u32);
    object!(m, std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___::constructor_1());
    (( { std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ :: operator_index_3 ( LvalueRef::bind(m .as_pointer() ) , LvalueRef ::bind ( k .as_pointer() ) , ) } ) ).as_pointer() .write( 10_u32 ) ;
    let mut mapped_value: u32 = ({
        match ({ 1_u32 }, {
            (( { std_map_int__unsigned_int__std_less_int___std_allocator_std_pair_const_int__unsigned_int___ :: operator_index_3 ( LvalueRef::bind(m .as_pointer() ) , LvalueRef ::bind ( k .as_pointer() ) , ) } ) ).as_pointer()
        }) {
            (__tmp_157, __tmp_158) => __tmp_158.with_mut(|__tmp_158| {
                (*__tmp_158) = (*__tmp_158).wrapping_add(__tmp_157);
                (*__tmp_158)
            }),
        }
    });
    printf!(b"nonflat values %u %u\n", iterator_value, mapped_value);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct Counts_65 {
    #[offset(0)]
    #[byte_size(24)]
    pub counts: CxxVector<u32>,
}
impl Counts_65 {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Counts_65>) {
        let _a0 = _a0.as_pointer();
        CxxVector::construct(
            (field_ptr!(this, counts)),
            ((field_ptr!(_a0, counts)).bind_rvalue(),),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        CxxVector::construct((field_ptr!(this, counts)), ());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Pair_66 {
    #[offset(0)]
    pub u: u32,
    #[offset(4)]
    pub f: i32,
}
pub fn test_library_call_67() {
    let n: Value<i32> = Rc::new(RefCell::new(0));
    let mut p: Ptr<i32> = (n.as_pointer());
    (*n.borrow_mut()) = ((({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"library call")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().with_mut(|__f| __f.write(&__bytes)) == __bytes.len() {
            true => 0,
            false => -1,
        }
    } >= 0) as i32)
        + 1);
    printf!(b"library call %d\n", (p.read()));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_stable_containers_64() });
    ({ test_scoped_pointer_selectors_61() });
    let a: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([10, 20])));
    let mut index: i32 = 1;
    let mut value: i32 = ({
        (*a.borrow_mut())[(index) as usize] = 99;
        (*a.borrow())[(index) as usize]
    });
    printf!(
        b"stable index %d %d %d %d\n",
        index,
        value,
        (*a.borrow())[(0) as usize],
        (*a.borrow())[(1) as usize]
    );
    value = ({
        (*a.borrow_mut())[(index - 1) as usize] = 42;
        (*a.borrow())[(index - 1) as usize]
    });
    printf!(
        b"stable arithmetic %d %d %d\n",
        value,
        (*a.borrow())[(0) as usize],
        (*a.borrow())[(1) as usize]
    );
    let mut selector: Index_68 = Index_68 { value: 1 };
    value = ({
        (*a.borrow_mut())[(selector.value) as usize] = 88;
        (*a.borrow())[(selector.value) as usize]
    });
    let rows: Value<Box<[Box<[i32]>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Box::<[_]>::from([1, 2]),
        Box::<[_]>::from([3, 4]),
    ])));
    let mut row_value: i32 = ({
        (*rows.borrow_mut())[(index) as usize][(index) as usize] = 55;
        (*rows.borrow())[(index) as usize][(index) as usize]
    });
    printf!(
        b"stable composite %d %d %d\n",
        value,
        (*a.borrow())[(1) as usize],
        row_value
    );
    let alias: Ptr<i32> = a.decay().offset(0);
    alias.write(0);
    value = ({
        match ({ 1 }, { a.decay().offset((alias.read())) }) {
            (__tmp_159, __tmp_160) => __tmp_160.with_mut(|__tmp_160| {
                (*__tmp_160) = __tmp_159;
                (*__tmp_160)
            }),
        }
    });
    printf!(
        b"aliased index %d %d %d\n",
        value,
        (*a.borrow())[(0) as usize],
        (*a.borrow())[(1) as usize]
    );
    let mut pointer: Ptr<i32> = a.decay();
    let reference: Ptr<i32> = a.decay();
    value = ({
        elem!(pointer, index).write(66);
        (elem!(pointer, index).read())
    });
    let mut reference_value: i32 = ({
        elem!(reference, index).write(77);
        (elem!(reference, index).read())
    });
    let mut deref_value: i32 = ({
        pointer.write(55);
        (pointer.read())
    });
    printf!(
        b"stable indirect %d %d %d %d %d\n",
        value,
        reference_value,
        deref_value,
        (*a.borrow())[(0) as usize],
        (*a.borrow())[(1) as usize]
    );
    let mut indices: [i32; 2] = [1, 0];
    value = ({
        elem!(pointer, selector.value).write(55);
        (elem!(pointer, selector.value).read())
    });
    reference_value = ({
        elem!(reference, indices[(0) as usize]).write(44);
        (elem!(reference, indices[(0) as usize]).read())
    });
    deref_value = ({
        (pointer.offset((selector.value) as isize)).write(33);
        ((pointer.offset((selector.value) as isize)).read())
    });
    printf!(
        b"aggregate selectors %d %d %d %d\n",
        value,
        reference_value,
        deref_value,
        (*a.borrow())[(1) as usize]
    );
    let mut owner: Owner_69 = Owner_69 {
        values: Box::<[_]>::from([0, 20]),
        index: 0,
    };
    value = ({
        match (
            { 1 },
            &mut (owner.values[(owner.values[(0) as usize]) as usize]),
        ) {
            (__tmp_161, __tmp_162) => {
                (*__tmp_162) = __tmp_161;
                (*__tmp_162)
            }
        }
    });
    reference_value = ({
        owner.values[(owner.index) as usize] = 11;
        owner.values[(owner.index) as usize]
    });
    printf!(
        b"owner selectors %d %d %d %d\n",
        value,
        reference_value,
        owner.values[(0) as usize],
        owner.values[(1) as usize]
    );
    let alias_selector: Value<Index_68> = Rc::new(RefCell::new(Index_68 { value: 0 }));
    let mut member_alias: Ptr<i32> = (field_ptr!(alias_selector.as_pointer(), value));
    value = ({
        match ({ 1 }, {
            member_alias.offset(({ (*alias_selector.borrow()).value }) as isize)
        }) {
            (__tmp_163, __tmp_164) => __tmp_164.with_mut(|__tmp_164| {
                (*__tmp_164) = __tmp_163;
                (*__tmp_164)
            }),
        }
    });
    printf!(b"member alias %d %d\n", value, {
        (*alias_selector.borrow()).value
    });
    let self_index: Value<i32> = Rc::new(RefCell::new(0));
    let mut self_: Ptr<i32> = (self_index.as_pointer());
    value = ({
        match ({ 1 }, { self_.offset((*self_index.borrow()) as isize) }) {
            (__tmp_165, __tmp_166) => __tmp_166.with_mut(|__tmp_166| {
                (*__tmp_166) = __tmp_165;
                (*__tmp_166)
            }),
        }
    });
    printf!(b"aliased indirect %d %d\n", value, (*self_index.borrow()));
    let captured_index: Value<i32> = Rc::new(RefCell::new(0));
    let captured_pointer: Value<Ptr<i32>> = Rc::new(RefCell::new((captured_index.as_pointer())));
    let assign_captured: Value<FnPtr<fn() -> i32>> = Rc::new(RefCell::new(lambda!(
        {
            let captured_pointer: Ptr<Ptr<i32>> = captured_pointer.as_pointer();
            let captured_index: Ptr<i32> = captured_index.as_pointer();
        },
        || -> i32 {
            return ({
                match ({ 10000 }, {
                    (captured_pointer.read()).offset((captured_index.read()) as isize)
                }) {
                    (__tmp_167, __tmp_168) => __tmp_168.with_mut(|__tmp_168| {
                        (*__tmp_168) = __tmp_167;
                        (*__tmp_168)
                    }),
                }
            });
        }
    )));
    value = ({ (*assign_captured.borrow()).call() });
    printf!(
        b"captured indirect %d %d\n",
        value,
        (*captured_index.borrow())
    );
    ({ test_local_members_54() });
    ({ test_global_members_55() });
    ({ test_static_members_56() });
    ({ test_reference_members_11() });
    ({ test_reference_members_13() });
    ({ test_reference_members_15() });
    ({ test_pointer_elements_17() });
    ({ test_reference_pointer_19() });
    ({ test_reference_subfields_21() });
    ({ test_reference_subfields_24() });
    ({ test_captured_alias_27() });
    ({ test_6() });
    ({ test_7() });
    ({ test_8() });
    ({ test_comma_9() });
    ({ test_comma_10() });
    let values: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([10_u32, 20_u32])));
    let ref_: Ptr<u32> = values.decay();
    let mut i: i32 = 0;
    let mut result: u32 = ({
        match ({ 5_u32 }, {
            {
                i.prefix_inc();
                (ref_).clone()
            }
            .offset((0) as isize)
        }) {
            (__tmp_169, __tmp_170) => __tmp_170.with_mut(|__tmp_170| {
                (*__tmp_170) = (*__tmp_170).wrapping_add(__tmp_169);
                (*__tmp_170)
            }),
        }
    });
    printf!(
        b"array reference %d %u %u\n",
        i,
        result,
        (*values.borrow())[(0) as usize]
    );
    ({ test_borrows_35() });
    ({ test_binding_41() });
    ({ test_library_call_67() });
    ({ test_alias_scopes_46(10_i16) });
    ({ test_boxed_array_47() });
    ({ test_boxed_array_49() });
    let mut global_result: u32 = ({
        match ({ 1_u32 }, {
            global_array_51.with(|v| v.decay()).offset(
                ({
                    let __idx0 = (0) as usize;
                    global_array_51.with(|rc| rc.borrow()[__idx0])
                }),
            )
        }) {
            (__tmp_171, __tmp_172) => __tmp_172.with_mut(|__tmp_172| {
                (*__tmp_172) = (*__tmp_172).wrapping_add(__tmp_171);
                (*__tmp_172)
            }),
        }
    });
    printf!(
        b"global array %u %u\n",
        global_result,
        ({
            let __idx0 = (0) as usize;
            global_array_51.with(|rc| rc.borrow()[__idx0])
        })
    );
    i = 0;
    result = ({
        match ({ 1_u32 }, {
            global_rows_52
                .with(|v| v.decay())
                .offset(
                    ({
                        let __idx0 = (i.postfix_inc()) as usize;
                        let __idx1 = (0) as usize;
                        global_rows_52.with(|rc| rc.borrow()[__idx0][__idx1])
                    }),
                )
                .decay()
                .offset(0)
        }) {
            (__tmp_173, __tmp_174) => __tmp_174.with_mut(|__tmp_174| {
                (*__tmp_174) = (*__tmp_174).wrapping_add(__tmp_173);
                (*__tmp_174)
            }),
        }
    });
    printf!(
        b"nested array %d %u %u %u\n",
        i,
        result,
        ({
            let __idx0 = (0) as usize;
            let __idx1 = (0) as usize;
            global_rows_52.with(|rc| rc.borrow()[__idx0][__idx1])
        }),
        ({
            let __idx0 = (1) as usize;
            let __idx1 = (0) as usize;
            global_rows_52.with(|rc| rc.borrow()[__idx0][__idx1])
        })
    );
    return 0;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Index_68 {
    #[offset(0)]
    pub value: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(12)]
pub struct Owner_69 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(2)]
    pub values: Box<[i32]>,
    #[offset(8)]
    pub index: i32,
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_
{
    type IndirectionResult = LvalueRef<(Value<i32>, Value<u32>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<u32>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Pair_66 {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__unsigned_int___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Pair_66 {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = global_28.with(|_| ());
    let _ = global_record_31.with(|_| ());
    let _ = targets_33.with(|_| ());
    let _ = cursor_34.with(|_| ());
    let _ = selected_values_40.with(|_| ());
    let _ = initializer_target_43.with(|_| ());
    let _ = initializer_result_45.with(|_| ());
    let _ = global_array_51.with(|_| ());
    let _ = global_rows_52.with(|_| ());
    let _ = global_members_53.with(|_| ());
    let _ = scoped_values_58.with(|_| ());
    let _ = scoped_pointers_59.with(|_| ());
    let _ = scoped_record_60.with(|_| ());
}
