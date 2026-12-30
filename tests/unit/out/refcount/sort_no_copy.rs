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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false__
{
    type DifferenceType = isize;
    type ValueType = (Value<Bag>, Value<i32>);
    type Pointer = Ptr<(Value<Bag>, Value<i32>)>;
    type Reference = LvalueRef<(Value<Bag>, Value<i32>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_Bag__int___true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_Bag__int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_Bag__int___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_Bag__int___true__
{
    type DifferenceType = isize;
    type ValueType = (Value<Bag>, Value<i32>);
    type Pointer = Ptr<(Value<Bag>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<Bag>, Value<i32>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_less_Bag_ {}
impl std_less_Bag_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Bag>>,
        b: LvalueRef<Const<Bag>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return ({ operator_lt_0(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_Bag__int_ {}
impl std___cpp2rust_key_of_map_Bag__int_ {
    pub fn key(value: LvalueRef<Const<(Value<Bag>, Value<i32>)>>) -> LvalueRef<Const<Bag>> {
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
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Bag__int____std_pair_const_Bag__int__
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_Bag__int__>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Bag__int____std_pair_const_Bag__int__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Bag__int____std_pair_const_Bag__int__ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_Bag__int__>::null() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Bag__int____std_pair_const_Bag__int__ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Bag__int____std_pair_const_Bag__int__ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Bag__int____std_pair_const_Bag__int__ > { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_Bag__int__ > = other.with(|__s| __s . __node_ .clone()) ;
;
;
field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_Bag__int__>::null() ) ;
{ let __p = this .with(|__s| __s . __node_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
field!(this , __node_) .write( (node ).clone() ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Bag__int____std_pair_const_Bag__int__ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); { let __p = this .with(|__s| __s . __node_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Bag__int____std_pair_const_Bag__int__ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Bag__int____std_pair_const_Bag__int__ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_Bag__int__>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(24)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Bag__int____std_pair_const_Bag__int___ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(8)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Bag__int____std_pair_const_Bag__int__ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Bag__int____std_pair_const_Bag__int___ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Bag__int____std_pair_const_Bag__int___ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Bag__int____std_pair_const_Bag__int__::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Bag__int____std_pair_const_Bag__int___ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Bag__int____std_pair_const_Bag__int___ { position : <std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_Bag__int____std_pair_const_Bag__int__ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_Bag__int__ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<(Value<Bag>, Value<i32>)>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_Bag__int__ {
    pub fn constructor_2_2(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped, key: RvalueRef<Bag>) {
        let key = key.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            Bag::constructor_3(
                (field_ptr!(this, value)).with(|__p| __p.0.as_pointer()),
                RvalueRef::bind((key).clone()),
            );
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(0_i32);
        };
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(64)]
pub struct std___cpp2rust_tree_node_std_pair_const_Bag__int__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(32)]
    pub value: (Value<Bag>, Value<i32>),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_Bag__int__ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tree_node_std_pair_const_Bag__int__>,
    ) -> Ptr<std___cpp2rust_tree_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_Bag__int__> for std___cpp2rust_tree_link {
    fn downcast(
        __p: Ptr<std___cpp2rust_tree_link>,
    ) -> Ptr<std___cpp2rust_tree_node_std_pair_const_Bag__int__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_Bag__int__>(offset_of_field!(
                std___cpp2rust_tree_node_std_pair_const_Bag__int__,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tree_node_std_pair_const_Bag__int__ {
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_tree_node_std_pair_const_Bag__int__>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __base).write(((*_a0.upgrade().deref()).__base).clone());
        Constructor::construct(
            (field_ptr!(this, value)),
            ((field_ptr!(_a0, value)).bind_lvalue_const(),),
        );
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_Bag__int__>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write(((*_a0.upgrade().deref()).__base).clone());
        Constructor::construct(
            (field_ptr!(this, value)),
            ((field_ptr!(_a0, value)).bind_rvalue(),),
        );
    }
}
pub fn __cpp2rust_tree_next_1(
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
pub fn __cpp2rust_tree_previous_2(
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
pub fn __cpp2rust_tree_replace_3(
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
pub fn __cpp2rust_tree_rotate_left_4(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.right.clone());
    field!(link, right).write(up.with(|__s| __s.left.clone()));
    if !((up.with(|__s| __s.left.clone())).is_null()) {
        field!(up.with(|__s| __s.left.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_3((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_5(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.left.clone());
    field!(link, left).write(up.with(|__s| __s.right.clone()));
    if !((up.with(|__s| __s.right.clone())).is_null()) {
        field!(up.with(|__s| __s.right.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_3((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_6(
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
                ({ __cpp2rust_tree_rotate_left_4((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_right_5((header).clone(), (grandparent).clone()) });
        } else {
            if ({ (link).clone() } == { parent.with(|__s| __s.left.clone()) }) {
                ({ __cpp2rust_tree_rotate_right_5((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_left_4((header).clone(), (grandparent).clone()) });
        }
    }
    field!(header.with(|__s| __s.parent.clone()), red).write(false);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<Bag>, Value<i32>)> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_Bag__int__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_pair_const_Bag__int__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<Bag>, Value<i32>)> {
        let this = this.const_cast();
        return (field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_Bag__int__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_pair_const_Bag__int__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_> {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_1(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_ =
            (*this.upgrade().deref()).clone();
        let __rhs = ({ __cpp2rust_tree_next_1(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_ {
    type DifferenceType = isize;
    type ValueType = (Value<Bag>, Value<i32>);
    type Pointer = Ptr<(Value<Bag>, Value<i32>)>;
    type Reference = LvalueRef<(Value<Bag>, Value<i32>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_ {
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_Bag__int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_Bag__int___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_Bag__int___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<Bag>, Value<i32>);
    type Pointer = Ptr<(Value<Bag>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<Bag>, Value<i32>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_eq_7(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_Bag_,
}
impl std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_Bag_ >::default() ); ( { std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___true_ :: __reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_7(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___true_ :: __reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___true_ :: __copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_8(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___true_ :: __reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn end_16 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___true_ :: __destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___true_ :: __reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn find_49 ( this: LvalueRef<Self> , key: LvalueRef<Const<Bag >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___true_ :: __find_73_struct_Bag ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn lower_bound_53 ( this: LvalueRef<Self> , key: LvalueRef<Const<Bag >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___true_ :: __lower_bound_71_struct_Bag ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<Bag >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_Bag__int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_Bag__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_Bag__int__, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Bag >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left = ( { std_less_Bag_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_2 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_Bag_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_Bag__int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_Bag_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_Bag__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_6 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___true_ :: __destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
{ let __p = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_Bag__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_Bag__int__, __base))) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
link = (left ).clone() ;
} } fn __copy ( mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = ({ let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_Bag__int__  as ZeroInitialization>::zero_init()); std___cpp2rust_tree_node_std_pair_const_Bag__int__::constructor_1_1(__p.clone(), LvalueRef::bind(field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_Bag__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_Bag__int__, __base))) , value) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___true_::__copy ( from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___true_::__copy ( other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} fn __lower_bound_71_struct_Bag ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Bag >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_Bag_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} fn __find_73_struct_Bag ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Bag >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___true_ :: __lower_bound_71_struct_Bag ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
return if ( ({ (bound ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_Bag_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___true_::__key ( (bound ).clone() , ) } ) ).const_cast() ) , ) } ) ) { this .with(|__s| __s . header_ .clone()) } else { (bound ).clone() } ;
} }
impl Destructible for std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___true_ :: __destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
} }
impl CopyAssignable for std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___true_ :: clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___true_ :: __copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___true_ >, ) -> LvalueRef<std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___true_ :: clear ( LvalueRef::bind(this.clone()) , ) } ) ;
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
pub struct std_map_Bag__int__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_Bag_,
}
impl std_map_Bag__int__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_Bag__int__std_less_Bag___std_allocator_std_pair_const_Bag__int___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___true_ , }
impl Upcast<std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___true_> for std_map_Bag__int__std_less_Bag___std_allocator_std_pair_const_Bag__int___ {  fn upcast(__p: Ptr< std_map_Bag__int__std_less_Bag___std_allocator_std_pair_const_Bag__int___ > ) -> Ptr< std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_Bag__int__std_less_Bag___std_allocator_std_pair_const_Bag__int___> for std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___true_ > ) -> Ptr< std_map_Bag__int__std_less_Bag___std_allocator_std_pair_const_Bag__int___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_Bag__int__std_less_Bag___std_allocator_std_pair_const_Bag__int___>(offset_of_field!(std_map_Bag__int__std_less_Bag___std_allocator_std_pair_const_Bag__int___, __base))) } }
impl std_map_Bag__int__std_less_Bag___std_allocator_std_pair_const_Bag__int___ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___true_::constructor_1(field_ptr!(this, __base)) ;
    }
    pub fn operator_index_4(this: LvalueRef<Self>, key: RvalueRef<Bag>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        let key = key.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_1: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_0: Value<std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (( * ( { std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_0 = Rc::new(RefCell::new(((*((*temporary!(__tmp_1, ( { std_map_Bag__int__std_less_Bag___std_allocator_std_pair_const_Bag__int___ :: try_emplace_9 ( LvalueRef::bind(this.clone()) , __tmp_1.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer()
        });
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std_map_Bag__int__std_less_Bag___std_allocator_std_pair_const_Bag__int___>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___true_::constructor_7(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std_map_Bag__int__std_less_Bag___std_allocator_std_pair_const_Bag__int___>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___true_::constructor_8(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn try_emplace_9(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_>,
            Value<bool>,
        )>,
        key: RvalueRef<Bag>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        ({
            std_map_Bag__int__std_less_Bag___std_allocator_std_pair_const_Bag__int___ :: __try_emplace_12_struct_Bag ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , )
        });
        return;
    }
    fn __try_emplace_12_struct_Bag(
        this: LvalueRef<Self>,
        __return: Ptr<(
            Value<std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_>,
            Value<bool>,
        )>,
        key: RvalueRef<Bag>,
    ) {
        let this = this.as_pointer();
        let key = key.as_pointer();
        let mut parent: Ptr<std___cpp2rust_tree_link> = ({
            std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___true_ :: __unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , )
        });
        if (parent).is_null() {
            __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___true_ :: lower_bound_53 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
            return;
        }
        __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___true_ :: __attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , { let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_Bag__int__  as ZeroInitialization>::zero_init()); std___cpp2rust_tree_node_std_pair_const_Bag__int__::constructor_2_2(__p.clone(), <std___cpp2rust_mapped >::default() , RvalueRef::bind((key ).clone() )) ;
__p } , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
        return;
    }
}
thread_local!(
    pub static copies_8: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct Tracked {
    #[offset(0)]
    pub v: i32,
}
impl Tracked {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
    }
    pub fn constructor_3(this: Ptr<Self>, o: LvalueRef<Const<Tracked>>) {
        let o = o.const_cast();
        field!(this, v).write(o.with(|__s| __s.v));
        (*copies_8.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_4(this: Ptr<Self>, o: RvalueRef<Tracked>) {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
    }
}
impl CopyAssignable for Tracked {
    fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<Tracked>>) -> LvalueRef<Tracked> {
        let this = this.as_pointer();
        let o = o.const_cast();
        field!(this, v).write(o.with(|__s| __s.v));
        (*copies_8.with(Value::clone).borrow_mut()).prefix_inc();
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for Tracked {
    fn move_assign(this: LvalueRef<Self>, o: RvalueRef<Tracked>) -> LvalueRef<Tracked> {
        let this = this.as_pointer();
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        return LvalueRef::bind((this).clone());
    }
}
impl Default for Tracked {
    fn default() -> Self {
        { Tracked { v: 0 } }
    }
}
pub fn operator_lt_9(a: LvalueRef<Const<Tracked>>, b: LvalueRef<Const<Tracked>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.v) } < { b.with(|__s| __s.v) });
}
pub fn greater_10(a: LvalueRef<Const<Tracked>>, b: LvalueRef<Const<Tracked>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.v) } > { b.with(|__s| __s.v) });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(4)]
pub struct MoveOnly {
    #[offset(0)]
    pub v: i32,
}
impl MoveOnly {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: RvalueRef<MoveOnly>) {
        let _a0 = _a0.as_pointer();
        field!(this, v).write({ (*_a0.upgrade().deref()).v });
    }
}
pub fn operator_lt_11(a: LvalueRef<Const<MoveOnly>>, b: LvalueRef<Const<MoveOnly>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.v) } < { b.with(|__s| __s.v) });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct Bag {
    #[offset(0)]
    #[byte_size(24)]
    pub items: CxxVector<Tracked>,
}
impl Bag {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Bag>>) {
        let _a0 = _a0.const_cast();
        CxxVector::construct(
            (field_ptr!(this, items)),
            ((field_ptr!(_a0, items)).bind_lvalue_const(),),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Bag>) {
        let _a0 = _a0.as_pointer();
        CxxVector::construct(
            (field_ptr!(this, items)),
            ((field_ptr!(_a0, items)).bind_rvalue(),),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        CxxVector::construct((field_ptr!(this, items)), ());
    }
}
pub fn operator_lt_0(a: LvalueRef<Const<Bag>>, b: LvalueRef<Const<Bag>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ ((*a.upgrade().deref()).items).size() } < { ((*b.upgrade().deref()).items).size() });
}
pub fn operator_eq_12(a: LvalueRef<Const<Bag>>, b: LvalueRef<Const<Bag>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ ((*a.upgrade().deref()).items).size() } == {
        ((*b.upgrade().deref()).items).size()
    });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let arr: Value<Box<[Tracked]>> = Rc::new(RefCell::new(
        (0..5).map(|_| ZeroInitialization::zero_init()).collect(),
    ));
    {
        Tracked::constructor_2(arr.as_pointer().decay().offset(0), 3);
        Tracked::constructor_2(arr.as_pointer().decay().offset(1), 1);
        Tracked::constructor_2(arr.as_pointer().decay().offset(2), 4);
        Tracked::constructor_2(arr.as_pointer().decay().offset(3), 1);
        Tracked::constructor_2(arr.as_pointer().decay().offset(4), 5);
    };
    {
        temporary!(__tmp_2: Value<Ptr< Tracked > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<Ptr< Tracked > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first =
                (temporary!(__tmp_2 = Rc::new(RefCell::new(arr.decay())))).bind_parameter_object();
            let __last =
                (temporary!(__tmp_3 = Rc::new(RefCell::new(arr.decay().offset((5) as isize)))))
                    .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<Tracked> {
                let __index: Value<isize> = Rc::new(RefCell::new(__i));
                Subscripting::subscripting(
                    __first.as_pointer().bind_lvalue_const(),
                    __index.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x).into(), &__at(__y).into()));
            reorder(__order, __at);
        }
    };
    assert!(
        (({ (*arr.borrow())[(0) as usize].v } == 1)
            && ({ (*arr.borrow())[(1) as usize].v } == 1)
            && ({ (*arr.borrow())[(2) as usize].v } == 3)
            && ({ (*arr.borrow())[(3) as usize].v } == 4)
            && ({ (*arr.borrow())[(4) as usize].v } == 5))
    );
    assert!((copies_8.with(|rc| *rc.borrow()) == 0));
    object!(mut vec_, (CxxVector<Tracked>), |vec_| CxxVector::construct(
        (vec_),
        ()
    ));
    CxxVector::reserve((&mut vec_), (4_usize));
    CxxVector::emplace_back(
        (&mut vec_),
        (<RvalueRef<i32>>::bind(
            (Rc::new(RefCell::new(2))).as_pointer(),
        ),),
    );
    CxxVector::emplace_back(
        (&mut vec_),
        (<RvalueRef<i32>>::bind(
            (Rc::new(RefCell::new(7))).as_pointer(),
        ),),
    );
    CxxVector::emplace_back(
        (&mut vec_),
        (<RvalueRef<i32>>::bind(
            (Rc::new(RefCell::new(1))).as_pointer(),
        ),),
    );
    CxxVector::emplace_back(
        (&mut vec_),
        (<RvalueRef<i32>>::bind(
            (Rc::new(RefCell::new(8))).as_pointer(),
        ),),
    );
    {
        temporary!(__tmp_4: Value<RandomAccessIterator<Tracked> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<RandomAccessIterator<Tracked> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first = (temporary!(__tmp_4 = Rc::new(RefCell::new((vec_).begin()))))
                .bind_parameter_object();
            let __last =
                (temporary!(__tmp_5 = Rc::new(RefCell::new((vec_).end())))).bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<Tracked> {
                let __index: Value<isize> = Rc::new(RefCell::new(__i));
                Subscripting::subscripting(
                    __first.as_pointer().bind_lvalue_const(),
                    __index.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x).into(), &__at(__y).into()));
            reorder(__order, __at);
        }
    };
    assert!(
        (((vec_).element((0_usize)).with(|__s| __s.v) == 1)
            && ((vec_).element((1_usize)).with(|__s| __s.v) == 2)
            && ((vec_).element((2_usize)).with(|__s| __s.v) == 7)
            && ((vec_).element((3_usize)).with(|__s| __s.v) == 8))
    );
    assert!((copies_8.with(|rc| *rc.borrow()) == 0));
    stable_sort(
        ((Rc::new(RefCell::new((vec_).begin()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new((vec_).end()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new(FnPtr::<
            fn(LvalueRef<Const<Tracked>>, LvalueRef<Const<Tracked>>) -> bool,
        >::new(greater_10))))
        .as_pointer())
        .bind_parameter_object(),
    );
    assert!(
        (((vec_).element((0_usize)).with(|__s| __s.v) == 8)
            && ((vec_).element((3_usize)).with(|__s| __s.v) == 1))
    );
    assert!((copies_8.with(|rc| *rc.borrow()) == 0));
    stable_sort(
        ((Rc::new(RefCell::new((vec_).begin()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new((vec_).end()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new(FnPtr::<
            fn(LvalueRef<Const<Tracked>>, LvalueRef<Const<Tracked>>) -> bool,
        >::new(
            |a: LvalueRef<Const<Tracked>>, b: LvalueRef<Const<Tracked>>| -> bool {
                {
                    let a = a.const_cast();
                    let b = b.const_cast();
                    return ({ a.with(|__s| __s.v) } < { b.with(|__s| __s.v) });
                }
            },
        ))))
        .as_pointer())
        .bind_parameter_object(),
    );
    assert!(
        (((vec_).element((0_usize)).with(|__s| __s.v) == 1)
            && ((vec_).element((3_usize)).with(|__s| __s.v) == 8))
    );
    assert!((copies_8.with(|rc| *rc.borrow()) == 0));
    {
        temporary!(__tmp_7: Value<RandomAccessIterator<Tracked> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_6: Value<RandomAccessIterator<Tracked> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        stable_sort(
            (temporary!(__tmp_6, {
                let __n: Value<isize> = Rc::new(RefCell::new((1_isize)));
                Addition::addition(
                    (__tmp_6.as_pointer()),
                    (temporary!(__tmp_7 = Rc::new(RefCell::new((vec_).begin()))))
                        .bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
            }))
            .bind_parameter_object(),
            ((Rc::new(RefCell::new((vec_).end()))).as_pointer()).bind_parameter_object(),
            ((Rc::new(RefCell::new(FnPtr::<
                fn(LvalueRef<Const<Tracked>>, LvalueRef<Const<Tracked>>) -> bool,
            >::new(greater_10))))
            .as_pointer())
            .bind_parameter_object(),
        )
    };
    assert!(
        (((vec_).element((0_usize)).with(|__s| __s.v) == 1)
            && ((vec_).element((1_usize)).with(|__s| __s.v) == 8)
            && ((vec_).element((3_usize)).with(|__s| __s.v) == 2))
    );
    assert!((copies_8.with(|rc| *rc.borrow()) == 0));
    let bags: Value<Box<[Bag]>> = Rc::new(RefCell::new(
        (0..3).map(|_| ZeroInitialization::zero_init()).collect(),
    ));
    for __tmp_8 in 0..3 {
        Bag::constructor_1(bags.as_pointer().decay().offset(__tmp_8));
    }
    let _dtor_bags = DestroyGuard::new(&bags);
    CxxVector::emplace_back(
        (field_ptr!(bags.decay().offset(0), items)).bind_lvalue(),
        (<RvalueRef<i32>>::bind(
            (Rc::new(RefCell::new(1))).as_pointer(),
        ),),
    );
    CxxVector::emplace_back(
        (field_ptr!(bags.decay().offset(0), items)).bind_lvalue(),
        (<RvalueRef<i32>>::bind(
            (Rc::new(RefCell::new(2))).as_pointer(),
        ),),
    );
    CxxVector::emplace_back(
        (field_ptr!(bags.decay().offset(2), items)).bind_lvalue(),
        (<RvalueRef<i32>>::bind(
            (Rc::new(RefCell::new(3))).as_pointer(),
        ),),
    );
    {
        temporary!(__tmp_9: Value<Ptr< Bag > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_10: Value<Ptr< Bag > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first =
                (temporary!(__tmp_9 = Rc::new(RefCell::new(bags.decay())))).bind_parameter_object();
            let __last =
                (temporary!(__tmp_10 = Rc::new(RefCell::new(bags.decay().offset((3) as isize)))))
                    .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<Bag> {
                let __index: Value<isize> = Rc::new(RefCell::new(__i));
                Subscripting::subscripting(
                    __first.as_pointer().bind_lvalue_const(),
                    __index.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x).into(), &__at(__y).into()));
            reorder(__order, __at);
        }
    };
    assert!(
        ({
            (((*bags.borrow())[(0) as usize].items).empty())
                && (((*bags.borrow())[(1) as usize].items).size() == 1_usize)
                && (((*bags.borrow())[(2) as usize].items).size() == 2_usize)
        })
    );
    assert!((copies_8.with(|rc| *rc.borrow()) == 0));
    object!(mut bag_vec, (CxxVector<Bag>), |bag_vec| {
        CxxVector::construct((bag_vec), ((3_usize),))
    });
    CxxVector::emplace_back(
        (field_ptr!((bag_vec).element((1_usize)), items)).bind_lvalue(),
        (<RvalueRef<i32>>::bind(
            (Rc::new(RefCell::new(4))).as_pointer(),
        ),),
    );
    CxxVector::emplace_back(
        (field_ptr!((bag_vec).element((1_usize)), items)).bind_lvalue(),
        (<RvalueRef<i32>>::bind(
            (Rc::new(RefCell::new(5))).as_pointer(),
        ),),
    );
    CxxVector::emplace_back(
        (field_ptr!((bag_vec).element((2_usize)), items)).bind_lvalue(),
        (<RvalueRef<i32>>::bind(
            (Rc::new(RefCell::new(6))).as_pointer(),
        ),),
    );
    {
        temporary!(__tmp_11: Value<RandomAccessIterator<Bag> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_12: Value<RandomAccessIterator<Bag> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first = (temporary!(__tmp_11 = Rc::new(RefCell::new((bag_vec).begin()))))
                .bind_parameter_object();
            let __last = (temporary!(__tmp_12 = Rc::new(RefCell::new((bag_vec).end()))))
                .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<Bag> {
                let __index: Value<isize> = Rc::new(RefCell::new(__i));
                Subscripting::subscripting(
                    __first.as_pointer().bind_lvalue_const(),
                    __index.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x).into(), &__at(__y).into()));
            reorder(__order, __at);
        }
    };
    assert!(
        ({
            (((*(bag_vec).element((0_usize)).upgrade().deref()).items).empty())
                && (((*(bag_vec).element((1_usize)).upgrade().deref()).items).size() == 1_usize)
                && (({
                    ((*(bag_vec).element((2_usize)).upgrade().deref()).items).element((1_usize))
                })
                .with(|__s| __s.v)
                    == 5)
        })
    );
    assert!((copies_8.with(|rc| *rc.borrow()) == 0));
    {
        temporary!(__tmp_14: Value<RandomAccessIterator<Bag> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_15: Value<RandomAccessIterator<Bag> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_13: Value<RandomAccessIterator<Bag> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_17: Value<RandomAccessIterator<Bag> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_16: Value<RandomAccessIterator<Bag> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(__tmp_13, {
                    let __it = (temporary!(__tmp_14 = Rc::new(RefCell::new((bag_vec).begin()))))
                        .bind_parameter_object();
                    let __last = (temporary!(__tmp_15 = Rc::new(RefCell::new((bag_vec).end()))))
                        .bind_parameter_object();
                    let __value =
                        <Bag>::reference_from((bags.decay().offset(1)).bind_lvalue_const());
                    while NotEqualComparable::is_not_equal(
                        __it.as_pointer().bind_lvalue_const(),
                        __last.as_pointer().bind_lvalue_const(),
                    ) && !Cpp17EqualityComparable::is_equal(
                        Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                        __value.clone(),
                    ) {
                        PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                    }
                    Constructor::construct(
                        (__tmp_13.as_pointer()),
                        (__it.as_pointer().bind_rvalue(),),
                    );
                }))
                .bind_lvalue_const(),
                (temporary!(__tmp_16, {
                    let __n: Value<isize> = Rc::new(RefCell::new((1_isize)));
                    Addition::addition(
                        (__tmp_16.as_pointer()),
                        (temporary!(__tmp_17 = Rc::new(RefCell::new((bag_vec).begin()))))
                            .bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                }))
                .bind_lvalue_const()
            ))
        )
    };
    {
        temporary!(__tmp_19: Value<RandomAccessIterator<Bag> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_20: Value<RandomAccessIterator<Bag> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_18: Value<RandomAccessIterator<Bag> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_22: Value<RandomAccessIterator<Bag> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_21: Value<RandomAccessIterator<Bag> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(__tmp_18, {
                    let __it = (temporary!(__tmp_19 = Rc::new(RefCell::new((bag_vec).begin()))))
                        .bind_parameter_object();
                    let __last = (temporary!(__tmp_20 = Rc::new(RefCell::new((bag_vec).end()))))
                        .bind_parameter_object();
                    object!(__best, RandomAccessIterator<Bag>, |__this| {
                        Constructor::construct(__this, (__it.as_pointer().bind_lvalue_const(),))
                    });
                    if NotEqualComparable::is_not_equal(
                        __it.as_pointer().bind_lvalue_const(),
                        __last.as_pointer().bind_lvalue_const(),
                    ) {
                        PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                        while NotEqualComparable::is_not_equal(
                            __it.as_pointer().bind_lvalue_const(),
                            __last.as_pointer().bind_lvalue_const(),
                        ) {
                            if LessThanComparable::is_less(
                                Indirection::indirection(__best.as_pointer().bind_lvalue_const()),
                                Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                            ) {
                                CopyAssignable::copy_assign(
                                    __best.as_pointer().bind_lvalue(),
                                    __it.as_pointer().bind_lvalue_const(),
                                );
                            }
                            PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                        }
                    }
                    Constructor::construct(
                        (__tmp_18.as_pointer()),
                        (__best.as_pointer().bind_rvalue(),),
                    );
                }))
                .bind_lvalue_const(),
                (temporary!(__tmp_21, {
                    let __n: Value<isize> = Rc::new(RefCell::new((2_isize)));
                    Addition::addition(
                        (__tmp_21.as_pointer()),
                        (temporary!(__tmp_22 = Rc::new(RefCell::new((bag_vec).begin()))))
                            .bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                }))
                .bind_lvalue_const()
            ))
        )
    };
    assert!(
        (((libcc2rs::min(
            (bags.decay().offset(0)).bind_lvalue_const(),
            (bags.decay().offset(2)).bind_lvalue_const()
        ))
        .const_cast())
            == (bags.decay().offset(0)))
    );
    assert!(
        (((libcc2rs::max(
            (bags.decay().offset(0)).bind_lvalue_const(),
            (bags.decay().offset(2)).bind_lvalue_const()
        ))
        .const_cast())
            == (bags.decay().offset(2)))
    );
    assert!((copies_8.with(|rc| *rc.borrow()) == 0));
    object!(
        bag_map,
        std_map_Bag__int__std_less_Bag___std_allocator_std_pair_const_Bag__int___::constructor_1()
    );
    ({
        std_map_Bag__int__std_less_Bag___std_allocator_std_pair_const_Bag__int___::operator_index_4(
            LvalueRef::bind(bag_map.as_pointer()),
            RvalueRef::bind((bag_vec).element((2_usize))),
        )
    })
    .as_pointer()
    .write(2);
    ({
        std_map_Bag__int__std_less_Bag___std_allocator_std_pair_const_Bag__int___::operator_index_4(
            LvalueRef::bind(bag_map.as_pointer()),
            RvalueRef::bind((bag_vec).element((0_usize))),
        )
    })
    .as_pointer()
    .write(0);
    {
        temporary!(__tmp_23: Value<std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!((( (*(( * ( { std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_23 = Rc::new(RefCell::new(( { std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___true_ :: find_49 ( LvalueRef::bind(field_ptr!(bag_map .as_pointer() , __base) ) , LvalueRef ::bind ( bags .decay() .offset(2 ) ) , ) } ) )))) , ) } ) .upgrade().deref() ) ).1.borrow()) == 2 ) ))
    };
    {
        temporary!(__tmp_24: Value<std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_25: Value<std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(
                    __tmp_24 = Rc::new(RefCell::new(
                        ({
                            std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___true_ :: find_49 ( LvalueRef::bind(field_ptr!(bag_map .as_pointer() , __base) ) , LvalueRef ::bind ( bags .decay() .offset(1 ) ) , )
                        })
                    ))
                );
                temporary!(
                    __tmp_25 = Rc::new(RefCell::new(
                        ({
                            std___cpp2rust_tree_Bag__std_pair_const_Bag__int___std___cpp2rust_key_of_map_Bag__int___std_less_Bag___true_ :: end_16 ( LvalueRef::bind(field_ptr!(bag_map .as_pointer() , __base) ) , )
                        })
                    ))
                );
                operator_eq_7(
                    LvalueRef::bind(__tmp_24.as_pointer()),
                    LvalueRef::bind(__tmp_25.as_pointer()),
                )
            })
        )
    };
    assert!((copies_8.with(|rc| *rc.borrow()) == 0));
    object!(mut moves, (CxxVector<MoveOnly>), |moves| {
        CxxVector::construct((moves), ())
    });
    CxxVector::emplace_back((&mut moves), {
        let __v: Value<MoveOnly> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        MoveOnly::constructor_1(__v.as_pointer(), 3);
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    });
    CxxVector::emplace_back((&mut moves), {
        let __v: Value<MoveOnly> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        MoveOnly::constructor_1(__v.as_pointer(), 1);
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    });
    CxxVector::emplace_back((&mut moves), {
        let __v: Value<MoveOnly> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        MoveOnly::constructor_1(__v.as_pointer(), 2);
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    });
    {
        temporary!(__tmp_26: Value<RandomAccessIterator<MoveOnly> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_27: Value<RandomAccessIterator<MoveOnly> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first = (temporary!(__tmp_26 = Rc::new(RefCell::new((moves).begin()))))
                .bind_parameter_object();
            let __last = (temporary!(__tmp_27 = Rc::new(RefCell::new((moves).end()))))
                .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<MoveOnly> {
                let __index: Value<isize> = Rc::new(RefCell::new(__i));
                Subscripting::subscripting(
                    __first.as_pointer().bind_lvalue_const(),
                    __index.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x).into(), &__at(__y).into()));
            reorder(__order, __at);
        }
    };
    assert!(
        (((moves).element((0_usize)).with(|__s| __s.v) == 1)
            && ((moves).element((1_usize)).with(|__s| __s.v) == 2)
            && ((moves).element((2_usize)).with(|__s| __s.v) == 3))
    );
    stable_sort(
        ((Rc::new(RefCell::new((moves).begin()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new((moves).end()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new(FnPtr::<
            fn(LvalueRef<Const<MoveOnly>>, LvalueRef<Const<MoveOnly>>) -> bool,
        >::new(
            |a: LvalueRef<Const<MoveOnly>>, b: LvalueRef<Const<MoveOnly>>| -> bool {
                {
                    let a = a.const_cast();
                    let b = b.const_cast();
                    return ({ a.with(|__s| __s.v) } > { b.with(|__s| __s.v) });
                }
            },
        ))))
        .as_pointer())
        .bind_parameter_object(),
    );
    assert!(
        (((moves).element((0_usize)).with(|__s| __s.v) == 3)
            && ((moves).element((1_usize)).with(|__s| __s.v) == 2)
            && ((moves).element((2_usize)).with(|__s| __s.v) == 1))
    );
    return copies_8.with(|rc| *rc.borrow());
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Tracked {
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return
            .write(({ operator_lt_9(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }));
    }
}
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (RvalueRef<i32>,), OrphanRuleMarker>
    for Tracked
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: Ptr<Self>,
        __args: (RvalueRef<i32>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            Tracked::constructor_2(__p.clone(), (args.read()));
            __p
        });
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Bag {
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return
            .write(({ operator_lt_0(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }));
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Self>, LvalueRef<Const<Self>>> for Bag {
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Self>, b: LvalueRef<Const<Self>>) {
        let a = a.as_pointer();
        let b = b.const_cast();
        __return.write(
            ({ operator_eq_12(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl LessThanComparable<Self, LvalueRef<Self>, LvalueRef<Self>> for Bag {
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Self>, b: LvalueRef<Self>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return
            .write(({ operator_lt_0(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }));
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for MoveOnly {
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(
            ({ operator_lt_11(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_
{
    type IndirectionResult = LvalueRef<(Value<Bag>, Value<i32>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<Bag>, Value<i32>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Bag {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        Bag::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Const<Self>>,)> for Bag {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        Bag::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Bag {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Bag::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Tracked {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        Tracked::constructor_3(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Tracked {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Tracked::constructor_4(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<()> for Bag {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        Bag::constructor_1(__return.clone());
    }
}
impl Constructor<(RvalueRef<Self>,)> for MoveOnly {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        MoveOnly::constructor_2(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_Bag__int___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = copies_8.with(|_| ());
}
