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
        return ({ (a.read()) } == { (b.read()) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<i8>>>,
        b: LvalueRef<Const<Vec<i8>>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return (&(*a.upgrade().deref())) == (&(*b.upgrade().deref()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_equal_to_P_ {}
impl std_equal_to_P_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<P>>,
        b: LvalueRef<Const<P>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return ({ P::operator_eq(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_equal_to_double_ {}
impl std_equal_to_double_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<f64>>,
        b: LvalueRef<Const<f64>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return ({ (a.read()) } == { (b.read()) });
    }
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
        return (value as usize);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_hash_double_ {}
impl std_hash_double_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, value: f64) -> usize {
        let this = this.const_cast();
        let value: Value<f64> = Rc::new(RefCell::new(value));
        return if ((*value.borrow()) != 0_f64) {
            ({
                __cpp2rust_hash_bytes_0(
                    (value.as_pointer()).reinterpret_cast::<u8>(),
                    ::std::mem::size_of::<f64>(),
                    (3339675911_u64 as usize),
                )
            })
        } else {
            0_usize
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
pub fn __cpp2rust_shift_mix_1(mut value: usize) -> usize {
    return (value ^ (value >> 47));
}
pub fn __cpp2rust_hash_bytes_0(mut bytes: Ptr<u8>, mut size: usize, mut seed: usize) -> usize {
    let mut mul: usize = (14313749767032793493_u64 as usize);
    let mut hash: usize = (seed ^ ((size).wrapping_mul(mul)));
    let mut i: usize = 0_usize;
    'loop_: while ((i).wrapping_add(8_usize) <= size) {
        'for_body: {
            let mut word: usize = 0_usize;
            {
                let mut j: usize = 8_usize;
                'loop_: while (j > 0_usize) {
                    'for_body: {
                        word = ({ (word << 8) } | {
                            ((elem!(bytes, ((i).wrapping_add(j)).wrapping_sub(1_usize)).read())
                                as usize)
                        });
                    }
                    j.prefix_dec();
                }
            }
            hash ^= ({ __cpp2rust_shift_mix_1((word).wrapping_mul(mul)) }).wrapping_mul(mul);
            hash = { (hash).wrapping_mul(mul) };
        }
        i = { (i).wrapping_add(8_usize) };
    }
    if (i < size) {
        let mut word: usize = 0_usize;
        {
            let mut j: usize = size;
            'loop_: while (j > i) {
                'for_body: {
                    word = ({ (word << 8) } | {
                        ((elem!(bytes, (j).wrapping_sub(1_usize)).read()) as usize)
                    });
                }
                j.prefix_dec();
            }
        }
        hash ^= word;
        hash = { (hash).wrapping_mul(mul) };
    }
    hash = ({ __cpp2rust_shift_mix_1(hash) }).wrapping_mul(mul);
    return ({ __cpp2rust_shift_mix_1(hash) });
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
pub struct std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char___
{}
impl std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn key(value: LvalueRef<Const<Vec<i8>>>) -> LvalueRef<Const<Vec<i8>>> {
        let value = value.const_cast();
        return LvalueRef::bind((value).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_set_double_ {}
impl std___cpp2rust_key_of_set_double_ {
    pub fn key(value: LvalueRef<Const<f64>>) -> LvalueRef<Const<f64>> {
        let value = value.const_cast();
        return LvalueRef::bind((value).clone());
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
pub struct std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{}
impl std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ { pub fn key ( value: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>, ) -> LvalueRef<Const<Vec<i8> >> { let value = value.const_cast(); return LvalueRef ::bind ( ((*value.upgrade().deref()) ).0 .as_pointer() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char___
{}
impl
    std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    pub fn key(value: LvalueRef<Const<(Value<P>, Value<Vec<i8>>)>>) -> LvalueRef<Const<P>> {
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
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int__
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_hash_node_std_pair_const_int__int__>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int__ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>::null() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int__ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int__ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int__ > { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > = other.with(|__s| __s . __node_ .clone()) ;
;
;
field!(other, __node_) .write( Ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>::null() ) ;
this .with(|__s| __s . __node_ .clone()) .delete() ;
field!(this , __node_) .write( (node ).clone() ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int__ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); this .with(|__s| __s . __node_ .clone()) .delete() ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int__ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int__ { __node_ : Ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { #[offset(0)] #[byte_size(8)] pub __node_ : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > , }
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>::null() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > = other.with(|__s| __s . __node_ .clone()) ;
;
;
field!(other, __node_) .write( Ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>::null() ) ;
{ let __p = this .with(|__s| __s . __node_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
field!(this , __node_) .write( (node ).clone() ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); { let __p = this .with(|__s| __s . __node_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { __node_ : Ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_hash_node_int_>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int_>,
    ) {
        let other = other.as_pointer();
        field!(this, __node_).write(other.with(|__s| __s.__node_.clone()));
        field!(other, __node_).write(Ptr::<std___cpp2rust_hash_node_int_>::null());
    }
}
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int_ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int_>,
    ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int_> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        let mut node: Ptr<std___cpp2rust_hash_node_int_> = other.with(|__s| __s.__node_.clone());
        field!(other, __node_).write(Ptr::<std___cpp2rust_hash_node_int_>::null());
        this.with(|__s| __s.__node_.clone()).delete();
        field!(this, __node_).write((node).clone());
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        this.with(|__s| __s.__node_.clone()).delete();
    }
}
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int_ {
    fn default() -> Self {
        {
            std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int_ {
                __node_: Ptr::<std___cpp2rust_hash_node_int_>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ { #[offset(0)] #[byte_size(8)] pub __node_ : Ptr< std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ > , }
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____>::null() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ > = other.with(|__s| __s . __node_ .clone()) ;
;
;
field!(other, __node_) .write( Ptr::<std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____>::null() ) ;
{ let __p = this .with(|__s| __s . __node_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
field!(this , __node_) .write( (node ).clone() ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); { let __p = this .with(|__s| __s . __node_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ { __node_ : Ptr::<std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ { #[offset(0)] #[byte_size(8)] pub __node_ : Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ > , }
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>::null() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ > { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = other.with(|__s| __s . __node_ .clone()) ;
;
;
field!(other, __node_) .write( Ptr::<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>::null() ) ;
{ let __p = this .with(|__s| __s . __node_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
field!(this , __node_) .write( (node ).clone() ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); { let __p = this .with(|__s| __s . __node_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ { __node_ : Ptr::<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_hash_node_double_>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double_>,
    ) {
        let other = other.as_pointer();
        field!(this, __node_).write(other.with(|__s| __s.__node_.clone()));
        field!(other, __node_).write(Ptr::<std___cpp2rust_hash_node_double_>::null());
    }
}
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double_ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double_>,
    ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double_> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        let mut node: Ptr<std___cpp2rust_hash_node_double_> = other.with(|__s| __s.__node_.clone());
        field!(other, __node_).write(Ptr::<std___cpp2rust_hash_node_double_>::null());
        this.with(|__s| __s.__node_.clone()).delete();
        field!(this, __node_).write((node).clone());
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        this.with(|__s| __s.__node_.clone()).delete();
    }
}
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double_ {
    fn default() -> Self {
        {
            std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double_ {
                __node_: Ptr::<std___cpp2rust_hash_node_double_>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(24)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(8)] pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int__ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int__::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___ { position : <std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int__ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(24)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(8)] pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { position : <std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(24)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__
{
    #[offset(0)]
    #[byte_size(8)]
    pub position: std___cpp2rust_hash_iterator_int__true_,
    #[offset(8)]
    pub inserted: bool,
    #[offset(16)]
    #[byte_size(8)]
    pub node: std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int_,
}
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int_::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__ { position : <std___cpp2rust_hash_iterator_int__true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int_ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(24)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(8)] pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { position : <std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(24)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(8)] pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____ { position : <std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(24)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_double__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double__
{
    #[offset(0)]
    #[byte_size(8)]
    pub position: std___cpp2rust_hash_iterator_double__true_,
    #[offset(8)]
    pub inserted: bool,
    #[offset(16)]
    #[byte_size(8)]
    pub node: std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double_,
}
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_double__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double__ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_double__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double__ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double_::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_double__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double__ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_double__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double__ { position : <std___cpp2rust_hash_iterator_double__true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double_ >::default() , } } } }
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
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<(Value<i32>, Value<i32>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_hash_node_std_pair_const_int__int__ {
    pub fn constructor_1_2(this: Ptr<Self>, args_0: RvalueRef<i32>, args_1: RvalueRef<i32>) {
        let args_0 = args_0.as_pointer();
        let args_1 = args_1.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        field!(this, value).write((
            Rc::new(RefCell::new((args_0.read()))),
            Rc::new(RefCell::new((args_1.read()))),
        ));
    }
}
impl std___cpp2rust_hash_node_std_pair_const_int__int__ {
    pub fn constructor_2_3(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped, key: RvalueRef<i32>) {
        let key = key.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(0_i32);
        };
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
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write((args.read()));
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
impl Upcast<std___cpp2rust_hash_link> for std___cpp2rust_hash_node_std_pair_const_int__int__ {
    fn upcast(
        __p: Ptr<std___cpp2rust_hash_node_std_pair_const_int__int__>,
    ) -> Ptr<std___cpp2rust_hash_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_hash_node_std_pair_const_int__int__> for std___cpp2rust_hash_link {
    fn downcast(
        __p: Ptr<std___cpp2rust_hash_link>,
    ) -> Ptr<std___cpp2rust_hash_node_std_pair_const_int__int__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(
                std___cpp2rust_hash_node_std_pair_const_int__int__,
                __base
            ))
        })
    }
}
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub  fn constructor_1_1(this: Ptr<Self>, args: RvalueRef<(Value<Vec<i8>>, Value<i32>) >, ) { let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_hash_link >::default() ); field!(this, code).write(0_usize ); Constructor::construct((field_ptr!(this, value)), (((args ).clone()).bind_rvalue(),)) ;
} }
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub  fn constructor_1_2(this: Ptr<Self>, args_0: Ptr< i8 > , args_1: RvalueRef<i32 >, ) { let args_1 = args_1.as_pointer(); field!(this, __base).write(<std___cpp2rust_hash_link >::default() ); field!(this, code).write(0_usize ); field!(this, value).write((Rc::new(RefCell::new(({let mut __bytes = (args_0 ).to_c_bytes(); __bytes.push(0); __bytes} ))), Rc::new(RefCell::new(((args_1.read()) )))) ); } }
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub  fn constructor_1_3(this: Ptr<Self>, args: LvalueRef<(Value<Vec<i8>>, Value<i32>) >, ) { let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_hash_link >::default() ); field!(this, code).write(0_usize ); Constructor::construct((field_ptr!(this, value)), (((args ).clone()).bind_lvalue_const(),)) ;
} }
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub  fn constructor_2_4(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped , key: RvalueRef<Vec<i8> >, ) { let key = key.as_pointer(); field!(this, __base).write(<std___cpp2rust_hash_link >::default() ); field!(this, code).write(0_usize ); { ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write(key.with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ) ;
((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(0_i32 ) ;
} ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__
{
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_link,
    #[offset(8)]
    pub code: usize,
    #[offset(16)]
    #[byte_size(40)]
    pub value: (Value<Vec<i8>>, Value<i32>),
}
impl Upcast<std___cpp2rust_hash_link> for std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ {  fn upcast(__p: Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > ) -> Ptr< std___cpp2rust_hash_link >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__> for std___cpp2rust_hash_link {  fn downcast(__p: Ptr< std___cpp2rust_hash_link > ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) } }
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub  fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write(((*_a0.upgrade().deref()) . __base ).clone() ); field!(this, code).write({ (*_a0.upgrade().deref()) . code  } ); Constructor::construct((field_ptr!(this, value)), ((field_ptr!(_a0 , value) ).bind_rvalue(),)) ;
} }
impl std___cpp2rust_hash_node_int_ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<i32>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        field!(this, value).write((args.read()));
    }
}
impl std___cpp2rust_hash_node_int_ {
    pub fn constructor_1_2(this: Ptr<Self>, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        field!(this, value).write((args.read()));
    }
}
impl std___cpp2rust_hash_node_int_ {
    pub fn constructor_1_3(this: Ptr<Self>, args: LvalueRef<i32>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        field!(this, value).write((args.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_hash_node_int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_link,
    #[offset(8)]
    pub code: usize,
    #[offset(16)]
    pub value: i32,
}
impl Upcast<std___cpp2rust_hash_link> for std___cpp2rust_hash_node_int_ {
    fn upcast(__p: Ptr<std___cpp2rust_hash_node_int_>) -> Ptr<std___cpp2rust_hash_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_hash_node_int_> for std___cpp2rust_hash_link {
    fn downcast(__p: Ptr<std___cpp2rust_hash_link>) -> Ptr<std___cpp2rust_hash_node_int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_hash_node_int_>(offset_of_field!(
                std___cpp2rust_hash_node_int_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_1_1(this: Ptr<Self>, args_0: RvalueRef<P >, args_1: Ptr< i8 > , ) { let args_0 = args_0.as_pointer(); field!(this, __base).write(<std___cpp2rust_hash_link >::default() ); field!(this, code).write(0_usize ); field!(this, value).write((Rc::new(RefCell::new(({ (*args_0.upgrade().deref())  }))), Rc::new(RefCell::new(({let mut __bytes = (args_1 ).to_c_bytes(); __bytes.push(0); __bytes} )))) ); } }
impl std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<(Value<P>, Value<Vec<i8>>) >, ) { let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_hash_link >::default() ); field!(this, code).write(0_usize ); Constructor::construct((field_ptr!(this, value)), (((args ).clone()).bind_lvalue_const(),)) ;
} }
impl std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_2_3(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped , key: RvalueRef<P >, ) { let key = key.as_pointer(); field!(this, __base).write(<std___cpp2rust_hash_link >::default() ); field!(this, code).write(0_usize ); { ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((*key.upgrade().deref()) ) ;
((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(vec![0] ) ;
} ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____
{
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_link,
    #[offset(8)]
    pub code: usize,
    #[offset(16)]
    #[byte_size(40)]
    pub value: (Value<P>, Value<Vec<i8>>),
}
impl Upcast<std___cpp2rust_hash_link> for std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ {  fn upcast(__p: Ptr< std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ > ) -> Ptr< std___cpp2rust_hash_link >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____> for std___cpp2rust_hash_link {  fn downcast(__p: Ptr< std___cpp2rust_hash_link > ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____, __base))) } }
impl std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write(((*_a0.upgrade().deref()) . __base ).clone() ); field!(this, code).write({ (*_a0.upgrade().deref()) . code  } ); Constructor::construct((field_ptr!(this, value)), ((field_ptr!(_a0 , value) ).bind_rvalue(),)) ;
} }
impl std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_1_1(this: Ptr<Self>, args: RvalueRef<Vec<i8>>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        field!(this, value).write(args.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
}
impl std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<Vec<i8>>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        field!(this, value).write((*args.upgrade().deref()).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_link,
    #[offset(8)]
    pub code: usize,
    #[offset(16)]
    #[byte_size(32)]
    pub value: Vec<i8>,
}
impl Upcast<std___cpp2rust_hash_link>
    for std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn upcast(
        __p: Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
    ) -> Ptr<std___cpp2rust_hash_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___> for std___cpp2rust_hash_link {  fn downcast(__p: Ptr< std___cpp2rust_hash_link > ) -> Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))) } }
impl std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write(((*_a0.upgrade().deref()).__base).clone());
        field!(this, code).write({ (*_a0.upgrade().deref()).code });
        field!(this, value)
            .write(field!(_a0, value).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
}
impl std___cpp2rust_hash_node_double_ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<f64>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        field!(this, value).write((args.read()));
    }
}
impl std___cpp2rust_hash_node_double_ {
    pub fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<f64>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        field!(this, value).write((args.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_hash_node_double_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_link,
    #[offset(8)]
    pub code: usize,
    #[offset(16)]
    pub value: f64,
}
impl Upcast<std___cpp2rust_hash_link> for std___cpp2rust_hash_node_double_ {
    fn upcast(__p: Ptr<std___cpp2rust_hash_node_double_>) -> Ptr<std___cpp2rust_hash_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_hash_node_double_> for std___cpp2rust_hash_link {
    fn downcast(__p: Ptr<std___cpp2rust_hash_link>) -> Ptr<std___cpp2rust_hash_node_double_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_hash_node_double_>(offset_of_field!(
                std___cpp2rust_hash_node_double_,
                __base
            ))
        })
    }
}
pub fn __cpp2rust_next_bucket_count_2(mut n: usize) -> usize {
    if (n < 14_usize) {
        return (({
            let __idx0 = (n) as usize;
            small_3.with(|rc| rc.borrow()[__idx0])
        }) as usize);
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div((::std::mem::size_of::<u32>() as usize));
    let mut first: usize = 0_usize;
    'loop_: while (count > 0_usize) {
        let mut half: usize = (count).wrapping_div(2_usize);
        if ((({
            let __idx0 = ((first).wrapping_add(half)) as usize;
            primes_4.with(|rc| rc.borrow()[__idx0])
        }) as usize)
            < n)
        {
            first = { (first).wrapping_add((half).wrapping_add(1_usize)) };
            count = { (count).wrapping_sub((half).wrapping_add(1_usize)) };
        } else {
            count = half;
        }
    }
    return if (first
        < (::std::mem::size_of::<[u32; 239]>() as usize)
            .wrapping_div((::std::mem::size_of::<u32>() as usize)))
    {
        (({
            let __idx0 = (first) as usize;
            primes_4.with(|rc| rc.borrow()[__idx0])
        }) as usize)
    } else {
        (n | 1_usize)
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
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(
                    offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<i32>, Value<i32>)> {
        let this = this.const_cast();
        return (field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(
                    offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_> {
        let this = this.as_pointer();
        field!(this, __link_).write(
            this.with(|__s| __s.__link_.clone())
                .with(|__s| __s.next.clone()),
        );
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ =
            (*this.upgrade().deref()).clone();
        field!(this, __link_).write(
            this.with(|__s| __s.__link_.clone())
                .with(|__s| __s.next.clone()),
        );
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
        field!(this, __link_).write(other.with(|__s| __s.__link_.clone()));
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
impl std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_hash_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<(Value<i32>, Value<i32>)>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(
                    offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_> {
        let this = this.as_pointer();
        field!(this, __link_).write(
            this.with(|__s| __s.__link_.clone())
                .with(|__s| __s.next.clone()),
        );
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ =
            (*this.upgrade().deref()).clone();
        field!(this, __link_).write(
            this.with(|__s| __s.__link_.clone())
                .with(|__s| __s.next.clone()),
        );
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<i32>)>>;
    type IteratorCategory = ForwardIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_hash_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Value<Vec<i8>>, Value<i32>) > { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) , value) ) ;
} pub fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> Ptr< (Value<Vec<i8>>, Value<i32>) > { let this = this.const_cast(); return ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) , value) ) ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > { let this = this.as_pointer(); field!(this , __link_) .write( this .with(|__s| __s . __link_ .clone()) .with(|__s| __s . next .clone()) ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); let mut old : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ = (( * this .upgrade().deref() ) ).clone() ;
;
;
field!(this , __link_) .write( this .with(|__s| __s . __link_ .clone()) .with(|__s| __s . next .clone()) ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<i32>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<i32>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<i32>) >; type IteratorCategory = ForwardIteratorTag ; }
impl Default for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { fn default() -> Self { { std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { __link_ : Ptr::<std___cpp2rust_hash_link>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ { }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<i32>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<i32>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>; type IteratorCategory = ForwardIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_int__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_int__true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_hash_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_hash_node_int_>(offset_of_field!(
                    std___cpp2rust_hash_node_int_,
                    __base
                ))
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_int__true_> {
        let this = this.as_pointer();
        field!(this, __link_).write(
            this.with(|__s| __s.__link_.clone())
                .with(|__s| __s.next.clone()),
        );
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_int__true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_hash_iterator_int__true_ = (*this.upgrade().deref()).clone();
        field!(this, __link_).write(
            this.with(|__s| __s.__link_.clone())
                .with(|__s| __s.next.clone()),
        );
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for std___cpp2rust_hash_iterator_int__true_ {
    fn default() -> Self {
        {
            std___cpp2rust_hash_iterator_int__true_ {
                __link_: Ptr::<std___cpp2rust_hash_link>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_hash_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Value<P>, Value<Vec<i8>>) > { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____, __base))) , value) ) ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ > { let this = this.as_pointer(); field!(this , __link_) .write( this .with(|__s| __s . __link_ .clone()) .with(|__s| __s . next .clone()) ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { let this = this.as_pointer(); let mut old : std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ = (( * this .upgrade().deref() ) ).clone() ;
;
;
field!(this , __link_) .write( this .with(|__s| __s . __link_ .clone()) .with(|__s| __s . next .clone()) ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { type DifferenceType = isize ; type ValueType = (Value<P>, Value<Vec<i8>>) ; type Pointer = Ptr< (Value<P>, Value<Vec<i8>>) > ; type Reference = LvalueRef<(Value<P>, Value<Vec<i8>>) >; type IteratorCategory = ForwardIteratorTag ; }
impl Default for std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { fn default() -> Self { { std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { __link_ : Ptr::<std___cpp2rust_hash_link>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { type DifferenceType = isize ; type ValueType = (Value<P>, Value<Vec<i8>>) ; type Pointer = Ptr< (Value<P>, Value<Vec<i8>>) > ; type Reference = LvalueRef<Const<(Value<P>, Value<Vec<i8>>) >>; type IteratorCategory = ForwardIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_hash_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<Vec<i8> >> { let this = this.const_cast(); return LvalueRef ::bind ( field_ref!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))) , value).as_pointer() ) ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > { let this = this.as_pointer(); field!(this , __link_) .write( this .with(|__s| __s . __link_ .clone()) .with(|__s| __s . next .clone()) ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = this.as_pointer(); let mut old : std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = (( * this .upgrade().deref() ) ).clone() ;
;
;
field!(this , __link_) .write( this .with(|__s| __s . __link_ .clone()) .with(|__s| __s . next .clone()) ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { type DifferenceType = isize ; type ValueType = Vec<i8> ; type Pointer = Ptr< Vec<i8> > ; type Reference = LvalueRef<Const<Vec<i8> >>; type IteratorCategory = ForwardIteratorTag ; }
impl Default for std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { fn default() -> Self { { std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { __link_ : Ptr::<std___cpp2rust_hash_link>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_double__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_double__true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_hash_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<f64>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_hash_node_double_>(offset_of_field!(
                    std___cpp2rust_hash_node_double_,
                    __base
                ))
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_double__true_> {
        let this = this.as_pointer();
        field!(this, __link_).write(
            this.with(|__s| __s.__link_.clone())
                .with(|__s| __s.next.clone()),
        );
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_double__true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_hash_iterator_double__true_ = (*this.upgrade().deref()).clone();
        field!(this, __link_).write(
            this.with(|__s| __s.__link_.clone())
                .with(|__s| __s.next.clone()),
        );
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_double__true_ {
    type DifferenceType = isize;
    type ValueType = f64;
    type Pointer = Ptr<f64>;
    type Reference = LvalueRef<Const<f64>>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for std___cpp2rust_hash_iterator_double__true_ {
    fn default() -> Self {
        {
            std___cpp2rust_hash_iterator_double__true_ {
                __link_: Ptr::<std___cpp2rust_hash_link>::null(),
            }
        }
    }
}
pub fn operator_eq_5(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_eq_6(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ >>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_eq_7(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_int__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_eq_8(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_eq_9(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_double__true_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_double__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_eq_10(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_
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
}
impl std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ { pub  fn constructor_1(this: Ptr<Self>, mut buckets: usize , hash: LvalueRef<Const<std_hash_int_ >>, equal: LvalueRef<Const<std_equal_to_int_ >>, ) { let hash = hash.const_cast(); let equal = equal.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(hash.read() ); field!(this, equal_).write(equal.read() ); ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __reset ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __reset ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) } ) , ) } ) ;
} pub  fn constructor_4(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_5(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ >, ) { let other = other.as_pointer(); field!(this, head_).write(other.with(|__s| __s . head_ .clone()) ); field!(this, buckets_).write(other.with(|__s| __s . buckets_ .clone()) ); field!(this, bucket_count_).write(other.with(|__s| __s . bucket_count_ ) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, max_load_factor_).write(other.with(|__s| __s . max_load_factor_ ) ); field!(this, next_resize_).write(other.with(|__s| __s . next_resize_ ) ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} pub fn begin_10 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn begin_11 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ { let this = this.const_cast(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___true_::constructor_2(__v.as_pointer(), this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_13 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_14 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ { let this = this.const_cast(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___true_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return this .with(|__s| __s . size_ ) ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __reset ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . bucket_count_ ) , ) } ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} pub fn erase_33 ( this: LvalueRef<Self> , mut position : std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let mut next : Ptr< std___cpp2rust_hash_link > = position . __link_ .with(|__s| __s . next .clone()) ;
;
;
( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __detach ( LvalueRef::bind(this.clone()) , (position . __link_ ).clone() , ) } ) .delete() ;
return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), (next ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn erase_34 ( this: LvalueRef<Self> , first : std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ , last : std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let first : Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ >  = Rc::new(RefCell::new(first)) ;
let last : Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ >  = Rc::new(RefCell::new(last)) ;
'loop_: while ! ( ( { operator_eq_10 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( last .as_pointer() ) , ) } ) ) { { temporary!(__tmp_1: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_0: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));MoveAssignable::move_assign((first .as_pointer() ).bind_lvalue(), (temporary!(__tmp_0, std___cpp2rust_hash_iterator_std_pair_const_int__int___true_::constructor_3_1(__tmp_0.as_pointer(), LvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: erase_33 ( LvalueRef::bind(this.clone()) , { ((*first.borrow()) ).clone()  } , ) } ) ))) )) )).bind_rvalue()).as_pointer() } ;
} return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), { (*last.borrow()) . __link_ .clone() } ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn erase_35 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> usize { let this = this.as_pointer(); let key = key.const_cast(); let mut old_size : usize = this .with(|__s| __s . size_ ) ;
;
;
object!(range, ((Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>, Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>) ), |range| ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: equal_range_45 ( LvalueRef::bind(this.clone()) , range.clone() , LvalueRef ::bind ( (key ).clone() ) , ) } ) ); ;
;
( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: erase_34 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind({ ((*range.borrow()) ).0 .as_pointer()  })) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind({ ((*range.borrow()) ).1 .as_pointer()  })) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ) } ) ;
return ( old_size ) . wrapping_sub ( this .with(|__s| __s . size_ ) ) ;
} pub fn find_41 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), (( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __find_72_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ( { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , (key.read()) , ) } ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn find_42 ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ { let this = this.const_cast(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___true_::constructor_2(__v.as_pointer(), (( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __find_72_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ( { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , (key.read()) , ) } ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn count ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> usize { let this = this.const_cast(); let key = key.const_cast(); return ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __count_71_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
} pub fn equal_range_45 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>, Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>) > , key: LvalueRef<Const<i32 >>, ) { let this = this.as_pointer(); let key = key.const_cast(); let mut first : Ptr< std___cpp2rust_hash_link > = (( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __find_72_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ( { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , (key.read()) , ) } ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
__return .write ( (Rc::new(RefCell::new(({ let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), (first ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ))), Rc::new(RefCell::new(({ let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __after_equal_73_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , (first ).clone() , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } )))) ) ;
return ;
;
} pub fn bucket_count ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return this .with(|__s| __s . bucket_count_ ) ;
} pub fn rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut needed : usize = ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __buckets_for ( LvalueRef::bind(this.clone()) , ( this .with(|__s| __s . size_ ) ) . wrapping_add ( 1_usize ) , ) } ) ;
;
;
count = ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __next_bucket_count ( LvalueRef::bind(this.clone()) , if ( count < needed ) { needed } else { count } , ) } ) ;
if ( count != this .with(|__s| __s . bucket_count_ ) ) { ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __rehash ( LvalueRef::bind(this.clone()) , count , ) } ) ;
} } pub fn reserve ( this: LvalueRef<Self> , mut size : usize , ) { let this = this.as_pointer(); ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: rehash ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __buckets_for ( LvalueRef::bind(this.clone()) , size , ) } ) , ) } ) ;
} pub fn __key_of ( position : std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ , ) -> LvalueRef<Const<i32 >> { let position : Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ >  = Rc::new(RefCell::new(position)) ;
return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( (( { std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).const_cast() ) , ) } ) ).const_cast() ) ;
} pub fn __detach ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > { let this = this.as_pointer(); let mut bucket : usize = ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } ) ;
;
;
let mut previous : Ptr< std___cpp2rust_hash_link > = ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ;
;
;
'loop_: while ({ previous .with(|__s| __s . next .clone())  } != { (link ).clone() }) { previous = previous .with(|__s| __s . next .clone()) ;
} let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
let mut next_bucket : usize = if ! ( ( next ).is_null() ) { ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __bucket ( LvalueRef::bind(this.clone()) , (next ).clone() , ) } ) } else { bucket } ;
;
;
if ( next_bucket != bucket ) { elem!(this .with(|__s| __s . buckets_ .clone()) , next_bucket ) .write( (previous ).clone() ) ;
} if ( ({ (previous ).clone() } == { ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() )  }) ) && ( ( ( ( next ).is_null() ) || ( ( next_bucket != bucket ) ) ) ) { elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} field!(previous , next) .write( (next ).clone() ) ;
field!(link , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_dec (); }) ;
return (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) ;
} fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) .with(|__s| __s . code ) ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize = ( { __cpp2rust_next_bucket_count_2 ( n , ) } ) ;
;
;
if ( n != 0_usize ) { field!(this , next_resize_) .write( ( ( ( ( count as f64 ) * ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ) as usize ) ) ;
} return count ;
} fn __buckets_for ( this: LvalueRef<Const<Self>> , mut size : usize , ) -> usize { let this = this.const_cast(); let mut count : f64 = ( ( size as f64 ) / ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ;
;
;
let mut buckets : usize = ( count as usize ) ;
;
;
return if ( ( buckets as f64 ) < count ) { ( buckets ) . wrapping_add ( 1_usize ) } else { buckets } ;
} fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = this.as_pointer(); if ( ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) <= this .with(|__s| __s . next_resize_ ) ) { ;
return ;
;
} let mut size : usize = ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) ;
;
;
if ( ( this .with(|__s| __s . next_resize_ ) == 0_usize ) ) && ( ( size < 11_usize ) ) { size = 11_usize ;
} let mut needed : f64 = ( ( size as f64 ) / ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ;
;
;
if ( needed >= ( this .with(|__s| __s . bucket_count_ ) as f64 ) ) { let mut count : usize = ( ( needed as usize ) ) . wrapping_add ( 1_usize ) ;
;
;
if ( count < ( this .with(|__s| __s . bucket_count_ ) ) . wrapping_mul ( 2_usize ) ) { count = ( this .with(|__s| __s . bucket_count_ ) ) . wrapping_mul ( 2_usize ) ;
} ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __rehash ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) } ) , ) } ) ;
} else { field!(this , next_resize_) .write( ( ( ( ( this .with(|__s| __s . bucket_count_ ) as f64 ) * ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ) as usize ) ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > , mut code : usize , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); { ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __grow ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
field!(node , code) .write( code ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) , ) } ) ;
} field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() ) { field!(link , next) .write( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ) ;
field!(( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( (link ).clone() ) ;
if ! ( ( link .with(|__s| __s . next .clone()) ).is_null() ) { elem!(this .with(|__s| __s . buckets_ .clone()) , ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __bucket ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . next .clone()) , ) } ) ) .write( (link ).clone() ) ;
} elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( this .with(|__s| __s . head_ .clone()) ) ;
} fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
let mut bucket : usize = ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } ) ;
;
;
{ ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) } ) ;
} previous = (link ).clone() ;
previous_bucket = bucket ;
link = (next ).clone() ;
} } fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); if ( ( count != this .with(|__s| __s . bucket_count_ ) ) ) || ( ( this .with(|__s| __s . buckets_ .clone()) ).is_null() ) { this .with(|__s| __s . buckets_ .clone()) .delete() ;
field!(this , buckets_) .write( Ptr::alloc_array((0..count ).map(|_| Ptr::<std___cpp2rust_hash_link>::null()).collect::<Box<[Ptr< std___cpp2rust_hash_link > ]>>()) ) ;
field!(this , bucket_count_) .write( count ) ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while ( i < count ) { 'for_body: { elem!(this .with(|__s| __s . buckets_ .clone()) , i ) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} i . prefix_inc () ;
} } } fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
field!(this , size_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
(link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) .delete() ;
link = (next ).clone() ;
} field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __reset ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . bucket_count_ ) , ) } ) ;
let mut last : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) ;
;
;
{ let mut link : Ptr< std___cpp2rust_hash_link > = other.with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > = { let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init()); std___cpp2rust_hash_node_std_pair_const_int__int__::constructor_1_1(__p.clone(), LvalueRef::bind(field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) , value) )) ;
__p } ;
;
;
field!(node , code) .write( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) .with(|__s| __s . code ) ) ;
field!(last , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
let mut bucket : usize = ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __bucket ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( (last ).clone() ) ;
} last = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} link = link .with(|__s| __s . next .clone()) ;
} } field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
field!(this , max_load_factor_) .write( other.with(|__s| __s . max_load_factor_ ) ) ;
field!(this , next_resize_) .write( other.with(|__s| __s . next_resize_ ) ) ;
} fn __count_71_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> usize { let this = this.const_cast(); let key = key.const_cast(); let mut link : Ptr< std___cpp2rust_hash_link > = (( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __find_72_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ( { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , (key.read()) , ) } ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
let mut count : usize = 0_usize ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ( { std_equal_to_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ) { count . prefix_inc () ;
link = link .with(|__s| __s . next .clone()) ;
} return count ;
} fn __find_72_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { return Ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ({ ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } )  } == { bucket  }) ) { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) ;
;
;
if ( ({ node .with(|__s| __s . code )  } == { code  }) ) && ( ( { std_equal_to_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ) { return node ;
} link = link .with(|__s| __s . next .clone()) ;
} return Ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>::null() ;
} fn __after_equal_73_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, mut link : Ptr< std___cpp2rust_hash_link > , ) -> Ptr< std___cpp2rust_hash_link > { let this = this.const_cast(); let key = key.const_cast(); 'loop_: while ( ! ( ( link ).is_null() ) ) && ( ( { std_equal_to_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ) { link = link .with(|__s| __s . next .clone()) ;
} return link ;
} }
impl Destructible for std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
this .with(|__s| __s . buckets_ .clone()) .delete() ;
this .with(|__s| __s . head_ .clone()) .delete() ;
} }
impl CopyAssignable for std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , hash_) .write( other.with(|__s| __s . hash_ ) ) ;
field!(this , equal_) .write( other.with(|__s| __s . equal_ ) ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: clear ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_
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
    hash_: StringHash,
    #[offset(49)]
    #[byte_size(1)]
    equal_: std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___,
}
impl std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { pub  fn constructor_1(this: Ptr<Self>, mut buckets: usize , hash: LvalueRef<Const<StringHash >>, equal: LvalueRef<Const<std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ >>, ) { let hash = hash.const_cast(); let equal = equal.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write((*hash.upgrade().deref()) ); field!(this, equal_).write(equal.read() ); ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __reset ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __reset ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) } ) , ) } ) ;
} pub  fn constructor_4(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_5(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ >, ) { let other = other.as_pointer(); field!(this, head_).write(other.with(|__s| __s . head_ .clone()) ); field!(this, buckets_).write(other.with(|__s| __s . buckets_ .clone()) ); field!(this, bucket_count_).write(other.with(|__s| __s . bucket_count_ ) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, max_load_factor_).write(other.with(|__s| __s . max_load_factor_ ) ); field!(this, next_resize_).write(other.with(|__s| __s . next_resize_ ) ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} pub fn begin_10 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_13 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __reset ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . bucket_count_ ) , ) } ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<Vec<i8> >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) .with(|__s| __s . code ) ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize = ( { __cpp2rust_next_bucket_count_2 ( n , ) } ) ;
;
;
if ( n != 0_usize ) { field!(this , next_resize_) .write( ( ( ( ( count as f64 ) * ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ) as usize ) ) ;
} return count ;
} fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = this.as_pointer(); if ( ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) <= this .with(|__s| __s . next_resize_ ) ) { ;
return ;
;
} let mut size : usize = ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) ;
;
;
if ( ( this .with(|__s| __s . next_resize_ ) == 0_usize ) ) && ( ( size < 11_usize ) ) { size = 11_usize ;
} let mut needed : f64 = ( ( size as f64 ) / ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ;
;
;
if ( needed >= ( this .with(|__s| __s . bucket_count_ ) as f64 ) ) { let mut count : usize = ( ( needed as usize ) ) . wrapping_add ( 1_usize ) ;
;
;
if ( count < ( this .with(|__s| __s . bucket_count_ ) ) . wrapping_mul ( 2_usize ) ) { count = ( this .with(|__s| __s . bucket_count_ ) ) . wrapping_mul ( 2_usize ) ;
} ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __rehash ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) } ) , ) } ) ;
} else { field!(this , next_resize_) .write( ( ( ( ( this .with(|__s| __s . bucket_count_ ) as f64 ) * ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ) as usize ) ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > , mut code : usize , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); { ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __grow ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
field!(node , code) .write( code ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) , ) } ) ;
} field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() ) { field!(link , next) .write( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ) ;
field!(( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( (link ).clone() ) ;
if ! ( ( link .with(|__s| __s . next .clone()) ).is_null() ) { elem!(this .with(|__s| __s . buckets_ .clone()) , ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __bucket ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . next .clone()) , ) } ) ) .write( (link ).clone() ) ;
} elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( this .with(|__s| __s . head_ .clone()) ) ;
} fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
let mut bucket : usize = ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } ) ;
;
;
{ ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) } ) ;
} previous = (link ).clone() ;
previous_bucket = bucket ;
link = (next ).clone() ;
} } fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); if ( ( count != this .with(|__s| __s . bucket_count_ ) ) ) || ( ( this .with(|__s| __s . buckets_ .clone()) ).is_null() ) { this .with(|__s| __s . buckets_ .clone()) .delete() ;
field!(this , buckets_) .write( Ptr::alloc_array((0..count ).map(|_| Ptr::<std___cpp2rust_hash_link>::null()).collect::<Box<[Ptr< std___cpp2rust_hash_link > ]>>()) ) ;
field!(this , bucket_count_) .write( count ) ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while ( i < count ) { 'for_body: { elem!(this .with(|__s| __s . buckets_ .clone()) , i ) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} i . prefix_inc () ;
} } } fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
field!(this , size_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
{ let __p = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
link = (next ).clone() ;
} field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __reset ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . bucket_count_ ) , ) } ) ;
let mut last : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) ;
;
;
{ let mut link : Ptr< std___cpp2rust_hash_link > = other.with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > = { let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  as ZeroInitialization>::zero_init()); std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_1_3(__p.clone(), LvalueRef::bind(field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) , value) )) ;
__p } ;
;
;
field!(node , code) .write( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) .with(|__s| __s . code ) ) ;
field!(last , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
let mut bucket : usize = ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __bucket ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( (last ).clone() ) ;
} last = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} link = link .with(|__s| __s . next .clone()) ;
} } field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
field!(this , max_load_factor_) .write( other.with(|__s| __s . max_load_factor_ ) ) ;
field!(this , next_resize_) .write( other.with(|__s| __s . next_resize_ ) ) ;
} fn __find_72_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { return Ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ({ ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } )  } == { bucket  }) ) { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) ;
;
;
if ( ({ node .with(|__s| __s . code )  } == { code  }) ) && ( ( { std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ) { return node ;
} link = link .with(|__s| __s . next .clone()) ;
} return Ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>::null() ;
} }
impl Destructible for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
this .with(|__s| __s . buckets_ .clone()) .delete() ;
this .with(|__s| __s . head_ .clone()) .delete() ;
} }
impl CopyAssignable for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , hash_) .write( other.with(|__s| __s . hash_ ) ) ;
field!(this , equal_) .write( other.with(|__s| __s . equal_ ) ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: clear ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_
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
}
impl std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ { pub  fn constructor_3(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<i32> >, mut buckets: usize , hash: LvalueRef<Const<std_hash_int_ >>, equal: LvalueRef<Const<std_equal_to_int_ >>, ) { let values = values.as_pointer(); let hash = hash.const_cast(); let equal = equal.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(hash.read() ); field!(this, equal_).write(equal.read() ); ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __reset ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
{ } ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __reset ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) } ) , ) } ) ;
{ ;
let __begin0 : Value<Ptr< i32 > > = Rc::new(RefCell::new(({ ((*values.upgrade().deref()) ).begin() }) )) ;
;
;
let __end0 : Value<Ptr< i32 > > = Rc::new(RefCell::new(({ ((*values.upgrade().deref()) ).end() }) )) ;
;
;
'loop_: for _ in Iterator::new( (__begin0 .as_pointer() ).bind_lvalue() , (__end0 .as_pointer() ).bind_lvalue_const() ) { let value : Ptr< i32 > = ((*__begin0.borrow()) ).clone() ;
;
;
{ let __v: Value<(Value<std___cpp2rust_hash_iterator_int__true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: insert_24 ( LvalueRef::bind(this.clone()) , __v.as_pointer() , LvalueRef ::bind ( (value ).clone() ) , ) } ) ;
} ;
} } } pub  fn constructor_4(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_5(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ >, ) { let other = other.as_pointer(); field!(this, head_).write(other.with(|__s| __s . head_ .clone()) ); field!(this, buckets_).write(other.with(|__s| __s . buckets_ .clone()) ); field!(this, bucket_count_).write(other.with(|__s| __s . bucket_count_ ) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, max_load_factor_).write(other.with(|__s| __s . max_load_factor_ ) ); field!(this, next_resize_).write(other.with(|__s| __s . next_resize_ ) ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} pub fn begin_10 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_int__true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_int__true_::constructor_2(__v.as_pointer(), this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_13 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_int__true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_int__true_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __reset ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . bucket_count_ ) , ) } ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} pub fn insert_24 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_int__true_>, Value<bool>) > , value: LvalueRef<Const<i32 >>, ) { let this = this.as_pointer(); let value = value.const_cast(); { let mut code : usize = ( { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , ((( { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( (value ).clone() ) , ) } ) ).const_cast().read()) , ) } ) ;
;
;
{ let mut node : Ptr< std___cpp2rust_hash_node_int_ > = ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __find_72_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( (value ).clone() ) , ) } ) ).const_cast() ) , code , ) } ) ;
;
;
if ! ( node ).is_null() { __return .write ( (Rc::new(RefCell::new(({ let __v: Value<std___cpp2rust_hash_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_int__true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __attach ( LvalueRef::bind(this.clone()) , { let __p = Ptr::alloc(<std___cpp2rust_hash_node_int_  as ZeroInitialization>::zero_init()); std___cpp2rust_hash_node_int_::constructor_1_1(__p.clone(), LvalueRef::bind((value ).clone() )) ;
__p } , code , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn insert_25 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_int__true_>, Value<bool>) > , value: RvalueRef<i32 >, ) { let this = this.as_pointer(); let value = value.as_pointer(); { let mut code : usize = ( { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , ((( { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( (value ).clone() ) , ) } ) ).const_cast().read()) , ) } ) ;
;
;
{ let mut node : Ptr< std___cpp2rust_hash_node_int_ > = ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __find_72_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( (value ).clone() ) , ) } ) ).const_cast() ) , code , ) } ) ;
;
;
if ! ( node ).is_null() { __return .write ( (Rc::new(RefCell::new(({ let __v: Value<std___cpp2rust_hash_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_int__true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __attach ( LvalueRef::bind(this.clone()) , { let __p = Ptr::alloc(<std___cpp2rust_hash_node_int_  as ZeroInitialization>::zero_init()); std___cpp2rust_hash_node_int_::constructor_1_2(__p.clone(), RvalueRef::bind((value ).clone() )) ;
__p } , code , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn contains ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> bool { let this = this.const_cast(); let key = key.const_cast(); return ! ( ( ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __find_72_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ( { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , (key.read()) , ) } ) , ) } ) ).is_null() ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_int_>(offset_of_field!(std___cpp2rust_hash_node_int_, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_int_>(offset_of_field!(std___cpp2rust_hash_node_int_, __base))) .with(|__s| __s . code ) ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize = ( { __cpp2rust_next_bucket_count_2 ( n , ) } ) ;
;
;
if ( n != 0_usize ) { field!(this , next_resize_) .write( ( ( ( ( count as f64 ) * ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ) as usize ) ) ;
} return count ;
} fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = this.as_pointer(); if ( ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) <= this .with(|__s| __s . next_resize_ ) ) { ;
return ;
;
} let mut size : usize = ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) ;
;
;
if ( ( this .with(|__s| __s . next_resize_ ) == 0_usize ) ) && ( ( size < 11_usize ) ) { size = 11_usize ;
} let mut needed : f64 = ( ( size as f64 ) / ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ;
;
;
if ( needed >= ( this .with(|__s| __s . bucket_count_ ) as f64 ) ) { let mut count : usize = ( ( needed as usize ) ) . wrapping_add ( 1_usize ) ;
;
;
if ( count < ( this .with(|__s| __s . bucket_count_ ) ) . wrapping_mul ( 2_usize ) ) { count = ( this .with(|__s| __s . bucket_count_ ) ) . wrapping_mul ( 2_usize ) ;
} ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __rehash ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) } ) , ) } ) ;
} else { field!(this , next_resize_) .write( ( ( ( ( this .with(|__s| __s . bucket_count_ ) as f64 ) * ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ) as usize ) ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_int_ > , mut code : usize , ) -> std___cpp2rust_hash_iterator_int__true_ { let this = this.as_pointer(); { ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __grow ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
field!(node , code) .write( code ) ;
( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) , ) } ) ;
} field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_int__true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() ) { field!(link , next) .write( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ) ;
field!(( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( (link ).clone() ) ;
if ! ( ( link .with(|__s| __s . next .clone()) ).is_null() ) { elem!(this .with(|__s| __s . buckets_ .clone()) , ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __bucket ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . next .clone()) , ) } ) ) .write( (link ).clone() ) ;
} elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( this .with(|__s| __s . head_ .clone()) ) ;
} fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
let mut bucket : usize = ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } ) ;
;
;
{ ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) } ) ;
} previous = (link ).clone() ;
previous_bucket = bucket ;
link = (next ).clone() ;
} } fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); if ( ( count != this .with(|__s| __s . bucket_count_ ) ) ) || ( ( this .with(|__s| __s . buckets_ .clone()) ).is_null() ) { this .with(|__s| __s . buckets_ .clone()) .delete() ;
field!(this , buckets_) .write( Ptr::alloc_array((0..count ).map(|_| Ptr::<std___cpp2rust_hash_link>::null()).collect::<Box<[Ptr< std___cpp2rust_hash_link > ]>>()) ) ;
field!(this , bucket_count_) .write( count ) ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while ( i < count ) { 'for_body: { elem!(this .with(|__s| __s . buckets_ .clone()) , i ) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} i . prefix_inc () ;
} } } fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
field!(this , size_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
(link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_int_>(offset_of_field!(std___cpp2rust_hash_node_int_, __base))) .delete() ;
link = (next ).clone() ;
} field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __reset ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . bucket_count_ ) , ) } ) ;
let mut last : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) ;
;
;
{ let mut link : Ptr< std___cpp2rust_hash_link > = other.with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : Ptr< std___cpp2rust_hash_node_int_ > = { let __p = Ptr::alloc(<std___cpp2rust_hash_node_int_  as ZeroInitialization>::zero_init()); std___cpp2rust_hash_node_int_::constructor_1_3(__p.clone(), LvalueRef::bind(field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_int_>(offset_of_field!(std___cpp2rust_hash_node_int_, __base))) , value) )) ;
__p } ;
;
;
field!(node , code) .write( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_int_>(offset_of_field!(std___cpp2rust_hash_node_int_, __base))) .with(|__s| __s . code ) ) ;
field!(last , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
let mut bucket : usize = ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __bucket ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( (last ).clone() ) ;
} last = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} link = link .with(|__s| __s . next .clone()) ;
} } field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
field!(this , max_load_factor_) .write( other.with(|__s| __s . max_load_factor_ ) ) ;
field!(this , next_resize_) .write( other.with(|__s| __s . next_resize_ ) ) ;
} fn __find_72_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_int_ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { return Ptr::<std___cpp2rust_hash_node_int_>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ({ ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } )  } == { bucket  }) ) { let mut node : Ptr< std___cpp2rust_hash_node_int_ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_int_>(offset_of_field!(std___cpp2rust_hash_node_int_, __base))) ;
;
;
if ( ({ node .with(|__s| __s . code )  } == { code  }) ) && ( ( { std_equal_to_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ) { return node ;
} link = link .with(|__s| __s . next .clone()) ;
} return Ptr::<std___cpp2rust_hash_node_int_>::null() ;
} }
impl Destructible for std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
this .with(|__s| __s . buckets_ .clone()) .delete() ;
this .with(|__s| __s . head_ .clone()) .delete() ;
} }
impl CopyAssignable for std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , hash_) .write( other.with(|__s| __s . hash_ ) ) ;
field!(this , equal_) .write( other.with(|__s| __s . equal_ ) ) ;
( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: clear ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: __reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_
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
}
impl std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ { pub  fn constructor_3(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<i32> >, mut buckets: usize , hash: LvalueRef<Const<std_hash_int_ >>, equal: LvalueRef<Const<std_equal_to_int_ >>, ) { let values = values.as_pointer(); let hash = hash.const_cast(); let equal = equal.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(hash.read() ); field!(this, equal_).write(equal.read() ); ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __reset ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
{ if ( buckets < ((*values.upgrade().deref()) ).size() ) { buckets = ((*values.upgrade().deref()) ).size() ;
} } ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __reset ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) } ) , ) } ) ;
{ ;
let __begin0 : Value<Ptr< i32 > > = Rc::new(RefCell::new(({ ((*values.upgrade().deref()) ).begin() }) )) ;
;
;
let __end0 : Value<Ptr< i32 > > = Rc::new(RefCell::new(({ ((*values.upgrade().deref()) ).end() }) )) ;
;
;
'loop_: for _ in Iterator::new( (__begin0 .as_pointer() ).bind_lvalue() , (__end0 .as_pointer() ).bind_lvalue_const() ) { let value : Ptr< i32 > = ((*__begin0.borrow()) ).clone() ;
;
;
( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: insert_24 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) } ) ;
} } } pub  fn constructor_4(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_5(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ >, ) { let other = other.as_pointer(); field!(this, head_).write(other.with(|__s| __s . head_ .clone()) ); field!(this, buckets_).write(other.with(|__s| __s . buckets_ .clone()) ); field!(this, bucket_count_).write(other.with(|__s| __s . bucket_count_ ) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, max_load_factor_).write(other.with(|__s| __s . max_load_factor_ ) ); field!(this, next_resize_).write(other.with(|__s| __s . next_resize_ ) ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} pub fn begin_10 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_int__true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_int__true_::constructor_2(__v.as_pointer(), this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_13 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_int__true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_int__true_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __reset ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . bucket_count_ ) , ) } ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} pub fn insert_24 ( this: LvalueRef<Self> , value: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_hash_iterator_int__true_ { let this = this.as_pointer(); let value = value.const_cast(); { return ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __insert_node ( LvalueRef::bind(this.clone()) , { let __p = Ptr::alloc(<std___cpp2rust_hash_node_int_  as ZeroInitialization>::zero_init()); std___cpp2rust_hash_node_int_::constructor_1_1(__p.clone(), LvalueRef::bind((value ).clone() )) ;
__p } , ) } ) ;
} panic!("ub: non-void function does not return a value") } pub fn insert_25 ( this: LvalueRef<Self> , value: RvalueRef<i32 >, ) -> std___cpp2rust_hash_iterator_int__true_ { let this = this.as_pointer(); let value = value.as_pointer(); { return ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __insert_node ( LvalueRef::bind(this.clone()) , { let __p = Ptr::alloc(<std___cpp2rust_hash_node_int_  as ZeroInitialization>::zero_init()); std___cpp2rust_hash_node_int_::constructor_1_2(__p.clone(), RvalueRef::bind((value ).clone() )) ;
__p } , ) } ) ;
} panic!("ub: non-void function does not return a value") } pub fn erase_33 ( this: LvalueRef<Self> , mut position : std___cpp2rust_hash_iterator_int__true_ , ) -> std___cpp2rust_hash_iterator_int__true_ { let this = this.as_pointer(); let mut next : Ptr< std___cpp2rust_hash_link > = position . __link_ .with(|__s| __s . next .clone()) ;
;
;
( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __detach ( LvalueRef::bind(this.clone()) , (position . __link_ ).clone() , ) } ) .delete() ;
return { let __v: Value<std___cpp2rust_hash_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_int__true_::constructor_2(__v.as_pointer(), (next ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn erase_34 ( this: LvalueRef<Self> , first : std___cpp2rust_hash_iterator_int__true_ , last : std___cpp2rust_hash_iterator_int__true_ , ) -> std___cpp2rust_hash_iterator_int__true_ { let this = this.as_pointer(); let first : Value<std___cpp2rust_hash_iterator_int__true_ >  = Rc::new(RefCell::new(first)) ;
let last : Value<std___cpp2rust_hash_iterator_int__true_ >  = Rc::new(RefCell::new(last)) ;
'loop_: while ! ( ( { operator_eq_7 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( last .as_pointer() ) , ) } ) ) { MoveAssignable::move_assign((first .as_pointer() ).bind_lvalue(), ((Rc::new(RefCell::new(( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: erase_33 ( LvalueRef::bind(this.clone()) , { ((*first.borrow()) ).clone()  } , ) } ) ))).as_pointer()).bind_rvalue()).as_pointer() ;
} return { let __v: Value<std___cpp2rust_hash_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_int__true_::constructor_2(__v.as_pointer(), { (*last.borrow()) . __link_ .clone() } ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn erase_35 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> usize { let this = this.as_pointer(); let key = key.const_cast(); let mut old_size : usize = this .with(|__s| __s . size_ ) ;
;
;
object!(range, ((Value<std___cpp2rust_hash_iterator_int__true_>, Value<std___cpp2rust_hash_iterator_int__true_>) ), |range| ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: equal_range_45 ( LvalueRef::bind(this.clone()) , range.clone() , LvalueRef ::bind ( (key ).clone() ) , ) } ) ); ;
;
( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: erase_34 ( LvalueRef::bind(this.clone()) , { ((*((*range.borrow()) ).0.borrow()) ).clone()  } , { ((*((*range.borrow()) ).1.borrow()) ).clone()  } , ) } ) ;
return ( old_size ) . wrapping_sub ( this .with(|__s| __s . size_ ) ) ;
} pub fn equal_range_45 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_int__true_>, Value<std___cpp2rust_hash_iterator_int__true_>) > , key: LvalueRef<Const<i32 >>, ) { let this = this.as_pointer(); let key = key.const_cast(); let mut first : Ptr< std___cpp2rust_hash_link > = (( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __find_72_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ( { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , (key.read()) , ) } ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
__return .write ( (Rc::new(RefCell::new(({ let __v: Value<std___cpp2rust_hash_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_int__true_::constructor_2(__v.as_pointer(), (first ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ))), Rc::new(RefCell::new(({ let __v: Value<std___cpp2rust_hash_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_int__true_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __after_equal_73_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , (first ).clone() , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } )))) ) ;
return ;
;
} pub fn __detach ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> Ptr< std___cpp2rust_hash_node_int_ > { let this = this.as_pointer(); let mut bucket : usize = ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } ) ;
;
;
let mut previous : Ptr< std___cpp2rust_hash_link > = ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ;
;
;
'loop_: while ({ previous .with(|__s| __s . next .clone())  } != { (link ).clone() }) { previous = previous .with(|__s| __s . next .clone()) ;
} let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
let mut next_bucket : usize = if ! ( ( next ).is_null() ) { ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __bucket ( LvalueRef::bind(this.clone()) , (next ).clone() , ) } ) } else { bucket } ;
;
;
if ( next_bucket != bucket ) { elem!(this .with(|__s| __s . buckets_ .clone()) , next_bucket ) .write( (previous ).clone() ) ;
} if ( ({ (previous ).clone() } == { ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() )  }) ) && ( ( ( ( next ).is_null() ) || ( ( next_bucket != bucket ) ) ) ) { elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} field!(previous , next) .write( (next ).clone() ) ;
field!(link , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_dec (); }) ;
return (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_int_>(offset_of_field!(std___cpp2rust_hash_node_int_, __base))) ;
} fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_int_>(offset_of_field!(std___cpp2rust_hash_node_int_, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_int_>(offset_of_field!(std___cpp2rust_hash_node_int_, __base))) .with(|__s| __s . code ) ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize = ( { __cpp2rust_next_bucket_count_2 ( n , ) } ) ;
;
;
if ( n != 0_usize ) { field!(this , next_resize_) .write( ( ( ( ( count as f64 ) * ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ) as usize ) ) ;
} return count ;
} fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = this.as_pointer(); if ( ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) <= this .with(|__s| __s . next_resize_ ) ) { ;
return ;
;
} let mut size : usize = ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) ;
;
;
if ( ( this .with(|__s| __s . next_resize_ ) == 0_usize ) ) && ( ( size < 11_usize ) ) { size = 11_usize ;
} let mut needed : f64 = ( ( size as f64 ) / ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ;
;
;
if ( needed >= ( this .with(|__s| __s . bucket_count_ ) as f64 ) ) { let mut count : usize = ( ( needed as usize ) ) . wrapping_add ( 1_usize ) ;
;
;
if ( count < ( this .with(|__s| __s . bucket_count_ ) ) . wrapping_mul ( 2_usize ) ) { count = ( this .with(|__s| __s . bucket_count_ ) ) . wrapping_mul ( 2_usize ) ;
} ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __rehash ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) } ) , ) } ) ;
} else { field!(this , next_resize_) .write( ( ( ( ( this .with(|__s| __s . bucket_count_ ) as f64 ) * ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ) as usize ) ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_int_ > , mut code : usize , ) -> std___cpp2rust_hash_iterator_int__true_ { let this = this.as_pointer(); { let mut after : bool = ( ! ( true ) ) && ( ( this .with(|__s| __s . size_ ) <= 20_usize ) ) ;
;
;
( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __grow ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
field!(node , code) .write( code ) ;
let mut bucket : usize = ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
;
;
let mut previous : Ptr< std___cpp2rust_hash_link > = ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __before ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , code , ) } ) ;
;
;
if ( previous ).is_null() { ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , bucket , ) } ) ;
} else { if after { previous = previous .with(|__s| __s . next .clone()) ;
} field!(field!(node , __base), next) .write( previous .with(|__s| __s . next .clone()) ) ;
field!(previous , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
if ( ! ( ( node .with(|__s| __s . __base . next .clone()) ).is_null() ) ) && ( ({ ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __bucket ( LvalueRef::bind(this.clone()) , node .with(|__s| __s . __base . next .clone()) , ) } )  } != { bucket  }) ) { elem!(this .with(|__s| __s . buckets_ .clone()) , ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __bucket ( LvalueRef::bind(this.clone()) , node .with(|__s| __s . __base . next .clone()) , ) } ) ) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
} } } field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_int__true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __before ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
;
;
let mut previous : Ptr< std___cpp2rust_hash_link > = ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ;
;
;
if ( previous ).is_null() { return Ptr::<std___cpp2rust_hash_link>::null() ;
} 'loop_: while ( ! ( ( previous .with(|__s| __s . next .clone()) ).is_null() ) ) && ( ({ ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __bucket ( LvalueRef::bind(this.clone()) , previous .with(|__s| __s . next .clone()) , ) } )  } == { bucket  }) ) { if ( ({ (previous .with(|__s| __s . next .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_int_>(offset_of_field!(std___cpp2rust_hash_node_int_, __base))) .with(|__s| __s . code )  } == { code  }) ) && ( ( { std_equal_to_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_::__key ( previous .with(|__s| __s . next .clone()) , ) } ) ).const_cast() ) , ) } ) ) { return previous ;
} previous = previous .with(|__s| __s . next .clone()) ;
} return Ptr::<std___cpp2rust_hash_link>::null() ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() ) { field!(link , next) .write( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ) ;
field!(( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( (link ).clone() ) ;
if ! ( ( link .with(|__s| __s . next .clone()) ).is_null() ) { elem!(this .with(|__s| __s . buckets_ .clone()) , ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __bucket ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . next .clone()) , ) } ) ) .write( (link ).clone() ) ;
} elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( this .with(|__s| __s . head_ .clone()) ) ;
} fn __insert_node ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_int_ > , ) -> std___cpp2rust_hash_iterator_int__true_ { let this = this.as_pointer(); let mut code : usize = ( { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , ((( { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast().read()) , ) } ) ;
;
;
{ return ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __attach ( LvalueRef::bind(this.clone()) , node , code , ) } ) ;
} panic!("ub: non-void function does not return a value") } fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
let mut bucket : usize = ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } ) ;
;
;
if ( ! ( false ) ) && ( ! ( ( previous ).is_null() ) ) && ( ( previous_bucket == bucket ) ) { field!(link , next) .write( previous .with(|__s| __s . next .clone()) ) ;
field!(previous , next) .write( (link ).clone() ) ;
if ( ! ( ( link .with(|__s| __s . next .clone()) ).is_null() ) ) && ( ({ ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __bucket ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . next .clone()) , ) } )  } != { bucket  }) ) { elem!(this .with(|__s| __s . buckets_ .clone()) , ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __bucket ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . next .clone()) , ) } ) ) .write( (link ).clone() ) ;
} } else { ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) } ) ;
} previous = (link ).clone() ;
previous_bucket = bucket ;
link = (next ).clone() ;
} } fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); if ( ( count != this .with(|__s| __s . bucket_count_ ) ) ) || ( ( this .with(|__s| __s . buckets_ .clone()) ).is_null() ) { this .with(|__s| __s . buckets_ .clone()) .delete() ;
field!(this , buckets_) .write( Ptr::alloc_array((0..count ).map(|_| Ptr::<std___cpp2rust_hash_link>::null()).collect::<Box<[Ptr< std___cpp2rust_hash_link > ]>>()) ) ;
field!(this , bucket_count_) .write( count ) ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while ( i < count ) { 'for_body: { elem!(this .with(|__s| __s . buckets_ .clone()) , i ) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} i . prefix_inc () ;
} } } fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
field!(this , size_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
(link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_int_>(offset_of_field!(std___cpp2rust_hash_node_int_, __base))) .delete() ;
link = (next ).clone() ;
} field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __reset ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . bucket_count_ ) , ) } ) ;
let mut last : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) ;
;
;
{ let mut link : Ptr< std___cpp2rust_hash_link > = other.with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : Ptr< std___cpp2rust_hash_node_int_ > = { let __p = Ptr::alloc(<std___cpp2rust_hash_node_int_  as ZeroInitialization>::zero_init()); std___cpp2rust_hash_node_int_::constructor_1_3(__p.clone(), LvalueRef::bind(field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_int_>(offset_of_field!(std___cpp2rust_hash_node_int_, __base))) , value) )) ;
__p } ;
;
;
field!(node , code) .write( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_int_>(offset_of_field!(std___cpp2rust_hash_node_int_, __base))) .with(|__s| __s . code ) ) ;
field!(last , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
let mut bucket : usize = ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __bucket ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( (last ).clone() ) ;
} last = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} link = link .with(|__s| __s . next .clone()) ;
} } field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
field!(this , max_load_factor_) .write( other.with(|__s| __s . max_load_factor_ ) ) ;
field!(this , next_resize_) .write( other.with(|__s| __s . next_resize_ ) ) ;
} fn __find_72_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_int_ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { return Ptr::<std___cpp2rust_hash_node_int_>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ({ ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } )  } == { bucket  }) ) { let mut node : Ptr< std___cpp2rust_hash_node_int_ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_int_>(offset_of_field!(std___cpp2rust_hash_node_int_, __base))) ;
;
;
if ( ({ node .with(|__s| __s . code )  } == { code  }) ) && ( ( { std_equal_to_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ) { return node ;
} link = link .with(|__s| __s . next .clone()) ;
} return Ptr::<std___cpp2rust_hash_node_int_>::null() ;
} fn __after_equal_73_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, mut link : Ptr< std___cpp2rust_hash_link > , ) -> Ptr< std___cpp2rust_hash_link > { let this = this.const_cast(); let key = key.const_cast(); 'loop_: while ( ! ( ( link ).is_null() ) ) && ( ( { std_equal_to_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ) { link = link .with(|__s| __s . next .clone()) ;
} return link ;
} }
impl Destructible for std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
this .with(|__s| __s . buckets_ .clone()) .delete() ;
this .with(|__s| __s . head_ .clone()) .delete() ;
} }
impl CopyAssignable for std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , hash_) .write( other.with(|__s| __s . hash_ ) ) ;
field!(this , equal_) .write( other.with(|__s| __s . equal_ ) ) ;
( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ >, ) -> LvalueRef<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: clear ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: __reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_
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
    hash_: PH,
    #[offset(49)]
    #[byte_size(1)]
    equal_: std_equal_to_P_,
}
impl std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ { pub  fn constructor_1(this: Ptr<Self>, mut buckets: usize , hash: LvalueRef<Const<PH >>, equal: LvalueRef<Const<std_equal_to_P_ >>, ) { let hash = hash.const_cast(); let equal = equal.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(hash.read() ); field!(this, equal_).write(equal.read() ); ( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __reset ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __reset ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) } ) , ) } ) ;
} pub  fn constructor_4(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); ( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_5(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ >, ) { let other = other.as_pointer(); field!(this, head_).write(other.with(|__s| __s . head_ .clone()) ); field!(this, buckets_).write(other.with(|__s| __s . buckets_ .clone()) ); field!(this, bucket_count_).write(other.with(|__s| __s . bucket_count_ ) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, max_load_factor_).write(other.with(|__s| __s . max_load_factor_ ) ); field!(this, next_resize_).write(other.with(|__s| __s . next_resize_ ) ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return this .with(|__s| __s . size_ ) ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __reset ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . bucket_count_ ) , ) } ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<P >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____, __base))) .with(|__s| __s . code ) ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize = ( { __cpp2rust_next_bucket_count_2 ( n , ) } ) ;
;
;
if ( n != 0_usize ) { field!(this , next_resize_) .write( ( ( ( ( count as f64 ) * ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ) as usize ) ) ;
} return count ;
} fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = this.as_pointer(); if ( ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) <= this .with(|__s| __s . next_resize_ ) ) { ;
return ;
;
} let mut size : usize = ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) ;
;
;
if ( ( this .with(|__s| __s . next_resize_ ) == 0_usize ) ) && ( ( size < 11_usize ) ) { size = 11_usize ;
} let mut needed : f64 = ( ( size as f64 ) / ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ;
;
;
if ( needed >= ( this .with(|__s| __s . bucket_count_ ) as f64 ) ) { let mut count : usize = ( ( needed as usize ) ) . wrapping_add ( 1_usize ) ;
;
;
if ( count < ( this .with(|__s| __s . bucket_count_ ) ) . wrapping_mul ( 2_usize ) ) { count = ( this .with(|__s| __s . bucket_count_ ) ) . wrapping_mul ( 2_usize ) ;
} ( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __rehash ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) } ) , ) } ) ;
} else { field!(this , next_resize_) .write( ( ( ( ( this .with(|__s| __s . bucket_count_ ) as f64 ) * ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ) as usize ) ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ > , mut code : usize , ) -> std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { let this = this.as_pointer(); { ( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __grow ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
field!(node , code) .write( code ) ;
( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) , ) } ) ;
} field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() ) { field!(link , next) .write( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ) ;
field!(( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( (link ).clone() ) ;
if ! ( ( link .with(|__s| __s . next .clone()) ).is_null() ) { elem!(this .with(|__s| __s . buckets_ .clone()) , ( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __bucket ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . next .clone()) , ) } ) ) .write( (link ).clone() ) ;
} elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( this .with(|__s| __s . head_ .clone()) ) ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ > , ) { let this = this.as_pointer(); let mut code : usize = ( { PH :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
{ { let mut found : Ptr< std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ > = ( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __find_72_struct_P ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , code , ) } ) ;
;
;
if ! ( found ).is_null() { { let __p = node ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
__return .write ( (Rc::new(RefCell::new(({ let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_::constructor_2(__v.as_pointer(), (found ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __attach ( LvalueRef::bind(this.clone()) , (node ).clone() , code , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
let mut bucket : usize = ( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } ) ;
;
;
{ ( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) } ) ;
} previous = (link ).clone() ;
previous_bucket = bucket ;
link = (next ).clone() ;
} } fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); if ( ( count != this .with(|__s| __s . bucket_count_ ) ) ) || ( ( this .with(|__s| __s . buckets_ .clone()) ).is_null() ) { this .with(|__s| __s . buckets_ .clone()) .delete() ;
field!(this , buckets_) .write( Ptr::alloc_array((0..count ).map(|_| Ptr::<std___cpp2rust_hash_link>::null()).collect::<Box<[Ptr< std___cpp2rust_hash_link > ]>>()) ) ;
field!(this , bucket_count_) .write( count ) ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while ( i < count ) { 'for_body: { elem!(this .with(|__s| __s . buckets_ .clone()) , i ) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} i . prefix_inc () ;
} } } fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
field!(this , size_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
{ let __p = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____, __base))) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
link = (next ).clone() ;
} field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); ( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __reset ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . bucket_count_ ) , ) } ) ;
let mut last : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) ;
;
;
{ let mut link : Ptr< std___cpp2rust_hash_link > = other.with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ > = { let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____  as ZeroInitialization>::zero_init()); std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_1_2(__p.clone(), LvalueRef::bind(field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____, __base))) , value) )) ;
__p } ;
;
;
field!(node , code) .write( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____, __base))) .with(|__s| __s . code ) ) ;
field!(last , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
let mut bucket : usize = ( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __bucket ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( (last ).clone() ) ;
} last = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} link = link .with(|__s| __s . next .clone()) ;
} } field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
field!(this , max_load_factor_) .write( other.with(|__s| __s . max_load_factor_ ) ) ;
field!(this , next_resize_) .write( other.with(|__s| __s . next_resize_ ) ) ;
} pub fn emplace_31_struct_P_const_char__ref_arr2arr ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_>, Value<bool>) > , args_0: RvalueRef<P >, args_1 : Ptr< i8 > , ) { let this = this.as_pointer(); let args_0 = args_0.as_pointer(); ( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __insert_node ( LvalueRef::bind(this.clone()) , __return.clone() , { let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____  as ZeroInitialization>::zero_init()); std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_1_1(__p.clone(), RvalueRef::bind((args_0 ).clone() ), (args_1 ).clone() ) ;
__p } , ) } ) ;
return ;
;
} fn __find_72_struct_P ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<P >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { return Ptr::<std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ({ ( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } )  } == { bucket  }) ) { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____, __base))) ;
;
;
if ( ({ node .with(|__s| __s . code )  } == { code  }) ) && ( ( { std_equal_to_P_ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ) { return node ;
} link = link .with(|__s| __s . next .clone()) ;
} return Ptr::<std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____>::null() ;
} }
impl Destructible for std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
this .with(|__s| __s . buckets_ .clone()) .delete() ;
this .with(|__s| __s . head_ .clone()) .delete() ;
} }
impl CopyAssignable for std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , hash_) .write( other.with(|__s| __s . hash_ ) ) ;
field!(this , equal_) .write( other.with(|__s| __s . equal_ ) ) ;
( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: clear ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_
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
    hash_: StringHash,
    #[offset(49)]
    #[byte_size(1)]
    equal_: std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___,
}
impl std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { pub  fn constructor_1(this: Ptr<Self>, mut buckets: usize , hash: LvalueRef<Const<StringHash >>, equal: LvalueRef<Const<std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ >>, ) { let hash = hash.const_cast(); let equal = equal.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write((*hash.upgrade().deref()) ); field!(this, equal_).write(equal.read() ); ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __reset ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __reset ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) } ) , ) } ) ;
} pub  fn constructor_4(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_5(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ >, ) { let other = other.as_pointer(); field!(this, head_).write(other.with(|__s| __s . head_ .clone()) ); field!(this, buckets_).write(other.with(|__s| __s . buckets_ .clone()) ); field!(this, bucket_count_).write(other.with(|__s| __s . bucket_count_ ) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, max_load_factor_).write(other.with(|__s| __s . max_load_factor_ ) ); field!(this, next_resize_).write(other.with(|__s| __s . next_resize_ ) ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __reset ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . bucket_count_ ) , ) } ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} pub fn insert_25 ( this: LvalueRef<Self> , value: RvalueRef<(Value<Vec<i8>>, Value<i32>) >, ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); let value = value.as_pointer(); { return ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __insert_node ( LvalueRef::bind(this.clone()) , { let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  as ZeroInitialization>::zero_init()); std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_1_1(__p.clone(), RvalueRef::bind((value ).clone() )) ;
__p } , ) } ) ;
} panic!("ub: non-void function does not return a value") } pub fn equal_range_45 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_>, Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_>) > , key: LvalueRef<Const<Vec<i8> >>, ) { let this = this.as_pointer(); let key = key.const_cast(); let mut first : Ptr< std___cpp2rust_hash_link > = (( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __find_72_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , { StringHash::hash((&(*key.upgrade().deref()) ))  } , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
__return .write ( (Rc::new(RefCell::new(({ let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(__v.as_pointer(), (first ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ))), Rc::new(RefCell::new(({ let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __after_equal_73_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , (first ).clone() , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } )))) ) ;
return ;
;
} fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<Vec<i8> >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) .with(|__s| __s . code ) ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize = ( { __cpp2rust_next_bucket_count_2 ( n , ) } ) ;
;
;
if ( n != 0_usize ) { field!(this , next_resize_) .write( ( ( ( ( count as f64 ) * ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ) as usize ) ) ;
} return count ;
} fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = this.as_pointer(); if ( ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) <= this .with(|__s| __s . next_resize_ ) ) { ;
return ;
;
} let mut size : usize = ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) ;
;
;
if ( ( this .with(|__s| __s . next_resize_ ) == 0_usize ) ) && ( ( size < 11_usize ) ) { size = 11_usize ;
} let mut needed : f64 = ( ( size as f64 ) / ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ;
;
;
if ( needed >= ( this .with(|__s| __s . bucket_count_ ) as f64 ) ) { let mut count : usize = ( ( needed as usize ) ) . wrapping_add ( 1_usize ) ;
;
;
if ( count < ( this .with(|__s| __s . bucket_count_ ) ) . wrapping_mul ( 2_usize ) ) { count = ( this .with(|__s| __s . bucket_count_ ) ) . wrapping_mul ( 2_usize ) ;
} ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __rehash ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) } ) , ) } ) ;
} else { field!(this , next_resize_) .write( ( ( ( ( this .with(|__s| __s . bucket_count_ ) as f64 ) * ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ) as usize ) ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > , mut code : usize , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); { let mut after : bool = ( ! ( false ) ) && ( ( this .with(|__s| __s . size_ ) <= 20_usize ) ) ;
;
;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __grow ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
field!(node , code) .write( code ) ;
let mut bucket : usize = ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
;
;
let mut previous : Ptr< std___cpp2rust_hash_link > = ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __before ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , code , ) } ) ;
;
;
if ( previous ).is_null() { ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , bucket , ) } ) ;
} else { if after { previous = previous .with(|__s| __s . next .clone()) ;
} field!(field!(node , __base), next) .write( previous .with(|__s| __s . next .clone()) ) ;
field!(previous , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
if ( ! ( ( node .with(|__s| __s . __base . next .clone()) ).is_null() ) ) && ( ({ ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __bucket ( LvalueRef::bind(this.clone()) , node .with(|__s| __s . __base . next .clone()) , ) } )  } != { bucket  }) ) { elem!(this .with(|__s| __s . buckets_ .clone()) , ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __bucket ( LvalueRef::bind(this.clone()) , node .with(|__s| __s . __base . next .clone()) , ) } ) ) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
} } } field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __before ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
;
;
let mut previous : Ptr< std___cpp2rust_hash_link > = ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ;
;
;
if ( previous ).is_null() { return Ptr::<std___cpp2rust_hash_link>::null() ;
} 'loop_: while ( ! ( ( previous .with(|__s| __s . next .clone()) ).is_null() ) ) && ( ({ ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __bucket ( LvalueRef::bind(this.clone()) , previous .with(|__s| __s . next .clone()) , ) } )  } == { bucket  }) ) { if ( ({ (previous .with(|__s| __s . next .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) .with(|__s| __s . code )  } == { code  }) ) && ( ( { std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_::__key ( previous .with(|__s| __s . next .clone()) , ) } ) ).const_cast() ) , ) } ) ) { return previous ;
} previous = previous .with(|__s| __s . next .clone()) ;
} return Ptr::<std___cpp2rust_hash_link>::null() ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() ) { field!(link , next) .write( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ) ;
field!(( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( (link ).clone() ) ;
if ! ( ( link .with(|__s| __s . next .clone()) ).is_null() ) { elem!(this .with(|__s| __s . buckets_ .clone()) , ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __bucket ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . next .clone()) , ) } ) ) .write( (link ).clone() ) ;
} elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( this .with(|__s| __s . head_ .clone()) ) ;
} fn __insert_node ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); let mut code : usize = StringHash::hash((&(*(( { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast().upgrade().deref()) )) ;
;
;
{ return ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __attach ( LvalueRef::bind(this.clone()) , node , code , ) } ) ;
} panic!("ub: non-void function does not return a value") } fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
let mut bucket : usize = ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } ) ;
;
;
if ( ! ( false ) ) && ( ! ( ( previous ).is_null() ) ) && ( ( previous_bucket == bucket ) ) { field!(link , next) .write( previous .with(|__s| __s . next .clone()) ) ;
field!(previous , next) .write( (link ).clone() ) ;
if ( ! ( ( link .with(|__s| __s . next .clone()) ).is_null() ) ) && ( ({ ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __bucket ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . next .clone()) , ) } )  } != { bucket  }) ) { elem!(this .with(|__s| __s . buckets_ .clone()) , ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __bucket ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . next .clone()) , ) } ) ) .write( (link ).clone() ) ;
} } else { ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) } ) ;
} previous = (link ).clone() ;
previous_bucket = bucket ;
link = (next ).clone() ;
} } fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); if ( ( count != this .with(|__s| __s . bucket_count_ ) ) ) || ( ( this .with(|__s| __s . buckets_ .clone()) ).is_null() ) { this .with(|__s| __s . buckets_ .clone()) .delete() ;
field!(this , buckets_) .write( Ptr::alloc_array((0..count ).map(|_| Ptr::<std___cpp2rust_hash_link>::null()).collect::<Box<[Ptr< std___cpp2rust_hash_link > ]>>()) ) ;
field!(this , bucket_count_) .write( count ) ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while ( i < count ) { 'for_body: { elem!(this .with(|__s| __s . buckets_ .clone()) , i ) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} i . prefix_inc () ;
} } } fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
field!(this , size_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
{ let __p = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
link = (next ).clone() ;
} field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __reset ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . bucket_count_ ) , ) } ) ;
let mut last : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) ;
;
;
{ let mut link : Ptr< std___cpp2rust_hash_link > = other.with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > = { let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  as ZeroInitialization>::zero_init()); std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_1_3(__p.clone(), LvalueRef::bind(field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) , value) )) ;
__p } ;
;
;
field!(node , code) .write( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) .with(|__s| __s . code ) ) ;
field!(last , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
let mut bucket : usize = ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __bucket ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( (last ).clone() ) ;
} last = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} link = link .with(|__s| __s . next .clone()) ;
} } field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
field!(this , max_load_factor_) .write( other.with(|__s| __s . max_load_factor_ ) ) ;
field!(this , next_resize_) .write( other.with(|__s| __s . next_resize_ ) ) ;
} pub fn emplace_31_const_char__ref_arr2arr_int ( this: LvalueRef<Self> , args_0 : Ptr< i8 > , args_1: RvalueRef<i32 >, ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); let args_1 = args_1.as_pointer(); return ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __insert_node ( LvalueRef::bind(this.clone()) , { let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  as ZeroInitialization>::zero_init()); std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_1_2(__p.clone(), (args_0 ).clone() , RvalueRef::bind((args_1 ).clone() )) ;
__p } , ) } ) ;
} fn __find_72_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { return Ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ({ ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } )  } == { bucket  }) ) { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) ;
;
;
if ( ({ node .with(|__s| __s . code )  } == { code  }) ) && ( ( { std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ) { return node ;
} link = link .with(|__s| __s . next .clone()) ;
} return Ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>::null() ;
} fn __after_equal_73_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, mut link : Ptr< std___cpp2rust_hash_link > , ) -> Ptr< std___cpp2rust_hash_link > { let this = this.const_cast(); let key = key.const_cast(); 'loop_: while ( ! ( ( link ).is_null() ) ) && ( ( { std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ) { link = link .with(|__s| __s . next .clone()) ;
} return link ;
} }
impl Destructible for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
this .with(|__s| __s . buckets_ .clone()) .delete() ;
this .with(|__s| __s . head_ .clone()) .delete() ;
} }
impl CopyAssignable for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , hash_) .write( other.with(|__s| __s . hash_ ) ) ;
field!(this , equal_) .write( other.with(|__s| __s . equal_ ) ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: clear ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: __reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_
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
    hash_: StringHash,
    #[offset(49)]
    #[byte_size(1)]
    equal_: std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___,
}
impl std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { pub  fn constructor_1(this: Ptr<Self>, mut buckets: usize , hash: LvalueRef<Const<StringHash >>, equal: LvalueRef<Const<std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ >>, ) { let hash = hash.const_cast(); let equal = equal.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write((*hash.upgrade().deref()) ); field!(this, equal_).write(equal.read() ); ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __reset ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __reset ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) } ) , ) } ) ;
} pub  fn constructor_4(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_5(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ >, ) { let other = other.as_pointer(); field!(this, head_).write(other.with(|__s| __s . head_ .clone()) ); field!(this, buckets_).write(other.with(|__s| __s . buckets_ .clone()) ); field!(this, bucket_count_).write(other.with(|__s| __s . bucket_count_ ) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, max_load_factor_).write(other.with(|__s| __s . max_load_factor_ ) ); field!(this, next_resize_).write(other.with(|__s| __s . next_resize_ ) ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} pub fn begin_10 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_2(__v.as_pointer(), this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_13 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __reset ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . bucket_count_ ) , ) } ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} pub fn insert_25 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_>, Value<bool>) > , value: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let value = value.as_pointer(); { let mut code : usize = StringHash::hash((&(*(( { std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind ( (value ).clone() ) , ) } ) ).const_cast().upgrade().deref()) )) ;
;
;
{ let mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __find_72_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind ( (value ).clone() ) , ) } ) ).const_cast() ) , code , ) } ) ;
;
;
if ! ( node ).is_null() { __return .write ( (Rc::new(RefCell::new(({ let __v: Value<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __attach ( LvalueRef::bind(this.clone()) , { let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___  as ZeroInitialization>::zero_init()); std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1_1(__p.clone(), RvalueRef::bind((value ).clone() )) ;
__p } , code , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<Vec<i8> >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind ( field_ref!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))) , value).as_pointer() ) , ) } ) ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))) .with(|__s| __s . code ) ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize = ( { __cpp2rust_next_bucket_count_2 ( n , ) } ) ;
;
;
if ( n != 0_usize ) { field!(this , next_resize_) .write( ( ( ( ( count as f64 ) * ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ) as usize ) ) ;
} return count ;
} fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = this.as_pointer(); if ( ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) <= this .with(|__s| __s . next_resize_ ) ) { ;
return ;
;
} let mut size : usize = ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) ;
;
;
if ( ( this .with(|__s| __s . next_resize_ ) == 0_usize ) ) && ( ( size < 11_usize ) ) { size = 11_usize ;
} let mut needed : f64 = ( ( size as f64 ) / ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ;
;
;
if ( needed >= ( this .with(|__s| __s . bucket_count_ ) as f64 ) ) { let mut count : usize = ( ( needed as usize ) ) . wrapping_add ( 1_usize ) ;
;
;
if ( count < ( this .with(|__s| __s . bucket_count_ ) ) . wrapping_mul ( 2_usize ) ) { count = ( this .with(|__s| __s . bucket_count_ ) ) . wrapping_mul ( 2_usize ) ;
} ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __rehash ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) } ) , ) } ) ;
} else { field!(this , next_resize_) .write( ( ( ( ( this .with(|__s| __s . bucket_count_ ) as f64 ) * ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ) as usize ) ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ > , mut code : usize , ) -> std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = this.as_pointer(); { ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __grow ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
field!(node , code) .write( code ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) , ) } ) ;
} field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() ) { field!(link , next) .write( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ) ;
field!(( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( (link ).clone() ) ;
if ! ( ( link .with(|__s| __s . next .clone()) ).is_null() ) { elem!(this .with(|__s| __s . buckets_ .clone()) , ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __bucket ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . next .clone()) , ) } ) ) .write( (link ).clone() ) ;
} elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( this .with(|__s| __s . head_ .clone()) ) ;
} fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
let mut bucket : usize = ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } ) ;
;
;
{ ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) } ) ;
} previous = (link ).clone() ;
previous_bucket = bucket ;
link = (next ).clone() ;
} } fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); if ( ( count != this .with(|__s| __s . bucket_count_ ) ) ) || ( ( this .with(|__s| __s . buckets_ .clone()) ).is_null() ) { this .with(|__s| __s . buckets_ .clone()) .delete() ;
field!(this , buckets_) .write( Ptr::alloc_array((0..count ).map(|_| Ptr::<std___cpp2rust_hash_link>::null()).collect::<Box<[Ptr< std___cpp2rust_hash_link > ]>>()) ) ;
field!(this , bucket_count_) .write( count ) ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while ( i < count ) { 'for_body: { elem!(this .with(|__s| __s . buckets_ .clone()) , i ) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} i . prefix_inc () ;
} } } fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
field!(this , size_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
{ let __p = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
link = (next ).clone() ;
} field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __reset ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . bucket_count_ ) , ) } ) ;
let mut last : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) ;
;
;
{ let mut link : Ptr< std___cpp2rust_hash_link > = other.with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = { let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___  as ZeroInitialization>::zero_init()); std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1_2(__p.clone(), LvalueRef::bind(field_ref!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))) , value).as_pointer() )) ;
__p } ;
;
;
field!(node , code) .write( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))) .with(|__s| __s . code ) ) ;
field!(last , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
let mut bucket : usize = ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __bucket ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( (last ).clone() ) ;
} last = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} link = link .with(|__s| __s . next .clone()) ;
} } field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
field!(this , max_load_factor_) .write( other.with(|__s| __s . max_load_factor_ ) ) ;
field!(this , next_resize_) .write( other.with(|__s| __s . next_resize_ ) ) ;
} fn __find_72_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { return Ptr::<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ({ ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } )  } == { bucket  }) ) { let mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))) ;
;
;
if ( ({ node .with(|__s| __s . code )  } == { code  }) ) && ( ( { std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ) { return node ;
} link = link .with(|__s| __s . next .clone()) ;
} return Ptr::<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>::null() ;
} }
impl Destructible for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
this .with(|__s| __s . buckets_ .clone()) .delete() ;
this .with(|__s| __s . head_ .clone()) .delete() ;
} }
impl CopyAssignable for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , hash_) .write( other.with(|__s| __s . hash_ ) ) ;
field!(this , equal_) .write( other.with(|__s| __s . equal_ ) ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: clear ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_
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
    hash_: std_hash_double_,
    #[offset(49)]
    #[byte_size(1)]
    equal_: std_equal_to_double_,
}
impl std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ { pub  fn constructor_3(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<f64> >, mut buckets: usize , hash: LvalueRef<Const<std_hash_double_ >>, equal: LvalueRef<Const<std_equal_to_double_ >>, ) { let values = values.as_pointer(); let hash = hash.const_cast(); let equal = equal.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(hash.read() ); field!(this, equal_).write(equal.read() ); ( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: __reset ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
{ } ( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: __reset ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: __next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) } ) , ) } ) ;
{ ;
let __begin0 : Value<Ptr< f64 > > = Rc::new(RefCell::new(({ ((*values.upgrade().deref()) ).begin() }) )) ;
;
;
let __end0 : Value<Ptr< f64 > > = Rc::new(RefCell::new(({ ((*values.upgrade().deref()) ).end() }) )) ;
;
;
'loop_: for _ in Iterator::new( (__begin0 .as_pointer() ).bind_lvalue() , (__end0 .as_pointer() ).bind_lvalue_const() ) { let value : Ptr< f64 > = ((*__begin0.borrow()) ).clone() ;
;
;
{ let __v: Value<(Value<std___cpp2rust_hash_iterator_double__true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); ( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: insert_24 ( LvalueRef::bind(this.clone()) , __v.as_pointer() , LvalueRef ::bind ( (value ).clone() ) , ) } ) ;
} ;
} } } pub  fn constructor_4(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); ( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: __copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_5(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ >, ) { let other = other.as_pointer(); field!(this, head_).write(other.with(|__s| __s . head_ .clone()) ); field!(this, buckets_).write(other.with(|__s| __s . buckets_ .clone()) ); field!(this, bucket_count_).write(other.with(|__s| __s . bucket_count_ ) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, max_load_factor_).write(other.with(|__s| __s . max_load_factor_ ) ); field!(this, next_resize_).write(other.with(|__s| __s . next_resize_ ) ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: __reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} pub fn begin_10 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_double__true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_double__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_double__true_::constructor_2(__v.as_pointer(), this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_13 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_double__true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_double__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_double__true_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: __destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: __reset ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . bucket_count_ ) , ) } ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} pub fn insert_24 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_double__true_>, Value<bool>) > , value: LvalueRef<Const<f64 >>, ) { let this = this.as_pointer(); let value = value.const_cast(); { let mut code : usize = ( { std_hash_double_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , ((( { std___cpp2rust_key_of_set_double_::key ( LvalueRef ::bind ( (value ).clone() ) , ) } ) ).const_cast().read()) , ) } ) ;
;
;
{ let mut node : Ptr< std___cpp2rust_hash_node_double_ > = ( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: __find_72_double ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_double_::key ( LvalueRef ::bind ( (value ).clone() ) , ) } ) ).const_cast() ) , code , ) } ) ;
;
;
if ! ( node ).is_null() { __return .write ( (Rc::new(RefCell::new(({ let __v: Value<std___cpp2rust_hash_iterator_double__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_double__true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: __attach ( LvalueRef::bind(this.clone()) , { let __p = Ptr::alloc(<std___cpp2rust_hash_node_double_  as ZeroInitialization>::zero_init()); std___cpp2rust_hash_node_double_::constructor_1_1(__p.clone(), LvalueRef::bind((value ).clone() )) ;
__p } , code , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<f64 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_double_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_double_>(offset_of_field!(std___cpp2rust_hash_node_double_, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_double_>(offset_of_field!(std___cpp2rust_hash_node_double_, __base))) .with(|__s| __s . code ) ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize = ( { __cpp2rust_next_bucket_count_2 ( n , ) } ) ;
;
;
if ( n != 0_usize ) { field!(this , next_resize_) .write( ( ( ( ( count as f64 ) * ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ) as usize ) ) ;
} return count ;
} fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = this.as_pointer(); if ( ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) <= this .with(|__s| __s . next_resize_ ) ) { ;
return ;
;
} let mut size : usize = ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) ;
;
;
if ( ( this .with(|__s| __s . next_resize_ ) == 0_usize ) ) && ( ( size < 11_usize ) ) { size = 11_usize ;
} let mut needed : f64 = ( ( size as f64 ) / ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ;
;
;
if ( needed >= ( this .with(|__s| __s . bucket_count_ ) as f64 ) ) { let mut count : usize = ( ( needed as usize ) ) . wrapping_add ( 1_usize ) ;
;
;
if ( count < ( this .with(|__s| __s . bucket_count_ ) ) . wrapping_mul ( 2_usize ) ) { count = ( this .with(|__s| __s . bucket_count_ ) ) . wrapping_mul ( 2_usize ) ;
} ( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: __rehash ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: __next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) } ) , ) } ) ;
} else { field!(this , next_resize_) .write( ( ( ( ( this .with(|__s| __s . bucket_count_ ) as f64 ) * ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ) as usize ) ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_double_ > , mut code : usize , ) -> std___cpp2rust_hash_iterator_double__true_ { let this = this.as_pointer(); { ( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: __grow ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
field!(node , code) .write( code ) ;
( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: __link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) , ) } ) ;
} field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_double__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_double__true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() ) { field!(link , next) .write( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ) ;
field!(( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( (link ).clone() ) ;
if ! ( ( link .with(|__s| __s . next .clone()) ).is_null() ) { elem!(this .with(|__s| __s . buckets_ .clone()) , ( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: __bucket ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . next .clone()) , ) } ) ) .write( (link ).clone() ) ;
} elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( this .with(|__s| __s . head_ .clone()) ) ;
} fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: __reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
let mut bucket : usize = ( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: __bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } ) ;
;
;
{ ( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: __link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) } ) ;
} previous = (link ).clone() ;
previous_bucket = bucket ;
link = (next ).clone() ;
} } fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); if ( ( count != this .with(|__s| __s . bucket_count_ ) ) ) || ( ( this .with(|__s| __s . buckets_ .clone()) ).is_null() ) { this .with(|__s| __s . buckets_ .clone()) .delete() ;
field!(this , buckets_) .write( Ptr::alloc_array((0..count ).map(|_| Ptr::<std___cpp2rust_hash_link>::null()).collect::<Box<[Ptr< std___cpp2rust_hash_link > ]>>()) ) ;
field!(this , bucket_count_) .write( count ) ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while ( i < count ) { 'for_body: { elem!(this .with(|__s| __s . buckets_ .clone()) , i ) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} i . prefix_inc () ;
} } } fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
field!(this , size_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: __reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
(link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_double_>(offset_of_field!(std___cpp2rust_hash_node_double_, __base))) .delete() ;
link = (next ).clone() ;
} field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); ( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: __reset ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . bucket_count_ ) , ) } ) ;
let mut last : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) ;
;
;
{ let mut link : Ptr< std___cpp2rust_hash_link > = other.with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : Ptr< std___cpp2rust_hash_node_double_ > = { let __p = Ptr::alloc(<std___cpp2rust_hash_node_double_  as ZeroInitialization>::zero_init()); std___cpp2rust_hash_node_double_::constructor_1_2(__p.clone(), LvalueRef::bind(field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_double_>(offset_of_field!(std___cpp2rust_hash_node_double_, __base))) , value) )) ;
__p } ;
;
;
field!(node , code) .write( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_double_>(offset_of_field!(std___cpp2rust_hash_node_double_, __base))) .with(|__s| __s . code ) ) ;
field!(last , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
let mut bucket : usize = ( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: __bucket ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( (last ).clone() ) ;
} last = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} link = link .with(|__s| __s . next .clone()) ;
} } field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
field!(this , max_load_factor_) .write( other.with(|__s| __s . max_load_factor_ ) ) ;
field!(this , next_resize_) .write( other.with(|__s| __s . next_resize_ ) ) ;
} fn __find_72_double ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<f64 >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_double_ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { return Ptr::<std___cpp2rust_hash_node_double_>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ({ ( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: __bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } )  } == { bucket  }) ) { let mut node : Ptr< std___cpp2rust_hash_node_double_ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_double_>(offset_of_field!(std___cpp2rust_hash_node_double_, __base))) ;
;
;
if ( ({ node .with(|__s| __s . code )  } == { code  }) ) && ( ( { std_equal_to_double_ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ) { return node ;
} link = link .with(|__s| __s . next .clone()) ;
} return Ptr::<std___cpp2rust_hash_node_double_>::null() ;
} }
impl Destructible for std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: __destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
this .with(|__s| __s . buckets_ .clone()) .delete() ;
this .with(|__s| __s . head_ .clone()) .delete() ;
} }
impl CopyAssignable for std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: __destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , hash_) .write( other.with(|__s| __s . hash_ ) ) ;
field!(this , equal_) .write( other.with(|__s| __s . equal_ ) ) ;
( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: __copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: clear ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: __reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
pub fn __cpp2rust_unordered_unique_equal_11(
    a: LvalueRef<Const<std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ >>,
    b: LvalueRef<Const<std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    if ({
        ({
            std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: size ( LvalueRef::bind(field_ptr!(a , __base) ) , )
        })
    } != {
        ({
            std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: size ( LvalueRef::bind(field_ptr!(b , __base) ) , )
        })
    }) {
        return false;
    }
    {
        let i: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_> = Rc::new(
            RefCell::new(
                ({
                    std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: begin_11 ( LvalueRef::bind(field_ptr!(a , __base) ) , )
                }),
            ),
        );
        'loop_: while {
            temporary!(__tmp_2: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(
                    __tmp_2 = Rc::new(RefCell::new(
                        ({
                            std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: end_14 ( LvalueRef::bind(field_ptr!(a , __base) ) , )
                        })
                    ))
                );
                operator_eq_10(
                    LvalueRef::bind(i.as_pointer()),
                    LvalueRef::bind(__tmp_2.as_pointer()),
                )
            })
        } {
            'for_body: {
                let j: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_> =
                    Rc::new(RefCell::new(
                        ({
                            std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: find_42 ( LvalueRef::bind(field_ptr!(b , __base) ) , LvalueRef ::bind ( (( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_::__key_of ( { ((*i.borrow()) ).clone()  } , ) } ) ).const_cast() ) , )
                        }),
                    ));
                if {
                    temporary!(__tmp_3: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    ( ( { temporary!(__tmp_3 = Rc::new(RefCell::new(( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: end_14 ( LvalueRef::bind(field_ptr!(b , __base) ) , ) } ) ))); operator_eq_10 ( LvalueRef ::bind ( j .as_pointer() ) , LvalueRef ::bind ( __tmp_3.as_pointer() ) , ) } ) ) || ( ! ( ( Cpp17EqualityComparable::is_equal(((( { std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ :: operator_deref ( LvalueRef::bind(i .as_pointer() ) , ) } ) ).const_cast() ).bind_lvalue_const(), ((( { std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ :: operator_deref ( LvalueRef::bind(j .as_pointer() ) , ) } ) ).const_cast() ).bind_lvalue_const()) ) ) )
                } {
                    return false;
                }
            }
            std___cpp2rust_hash_iterator_std_pair_const_int__int___true_::operator_inc_6(
                LvalueRef::bind(i.as_pointer()),
            );
        }
    }
    return true;
}
thread_local!(
    static small_3: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ])));
);
thread_local!(
    static primes_4: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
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
pub struct std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ , }
impl Upcast<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_> for std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ {  fn upcast(__p: Ptr< std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ > ) -> Ptr< std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___> for std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ {  fn downcast(__p: Ptr< std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ > ) -> Ptr< std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___>(offset_of_field!(std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___, __base))) } }
impl std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ { pub  fn constructor_1(this: Ptr<Self>, ) { { temporary!(__tmp_4: Value<std_hash_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_5: Value<std_equal_to_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_::constructor_1(field_ptr!(this, __base), 0_usize , LvalueRef::bind(temporary!(__tmp_4 = Rc::new(RefCell::new(<std_hash_int_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_5 = Rc::new(RefCell::new(<std_equal_to_int_ >::default() ))) )) } ;
} pub fn operator_index_3 ( this: LvalueRef<Self> , key: RvalueRef<i32 >, ) -> LvalueRef<i32 > { let this = this.as_pointer(); let key = key.as_pointer(); let mut code : usize = ( { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(field_ptr!(this , __base) , hash_) ) , (key.read()) , ) } ) ;
;
;
let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > = ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __find_72_int ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , code , ) } ) ;
;
;
if ( node ).is_null() { node = { let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init()); std___cpp2rust_hash_node_std_pair_const_int__int__::constructor_2_3(__p.clone(), <std___cpp2rust_mapped >::default() , RvalueRef::bind((key ).clone() )) ;
__p } ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (node ).clone() , code , ) } ) ;
} return LvalueRef ::bind ( ((*node .upgrade().deref()) . value ).1 .as_pointer() ) ;
} pub fn at_4 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> LvalueRef<i32 > { let this = this.as_pointer(); let key = key.const_cast(); let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > = ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __find_72_int ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ( { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(field_ptr!(this , __base) , hash_) ) , (key.read()) , ) } ) , ) } ) ;
;
;
if ( node ).is_null() { std::process::abort() ;
} return LvalueRef ::bind ( ((*node .upgrade().deref()) . value ).1 .as_pointer() ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_::constructor_4(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_::constructor_5(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub fn try_emplace_8_int ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>, Value<bool>) > , key: RvalueRef<i32 >, args: RvalueRef<i32 >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let args = args.as_pointer(); let mut code : usize = ( { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(field_ptr!(this , __base) , hash_) ) , (key.read()) , ) } ) ;
;
;
{ let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > = ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __find_72_int ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , code , ) } ) ;
;
;
if ! ( node ).is_null() { __return .write ( (Rc::new(RefCell::new(({ let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __attach ( LvalueRef::bind(field_ptr!(this , __base) ) , { let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init()); std___cpp2rust_hash_node_std_pair_const_int__int__::constructor_2_4(__p.clone(), <std___cpp2rust_mapped >::default() , RvalueRef::bind((key ).clone() ), RvalueRef::bind((args ).clone() )) ;
__p } , code , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} pub fn insert_or_assign_9_int ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>, Value<bool>) > , key: RvalueRef<i32 >, value: RvalueRef<i32 >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let value = value.as_pointer(); let mut code : usize = ( { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(field_ptr!(this , __base) , hash_) ) , (key.read()) , ) } ) ;
;
;
{ let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > = ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __find_72_int ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , code , ) } ) ;
;
;
if ! ( node ).is_null() { (*((*node .upgrade().deref()) . value ).1.borrow_mut()) = (value.read()) ;
__return .write ( (Rc::new(RefCell::new(({ let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: __attach ( LvalueRef::bind(field_ptr!(this , __base) ) , { let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init()); std___cpp2rust_hash_node_std_pair_const_int__int__::constructor_1_2(__p.clone(), RvalueRef::bind((key ).clone() ), RvalueRef::bind((value ).clone() )) ;
__p } , code , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ , }
impl Upcast<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_> for std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ {  fn upcast(__p: Ptr< std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ > ) -> Ptr< std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___> for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ {  fn downcast(__p: Ptr< std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ > ) -> Ptr< std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___>(offset_of_field!(std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___, __base))) } }
impl std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { pub  fn constructor_1(this: Ptr<Self>, ) { { temporary!(__tmp_6: Value<StringHash > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_7: Value<std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::constructor_1(field_ptr!(this, __base), 0_usize , LvalueRef::bind(temporary!(__tmp_6 = Rc::new(RefCell::new(StringHash ))) ), LvalueRef::bind(temporary!(__tmp_7 = Rc::new(RefCell::new(<std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() ))) )) } ;
} pub fn operator_index_3 ( this: LvalueRef<Self> , key: RvalueRef<Vec<i8> >, ) -> LvalueRef<i32 > { let this = this.as_pointer(); let key = key.as_pointer(); let mut code : usize = StringHash::hash((&(*key.upgrade().deref()) )) ;
;
;
let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > = ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __find_72_class_std_basic_string_char_ ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , code , ) } ) ;
;
;
if ( node ).is_null() { node = { let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  as ZeroInitialization>::zero_init()); std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_2_4(__p.clone(), <std___cpp2rust_mapped >::default() , RvalueRef::bind((key ).clone() )) ;
__p } ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (node ).clone() , code , ) } ) ;
} return LvalueRef ::bind ( ((*node .upgrade().deref()) . value ).1 .as_pointer() ) ;
} pub fn at_4 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> LvalueRef<i32 > { let this = this.as_pointer(); let key = key.const_cast(); let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > = ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: __find_72_class_std_basic_string_char_ ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , { StringHash::hash((&(*key.upgrade().deref()) ))  } , ) } ) ;
;
;
if ( node ).is_null() { std::process::abort() ;
} return LvalueRef ::bind ( ((*node .upgrade().deref()) . value ).1 .as_pointer() ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::constructor_4(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::constructor_5(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_unordered_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ , }
impl Upcast<std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_> for std_unordered_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ {  fn upcast(__p: Ptr< std_unordered_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ > ) -> Ptr< std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_unordered_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____> for std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ {  fn downcast(__p: Ptr< std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ > ) -> Ptr< std_unordered_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_unordered_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____>(offset_of_field!(std_unordered_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____, __base))) } }
impl std_unordered_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub  fn constructor_1(this: Ptr<Self>, ) { { temporary!(__tmp_8: Value<PH > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_9: Value<std_equal_to_P_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_::constructor_1(field_ptr!(this, __base), 0_usize , LvalueRef::bind(temporary!(__tmp_8 = Rc::new(RefCell::new(<PH >::default() ))) ), LvalueRef::bind(temporary!(__tmp_9 = Rc::new(RefCell::new(<std_equal_to_P_ >::default() ))) )) } ;
} pub fn operator_index_3 ( this: LvalueRef<Self> , key: RvalueRef<P >, ) -> LvalueRef<Vec<i8> > { let this = this.as_pointer(); let key = key.as_pointer(); let mut code : usize = ( { PH :: operator_call ( LvalueRef::bind(field_ptr!(field_ptr!(this , __base) , hash_) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ > = ( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __find_72_struct_P ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , code , ) } ) ;
;
;
if ( node ).is_null() { node = { let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____  as ZeroInitialization>::zero_init()); std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_2_3(__p.clone(), <std___cpp2rust_mapped >::default() , RvalueRef::bind((key ).clone() )) ;
__p } ;
( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: __attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (node ).clone() , code , ) } ) ;
} return LvalueRef ::bind ( ((*node .upgrade().deref()) . value ).1 .as_pointer() ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_unordered_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_::constructor_4(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_unordered_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_::constructor_5(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} }
pub fn operator_eq_12(
    a: LvalueRef<Const<std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ >>,
    b: LvalueRef<Const<std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        __cpp2rust_unordered_unique_equal_11(
            LvalueRef::bind((a).clone()),
            LvalueRef::bind((b).clone()),
        )
    });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_unordered_multimap_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ , }
impl Upcast<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_> for std_unordered_multimap_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ {  fn upcast(__p: Ptr< std_unordered_multimap_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ > ) -> Ptr< std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_unordered_multimap_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___> for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ {  fn downcast(__p: Ptr< std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ > ) -> Ptr< std_unordered_multimap_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_unordered_multimap_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___>(offset_of_field!(std_unordered_multimap_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___, __base))) } }
impl std_unordered_multimap_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { pub  fn constructor_1(this: Ptr<Self>, ) { { temporary!(__tmp_10: Value<StringHash > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_11: Value<std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_::constructor_1(field_ptr!(this, __base), 0_usize , LvalueRef::bind(temporary!(__tmp_10 = Rc::new(RefCell::new(StringHash ))) ), LvalueRef::bind(temporary!(__tmp_11 = Rc::new(RefCell::new(<std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() ))) )) } ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_unordered_multimap_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_::constructor_4(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_unordered_multimap_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_::constructor_5(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ , }
impl Upcast<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_> for std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__ {  fn upcast(__p: Ptr< std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__ > ) -> Ptr< std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__> for std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ {  fn downcast(__p: Ptr< std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ > ) -> Ptr< std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__>(offset_of_field!(std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__, __base))) } }
impl std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__ {
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_::constructor_4(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_::constructor_5(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_7(
        this: Ptr<Self>,
        __a0: ParameterObject<CxxInitializerList<i32>>,
        mut __a1: usize,
        __a2: LvalueRef<Const<std_hash_int_>>,
        __a3: LvalueRef<Const<std_equal_to_int_>>,
    ) {
        let __a0 = __a0.as_pointer();
        let __a2 = __a2.const_cast();
        let __a3 = __a3.const_cast();
        {
            temporary!(__tmp_12: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_::constructor_3(field_ptr!(this, __base), ParameterObject::bind(temporary!(__tmp_12 = Rc::new(RefCell::new(((*__a0.upgrade().deref()) ).clone() )))) , __a1 , LvalueRef::bind((__a2 ).clone() ), LvalueRef::bind((__a3 ).clone() ))
        };
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_unordered_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ , }
impl Upcast<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_> for std_unordered_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ {  fn upcast(__p: Ptr< std_unordered_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ > ) -> Ptr< std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_unordered_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ {  fn downcast(__p: Ptr< std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ > ) -> Ptr< std_unordered_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_unordered_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____>(offset_of_field!(std_unordered_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____, __base))) } }
impl std_unordered_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_1(this: Ptr<Self>, ) { { temporary!(__tmp_13: Value<StringHash > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_14: Value<std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::constructor_1(field_ptr!(this, __base), 0_usize , LvalueRef::bind(temporary!(__tmp_13 = Rc::new(RefCell::new(StringHash ))) ), LvalueRef::bind(temporary!(__tmp_14 = Rc::new(RefCell::new(<std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() ))) )) } ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_unordered_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::constructor_4(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_unordered_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::constructor_5(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_unordered_set_double__std_hash_double___std_equal_to_double___std_allocator_double__ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ , }
impl Upcast<std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_> for std_unordered_set_double__std_hash_double___std_equal_to_double___std_allocator_double__ {  fn upcast(__p: Ptr< std_unordered_set_double__std_hash_double___std_equal_to_double___std_allocator_double__ > ) -> Ptr< std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_unordered_set_double__std_hash_double___std_equal_to_double___std_allocator_double__> for std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ {  fn downcast(__p: Ptr< std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ > ) -> Ptr< std_unordered_set_double__std_hash_double___std_equal_to_double___std_allocator_double__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_unordered_set_double__std_hash_double___std_equal_to_double___std_allocator_double__>(offset_of_field!(std_unordered_set_double__std_hash_double___std_equal_to_double___std_allocator_double__, __base))) } }
impl std_unordered_set_double__std_hash_double___std_equal_to_double___std_allocator_double__ {
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_unordered_set_double__std_hash_double___std_equal_to_double___std_allocator_double__ >>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_::constructor_4(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std_unordered_set_double__std_hash_double___std_equal_to_double___std_allocator_double__ >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_::constructor_5(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_7(
        this: Ptr<Self>,
        __a0: ParameterObject<CxxInitializerList<f64>>,
        mut __a1: usize,
        __a2: LvalueRef<Const<std_hash_double_>>,
        __a3: LvalueRef<Const<std_equal_to_double_>>,
    ) {
        let __a0 = __a0.as_pointer();
        let __a2 = __a2.const_cast();
        let __a3 = __a3.const_cast();
        {
            temporary!(__tmp_15: Value<CxxInitializerList<f64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_::constructor_3(field_ptr!(this, __base), ParameterObject::bind(temporary!(__tmp_15 = Rc::new(RefCell::new(((*__a0.upgrade().deref()) ).clone() )))) , __a1 , LvalueRef::bind((__a2 ).clone() ), LvalueRef::bind((__a3 ).clone() ))
        };
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_unordered_multiset_int__std_hash_int___std_equal_to_int___std_allocator_int__ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ , }
impl Upcast<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_> for std_unordered_multiset_int__std_hash_int___std_equal_to_int___std_allocator_int__ {  fn upcast(__p: Ptr< std_unordered_multiset_int__std_hash_int___std_equal_to_int___std_allocator_int__ > ) -> Ptr< std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_unordered_multiset_int__std_hash_int___std_equal_to_int___std_allocator_int__> for std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ {  fn downcast(__p: Ptr< std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ > ) -> Ptr< std_unordered_multiset_int__std_hash_int___std_equal_to_int___std_allocator_int__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_unordered_multiset_int__std_hash_int___std_equal_to_int___std_allocator_int__>(offset_of_field!(std_unordered_multiset_int__std_hash_int___std_equal_to_int___std_allocator_int__, __base))) } }
impl std_unordered_multiset_int__std_hash_int___std_equal_to_int___std_allocator_int__ {
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<
                std_unordered_multiset_int__std_hash_int___std_equal_to_int___std_allocator_int__,
            >,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_::constructor_4(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std_unordered_multiset_int__std_hash_int___std_equal_to_int___std_allocator_int__,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_::constructor_5(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_7(
        this: Ptr<Self>,
        __a0: ParameterObject<CxxInitializerList<i32>>,
        mut __a1: usize,
        __a2: LvalueRef<Const<std_hash_int_>>,
        __a3: LvalueRef<Const<std_equal_to_int_>>,
    ) {
        let __a0 = __a0.as_pointer();
        let __a2 = __a2.const_cast();
        let __a3 = __a3.const_cast();
        {
            temporary!(__tmp_16: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_::constructor_3(field_ptr!(this, __base), ParameterObject::bind(temporary!(__tmp_16 = Rc::new(RefCell::new(((*__a0.upgrade().deref()) ).clone() )))) , __a1 , LvalueRef::bind((__a2 ).clone() ), LvalueRef::bind((__a3 ).clone() ))
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct P {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
impl P {
    pub fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<P>>) -> bool {
        let this = this.const_cast();
        let o = o.const_cast();
        return ({ this.with(|__s| __s.x) } == { o.with(|__s| __s.x) })
            && ({ this.with(|__s| __s.y) } == { o.with(|__s| __s.y) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct PH {}
impl PH {
    pub fn operator_call(this: LvalueRef<Const<Self>>, p: LvalueRef<Const<P>>) -> usize {
        let this = this.const_cast();
        let p = p.const_cast();
        return (({ (p.with(|__s| __s.x) * 31) } + { p.with(|__s| __s.y) }) as usize);
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(u, std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___::constructor_1());
    {
        temporary!(__tmp_17: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (( { temporary!(__tmp_17 = Rc::new(RefCell::new(4 ))); std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(u .as_pointer() ) , RvalueRef ::bind ( __tmp_17.as_pointer() ) , ) } ) ).as_pointer() .write( 5 )
    };
    {
        temporary!(__tmp_18: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (( { temporary!(__tmp_18 = Rc::new(RefCell::new(1 ))); std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(u .as_pointer() ) , RvalueRef ::bind ( __tmp_18.as_pointer() ) , ) } ) ).as_pointer() .write( 2 )
    };
    {
        temporary!(__tmp_19: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (( { temporary!(__tmp_19 = Rc::new(RefCell::new(4 ))); std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(u .as_pointer() ) , RvalueRef ::bind ( __tmp_19.as_pointer() ) , ) } ) ).as_pointer() .with_mut(|__v| { __v. prefix_inc (); })
    };
    {
        let mut i: i32 = 0;
        'loop_: while (i < 60) {
            'for_body: {
                {
                    temporary!(__tmp_20: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        (( { temporary!(__tmp_20 = Rc::new(RefCell::new(( i * 7 ) ))); std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(u .as_pointer() ) , RvalueRef ::bind ( __tmp_20.as_pointer() ) , ) } ) ).as_pointer().with_mut(|__v| *__v = *__v + i )
                    }
                };
            }
            i.postfix_inc();
        }
    }
    {
        let __begin1: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_> =
            Rc::new(RefCell::new(
                ({
                    std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: begin_10 ( LvalueRef::bind(field_ptr!(u .as_pointer() , __base) ) , )
                }),
            ));
        let __end1: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_> = Rc::new(
            RefCell::new(
                ({
                    std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: end_13 ( LvalueRef::bind(field_ptr!(u .as_pointer() , __base) ) , )
                }),
            ),
        );
        'loop_: while !({
            operator_eq_5(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let __decomp_13: Ptr<(Value<i32>, Value<i32>)> = ({
                    std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::operator_deref(
                        LvalueRef::bind(__begin1.as_pointer()),
                    )
                })
                .as_pointer();
                let k: Ptr<i32> = ({
                    (*__decomp_13.upgrade().deref())
                        .get_value::<0>()
                        .as_pointer()
                });
                let v: Ptr<i32> = ({
                    (*__decomp_13.upgrade().deref())
                        .get_value::<1>()
                        .as_pointer()
                });
                printf!(b"%d:%d ", (k.read()), (v.read()));
            }
            std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::operator_inc_6(
                LvalueRef::bind(__begin1.as_pointer()),
            );
        }
    }
    printf!(
        b"%zu %zu\n",
        ({
            std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: size ( LvalueRef::bind(field_ptr!(u .as_pointer() , __base) ) , )
        }),
        ({
            std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: bucket_count ( LvalueRef::bind(field_ptr!(u .as_pointer() , __base) ) , )
        })
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i < 60) {
            'for_body: {
                {
                    temporary!(__tmp_21: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    ({
                        temporary!(__tmp_21 = Rc::new(RefCell::new((i * 7))));
                        std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: erase_35 ( LvalueRef::bind(field_ptr!(u .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_21.as_pointer() ) , )
                    })
                };
            }
            i += 2;
        }
    }
    {
        let __begin1: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_> =
            Rc::new(RefCell::new(
                ({
                    std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: begin_10 ( LvalueRef::bind(field_ptr!(u .as_pointer() , __base) ) , )
                }),
            ));
        let __end1: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_> = Rc::new(
            RefCell::new(
                ({
                    std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: end_13 ( LvalueRef::bind(field_ptr!(u .as_pointer() , __base) ) , )
                }),
            ),
        );
        'loop_: while !({
            operator_eq_5(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let p: Ptr<(Value<i32>, Value<i32>)> = ({
                    std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::operator_deref(
                        LvalueRef::bind(__begin1.as_pointer()),
                    )
                })
                .as_pointer();
                printf!(b"%d ", (*(*p.upgrade().deref()).0.borrow()));
            }
            std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::operator_inc_6(
                LvalueRef::bind(__begin1.as_pointer()),
            );
        }
    }
    {
        temporary!(__tmp_22: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%zu\n",
            ({
                temporary!(__tmp_22 = Rc::new(RefCell::new(7)));
                std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: count ( LvalueRef::bind(field_ptr!(u .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_22.as_pointer() ) , )
            })
        )
    };
    let it: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_> = Rc::new(
        RefCell::new({
            temporary!(__tmp_23: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_23 = Rc::new(RefCell::new(21)));
                std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: find_41 ( LvalueRef::bind(field_ptr!(u .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_23.as_pointer() ) , )
            })
        }),
    );
    if {
        temporary!(__tmp_24: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        !({
            temporary!(
                __tmp_24 = Rc::new(RefCell::new(
                    ({
                        std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: end_13 ( LvalueRef::bind(field_ptr!(u .as_pointer() , __base) ) , )
                    })
                ))
            );
            operator_eq_5(
                LvalueRef::bind(it.as_pointer()),
                LvalueRef::bind(__tmp_24.as_pointer()),
            )
        })
    } {
        printf!(
            b"%d\n",
            (*(*({
                std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::operator_arrow(
                    LvalueRef::bind(it.as_pointer()),
                )
            })
            .upgrade()
            .deref())
            .1
            .borrow())
        );
    }
    object!(w, std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::constructor_1());
    let t: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Ptr::<i8>::from_string_literal(b"the"),
        Ptr::<i8>::from_string_literal(b"cat"),
        Ptr::<i8>::from_string_literal(b"the"),
        Ptr::<i8>::from_string_literal(b"dog"),
        Ptr::<i8>::from_string_literal(b"a"),
        Ptr::<i8>::from_string_literal(b"cat"),
        Ptr::<i8>::from_string_literal(b"the"),
    ])));
    {
        let __begin1: Value<Ptr<Ptr<i8>>> = Rc::new(RefCell::new(t.decay()));
        let __end1: Value<Ptr<Ptr<i8>>> = Rc::new(RefCell::new(t.decay().offset((7_i64) as isize)));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut s: Ptr<i8> = ((*__begin1.borrow()).read());
            {
                temporary!(__tmp_25: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                (( { temporary!(__tmp_25 = Rc::new(RefCell::new({let mut __bytes = (s ).to_c_bytes(); __bytes.push(0); __bytes} ))); std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ :: operator_index_3 ( LvalueRef::bind(w .as_pointer() ) , RvalueRef ::bind ( __tmp_25.as_pointer() ) , ) } ) ).as_pointer() .with_mut(|__v| __v. postfix_inc ())
            };
        }
    }
    {
        let __begin1 : Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: begin_10 ( LvalueRef::bind(field_ptr!(w .as_pointer() , __base) ) , ) } ) )) ;
        let __end1 : Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: end_13 ( LvalueRef::bind(field_ptr!(w .as_pointer() , __base) ) , ) } ) )) ;
        'loop_: while !({
            operator_eq_6(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let p : Ptr< (Value<Vec<i8>>, Value<i32>) > = (( { std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_deref ( LvalueRef::bind(__begin1 .as_pointer() ) , ) } ) ).as_pointer() ;
                printf!(
                    b"%s=%d ",
                    ({ (*p.upgrade().deref()).0.decay() }),
                    (*(*p.upgrade().deref()).1.borrow())
                );
            }
            std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_inc_6 ( LvalueRef::bind(__begin1 .as_pointer() ) , ) ;
        }
    }
    {
        temporary!(__tmp_26: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!( b"%d\n" , ((( { temporary!(__tmp_26 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"the" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ :: at_4 ( LvalueRef::bind(w .as_pointer() ) , LvalueRef ::bind ( __tmp_26.as_pointer() ) , ) } ) ).as_pointer().read()) )
    };
    object!(
        s,
        (std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__),
        |s| {
            temporary!(__tmp_28: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..5).map(|_| ZeroInitialization::zero_init()).collect())));
            temporary!(__tmp_27: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_29: Value<std_hash_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_30: Value<std_equal_to_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__::constructor_7(s.clone(), ParameterObject::bind(temporary!(__tmp_27 = Rc::new(RefCell::new(CxxInitializerList::new((temporary!(__tmp_28 = Rc::new(RefCell::new(Box::<[_]>::from( [ 5 , 1 , 5 , 9 , 30 , ] ) ))).decay() ), 5) )))) , 0_usize , LvalueRef::bind(temporary!(__tmp_29 = Rc::new(RefCell::new(<std_hash_int_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_30 = Rc::new(RefCell::new(<std_equal_to_int_ >::default() ))) ))
        }
    );
    {
        temporary!(__tmp_31: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(Value<std___cpp2rust_hash_iterator_int__true_>, Value<bool>)> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(__tmp_31 = Rc::new(RefCell::new(12)));
                std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: insert_25 ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , __v.as_pointer() , RvalueRef ::bind ( __tmp_31.as_pointer() ) , )
            });
        }
    };
    {
        let __begin1: Value<std___cpp2rust_hash_iterator_int__true_> = Rc::new(RefCell::new(
            ({
                std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: begin_10 ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , )
            }),
        ));
        let __end1: Value<std___cpp2rust_hash_iterator_int__true_> = Rc::new(RefCell::new(
            ({
                std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: end_13 ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , )
            }),
        ));
        'loop_: while !({
            operator_eq_7(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let mut x: i32 = (({
                    std___cpp2rust_hash_iterator_int__true_::operator_deref(LvalueRef::bind(
                        __begin1.as_pointer(),
                    ))
                })
                .const_cast()
                .read());
                printf!(b"%d ", x);
            }
            std___cpp2rust_hash_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                __begin1.as_pointer(),
            ));
        }
    }
    {
        temporary!(__tmp_32: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_33: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d%d\n",
            (({
                temporary!(__tmp_32 = Rc::new(RefCell::new(9)));
                std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: contains ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_32.as_pointer() ) , )
            }) as i32),
            (({
                temporary!(__tmp_33 = Rc::new(RefCell::new(2)));
                std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___true_ :: contains ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_33.as_pointer() ) , )
            }) as i32)
        )
    };
    object!(
        ms,
        (std_unordered_multiset_int__std_hash_int___std_equal_to_int___std_allocator_int__),
        |ms| {
            temporary!(__tmp_35: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..5).map(|_| ZeroInitialization::zero_init()).collect())));
            temporary!(__tmp_34: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_36: Value<std_hash_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_37: Value<std_equal_to_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_unordered_multiset_int__std_hash_int___std_equal_to_int___std_allocator_int__::constructor_7(ms.clone(), ParameterObject::bind(temporary!(__tmp_34 = Rc::new(RefCell::new(CxxInitializerList::new((temporary!(__tmp_35 = Rc::new(RefCell::new(Box::<[_]>::from( [ 3 , 1 , 3 , 2 , 3 , ] ) ))).decay() ), 5) )))) , 0_usize , LvalueRef::bind(temporary!(__tmp_36 = Rc::new(RefCell::new(<std_hash_int_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_37 = Rc::new(RefCell::new(<std_equal_to_int_ >::default() ))) ))
        }
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i < 20) {
            'for_body: {
                {
                    temporary!(__tmp_38: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    ({
                        temporary!(__tmp_38 = Rc::new(RefCell::new((i % 6))));
                        std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: insert_25 ( LvalueRef::bind(field_ptr!(ms .as_pointer() , __base) ) , RvalueRef ::bind ( __tmp_38.as_pointer() ) , )
                    })
                };
            }
            i.postfix_inc();
        }
    }
    {
        let __begin1: Value<std___cpp2rust_hash_iterator_int__true_> = Rc::new(RefCell::new(
            ({
                std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: begin_10 ( LvalueRef::bind(field_ptr!(ms .as_pointer() , __base) ) , )
            }),
        ));
        let __end1: Value<std___cpp2rust_hash_iterator_int__true_> = Rc::new(RefCell::new(
            ({
                std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: end_13 ( LvalueRef::bind(field_ptr!(ms .as_pointer() , __base) ) , )
            }),
        ));
        'loop_: while !({
            operator_eq_7(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let mut x: i32 = (({
                    std___cpp2rust_hash_iterator_int__true_::operator_deref(LvalueRef::bind(
                        __begin1.as_pointer(),
                    ))
                })
                .const_cast()
                .read());
                printf!(b"%d ", x);
            }
            std___cpp2rust_hash_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                __begin1.as_pointer(),
            ));
        }
    }
    {
        temporary!(__tmp_39: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%zu\n",
            ({
                temporary!(__tmp_39 = Rc::new(RefCell::new(3)));
                std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: erase_35 ( LvalueRef::bind(field_ptr!(ms .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_39.as_pointer() ) , )
            })
        )
    };
    {
        let __begin1: Value<std___cpp2rust_hash_iterator_int__true_> = Rc::new(RefCell::new(
            ({
                std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: begin_10 ( LvalueRef::bind(field_ptr!(ms .as_pointer() , __base) ) , )
            }),
        ));
        let __end1: Value<std___cpp2rust_hash_iterator_int__true_> = Rc::new(RefCell::new(
            ({
                std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___false_ :: end_13 ( LvalueRef::bind(field_ptr!(ms .as_pointer() , __base) ) , )
            }),
        ));
        'loop_: while !({
            operator_eq_7(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let mut x: i32 = (({
                    std___cpp2rust_hash_iterator_int__true_::operator_deref(LvalueRef::bind(
                        __begin1.as_pointer(),
                    ))
                })
                .const_cast()
                .read());
                printf!(b"%d ", x);
            }
            std___cpp2rust_hash_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                __begin1.as_pointer(),
            ));
        }
    }
    printf!(b"\n");
    object!(pm, std_unordered_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____::constructor_1());
    {
        temporary!(__tmp_41: Value<P > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match ((( { temporary!(__tmp_41 = Rc::new(RefCell::new(P { x : 1 , y : 2 , } ))); std_unordered_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ :: operator_index_3 ( LvalueRef::bind(pm .as_pointer() ) , RvalueRef ::bind ( __tmp_41.as_pointer() ) , ) } ) ).as_pointer() ,) { (__tmp_40,) => { __tmp_40.with_mut(|__b0| {let mut __s = (Ptr::<i8 >::from_string_literal(b"a" ) ).to_c_bytes(); __s.push(0); ((*__b0)) = __s;}) } }
    };
    {
        temporary!(__tmp_42: Value<P > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(Value<std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(__tmp_42 = Rc::new(RefCell::new(P { x: 3, y: 4 })));
                std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: emplace_31_struct_P_const_char__ref_arr2arr ( LvalueRef::bind(field_ptr!(pm .as_pointer() , __base) ) , __v.as_pointer() , RvalueRef ::bind ( __tmp_42.as_pointer() ) , Ptr::<i8 >::from_string_literal(b"b" ) , )
            });
        }
    };
    {
        temporary!(__tmp_43: Value<P > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!( b"%s %zu\n" , ((( { temporary!(__tmp_43 = Rc::new(RefCell::new(P { x : 3 , y : 4 , } ))); std_unordered_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ :: operator_index_3 ( LvalueRef::bind(pm .as_pointer() ) , RvalueRef ::bind ( __tmp_43.as_pointer() ) , ) } ) ).as_pointer() .decay()) , ( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___true_ :: size ( LvalueRef::bind(field_ptr!(pm .as_pointer() , __base) ) , ) } ) )
    };
    object!(mm, std_unordered_multimap_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::constructor_1());
    {
        temporary!(__tmp_44: Value<(Value<Vec<i8>>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_44 = Rc::new(RefCell::new((
                    Rc::new(RefCell::new(
                        ({
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"k")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        })
                    )),
                    Rc::new(RefCell::new((1)))
                )))
            );
            std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: insert_25 ( LvalueRef::bind(field_ptr!(mm .as_pointer() , __base) ) , RvalueRef ::bind ( __tmp_44.as_pointer() ) , )
        })
    };
    {
        temporary!(__tmp_45: Value<(Value<Vec<i8>>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_45 = Rc::new(RefCell::new((
                    Rc::new(RefCell::new(
                        ({
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"j")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        })
                    )),
                    Rc::new(RefCell::new((2)))
                )))
            );
            std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: insert_25 ( LvalueRef::bind(field_ptr!(mm .as_pointer() , __base) ) , RvalueRef ::bind ( __tmp_45.as_pointer() ) , )
        })
    };
    {
        temporary!(__tmp_46: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_46 = Rc::new(RefCell::new(3)));
            std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: emplace_31_const_char__ref_arr2arr_int ( LvalueRef::bind(field_ptr!(mm .as_pointer() , __base) ) , Ptr::<i8 >::from_string_literal(b"k" ) , RvalueRef ::bind ( __tmp_46.as_pointer() ) , )
        })
    };
    object!(r, ((Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_>, Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_>) ), |r| { temporary!(__tmp_47: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_47 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"k" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: equal_range_45 ( LvalueRef::bind(field_ptr!(mm .as_pointer() , __base) ) , r.clone() , LvalueRef ::bind ( __tmp_47.as_pointer() ) , ) } )  });
    {
        let i : Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(((*((*r.borrow()) ).0.borrow()) ).clone() )) ;
        'loop_: while !({
            operator_eq_6(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind({ (*r.borrow()).1.as_pointer() }),
            )
        }) {
            'for_body: {
                printf!( b"%d " , (*(( * ( { std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_arrow ( LvalueRef::bind(i .as_pointer() ) , ) } ) .upgrade().deref() ) ).1.borrow()) );
            }
            std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_inc_6 ( LvalueRef::bind(i .as_pointer() ) , ) ;
        }
    }
    printf!(b"\n");
    object!(u2, std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___::constructor_3(LvalueRef::bind(u .as_pointer() )));
    printf!(
        b"%d ",
        (({
            operator_eq_12(
                LvalueRef::bind(u2.as_pointer()),
                LvalueRef::bind(u.as_pointer()),
            )
        }) as i32)
    );
    {
        temporary!(__tmp_48: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (( { temporary!(__tmp_48 = Rc::new(RefCell::new(1000 ))); std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(u2 .as_pointer() ) , RvalueRef ::bind ( __tmp_48.as_pointer() ) , ) } ) ).as_pointer() .write( 1 )
    };
    printf!(
        b"%d\n",
        (({
            operator_eq_12(
                LvalueRef::bind(u2.as_pointer()),
                LvalueRef::bind(u.as_pointer()),
            )
        }) as i32)
    );
    object!(
        res,
        (
            (
                Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>,
                Value<bool>
            )
        ),
        |res| {
            temporary!(__tmp_49: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_50: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_49 = Rc::new(RefCell::new(1000)));
                temporary!(__tmp_50 = Rc::new(RefCell::new(4)));
                std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ :: try_emplace_8_int ( LvalueRef::bind(u2 .as_pointer() ) , res.clone() , RvalueRef ::bind ( __tmp_49.as_pointer() ) , RvalueRef ::bind ( __tmp_50.as_pointer() ) , )
            })
        }
    );
    printf!(
        b"%d %d\n",
        { ((*(*res.borrow()).1.borrow()) as i32) },
        (*(*({
            std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::operator_arrow(
                LvalueRef::bind({ (*res.borrow()).0.as_pointer() }),
            )
        })
        .upgrade()
        .deref())
        .1
        .borrow())
    );
    {
        temporary!(__tmp_51: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_52: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(__tmp_51 = Rc::new(RefCell::new(1000)));
                temporary!(__tmp_52 = Rc::new(RefCell::new(9)));
                std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ :: insert_or_assign_9_int ( LvalueRef::bind(u2 .as_pointer() ) , __v.as_pointer() , RvalueRef ::bind ( __tmp_51.as_pointer() ) , RvalueRef ::bind ( __tmp_52.as_pointer() ) , )
            });
        }
    };
    {
        temporary!(__tmp_53: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!( b"%d\n" , ((( { temporary!(__tmp_53 = Rc::new(RefCell::new(1000 ))); std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ :: at_4 ( LvalueRef::bind(u2 .as_pointer() ) , LvalueRef ::bind ( __tmp_53.as_pointer() ) , ) } ) ).as_pointer().read()) )
    };
    ({
        std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: reserve ( LvalueRef::bind(field_ptr!(u2 .as_pointer() , __base) ) , 500_usize , )
    });
    {
        let __begin1: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_> =
            Rc::new(RefCell::new(
                ({
                    std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: begin_10 ( LvalueRef::bind(field_ptr!(u2 .as_pointer() , __base) ) , )
                }),
            ));
        let __end1: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_> = Rc::new(
            RefCell::new(
                ({
                    std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: end_13 ( LvalueRef::bind(field_ptr!(u2 .as_pointer() , __base) ) , )
                }),
            ),
        );
        'loop_: while !({
            operator_eq_5(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let p: Ptr<(Value<i32>, Value<i32>)> = ({
                    std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::operator_deref(
                        LvalueRef::bind(__begin1.as_pointer()),
                    )
                })
                .as_pointer();
                printf!(b"%d ", (*(*p.upgrade().deref()).0.borrow()));
            }
            std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::operator_inc_6(
                LvalueRef::bind(__begin1.as_pointer()),
            );
        }
    }
    printf!(b"\n");
    assign!(u = RvalueRef(u2));
    printf!(
        b"%zu %zu\n",
        ({
            std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: size ( LvalueRef::bind(field_ptr!(u .as_pointer() , __base) ) , )
        }),
        ({
            std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___true_ :: size ( LvalueRef::bind(field_ptr!(u2 .as_pointer() , __base) ) , )
        })
    );
    object!(vis, std_unordered_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_1());
    {
        let mut i: i32 = 0;
        'loop_: while (i < 30) {
            'for_body: {
                {
                    temporary!(__tmp_54: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __v: Value<(Value<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        ({
                            temporary!(
                                __tmp_54 = Rc::new(RefCell::new(
                                    (i * i)
                                        .format_into(&mut std::fmt::NumBuffer::new())
                                        .bytes()
                                        .map(|__b| __b as i8)
                                        .chain([0])
                                        .collect::<Vec<_>>()
                                ))
                            );
                            std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: insert_25 ( LvalueRef::bind(field_ptr!(vis .as_pointer() , __base) ) , __v.as_pointer() , RvalueRef ::bind ( __tmp_54.as_pointer() ) , )
                        });
                    }
                };
            }
            i.postfix_inc();
        }
    }
    {
        let __begin1 : Value<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: begin_10 ( LvalueRef::bind(field_ptr!(vis .as_pointer() , __base) ) , ) } ) )) ;
        let __end1 : Value<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ :: end_13 ( LvalueRef::bind(field_ptr!(vis .as_pointer() , __base) ) , ) } ) )) ;
        'loop_: while !({
            operator_eq_8(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let x : Ptr< Vec<i8> > = (( { std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(__begin1 .as_pointer() ) , ) } ) ).const_cast() ;
                printf!(b"%s ", (x.decay()));
            }
            std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_6 ( LvalueRef::bind(__begin1 .as_pointer() ) , ) ;
        }
    }
    printf!(b"\n");
    object!(
        ds,
        (std_unordered_set_double__std_hash_double___std_equal_to_double___std_allocator_double__),
        |ds| {
            temporary!(__tmp_56: Value<Box<[ f64 ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
            temporary!(__tmp_55: Value<CxxInitializerList<f64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_57: Value<std_hash_double_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_58: Value<std_equal_to_double_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_unordered_set_double__std_hash_double___std_equal_to_double___std_allocator_double__::constructor_7(ds.clone(), ParameterObject::bind(temporary!(__tmp_55 = Rc::new(RefCell::new(CxxInitializerList::new((temporary!(__tmp_56 = Rc::new(RefCell::new(Box::<[_]>::from( [ 1.5_f64 , 2.5_f64 , 0_f64 , ] ) ))).decay() ), 3) )))) , 0_usize , LvalueRef::bind(temporary!(__tmp_57 = Rc::new(RefCell::new(<std_hash_double_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_58 = Rc::new(RefCell::new(<std_equal_to_double_ >::default() ))) ))
        }
    );
    {
        let __begin1: Value<std___cpp2rust_hash_iterator_double__true_> = Rc::new(RefCell::new(
            ({
                std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: begin_10 ( LvalueRef::bind(field_ptr!(ds .as_pointer() , __base) ) , )
            }),
        ));
        let __end1: Value<std___cpp2rust_hash_iterator_double__true_> = Rc::new(RefCell::new(
            ({
                std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___true_ :: end_13 ( LvalueRef::bind(field_ptr!(ds .as_pointer() , __base) ) , )
            }),
        ));
        'loop_: while !({
            operator_eq_9(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let mut d: f64 = (({
                    std___cpp2rust_hash_iterator_double__true_::operator_deref(LvalueRef::bind(
                        __begin1.as_pointer(),
                    ))
                })
                .const_cast()
                .read());
                printf!(b"%g ", d);
            }
            std___cpp2rust_hash_iterator_double__true_::operator_inc_6(LvalueRef::bind(
                __begin1.as_pointer(),
            ));
        }
    }
    printf!(b"\n");
    return 0;
}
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
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type IndirectionResult = LvalueRef<(Value<Vec<i8>>, Value<i32>) >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Value<Vec<i8>>, Value<i32>) > { let a = a.const_cast(); LvalueRef ::bind ( (( { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (( { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write ( ( { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) } ) ) ;
} }
impl Swappable for std___cpp2rust_hash_iterator_int__true_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_hash_iterator_int__true_ {
    type IndirectionResult = LvalueRef<Const<i32>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_hash_iterator_int__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_hash_iterator_int__true_ {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { type IndirectionResult = LvalueRef<(Value<P>, Value<Vec<i8>>) >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Value<P>, Value<Vec<i8>>) > { let a = a.const_cast(); LvalueRef ::bind ( (( { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (( { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write ( ( { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) } ) ) ;
} }
impl Swappable for std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { type IndirectionResult = LvalueRef<Const<Vec<i8> >>; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<Const<Vec<i8> >> { let a = a.const_cast(); LvalueRef ::bind ( (( { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) } ) ).const_cast() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (( { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write ( ( { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) } ) ) ;
} }
impl Swappable for std___cpp2rust_hash_iterator_double__true_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_hash_iterator_double__true_ {
    type IndirectionResult = LvalueRef<Const<f64>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<f64>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_hash_iterator_double__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_hash_iterator_double__true_ {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for P {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Const<Self>>,)> for P {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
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
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___true_
{
    type IndirectionResult = LvalueRef<Const<(Value<i32>, Value<i32>)>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<(Value<i32>, Value<i32>)>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___true_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___true_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for PH {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_P_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_hash_double_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_double_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_hash_iterator_int__true_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_hash_iterator_double__true_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for P {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___true_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_hash_iterator_int__true_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_hash_iterator_double__true_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___true_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {}
