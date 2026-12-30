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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false__ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<Vec<i8>>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<Vec<i8>>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<Vec<i8>>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____true__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____true__ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<Vec<i8>>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<Vec<i8>>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<Vec<i8>>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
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
pub struct std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char__ {}
impl std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char__ {
    pub fn key(
        value: LvalueRef<Const<(Value<Vec<i8>>, Value<Vec<i8>>)>>,
    ) -> LvalueRef<Const<Vec<i8>>> {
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
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<
        std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___,
    >,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___>::null() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char___ > { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ > = other.with(|__s| __s . __node_ .clone()) ;
;
;
field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___>::null() ) ;
{ let __p = this .with(|__s| __s . __node_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
field!(this , __node_) .write( (node ).clone() ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); { let __p = this .with(|__s| __s . __node_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(24)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(8)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char___ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ {
    pub fn constructor_1_1(
        this: Ptr<Self>,
        args: LvalueRef<Const<(Value<Vec<i8>>, Value<Vec<i8>>)>>,
    ) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ {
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
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(vec![0]);
        };
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(96)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___
{
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(64)]
    pub value: (Value<Vec<i8>>, Value<Vec<i8>>),
}
impl Upcast<std___cpp2rust_tree_link>
    for std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___
{
    fn upcast(
        __p: Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ >,
    ) -> Ptr<std___cpp2rust_tree_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl
    Downcast<
        std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___,
    > for std___cpp2rust_tree_link
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tree_link>,
    ) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___>
    {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___, __base)))
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ >,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write(((*_a0.upgrade().deref()).__base).clone());
        Constructor::construct(
            (field_ptr!(this, value)),
            ((field_ptr!(_a0, value)).bind_rvalue(),),
        );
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_tree_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Value<Vec<i8>>, Value<Vec<i8>>) > { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___, __base))) , value) ) ;
} pub fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> Ptr< (Value<Vec<i8>>, Value<Vec<i8>>) > { let this = this.const_cast(); return ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___, __base))) , value) ) ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ > { let this = this.as_pointer(); let __rhs = ( { __cpp2rust_tree_next_0 ( this .with(|__s| __s . __link_ .clone()) , ) } ) ;
field!(this , __link_) .write( __rhs ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { let this = this.as_pointer(); let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ = (( * this .upgrade().deref() ) ).clone() ;
;
;
let __rhs = ( { __cpp2rust_tree_next_0 ( this .with(|__s| __s . __link_ .clone()) , ) } ) ;
field!(this , __link_) .write( __rhs ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<Vec<i8>>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<Vec<i8>>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<Vec<i8>>) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { fn default() -> Self { { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { __link_ : Ptr::<std___cpp2rust_tree_link>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____true_ { }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____true_ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<Vec<i8>>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<Vec<i8>>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<Vec<i8>>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_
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
impl std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_std_basic_string_char__ >::default() ); ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ :: __reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_7(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ :: __reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ :: __copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_8(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ :: __reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ :: __destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ :: __reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn lower_bound_53 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ :: __lower_bound_71_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<Vec<i8> >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char__::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___, __base))) , value) ) , ) } ) ).const_cast() ) ;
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
left = ( { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_1 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char__::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_5 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ :: __destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
{ let __p = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___, __base))) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
link = (left ).clone() ;
} } fn __copy ( mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = ({ let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___  as ZeroInitialization>::zero_init()); std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___::constructor_1_1(__p.clone(), LvalueRef::bind(field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___, __base))) , value) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_::__copy ( from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_::__copy ( other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} fn __lower_bound_71_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ :: __destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ :: clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ :: __copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ :: clear ( LvalueRef::bind(this.clone()) , ) } ) ;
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
pub struct std_map_std_basic_string_char___std_basic_string_char___value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_std_basic_string_char__,
}
impl std_map_std_basic_string_char___std_basic_string_char___value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ , }
impl Upcast<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_> for std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ {  fn upcast(__p: Ptr< std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ > ) -> Ptr< std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____> for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ > ) -> Ptr< std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____>(offset_of_field!(std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____, __base))) } }
impl std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_::constructor_1(field_ptr!(this, __base)) ;
} pub fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<Vec<i8> >, ) -> LvalueRef<Vec<i8> > { let this = this.as_pointer(); let key = key.as_pointer(); return LvalueRef ::bind ( { temporary!(__tmp_1: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_0: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(( * ( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_0 = Rc::new(RefCell::new(((*((*temporary!(__tmp_1, ( { std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ :: try_emplace_9 ( LvalueRef::bind(this.clone()) , __tmp_1.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer() } ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_::constructor_7(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_::constructor_8(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub fn try_emplace_9 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_>, Value<bool>) > , key: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let key = key.as_pointer(); ( { std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ :: __try_emplace_12_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ;
return ;
;
} fn __try_emplace_12_class_std_basic_string_char_ ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_>, Value<bool>) > , key: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ :: __unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ :: lower_bound_53 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_less_std_basic_string_char____true_ :: __attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , { let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___  as ZeroInitialization>::zero_init()); std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_basic_string_char___::constructor_2_2(__p.clone(), <std___cpp2rust_mapped >::default() , RvalueRef::bind((key ).clone() )) ;
__p } , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(176)]
pub struct F {
    #[offset(0)]
    #[byte_size(32)]
    pub a: Vec<i8>,
    #[offset(32)]
    #[byte_size(32)]
    pub b: Vec<i8>,
    #[offset(64)]
    #[byte_size(24)]
    pub v: CxxVector<i32>,
    #[offset(88)]
    #[byte_size(24)]
    pub w: CxxVector<i32>,
    #[offset(112)]
    #[byte_size(64)]
    #[array_len(2)]
    pub t: Box<[Vec<i8>]>,
}
impl F {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<F>) {
        let _a0 = _a0.as_pointer();
        field!(this, a).write(field!(_a0, a).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        field!(this, b).write(field!(_a0, b).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        CxxVector::construct((field_ptr!(this, v)), ((field_ptr!(_a0, v)).bind_rvalue(),));
        CxxVector::construct((field_ptr!(this, w)), ((field_ptr!(_a0, w)).bind_rvalue(),));
        field!(this, t).write(Box::<[_]>::from(std::array::from_fn::<_, 2, _>(
            |__i: usize| index!(field!(_a0, t), __i).with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
        )));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, a).write({
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"x")).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        field!(this, b).write({
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"y")).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        CxxVector::construct(
            (field_ptr!(this, v)),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2])))).decay()),
                2,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        );
        CxxVector::construct(
            (field_ptr!(this, w)),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([3])))).decay()),
                1,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        );
        field!(this, t).write((0..2).map(|_| vec![0]).collect::<Box<[Vec<i8>]>>());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(208)]
pub struct W {
    #[offset(0)]
    #[byte_size(176)]
    pub f: F,
    #[offset(176)]
    #[byte_size(32)]
    pub out: Vec<i8>,
}
impl W {
    pub fn go(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let mut __tmp_2 = { this.with(|__s| __s.f.a.clone()) };
            field!(this, out).with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_2).chars()));
        };
        {
            let mut __tmp_3 = { this.with(|__s| __s.f.b.clone()) };
            field!(field!(this, f), a)
                .with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_3).chars()));
        };
        {
            let mut __tmp_4 = { this.with(|__s| __s.f.a.clone()) };
            field!(field!(this, f), b)
                .with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_4).chars()));
        };
        CopyAssignable::copy_assign(
            (field_ptr!(field_ptr!(this, f), v)).bind_lvalue(),
            (field_ptr!(field_ptr!(this, f), w)).bind_lvalue_const(),
        )
        .as_pointer();
        {
            field!(field!(this, f), a).write((this.with(|__s| __s.f.b.clone())));
        };
        {
            temporary!(__tmp_5: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            CxxVector::insert_iterators(
                (field_ptr!(field_ptr!(this, f), v)).bind_lvalue(),
                (temporary!(
                    __tmp_5,
                    Constructor::construct(
                        (__tmp_5.as_pointer()),
                        (
                            (({ Rc::new(RefCell::new(((*this.upgrade().deref()).f.v).end())) })
                                .as_pointer())
                            .bind_lvalue_const(),
                        )
                    )
                ))
                .bind_parameter_object(),
                (({ Rc::new(RefCell::new(((*this.upgrade().deref()).f.w).begin())) }).as_pointer())
                    .bind_parameter_object(),
                (({ Rc::new(RefCell::new(((*this.upgrade().deref()).f.w).end())) }).as_pointer())
                    .bind_parameter_object(),
            )
        };
        {
            let mut __tmp_6 = { this.with(|__s| __s.f.b.clone()) };
            field!(field!(this, f), a)
                .with_mut(|__v: &mut Vec<i8>| __v.insert_chars((0_usize), (__tmp_6).chars()));
        };
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<W>) {
        let _a0 = _a0.as_pointer();
        F::constructor_3(field_ptr!(this, f), RvalueRef::bind(field_ptr!(_a0, f)));
        field!(this, out).write(field!(_a0, out).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        F::constructor_1(field_ptr!(this, f));
        field!(this, out).write(vec![0]);
    }
}
pub fn test_0_6() -> i32 {
    object!(w, W::constructor_1());
    ({ W::go(LvalueRef::bind(w.as_pointer())) });
    {
        match (
            {
                {
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| {
                            __v.put_str(&string_bytes((&(*w.borrow()).out)))
                        });
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| {
                            __v.put_str(&string_bytes((&(*w.borrow()).f.a)))
                        });
                    }
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_str(&string_bytes((&(*w.borrow()).f.b)))
                    });
                    libcc2rs::cout()
                }
            },
            { ((((*w.borrow()).f.v).size()) as u64) },
        ) {
            (__tmp_7, mut __tmp_8) => {
                __tmp_7.with_mut(|__v: &mut Stream| __v.put((__tmp_8)));
            }
        };
        {
            let __bytes = (Ptr::<i8>::from_string_literal(b"\n")).to_c_u8_bytes();
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
        }
    };
    return 0;
}
pub fn app_7(x: LvalueRef<Vec<i8>>, y: LvalueRef<Const<Vec<i8>>>) {
    let x = x.as_pointer();
    let y = y.const_cast();
    {
        let mut __tmp_9 = { (*y.upgrade().deref()).clone() };
        x.with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_9).chars()));
    };
}
pub fn test_1_8() -> i32 {
    object!(f, F::constructor_1());
    let mut p: Ptr<F> = (f.as_pointer());
    {
        let mut __tmp_10 = { p.with(|__s| __s.b.clone()) };
        field!(p, a).with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_10).chars()));
    };
    ({
        app_7(
            LvalueRef::bind(field_ref!(f.as_pointer(), a).as_pointer()),
            LvalueRef::bind(field_ref!(f.as_pointer(), b).as_pointer()),
        )
    });
    ({
        app_7(
            LvalueRef::bind(field_ref!(f.as_pointer(), a).as_pointer()),
            LvalueRef::bind(field_ref!(f.as_pointer(), a).as_pointer()),
        )
    });
    let s: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"q")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_s = DestroyGuard::new(&s);
    ({
        app_7(
            LvalueRef::bind(s.as_pointer()),
            LvalueRef::bind(s.as_pointer()),
        )
    });
    {
        let mut __tmp_11 = { (*s.borrow()).clone() };
        (*s.borrow_mut()).append_chars((__tmp_11).chars());
    };
    {
        {
            {
                libcc2rs::cout()
                    .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&(*f.borrow()).a))));
            };
            {
                libcc2rs::cout()
                    .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&(*s.borrow())))));
            }
        };
        {
            let __bytes = (Ptr::<i8>::from_string_literal(b"\n")).to_c_u8_bytes();
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
        }
    };
    return 0;
}
pub fn test_2_9() -> i32 {
    object!(v, (CxxVector<Vec<i8>>), |v| {
        temporary!(__tmp_12: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        CxxVector::construct(
            (v.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (temporary!(
                    __tmp_12 = Rc::new(RefCell::new(Box::<[_]>::from([
                        {
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        },
                        {
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        },
                    ])))
                )
                .decay()),
                2,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    match (({ (*v.borrow()).element((0_usize)) }), {
        (*({ (*v.borrow()).element((1_usize)) }).upgrade().deref()).clone()
    }) {
        (__tmp_13, mut __tmp_14) => {
            __tmp_13.with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_14).chars()));
        }
    };
    match (({ (*v.borrow()).element((1_usize)) }), {
        (*({ (*v.borrow()).element((1_usize)) }).upgrade().deref()).clone()
    }) {
        (__tmp_15, mut __tmp_16) => {
            __tmp_15.with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_16).chars()));
        }
    };
    CxxVector::push_back(
        (v.as_pointer()).bind_lvalue(),
        ({ (*v.borrow()).element((0_usize)) }).bind_lvalue_const(),
    );
    object!(f, F::constructor_1());
    {
        let mut __tmp_17 = { { (*f.borrow()).a.clone() } };
        array_elem!(f.as_pointer(), t, 0)
            .with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_17).chars()));
    };
    {
        temporary!(__tmp_18: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            array_elem!(f.as_pointer(), t, 1).write(
                (temporary!(
                    __tmp_18 = Rc::new(RefCell::new({
                        let mut __s =
                            ({ (*array_elem!(f.as_pointer(), t, 0).upgrade().deref()).clone() });
                        __s.append_chars(((*f.borrow()).b).chars());
                        __s
                    }))
                ))
                .with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
            );
        }
    };
    {
        let mut __tmp_19 = { (*array_elem!(f.as_pointer(), t, 0).upgrade().deref()).clone() };
        array_elem!(f.as_pointer(), t, 1)
            .with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_19).chars()));
    };
    object!(g, F::constructor_1());
    {
        ((*g.borrow_mut()).a).append_chars(((*f.borrow()).a).chars());
    };
    let r: Ptr<CxxVector<Vec<i8>>> = v.as_pointer();
    match (({ (*r.upgrade().deref()).element((0_usize)) }), {
        (*({ (*r.upgrade().deref()).element((1_usize)) })
            .upgrade()
            .deref())
        .clone()
    }) {
        (__tmp_20, mut __tmp_21) => {
            __tmp_20.with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_21).chars()));
        }
    };
    {
        {
            {
                match (
                    match (
                        {
                            let mut __tmp_24 = {
                                (*({ (*v.borrow()).element((0_usize)) }).upgrade().deref()).clone()
                            };
                            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                __v.put_str(&string_bytes((&__tmp_24)))
                            });
                            libcc2rs::cout()
                        },
                        { (*({ (*v.borrow()).element((1_usize)) }).upgrade().deref()).clone() },
                    ) {
                        (__tmp_23, mut __tmp_25) => {
                            __tmp_23.with_mut(|__v: &mut Stream| {
                                __v.put_str(&string_bytes((&__tmp_25)))
                            });
                            (__tmp_23).clone()
                        }
                    },
                    { (*({ (*v.borrow()).element((2_usize)) }).upgrade().deref()).clone() },
                ) {
                    (__tmp_22, mut __tmp_26) => {
                        __tmp_22
                            .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_26))));
                    }
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_str(&string_bytes(
                            (&(*array_elem!(f.as_pointer(), t, 1).upgrade().deref())),
                        ))
                    });
                }
            };
            {
                libcc2rs::cout()
                    .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&(*g.borrow()).a))));
            }
        };
        {
            let __bytes = (Ptr::<i8>::from_string_literal(b"\n")).to_c_u8_bytes();
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
        }
    };
    return 0;
}
pub fn test_3_10() -> i32 {
    object!(f, F::constructor_1());
    let mut p: Ptr<F> = (f.as_pointer());
    ({
        basic_string_swap_11(
            LvalueRef::bind(field_ref!(p, a).as_pointer()),
            LvalueRef::bind(field_ref!(p, b).as_pointer()),
        )
    });
    swap(
        (field_ptr!(p, v)).bind_lvalue(),
        (field_ptr!(p, w)).bind_lvalue(),
    );
    Swappable::swap(
        (field_ptr!(p, v)).bind_lvalue(),
        (field_ptr!(p, w)).bind_lvalue(),
    );
    if (&(*p.upgrade().deref()).a) == (&(*p.upgrade().deref()).b) {
        return 1;
    }
    ({
        basic_string_assign_12(
            LvalueRef::bind(field_ref!(p, a).as_pointer()),
            LvalueRef::bind(field_ref!(p, b).as_pointer()),
        )
    });
    ({
        basic_string_replace_13(
            LvalueRef::bind(field_ref!(p, a).as_pointer()),
            0_usize,
            1_usize,
            LvalueRef::bind(field_ref!(p, b).as_pointer()),
        )
    });
    object!(m, std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____::constructor_1());
    {
        temporary!(__tmp_28: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match ((( { temporary!(__tmp_28 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"a" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_28.as_pointer() ) , ) } ) ).as_pointer() ,) { (__tmp_27,) => { {let __s = (Ptr::<i8 >::from_string_literal(b"z" ) ).to_c_bytes(); __tmp_27.with_mut(|__v: &mut Vec<i8>| __v.append_chars(&__s));} } }
    };
    let mut q : Ptr< std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ > = ( m .as_pointer() ) ;
    {
        temporary!(__tmp_30: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_32: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match ((( { temporary!(__tmp_30 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"b" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ :: operator_index_4 ( LvalueRef::bind((( q ) ).clone()) , RvalueRef ::bind ( __tmp_30.as_pointer() ) , ) } ) ).as_pointer() , (( { temporary!(__tmp_32 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"a" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ :: operator_index_4 ( LvalueRef::bind((( q ) ).clone()) , RvalueRef ::bind ( __tmp_32.as_pointer() ) , ) } ) ).as_pointer() ,) { (__tmp_29, __tmp_31,) => { {__tmp_29.with_mut(|__v: &mut Vec<i8>| __v.append_chars(((*__tmp_31.upgrade().deref()) ).chars()));} } }
    };
    {
        temporary!(__tmp_41: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    match (
                        match (
                            {
                                {
                                    let mut __tmp_37 = { p.with(|__s| __s.a.clone()) };
                                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                        __v.put_str(&string_bytes((&__tmp_37)))
                                    });
                                };
                                {
                                    let mut __tmp_38 = { p.with(|__s| __s.b.clone()) };
                                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                        __v.put_str(&string_bytes((&__tmp_38)))
                                    });
                                    libcc2rs::cout()
                                }
                            },
                            { ((((*p.upgrade().deref()).v).size()) as u64) },
                        ) {
                            (__tmp_36, mut __tmp_39) => {
                                __tmp_36.with_mut(|__v: &mut Stream| __v.put((__tmp_39)));
                                (__tmp_36).clone()
                            }
                        },
                        {
                            ((*(( { temporary!(__tmp_41 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"b" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_41.as_pointer() ) , ) } ) ).as_pointer().upgrade().deref()) ).clone()
                        },
                    ) {
                        (__tmp_35, mut __tmp_40) => {
                            __tmp_35.with_mut(|__v: &mut Stream| {
                                __v.put_str(&string_bytes((&__tmp_40)))
                            });
                            (__tmp_35).clone()
                        }
                    },
                    {
                        (((*p.upgrade().deref()).a)
                            .compare_chars(((*p.upgrade().deref()).b).chars())
                            .is_lt())
                    },
                ) {
                    (__tmp_34, mut __tmp_42) => {
                        __tmp_34.with_mut(|__v: &mut Stream| __v.put((__tmp_42)));
                        (__tmp_34).clone()
                    }
                },
                {
                    ((((*p.upgrade().deref()).a)
                        .find_chars(((*p.upgrade().deref()).b).chars(), (0_usize)))
                        as u64)
                },
            ) {
                (__tmp_33, mut __tmp_43) => {
                    __tmp_33.with_mut(|__v: &mut Stream| __v.put((__tmp_43)));
                }
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b"\n")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            }
        }
    };
    return 0;
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(104)]
pub struct Node { #[offset(0)] #[byte_size(32)] pub name : Vec<i8> , #[offset(32)] #[byte_size(24)] pub kids : CxxVector<Node> , #[offset(56)] #[byte_size(24)] pub tags : CxxVector<Vec<i8>> , #[offset(80)] #[byte_size(24)] pub m : std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ , }
impl Node {
    pub fn grow(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        match (
            field_ref!(
                ({
                    ((*this.upgrade().deref()).kids).element(
                        ({ (((*this.upgrade().deref()).kids).size()).wrapping_sub(1_usize) }),
                    )
                }),
                name
            )
            .as_pointer(),
            { this.with(|__s| __s.name.clone()) },
        ) {
            (__tmp_44, mut __tmp_45) => {
                __tmp_44.with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_45).chars()));
            }
        };
        match (
            ({
                ((*this.upgrade().deref()).tags)
                    .element(({ (((*this.upgrade().deref()).tags).size()).wrapping_sub(1_usize) }))
            }),
            ({ ((*this.upgrade().deref()).tags).element((0_usize)) }),
        ) {
            (__tmp_46, __tmp_47) => {
                __tmp_46.write(({ (*__tmp_47.upgrade().deref()).clone() }));
            }
        };
        CxxVector::push_back(
            (field_ptr!(this, tags)).bind_lvalue(),
            ({ ((*this.upgrade().deref()).tags).back() }).bind_lvalue_const(),
        );
        match (({ ((*this.upgrade().deref()).tags).back() }), {
            (*({ ((*this.upgrade().deref()).tags).front() })
                .upgrade()
                .deref())
            .clone()
        }) {
            (__tmp_48, mut __tmp_49) => {
                __tmp_48.with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_49).chars()));
            }
        };
        {
            temporary!(__tmp_51: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match ((( { temporary!(__tmp_51 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"k" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ :: operator_index_4 ( LvalueRef::bind(field_ptr!(this , m) ) , RvalueRef ::bind ( __tmp_51.as_pointer() ) , ) } ) ).as_pointer() , ({ ((*this .upgrade().deref()) . tags ).element((0_usize )) }) ,) { (__tmp_50, __tmp_52,) => { {__tmp_50 .write( ({ ((*__tmp_52.upgrade().deref()) ).clone() }) ) ;
} } }
        };
        {
            temporary!(__tmp_54: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match ((( { temporary!(__tmp_54 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"k" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ :: operator_index_4 ( LvalueRef::bind(field_ptr!(this , m) ) , RvalueRef ::bind ( __tmp_54.as_pointer() ) , ) } ) ).as_pointer() , { this .with(|__s| __s . name .clone())  },) { (__tmp_53, mut __tmp_55,) => { {__tmp_53.with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_55 ).chars()));} } }
        };
        {
            temporary!(__tmp_57: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let mut __tmp_56 = {
                    ((*(( { temporary!(__tmp_57 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"k" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ :: operator_index_4 ( LvalueRef::bind(field_ptr!(this , m) ) , RvalueRef ::bind ( __tmp_57.as_pointer() ) , ) } ) ).as_pointer().upgrade().deref()) ).clone()
                };
                field!(this, name)
                    .with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_56).chars()));
            }
        };
        {
            temporary!(__tmp_58: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                field!(this, name).write(
                    (temporary!(
                        __tmp_58 = Rc::new(RefCell::new({
                            let mut __s = (this.with(|__s| __s.name.clone()));
                            __s.append_chars(((*this.upgrade().deref()).name).chars());
                            __s
                        }))
                    ))
                    .with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
                );
            }
        };
        {
            temporary!(__tmp_59: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            CxxVector::insert(
                (field_ptr!(this, tags)).bind_lvalue(),
                (temporary!(
                    __tmp_59,
                    Constructor::construct(
                        (__tmp_59.as_pointer()),
                        (
                            (({ Rc::new(RefCell::new(((*this.upgrade().deref()).tags).begin())) })
                                .as_pointer())
                            .bind_lvalue_const(),
                        )
                    )
                ))
                .bind_parameter_object(),
                ({ ((*this.upgrade().deref()).tags).element((1_usize)) }).bind_lvalue_const(),
            )
        };
        CxxVector::push_back(
            (field_ptr!(
                ({ ((*this.upgrade().deref()).kids).element((0_usize)) }),
                tags
            ))
            .bind_lvalue(),
            (field_ref!(this, name).as_pointer()).bind_lvalue_const(),
        );
        ({
            basic_string_append_14(
                LvalueRef::bind(field_ref!(this, name).as_pointer()),
                LvalueRef::bind(({ ((*this.upgrade().deref()).tags).element((0_usize)) })),
                0_usize,
                1_usize,
            )
        });
        if ((*this.upgrade().deref()).name)
            .compare_chars(
                (*({ ((*this.upgrade().deref()).tags).element((0_usize)) })
                    .upgrade()
                    .deref())
                .chars(),
            )
            .is_lt()
        {
            field!(this, name).with_mut(|__b0| {
                let mut __s = (Ptr::<i8>::from_string_literal(b"bad")).to_c_bytes();
                __s.push(0);
                (*__b0) = __s;
            });
        }
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Node>>) {
        let _a0 = _a0.const_cast();
        field!(this, name).write(((*_a0.upgrade().deref()).name).clone());
        CxxVector::construct(
            (field_ptr!(this, kids)),
            ((field_ptr!(_a0, kids)).bind_lvalue_const(),),
        );
        CxxVector::construct(
            (field_ptr!(this, tags)),
            ((field_ptr!(_a0, tags)).bind_lvalue_const(),),
        );
        std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____::constructor_3(field_ptr!(this, m), LvalueRef::bind(field_ptr!(_a0 , m) )) ;
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Node>) {
        let _a0 = _a0.as_pointer();
        field!(this, name).write(field!(_a0, name).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        CxxVector::construct(
            (field_ptr!(this, kids)),
            ((field_ptr!(_a0, kids)).bind_rvalue(),),
        );
        CxxVector::construct(
            (field_ptr!(this, tags)),
            ((field_ptr!(_a0, tags)).bind_rvalue(),),
        );
        std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____::constructor_4(field_ptr!(this, m), RvalueRef::bind(field_ptr!(_a0 , m) )) ;
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, name).write(vec![0]);
        CxxVector::construct((field_ptr!(this, kids)), ());
        CxxVector::construct((field_ptr!(this, tags)), ());
        std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____::constructor_1(field_ptr!(this, m)) ;
    }
}
pub fn test_4_15() -> i32 {
    object!(n, Node::constructor_1());
    {
        let mut __s = (Ptr::<i8>::from_string_literal(b"n")).to_c_bytes();
        __s.push(0);
        ((*n.borrow_mut()).name) = __s;
    };
    {
        temporary!(__tmp_60: Value<Node > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back((field_ptr!(n .as_pointer() , kids) ).bind_lvalue(), (temporary!(__tmp_60, { (field_ptr!(__tmp_60.as_pointer(), name)).write({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"kid" ) ).to_c_bytes(); __bytes.push(0); __bytes} ) ;
CxxVector::construct((field_ptr!(__tmp_60.as_pointer(), kids)), ()) ;
CxxVector::construct((field_ptr!(__tmp_60.as_pointer(), tags)), ()) ;
std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____::constructor_1(field_ptr!(__tmp_60.as_pointer(), m)) ;
} )).bind_rvalue())
    };
    {
        temporary!(__tmp_62: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_61: Value<CxxInitializerList<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            CxxVector::assign_list(
                (field_ptr!(n.as_pointer(), tags)).bind_lvalue(),
                (temporary!(
                    __tmp_61 = Rc::new(RefCell::new(CxxInitializerList::new(
                        (temporary!(
                            __tmp_62 = Rc::new(RefCell::new(Box::<[_]>::from([
                                {
                                    let mut __bytes =
                                        (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                                    __bytes.push(0);
                                    __bytes
                                },
                                {
                                    let mut __bytes =
                                        (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                                    __bytes.push(0);
                                    __bytes
                                },
                            ])))
                        )
                        .decay()),
                        2
                    )))
                ))
                .bind_parameter_object(),
            );
        }
    };
    ({ Node::grow(LvalueRef::bind(n.as_pointer())) });
    match (
        {
            match (
                {
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| {
                            __v.put_str(&string_bytes((&(*n.borrow()).name)))
                        });
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                        libcc2rs::cout()
                    }
                },
                { ({ ((*n.borrow()).kids).element((0_usize)) }).with(|__s| __s.name.clone()) },
            ) {
                (__tmp_64, mut __tmp_65) => {
                    __tmp_64.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_65))));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                libcc2rs::cout()
            }
        },
        {
            (*({
                ((*({ ((*n.borrow()).kids).element((0_usize)) })
                    .upgrade()
                    .deref())
                .tags)
                    .element((0_usize))
            })
            .upgrade()
            .deref())
            .clone()
        },
    ) {
        (__tmp_63, mut __tmp_66) => {
            __tmp_63.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_66))));
        }
    };
    {
        let __begin1: Value<RandomAccessIterator<Vec<i8>>> =
            Rc::new(RefCell::new(((*n.borrow()).tags).begin()));
        let __end1: Value<RandomAccessIterator<Vec<i8>>> =
            Rc::new(RefCell::new(((*n.borrow()).tags).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let t: Ptr<Vec<i8>> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                };
                {
                    let mut __tmp_67 = { (*t.upgrade().deref()).clone() };
                    libcc2rs::cout()
                        .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_67))));
                }
            };
        }
    }
    {
        temporary!(__tmp_70: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                    libcc2rs::cout()
                },
                {
                    ((*(( { temporary!(__tmp_70 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"k" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); std_map_std_basic_string_char___std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ :: operator_index_4 ( LvalueRef::bind(field_ptr!(n .as_pointer() , m) ) , RvalueRef ::bind ( __tmp_70.as_pointer() ) , ) } ) ).as_pointer().upgrade().deref()) ).clone()
                },
            ) {
                (__tmp_68, mut __tmp_69) => {
                    __tmp_68.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_69))));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    object!(vv, (CxxVector<CxxVector<i32>>), |vv| {
        temporary!(__tmp_71: Value<Box<[ CxxVector<i32> ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        CxxVector::construct(
            (vv.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (temporary!(__tmp_71, {
                    CxxVector::construct(
                        (__tmp_71.as_pointer().decay().offset(0)),
                        (((Rc::new(RefCell::new(CxxInitializerList::new(
                            ((Rc::new(RefCell::new(Box::<[_]>::from([1])))).decay()),
                            1,
                        ))))
                        .as_pointer())
                        .bind_parameter_object(),),
                    );
                    CxxVector::construct(
                        (__tmp_71.as_pointer().decay().offset(1)),
                        (((Rc::new(RefCell::new(CxxInitializerList::new(
                            ((Rc::new(RefCell::new(Box::<[_]>::from([2, 3])))).decay()),
                            2,
                        ))))
                        .as_pointer())
                        .bind_parameter_object(),),
                    );
                })
                .decay()),
                2,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    match (({ (*vv.borrow()).element((1_usize)) }),) {
        (__tmp_72,) => CopyAssignable::copy_assign(
            ({ (*vv.borrow()).element((0_usize)) }).bind_lvalue(),
            ((__tmp_72).clone()).bind_lvalue_const(),
        )
        .as_pointer(),
    };
    CxxVector::push_back(
        (vv.as_pointer()).bind_lvalue(),
        ({ (*vv.borrow()).element((0_usize)) }).bind_lvalue_const(),
    );
    {
        temporary!(__tmp_73: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::insert_iterators(
            ({ (*vv.borrow()).element((1_usize)) }).bind_lvalue(),
            (temporary!(
                __tmp_73,
                Constructor::construct(
                    (__tmp_73.as_pointer()),
                    ((({
                        Rc::new(RefCell::new(
                            (*({ (*vv.borrow()).element((1_usize)) }).upgrade().deref()).end(),
                        ))
                    })
                    .as_pointer())
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (({
                Rc::new(RefCell::new(
                    (*({ (*vv.borrow()).element((0_usize)) }).upgrade().deref()).begin(),
                ))
            })
            .as_pointer())
            .bind_parameter_object(),
            (({
                Rc::new(RefCell::new(
                    (*({ (*vv.borrow()).element((0_usize)) }).upgrade().deref()).end(),
                ))
            })
            .as_pointer())
            .bind_parameter_object(),
        )
    };
    let __rhs =
        (({ (*({ (*vv.borrow()).element((1_usize)) }).upgrade().deref()).element((0_usize)) })
            .read());
    ({
        (*({ (*vv.borrow()).element((1_usize)) }).upgrade().deref()).element(
            ({
                ((*({ (*vv.borrow()).element((1_usize)) }).upgrade().deref()).size())
                    .wrapping_sub(1_usize)
            }),
        )
    })
    .write(__rhs);
    {
        match (
            match (
                {
                    let mut __tmp_76 = {
                        (((*({ (*vv.borrow()).element((1_usize)) }).upgrade().deref()).size())
                            as u64)
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_76)));
                    libcc2rs::cout()
                },
                { (((*({ (*vv.borrow()).element((2_usize)) }).upgrade().deref()).size()) as u64) },
            ) {
                (__tmp_75, mut __tmp_77) => {
                    __tmp_75.with_mut(|__v: &mut Stream| __v.put((__tmp_77)));
                    (__tmp_75).clone()
                }
            },
            {
                (({
                    (*({ (*vv.borrow()).element((1_usize)) }).upgrade().deref()).element((3_usize))
                })
                .read())
            },
        ) {
            (__tmp_74, mut __tmp_78) => {
                __tmp_74.with_mut(|__v: &mut Stream| __v.put((__tmp_78)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    return 0;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(64)]
pub struct Log {
    #[offset(0)]
    #[byte_size(32)]
    pub out: Vec<i8>,
    #[offset(32)]
    pub n: i32,
    #[offset(40)]
    #[byte_size(24)]
    pub v: CxxVector<i32>,
}
impl Log {
    pub fn dash(this: LvalueRef<Self>, __return: Ptr<Vec<i8>>) {
        let this = this.as_pointer();
        field!(this, n).with_mut(|__v| {
            __v.prefix_inc();
        });
        __return.write(
            vec![('-' as i8); (this.with(|__s| __s.n) as usize) as usize]
                .iter()
                .cloned()
                .chain(std::iter::once(0))
                .collect::<Vec<_>>(),
        );
        return;
    }
    pub fn copy(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        __return.write(((*this.upgrade().deref()).out).clone());
        return;
    }
    pub fn go(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let mut __tmp_79 = {
                {
                    let __v: Value<Vec<i8>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    ({ Log::dash(LvalueRef::bind(this.clone()), __v.as_pointer()) });
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            };
            field!(this, out).with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_79).chars()));
        };
        {
            temporary!(__tmp_81: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let mut __tmp_80 = {
                    {
                        let mut __s = ((this.with(|__s| __s.n))
                            .format_into(&mut std::fmt::NumBuffer::new())
                            .bytes()
                            .map(|__b| __b as i8)
                            .chain([0])
                            .collect::<Vec<_>>());
                        __s.append_chars(
                            (*temporary!(
                                __tmp_81,
                                ({
                                    Log::copy(LvalueRef::bind(this.clone()), __tmp_81.as_pointer())
                                })
                            )
                            .upgrade()
                            .deref())
                            .chars(),
                        );
                        __s
                    }
                };
                field!(this, out)
                    .with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_80).chars()));
            }
        };
        {
            let mut __tmp_82 = {
                {
                    let __v: Value<Vec<i8>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    ({ Log::copy(LvalueRef::bind(this.clone()), __v.as_pointer()) });
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            };
            field!(this, out).with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_82).chars()));
        };
        {
            let mut __tmp_83 = {
                {
                    let __v: Value<Vec<i8>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    ({ Log::dash(LvalueRef::bind(this.clone()), __v.as_pointer()) });
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            };
            field!(this, out)
                .with_mut(|__v: &mut Vec<i8>| __v.insert_chars((0_usize), (__tmp_83).chars()));
        };
        CxxVector::push_back(
            (field_ptr!(this, v)).bind_lvalue(),
            ({
                (((((*this.upgrade().deref()).v).size())
                    .wrapping_add((this.with(|__s| __s.n) as usize))) as i32)
            }),
        );
        {
            temporary!(__tmp_84: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_85: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            CxxVector::insert(
                (field_ptr!(this, v)).bind_lvalue(),
                (temporary!(
                    __tmp_84,
                    Constructor::construct(
                        (__tmp_84.as_pointer()),
                        (
                            (({ Rc::new(RefCell::new(((*this.upgrade().deref()).v).begin())) })
                                .as_pointer())
                            .bind_lvalue_const(),
                        )
                    )
                ))
                .bind_parameter_object(),
                (((*temporary!(
                    __tmp_85,
                    ({ Log::copy(LvalueRef::bind(this.clone()), __tmp_85.as_pointer(),) })
                )
                .upgrade()
                .deref())
                .len()
                    - 1) as i32),
            )
        };
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Log>) {
        let _a0 = _a0.as_pointer();
        field!(this, out).write(field!(_a0, out).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        field!(this, n).write({ (*_a0.upgrade().deref()).n });
        CxxVector::construct((field_ptr!(this, v)), ((field_ptr!(_a0, v)).bind_rvalue(),));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, out).write(vec![0]);
        field!(this, n).write(3);
        CxxVector::construct(
            (field_ptr!(this, v)),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2])))).decay()),
                2,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        );
    }
}
pub fn test_5_16() -> i32 {
    object!(w, Log::constructor_1());
    ({ Log::go(LvalueRef::bind(w.as_pointer())) });
    {
        let mut __tmp_86 = {
            {
                let __v: Value<Vec<i8>> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({ Log::copy(LvalueRef::bind(w.as_pointer()), __v.as_pointer()) });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
        ((*w.borrow_mut()).out).append_chars((__tmp_86).chars());
    };
    let mut p: Ptr<Log> = (w.as_pointer());
    {
        let mut __tmp_87 = {
            {
                let __v: Value<Vec<i8>> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({ Log::dash(LvalueRef::bind((p).clone()), __v.as_pointer()) });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
        field!(p, out).with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_87).chars()));
    };
    {
        match (
            match (
                match (
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| {
                            __v.put_str(&string_bytes((&(*w.borrow()).out)))
                        });
                        libcc2rs::cout()
                    },
                    { ((((*w.borrow()).v).size()) as u64) },
                ) {
                    (__tmp_90, mut __tmp_91) => {
                        __tmp_90.with_mut(|__v: &mut Stream| __v.put((__tmp_91)));
                        (__tmp_90).clone()
                    }
                },
                { (({ ((*w.borrow()).v).element((0_usize)) }).read()) },
            ) {
                (__tmp_89, mut __tmp_92) => {
                    __tmp_89.with_mut(|__v: &mut Stream| __v.put((__tmp_92)));
                    (__tmp_89).clone()
                }
            },
            { (({ ((*w.borrow()).v).element((3_usize)) }).read()) },
        ) {
            (__tmp_88, mut __tmp_93) => {
                __tmp_88.with_mut(|__v: &mut Stream| __v.put((__tmp_93)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    return 0;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0_6() });
    ({ test_1_8() });
    ({ test_2_9() });
    ({ test_3_10() });
    ({ test_4_15() });
    ({ test_5_16() });
    return 0;
}
pub fn basic_string_construct_17(
    __return: Ptr<Vec<i8>>,
    other: LvalueRef<Const<Vec<i8>>>,
    mut pos: usize,
    mut n: usize,
) {
    let other = other.const_cast();
    if ({ pos } > { ((*other.upgrade().deref()).len() - 1) }) {
        std::process::abort();
    }
    __return.write({
        let mut __tmp_94 = { (other.decay()).offset((pos) as isize) };
        let mut __tmp_95 = {
            ((libcc2rs::min(
                (n as u64),
                ({ (((*other.upgrade().deref()).len() - 1) as u64).wrapping_sub((pos as u64)) }),
            )) as usize)
        };
        let mut __v = Vec::with_capacity((__tmp_95) + 1);
        (__tmp_94).with_slice((__tmp_95), |__s| __v.extend_from_slice(__s));
        __v.push(0);
        __v
    });
    return;
}
pub fn basic_string_append_14(
    self_: LvalueRef<Vec<i8>>,
    other: LvalueRef<Const<Vec<i8>>>,
    mut pos: usize,
    mut n: usize,
) -> LvalueRef<Vec<i8>> {
    let self_ = self_.as_pointer();
    let other = other.const_cast();
    return LvalueRef::bind({
        let mut __tmp_96 = {
            {
                let __v: Value<Vec<i8>> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    basic_string_construct_17(
                        __v.as_pointer(),
                        LvalueRef::bind((other).clone()),
                        pos,
                        n,
                    )
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
        self_.with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_96).chars()));
        (self_).clone()
    });
}
pub fn basic_string_assign_12(
    self_: LvalueRef<Vec<i8>>,
    other: LvalueRef<Const<Vec<i8>>>,
) -> LvalueRef<Vec<i8>> {
    let self_ = self_.as_pointer();
    let other = other.const_cast();
    return LvalueRef::bind({
        self_.write(({ (*other.upgrade().deref()).clone() }));
        (self_).clone()
    });
}
pub fn basic_string_replace_13(
    self_: LvalueRef<Vec<i8>>,
    mut pos: usize,
    mut count: usize,
    other: LvalueRef<Const<Vec<i8>>>,
) -> LvalueRef<Vec<i8>> {
    let self_ = self_.as_pointer();
    let other = other.const_cast();
    if ({ (other).clone() } == { (self_).clone() }) {
        let copy: Value<Vec<i8>> = Rc::new(RefCell::new((*other.upgrade().deref()).clone()));
        let _dtor_copy = DestroyGuard::new(&copy);
        return LvalueRef::bind({
            let mut __tmp_97 = { (copy.decay()) };
            let mut __tmp_98 = { ((*copy.borrow()).len() - 1) };
            let __s = (__tmp_97).with_slice((__tmp_98), |__s| __s.to_vec());
            self_.with_mut(|__v: &mut Vec<i8>| __v.replace_chars((pos), (count), &__s));
            (self_).clone()
        });
    }
    return LvalueRef::bind({
        let mut __tmp_99 = { (other.decay()) };
        let mut __tmp_100 = { ((*other.upgrade().deref()).len() - 1) };
        let __s = (__tmp_99).with_slice((__tmp_100), |__s| __s.to_vec());
        self_.with_mut(|__v: &mut Vec<i8>| __v.replace_chars((pos), (count), &__s));
        (self_).clone()
    });
}
pub fn basic_string_swap_11(self_: LvalueRef<Vec<i8>>, other: LvalueRef<Vec<i8>>) {
    let self_ = self_.as_pointer();
    let other = other.as_pointer();
    swap(
        ((self_).clone()).bind_lvalue(),
        ((other).clone()).bind_lvalue(),
    );
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { type IndirectionResult = LvalueRef<(Value<Vec<i8>>, Value<Vec<i8>>) >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Value<Vec<i8>>, Value<Vec<i8>>) > { let a = a.const_cast(); LvalueRef ::bind ( (( { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (( { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write ( ( { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) } ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for Node {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        Node::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Node {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Node::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
pub fn __cpp2rust_init_globals() {}
