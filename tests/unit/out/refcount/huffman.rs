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
pub struct std_default_delete_MinHeapNode_ptrarrarr_ {}
impl std_default_delete_MinHeapNode_ptrarrarr_ {
    pub fn operator_call_3_class_MinHeapNode_ptr(
        this: LvalueRef<Const<Self>>,
        mut p: Ptr<Ptr<MinHeapNode>>,
    ) {
        let this = this.const_cast();
        const _: () = assert!((8usize > 0_usize), "sizeof(T) > 0");;
        p.delete();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_MinHeapNodearrarr_ {}
impl std_default_delete_MinHeapNodearrarr_ {
    pub fn operator_call_3_class_MinHeapNode(
        this: LvalueRef<Const<Self>>,
        mut p: Ptr<MinHeapNode>,
    ) {
        let this = this.const_cast();
        const _: () = assert!((24usize > 0_usize), "sizeof(T) > 0");;
        p.delete();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_chararrarr_ {}
impl std_default_delete_chararrarr_ {
    pub fn operator_call_3_char(this: LvalueRef<Const<Self>>, mut p: Ptr<i8>) {
        let this = this.const_cast();
        const _: () = assert!((::std::mem::size_of::<i8>() > 0_usize), "sizeof(T) > 0");;
        p.delete();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_intarrarr_ {}
impl std_default_delete_intarrarr_ {
    pub fn operator_call_3_int(this: LvalueRef<Const<Self>>, mut p: Ptr<i32>) {
        let this = this.const_cast();
        const _: () = assert!((::std::mem::size_of::<i32>() > 0_usize), "sizeof(T) > 0");;
        p.delete();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_MinHeap_ {}
impl std_default_delete_MinHeap_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<MinHeap>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((32usize > 0_usize), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
impl std___unique_ptr_data_MinHeapNode_ptrptr__std_default_delete_MinHeapNode_ptrarrarr___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<Ptr<MinHeapNode>>,
        _a1: LvalueRef<std___unique_ptr_data_MinHeapNode_ptrptr__std_default_delete_MinHeapNode_ptrarrarr___true_ >,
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
pub struct std___unique_ptr_data_MinHeapNode_ptrptr__std_default_delete_MinHeapNode_ptrarrarr___true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Ptr<MinHeapNode>>,
}
impl std___unique_ptr_data_MinHeapNode_ptrptr__std_default_delete_MinHeapNode_ptrarrarr___true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<Ptr<MinHeapNode>>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Ptr<MinHeapNode>>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_MinHeapNode_ptrarrarr_> = Rc::new(RefCell::new(
            <std_default_delete_MinHeapNode_ptrarrarr_>::default(),
        ));
        std_default_delete_MinHeapNode_ptrarrarr_::operator_call_3_class_MinHeapNode_ptr(
            LvalueRef::bind(deleter.as_pointer()),
            (p).clone(),
        );
    }
    pub fn __reset(this: LvalueRef<Self>, mut p: Ptr<Ptr<MinHeapNode>>) {
        let this = this.as_pointer();
        let mut old: Ptr<Ptr<MinHeapNode>> = this.with(|__s| __s.pointer_.clone());
        field!(this, pointer_).write((p).clone());
        if !((old).is_null()) {
            ({
                std___unique_ptr_data_MinHeapNode_ptrptr__std_default_delete_MinHeapNode_ptrarrarr___true_::__destroy ( LvalueRef::bind(this.clone()) , (old ).clone() , )
            });
        }
    }
    pub fn __assign_8_class_MinHeapNode_ptrptr_struct_std_default_delete_class_MinHeapNode_ptrarrarr__1(
        this: LvalueRef<Self>,
        mut p: Ptr<Ptr<MinHeapNode>>,
        _a1: LvalueRef<std___unique_ptr_data_MinHeapNode_ptrptr__std_default_delete_MinHeapNode_ptrarrarr___true_ >,
    ) {
        let this = this.as_pointer();
        let _a1 = _a1.as_pointer();
        ({
            std___unique_ptr_data_MinHeapNode_ptrptr__std_default_delete_MinHeapNode_ptrarrarr___true_::__reset ( LvalueRef::bind(this.clone()) , (p ).clone() , )
        });
    }
}
impl Default
    for std___unique_ptr_data_MinHeapNode_ptrptr__std_default_delete_MinHeapNode_ptrarrarr___true_
{
    fn default() -> Self {
        {
            std___unique_ptr_data_MinHeapNode_ptrptr__std_default_delete_MinHeapNode_ptrarrarr___true_ { pointer_ : Ptr::<Ptr< MinHeapNode >>::null() , }
        }
    }
}
impl std___unique_ptr_data_MinHeapNode_ptr__std_default_delete_MinHeapNodearrarr___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<MinHeapNode>,
        _a1: LvalueRef<
            std___unique_ptr_data_MinHeapNode_ptr__std_default_delete_MinHeapNodearrarr___true_,
        >,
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
pub struct std___unique_ptr_data_MinHeapNode_ptr__std_default_delete_MinHeapNodearrarr___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<MinHeapNode>,
}
impl std___unique_ptr_data_MinHeapNode_ptr__std_default_delete_MinHeapNodearrarr___true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<MinHeapNode>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<MinHeapNode>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_MinHeapNodearrarr_> = Rc::new(RefCell::new(
            <std_default_delete_MinHeapNodearrarr_>::default(),
        ));
        std_default_delete_MinHeapNodearrarr_::operator_call_3_class_MinHeapNode(
            LvalueRef::bind(deleter.as_pointer()),
            (p).clone(),
        );
    }
    pub fn __reset(this: LvalueRef<Self>, mut p: Ptr<MinHeapNode>) {
        let this = this.as_pointer();
        let mut old: Ptr<MinHeapNode> = this.with(|__s| __s.pointer_.clone());
        field!(this, pointer_).write((p).clone());
        if !((old).is_null()) {
            ({
                std___unique_ptr_data_MinHeapNode_ptr__std_default_delete_MinHeapNodearrarr___true_::__destroy ( LvalueRef::bind(this.clone()) , (old ).clone() , )
            });
        }
    }
    pub fn __assign_8_class_MinHeapNode_ptr_struct_std_default_delete_class_MinHeapNodearrarr__1(
        this: LvalueRef<Self>,
        mut p: Ptr<MinHeapNode>,
        _a1: LvalueRef<
            std___unique_ptr_data_MinHeapNode_ptr__std_default_delete_MinHeapNodearrarr___true_,
        >,
    ) {
        let this = this.as_pointer();
        let _a1 = _a1.as_pointer();
        ({
            std___unique_ptr_data_MinHeapNode_ptr__std_default_delete_MinHeapNodearrarr___true_::__reset ( LvalueRef::bind(this.clone()) , (p ).clone() , )
        });
    }
}
impl Default
    for std___unique_ptr_data_MinHeapNode_ptr__std_default_delete_MinHeapNodearrarr___true_
{
    fn default() -> Self {
        {
            std___unique_ptr_data_MinHeapNode_ptr__std_default_delete_MinHeapNodearrarr___true_ {
                pointer_: Ptr::<MinHeapNode>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_char_ptr__std_default_delete_chararrarr___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<i8>,
}
impl std___unique_ptr_data_char_ptr__std_default_delete_chararrarr___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<i8>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<i8>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_chararrarr_> =
            Rc::new(RefCell::new(<std_default_delete_chararrarr_>::default()));
        std_default_delete_chararrarr_::operator_call_3_char(
            LvalueRef::bind(deleter.as_pointer()),
            (p).clone(),
        );
    }
}
impl std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<i32>,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_>,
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
pub struct std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<i32>,
}
impl std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<i32>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_intarrarr_> =
            Rc::new(RefCell::new(<std_default_delete_intarrarr_>::default()));
        std_default_delete_intarrarr_::operator_call_3_int(
            LvalueRef::bind(deleter.as_pointer()),
            (p).clone(),
        );
    }
}
impl std___unique_ptr_data_MinHeap_ptr__std_default_delete_MinHeap___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<MinHeap>,
        _a1: LvalueRef<std___unique_ptr_data_MinHeap_ptr__std_default_delete_MinHeap___true_>,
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
pub struct std___unique_ptr_data_MinHeap_ptr__std_default_delete_MinHeap___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<MinHeap>,
}
impl std___unique_ptr_data_MinHeap_ptr__std_default_delete_MinHeap___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<MinHeap>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<MinHeap>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_MinHeap_> =
            Rc::new(RefCell::new(<std_default_delete_MinHeap_>::default()));
        std_default_delete_MinHeap_::operator_call(
            LvalueRef::bind(deleter.as_pointer()),
            (p).clone(),
        );
    }
}
impl std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__ {
    pub fn constructor_1_1(this: Ptr<Self>) {
        field!(this, data_).write(<std___unique_ptr_data_MinHeapNode_ptrptr__std_default_delete_MinHeapNode_ptrarrarr___true_ >::default() );
    }
}
impl std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__ {
    pub fn constructor_3_2(this: Ptr<Self>, mut p: Ptr<Ptr<MinHeapNode>>) {
        std___unique_ptr_data_MinHeapNode_ptrptr__std_default_delete_MinHeapNode_ptrarrarr___true_::constructor_2(field_ptr!(this, data_), (p ).clone() ) ;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__ {
    #[offset(0)]
    #[byte_size(8)]
    data_:
        std___unique_ptr_data_MinHeapNode_ptrptr__std_default_delete_MinHeapNode_ptrarrarr___true_,
}
impl std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        other: RvalueRef<
            std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__,
        >,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_MinHeapNode_ptrptr__std_default_delete_MinHeapNode_ptrarrarr___true_::constructor_4_1(field_ptr!(this, data_), ( { std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__::release ( LvalueRef::bind((other ).clone()) , ) } ) , LvalueRef::bind(field_ptr!(other , data_) ), TrueType ) ;
    }
    pub fn operator_index(
        this: LvalueRef<Const<Self>>,
        mut i: usize,
    ) -> LvalueRef<Ptr<MinHeapNode>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            this.with(|__s| __s.data_.pointer_.clone())
                .offset((i) as isize),
        );
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<Ptr<MinHeapNode>> {
        let this = this.as_pointer();
        let mut p: Ptr<Ptr<MinHeapNode>> = this.with(|__s| __s.data_.pointer_.clone());
        field!(field!(this, data_), pointer_).write(Ptr::<Ptr<MinHeapNode>>::null());
        return p;
    }
}
impl Destructible
    for std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_MinHeapNode_ptrptr__std_default_delete_MinHeapNode_ptrarrarr___true_::__destroy ( LvalueRef::bind(field_ptr!(this , data_) ) , this .with(|__s| __s . data_ . pointer_ .clone()) , )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Ptr<MinHeapNode>>::null());
    }
}
impl MoveAssignable
    for std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__
{
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__,
        >,
    ) -> LvalueRef<std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__>
    {
        let this = this.as_pointer();
        let other = other.as_pointer();
        ({
            std___unique_ptr_data_MinHeapNode_ptrptr__std_default_delete_MinHeapNode_ptrarrarr___true_::__assign_8_class_MinHeapNode_ptrptr_struct_std_default_delete_class_MinHeapNode_ptrarrarr__1 ( LvalueRef::bind(field_ptr!(this , data_) ) , ( { std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__::release ( LvalueRef::bind((other ).clone()) , ) } ) , LvalueRef ::bind ( field_ptr!(other , data_) ) , )
        });
        return LvalueRef::bind((this).clone());
    }
}
impl std_unique_ptr_MinHeapNodearrarr__std_default_delete_MinHeapNodearrarr__ {
    pub fn constructor_1_1(this: Ptr<Self>) {
        field!(this, data_).write(<std___unique_ptr_data_MinHeapNode_ptr__std_default_delete_MinHeapNodearrarr___true_ >::default() );
    }
}
impl std_unique_ptr_MinHeapNodearrarr__std_default_delete_MinHeapNodearrarr__ {
    pub fn constructor_3_2(this: Ptr<Self>, mut p: Ptr<MinHeapNode>) {
        std___unique_ptr_data_MinHeapNode_ptr__std_default_delete_MinHeapNodearrarr___true_::constructor_2(field_ptr!(this, data_), (p ).clone() ) ;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_MinHeapNodearrarr__std_default_delete_MinHeapNodearrarr__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_MinHeapNode_ptr__std_default_delete_MinHeapNodearrarr___true_,
}
impl std_unique_ptr_MinHeapNodearrarr__std_default_delete_MinHeapNodearrarr__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_MinHeapNodearrarr__std_default_delete_MinHeapNodearrarr__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_MinHeapNode_ptr__std_default_delete_MinHeapNodearrarr___true_::constructor_4_1(field_ptr!(this, data_), ( { std_unique_ptr_MinHeapNodearrarr__std_default_delete_MinHeapNodearrarr__::release ( LvalueRef::bind((other ).clone()) , ) } ) , LvalueRef::bind(field_ptr!(other , data_) ), TrueType ) ;
    }
    pub fn operator_index(this: LvalueRef<Const<Self>>, mut i: usize) -> LvalueRef<MinHeapNode> {
        let this = this.const_cast();
        return LvalueRef::bind(
            this.with(|__s| __s.data_.pointer_.clone())
                .offset((i) as isize),
        );
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<MinHeapNode> {
        let this = this.as_pointer();
        let mut p: Ptr<MinHeapNode> = this.with(|__s| __s.data_.pointer_.clone());
        field!(field!(this, data_), pointer_).write(Ptr::<MinHeapNode>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_MinHeapNodearrarr__std_default_delete_MinHeapNodearrarr__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_MinHeapNode_ptr__std_default_delete_MinHeapNodearrarr___true_::__destroy ( LvalueRef::bind(field_ptr!(this , data_) ) , this .with(|__s| __s . data_ . pointer_ .clone()) , )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<MinHeapNode>::null());
    }
}
impl MoveAssignable for std_unique_ptr_MinHeapNodearrarr__std_default_delete_MinHeapNodearrarr__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_MinHeapNodearrarr__std_default_delete_MinHeapNodearrarr__>,
    ) -> LvalueRef<std_unique_ptr_MinHeapNodearrarr__std_default_delete_MinHeapNodearrarr__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        ({
            std___unique_ptr_data_MinHeapNode_ptr__std_default_delete_MinHeapNodearrarr___true_::__assign_8_class_MinHeapNode_ptr_struct_std_default_delete_class_MinHeapNodearrarr__1 ( LvalueRef::bind(field_ptr!(this , data_) ) , ( { std_unique_ptr_MinHeapNodearrarr__std_default_delete_MinHeapNodearrarr__::release ( LvalueRef::bind((other ).clone()) , ) } ) , LvalueRef ::bind ( field_ptr!(other , data_) ) , )
        });
        return LvalueRef::bind((this).clone());
    }
}
impl std_unique_ptr_chararrarr__std_default_delete_chararrarr__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<i8>) {
        std___unique_ptr_data_char_ptr__std_default_delete_chararrarr___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_chararrarr__std_default_delete_chararrarr__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_char_ptr__std_default_delete_chararrarr___true_,
}
impl std_unique_ptr_chararrarr__std_default_delete_chararrarr__ {
    pub fn operator_index(this: LvalueRef<Const<Self>>, mut i: usize) -> LvalueRef<i8> {
        let this = this.const_cast();
        return LvalueRef::bind(
            this.with(|__s| __s.data_.pointer_.clone())
                .offset((i) as isize),
        );
    }
}
impl Destructible for std_unique_ptr_chararrarr__std_default_delete_chararrarr__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_char_ptr__std_default_delete_chararrarr___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<i8>::null());
    }
}
impl std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<i32>) {
        std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_,
}
impl std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_intarrarr__std_default_delete_intarrarr__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_::constructor_4_1(
            field_ptr!(this, data_),
            ({
                std_unique_ptr_intarrarr__std_default_delete_intarrarr__::release(LvalueRef::bind(
                    (other).clone(),
                ))
            }),
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
    pub fn operator_index(this: LvalueRef<Const<Self>>, mut i: usize) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(
            this.with(|__s| __s.data_.pointer_.clone())
                .offset((i) as isize),
        );
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        let mut p: Ptr<i32> = this.with(|__s| __s.data_.pointer_.clone());
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
    }
}
impl std_unique_ptr_MinHeap__std_default_delete_MinHeap__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<MinHeap>) {
        std___unique_ptr_data_MinHeap_ptr__std_default_delete_MinHeap___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_MinHeap__std_default_delete_MinHeap__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_MinHeap_ptr__std_default_delete_MinHeap___true_,
}
impl std_unique_ptr_MinHeap__std_default_delete_MinHeap__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_MinHeap__std_default_delete_MinHeap__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_MinHeap_ptr__std_default_delete_MinHeap___true_::constructor_4_1(
            field_ptr!(this, data_),
            ({
                std_unique_ptr_MinHeap__std_default_delete_MinHeap__::release(LvalueRef::bind(
                    (other).clone(),
                ))
            }),
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<MinHeap> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.data_.pointer_.clone()));
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<MinHeap> {
        let this = this.as_pointer();
        let mut p: Ptr<MinHeap> = this.with(|__s| __s.data_.pointer_.clone());
        field!(field!(this, data_), pointer_).write(Ptr::<MinHeap>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_MinHeap__std_default_delete_MinHeap__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_MinHeap_ptr__std_default_delete_MinHeap___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<MinHeap>::null());
    }
}
pub fn make_unique_0(
    __return: Ptr<std_unique_ptr_MinHeap__std_default_delete_MinHeap__>,
    args: RvalueRef<MinHeap>,
) {
    let args = args.as_pointer();
    std_unique_ptr_MinHeap__std_default_delete_MinHeap__::constructor_3_1(__return.clone(), {
        let __p = Ptr::alloc(<MinHeap as ZeroInitialization>::zero_init());
        MinHeap::constructor_3(__p.clone(), RvalueRef::bind((args).clone()));
        __p
    });
    return;
}
pub fn make_unique_1(
    __return: Ptr<std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__>,
    mut size: usize,
) {
    std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__::constructor_3_2(__return.clone(), Ptr::alloc_array((0..size ).map(|_| Ptr::<MinHeapNode>::null()).collect::<Box<[Ptr< MinHeapNode > ]>>()) ) ;
    return;
}
pub fn make_unique_2(
    __return: Ptr<std_unique_ptr_MinHeapNodearrarr__std_default_delete_MinHeapNodearrarr__>,
    mut size: usize,
) {
    std_unique_ptr_MinHeapNodearrarr__std_default_delete_MinHeapNodearrarr__::constructor_3_2(
        __return.clone(),
        Ptr::alloc_array(
            (0..size)
                .map(|_| <MinHeapNode>::default())
                .collect::<Box<[MinHeapNode]>>(),
        ),
    );
    return;
}
pub fn make_unique_3(
    __return: Ptr<std_unique_ptr_intarrarr__std_default_delete_intarrarr__>,
    mut size: usize,
) {
    std_unique_ptr_intarrarr__std_default_delete_intarrarr__::constructor_3_1(
        __return.clone(),
        Ptr::alloc_array((0..size).map(|_| 0_i32).collect::<Box<[i32]>>()),
    );
    return;
}
pub fn make_unique_4(
    __return: Ptr<std_unique_ptr_chararrarr__std_default_delete_chararrarr__>,
    mut size: usize,
) {
    std_unique_ptr_chararrarr__std_default_delete_chararrarr__::constructor_3_1(
        __return.clone(),
        Ptr::alloc_array((0..size).map(|_| 0_i8).collect::<Box<[i8]>>()),
    );
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(24)]
pub struct MinHeapNode {
    #[offset(0)]
    pub data: i8,
    #[offset(4)]
    pub freq: i32,
    #[offset(8)]
    #[byte_size(8)]
    pub left: Ptr<MinHeapNode>,
    #[offset(16)]
    #[byte_size(8)]
    pub right: Ptr<MinHeapNode>,
}
impl MinHeapNode {
    pub fn IsLeaf(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ((this.with(|__s| __s.left.clone())).is_null())
            && ((this.with(|__s| __s.right.clone())).is_null());
    }
}
pub fn Swap_5(a: LvalueRef<MinHeapNode>, b: LvalueRef<MinHeapNode>) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    let mut t: MinHeapNode = MinHeapNode {
        data: a.with(|__s| __s.data),
        freq: a.with(|__s| __s.freq),
        left: a.with(|__s| __s.left.clone()),
        right: a.with(|__s| __s.right.clone()),
    };
    a.write(MinHeapNode {
        data: b.with(|__s| __s.data),
        freq: b.with(|__s| __s.freq),
        left: b.with(|__s| __s.left.clone()),
        right: b.with(|__s| __s.right.clone()),
    });
    b.write(MinHeapNode {
        data: t.data,
        freq: t.freq,
        left: (t.left).clone(),
        right: (t.right).clone(),
    });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct MinHeap {
    #[offset(0)]
    pub size: i32,
    #[offset(4)]
    pub capacity: i32,
    #[offset(8)]
    #[byte_size(8)]
    pub arr: std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__,
    #[offset(16)]
    pub next: i32,
    #[offset(24)]
    #[byte_size(8)]
    pub alloc: std_unique_ptr_MinHeapNodearrarr__std_default_delete_MinHeapNodearrarr__,
}
impl MinHeap {
    pub fn Alloc(this: LvalueRef<Self>, mut data: i8, mut freq: i32) -> Ptr<MinHeapNode> {
        let this = this.as_pointer();
        (( { std_unique_ptr_MinHeapNodearrarr__std_default_delete_MinHeapNodearrarr__ :: operator_index ( LvalueRef::bind(field_ptr!(this , alloc) ) , ( this .with(|__s| __s . next ) as usize ) , ) } ) ).as_pointer() .write( MinHeapNode { data : data , freq : freq , left : Ptr::<MinHeapNode>::null() , right : Ptr::<MinHeapNode>::null() , } ) ;
        return ( (( { std_unique_ptr_MinHeapNodearrarr__std_default_delete_MinHeapNodearrarr__ :: operator_index ( LvalueRef::bind(field_ptr!(this , alloc) ) , ( field!(this , next) .with_mut(|__v| __v. postfix_inc ()) as usize ) , ) } ) ).as_pointer() ) ;
    }
    pub fn Heapify(this: LvalueRef<Self>, mut idx: i32) {
        let this = this.as_pointer();
        let mut smallest: i32 = idx;
        let mut left: i32 = ((2 * idx) + 1);
        let mut right: i32 = ((2 * idx) + 2);
        if ( ( left < this .with(|__s| __s . size ) ) ) && ( ( ((( { std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__ :: operator_index ( LvalueRef::bind(field_ptr!(this , arr) ) , ( left as usize ) , ) } ) ).as_pointer().read()) .with(|__s| __s . freq ) < ((( { std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__ :: operator_index ( LvalueRef::bind(field_ptr!(this , arr) ) , ( smallest as usize ) , ) } ) ).as_pointer().read()) .with(|__s| __s . freq ) ) ) { smallest = left ;
}
        if ( ( right < this .with(|__s| __s . size ) ) ) && ( ( ((( { std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__ :: operator_index ( LvalueRef::bind(field_ptr!(this , arr) ) , ( right as usize ) , ) } ) ).as_pointer().read()) .with(|__s| __s . freq ) < ((( { std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__ :: operator_index ( LvalueRef::bind(field_ptr!(this , arr) ) , ( smallest as usize ) , ) } ) ).as_pointer().read()) .with(|__s| __s . freq ) ) ) { smallest = right ;
}
        if (smallest != idx) {
            ({
                Swap_5 ( LvalueRef ::bind ( ((( { std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__ :: operator_index ( LvalueRef::bind(field_ptr!(this , arr) ) , ( smallest as usize ) , ) } ) ).as_pointer().read()) ) , LvalueRef ::bind ( ((( { std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__ :: operator_index ( LvalueRef::bind(field_ptr!(this , arr) ) , ( idx as usize ) , ) } ) ).as_pointer().read()) ) , )
            });
            ({ MinHeap::Heapify(LvalueRef::bind(this.clone()), smallest) });
        }
    }
    pub fn ExtractMin(this: LvalueRef<Self>) -> Ptr<MinHeapNode> {
        let this = this.as_pointer();
        let mut out : Ptr< MinHeapNode > = ((( { std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__ :: operator_index ( LvalueRef::bind(field_ptr!(this , arr) ) , 0_usize , ) } ) ).as_pointer().read()) ;
        field!(this, size).with_mut(|__v| {
            __v.prefix_dec();
        });
        let __rhs = ((( { std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__ :: operator_index ( LvalueRef::bind(field_ptr!(this , arr) ) , ( this .with(|__s| __s . size ) as usize ) , ) } ) ).as_pointer().read()) ;
        (( { std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__ :: operator_index ( LvalueRef::bind(field_ptr!(this , arr) ) , 0_usize , ) } ) ).as_pointer() .write( __rhs ) ;
        ({ MinHeap::Heapify(LvalueRef::bind(this.clone()), 0) });
        return out;
    }
    pub fn Insert(this: LvalueRef<Self>, mut node: Ptr<MinHeapNode>) {
        let this = this.as_pointer();
        field!(this, size).with_mut(|__v| {
            __v.prefix_inc();
        });
        let mut i: i32 = (this.with(|__s| __s.size) - 1);
        'loop_: while (i != 0)
            && ({ node.with(|__s| __s.freq) }
                < {
                    ((( { std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__ :: operator_index ( LvalueRef::bind(field_ptr!(this , arr) ) , ( ( ( ( ( i - 1 ) ) / 2 ) ) as usize ) , ) } ) ).as_pointer().read()) .with(|__s| __s . freq )
                })
        {
            let __rhs = ((( { std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__ :: operator_index ( LvalueRef::bind(field_ptr!(this , arr) ) , ( ( ( ( ( i - 1 ) ) / 2 ) ) as usize ) , ) } ) ).as_pointer().read()) ;
            (( { std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__ :: operator_index ( LvalueRef::bind(field_ptr!(this , arr) ) , ( i as usize ) , ) } ) ).as_pointer() .write( __rhs ) ;
            i = ((i - 1) / 2);
        }
        (( { std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__ :: operator_index ( LvalueRef::bind(field_ptr!(this , arr) ) , ( i as usize ) , ) } ) ).as_pointer() .write( (node ).clone() ) ;
    }
    pub fn Build(
        this: LvalueRef<Self>,
        data: LvalueRef<std_unique_ptr_chararrarr__std_default_delete_chararrarr__>,
        freq: LvalueRef<std_unique_ptr_intarrarr__std_default_delete_intarrarr__>,
        mut n: i32,
    ) {
        let this = this.as_pointer();
        let data = data.as_pointer();
        let freq = freq.as_pointer();
        {
            let mut i: i32 = 0;
            'loop_: while (i < n) {
                'for_body: {
                    let __rhs = ({
                        MinHeap::Alloc ( LvalueRef::bind(this.clone()) , ((( { std_unique_ptr_chararrarr__std_default_delete_chararrarr__ :: operator_index ( LvalueRef::bind((data ).clone()) , ( i as usize ) , ) } ) ).as_pointer().read()) , ((( { std_unique_ptr_intarrarr__std_default_delete_intarrarr__ :: operator_index ( LvalueRef::bind((freq ).clone()) , ( i as usize ) , ) } ) ).as_pointer().read()) , )
                    });
                    (( { std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__ :: operator_index ( LvalueRef::bind(field_ptr!(this , arr) ) , ( field!(this , size) .with_mut(|__v| __v. postfix_inc ()) as usize ) , ) } ) ).as_pointer() .write( __rhs ) ;
                }
                i.prefix_inc();
            }
        }
        {
            let mut i: i32 = ((this.with(|__s| __s.size) - 2) / 2);
            'loop_: while (i >= 0) {
                'for_body: {
                    ({ MinHeap::Heapify(LvalueRef::bind(this.clone()), i) });
                }
                i.prefix_dec();
            }
        }
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<MinHeap>) {
        let _a0 = _a0.as_pointer();
        field!(this, size).write({ (*_a0.upgrade().deref()).size });
        field!(this, capacity).write({ (*_a0.upgrade().deref()).capacity });
        std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__::constructor_6(field_ptr!(this, arr), RvalueRef::bind(field_ptr!(_a0 , arr) )) ;
        field!(this, next).write({ (*_a0.upgrade().deref()).next });
        std_unique_ptr_MinHeapNodearrarr__std_default_delete_MinHeapNodearrarr__::constructor_6(
            field_ptr!(this, alloc),
            RvalueRef::bind(field_ptr!(_a0, alloc)),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, size).write(0_i32);
        field!(this, capacity).write(0_i32);
        std_unique_ptr_MinHeapNode_ptrarrarr__std_default_delete_MinHeapNode_ptrarrarr__::constructor_1_1(field_ptr!(this, arr)) ;
        field!(this, next).write(0_i32);
        std_unique_ptr_MinHeapNodearrarr__std_default_delete_MinHeapNodearrarr__::constructor_1_1(
            field_ptr!(this, alloc),
        );
    }
}
pub fn AllocMinHeap_6(
    __return: Ptr<std_unique_ptr_MinHeap__std_default_delete_MinHeap__>,
    mut capacity: i32,
) {
    object!(
        minHeap,
        (std_unique_ptr_MinHeap__std_default_delete_MinHeap__),
        |minHeap| {
            temporary!(__tmp_0: Value<MinHeap > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_0, {
                    (field_ptr!(__tmp_0.as_pointer(), size)).write(0);
                    (field_ptr!(__tmp_0.as_pointer(), capacity)).write(capacity);
                    ({ make_unique_1(field_ptr!(__tmp_0.as_pointer(), arr), (capacity as usize)) });
                    (field_ptr!(__tmp_0.as_pointer(), next)).write(0);
                    ({ make_unique_2(field_ptr!(__tmp_0.as_pointer(), alloc), 10000_usize) });
                });
                make_unique_0(minHeap.clone(), RvalueRef::bind(__tmp_0.as_pointer()))
            })
        }
    );
    std_unique_ptr_MinHeap__std_default_delete_MinHeap__::constructor_6(
        __return.clone(),
        RvalueRef::bind(minHeap.as_pointer()),
    );
    return;
}
pub fn Huffman_7(
    __return: Ptr<std_unique_ptr_MinHeap__std_default_delete_MinHeap__>,
    data: LvalueRef<std_unique_ptr_chararrarr__std_default_delete_chararrarr__>,
    freq: LvalueRef<std_unique_ptr_intarrarr__std_default_delete_intarrarr__>,
    mut size: i32,
) {
    let data = data.as_pointer();
    let freq = freq.as_pointer();
    object!(
        minHeap,
        (std_unique_ptr_MinHeap__std_default_delete_MinHeap__),
        |minHeap| ({ AllocMinHeap_6(minHeap.clone(), size,) })
    );
    ({
        MinHeap::Build(
            LvalueRef::bind(
                (({
                    std_unique_ptr_MinHeap__std_default_delete_MinHeap__::operator_deref(
                        LvalueRef::bind(minHeap.as_pointer()),
                    )
                })
                .as_pointer()),
            ),
            LvalueRef::bind((data).clone()),
            LvalueRef::bind((freq).clone()),
            size,
        )
    });
    'loop_: while (({
        std_unique_ptr_MinHeap__std_default_delete_MinHeap__::operator_deref(LvalueRef::bind(
            minHeap.as_pointer(),
        ))
    })
    .as_pointer()
    .with(|__s| (__s).size)
        != 1)
    {
        let mut left: Ptr<MinHeapNode> = ({
            MinHeap::ExtractMin(LvalueRef::bind(
                (({
                    std_unique_ptr_MinHeap__std_default_delete_MinHeap__::operator_deref(
                        LvalueRef::bind(minHeap.as_pointer()),
                    )
                })
                .as_pointer()),
            ))
        });
        let mut right: Ptr<MinHeapNode> = ({
            MinHeap::ExtractMin(LvalueRef::bind(
                (({
                    std_unique_ptr_MinHeap__std_default_delete_MinHeap__::operator_deref(
                        LvalueRef::bind(minHeap.as_pointer()),
                    )
                })
                .as_pointer()),
            ))
        });
        let mut top: Ptr<MinHeapNode> = ({
            MinHeap::Alloc(
                LvalueRef::bind(
                    (({
                        std_unique_ptr_MinHeap__std_default_delete_MinHeap__::operator_deref(
                            LvalueRef::bind(minHeap.as_pointer()),
                        )
                    })
                    .as_pointer()),
                ),
                ('$' as i8),
                ({ left.with(|__s| __s.freq) } + { right.with(|__s| __s.freq) }),
            )
        });
        field!(top, left).write((left).clone());
        field!(top, right).write((right).clone());
        ({
            MinHeap::Insert(
                LvalueRef::bind(
                    (({
                        std_unique_ptr_MinHeap__std_default_delete_MinHeap__::operator_deref(
                            LvalueRef::bind(minHeap.as_pointer()),
                        )
                    })
                    .as_pointer()),
                ),
                (top).clone(),
            )
        });
    }
    std_unique_ptr_MinHeap__std_default_delete_MinHeap__::constructor_6(
        __return.clone(),
        RvalueRef::bind(minHeap.as_pointer()),
    );
    return;
}
pub fn CollectCode_8(
    arr: LvalueRef<std_unique_ptr_intarrarr__std_default_delete_intarrarr__>,
    mut top: i32,
    out: LvalueRef<std_unique_ptr_intarrarr__std_default_delete_intarrarr__>,
    next: LvalueRef<i32>,
) {
    let arr = arr.as_pointer();
    let out = out.as_pointer();
    let next = next.as_pointer();
    ({
        std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
            LvalueRef::bind((out).clone()),
            ((next.read()) as usize),
        )
    })
    .as_pointer()
    .write(0);
    {
        let mut i: i32 = 0;
        'loop_: while (i < top) {
            'for_body: {
                let __rhs = ((({
                    std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                        LvalueRef::bind((out).clone()),
                        ((next.read()) as usize),
                    )
                })
                .as_pointer()
                .read())
                    * 10);
                ({
                    std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                        LvalueRef::bind((out).clone()),
                        ((next.read()) as usize),
                    )
                })
                .as_pointer()
                .write(__rhs);
                let __rhs = ({
                    (({
                        std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                            LvalueRef::bind((out).clone()),
                            ((next.read()) as usize),
                        )
                    })
                    .as_pointer()
                    .read())
                } + {
                    (({
                        std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                            LvalueRef::bind((arr).clone()),
                            (i as usize),
                        )
                    })
                    .as_pointer()
                    .read())
                });
                ({
                    std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                        LvalueRef::bind((out).clone()),
                        ((next.read()) as usize),
                    )
                })
                .as_pointer()
                .write(__rhs);
            }
            i.prefix_inc();
        }
    }
    next.with_mut(|__v| {
        __v.prefix_inc();
    });
}
pub fn CollectCodes_9(
    mut root: Ptr<MinHeapNode>,
    arr: LvalueRef<std_unique_ptr_intarrarr__std_default_delete_intarrarr__>,
    mut top: i32,
    out: LvalueRef<std_unique_ptr_intarrarr__std_default_delete_intarrarr__>,
    next: LvalueRef<i32>,
) {
    let arr = arr.as_pointer();
    let out = out.as_pointer();
    let next = next.as_pointer();
    if !((root.with(|__s| __s.left.clone())).is_null()) {
        ({
            std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                LvalueRef::bind((arr).clone()),
                (top as usize),
            )
        })
        .as_pointer()
        .write(0);
        ({
            CollectCodes_9(
                root.with(|__s| __s.left.clone()),
                LvalueRef::bind((arr).clone()),
                (top + 1),
                LvalueRef::bind((out).clone()),
                LvalueRef::bind((next).clone()),
            )
        });
    }
    if !((root.with(|__s| __s.right.clone())).is_null()) {
        ({
            std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                LvalueRef::bind((arr).clone()),
                (top as usize),
            )
        })
        .as_pointer()
        .write(1);
        ({
            CollectCodes_9(
                root.with(|__s| __s.right.clone()),
                LvalueRef::bind((arr).clone()),
                (top + 1),
                LvalueRef::bind((out).clone()),
                LvalueRef::bind((next).clone()),
            )
        });
    }
    if ({ MinHeapNode::IsLeaf(LvalueRef::bind((root).clone())) }) {
        ({
            CollectCode_8(
                LvalueRef::bind((arr).clone()),
                top,
                LvalueRef::bind((out).clone()),
                LvalueRef::bind((next).clone()),
            )
        });
    }
}
pub fn HuffmanCodes_10(
    __return: Ptr<std_unique_ptr_intarrarr__std_default_delete_intarrarr__>,
    data: LvalueRef<std_unique_ptr_chararrarr__std_default_delete_chararrarr__>,
    freq: LvalueRef<std_unique_ptr_intarrarr__std_default_delete_intarrarr__>,
    mut size: i32,
) {
    let data = data.as_pointer();
    let freq = freq.as_pointer();
    object!(
        minHeap,
        (std_unique_ptr_MinHeap__std_default_delete_MinHeap__),
        |minHeap| ({
            Huffman_7(
                minHeap.clone(),
                LvalueRef::bind((data).clone()),
                LvalueRef::bind((freq).clone()),
                size,
            )
        })
    );
    let mut root: Ptr<MinHeapNode> = ({
        MinHeap::ExtractMin(LvalueRef::bind(
            (({
                std_unique_ptr_MinHeap__std_default_delete_MinHeap__::operator_deref(
                    LvalueRef::bind(minHeap.as_pointer()),
                )
            })
            .as_pointer()),
        ))
    });
    object!(
        arr,
        (std_unique_ptr_intarrarr__std_default_delete_intarrarr__),
        |arr| ({ make_unique_3(arr.clone(), 100_usize,) })
    );
    object!(
        out,
        (std_unique_ptr_intarrarr__std_default_delete_intarrarr__),
        |out| ({ make_unique_3(out.clone(), 100_usize,) })
    );
    let mut top: i32 = 0;
    let next: Value<i32> = Rc::new(RefCell::new(0));
    ({
        CollectCodes_9(
            (root).clone(),
            LvalueRef::bind(arr.as_pointer()),
            top,
            LvalueRef::bind(out.as_pointer()),
            LvalueRef::bind(next.as_pointer()),
        )
    });
    std_unique_ptr_intarrarr__std_default_delete_intarrarr__::constructor_6(
        __return.clone(),
        RvalueRef::bind(out.as_pointer()),
    );
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut size: i32 = 6;
    let mut arr1: [i8; 6] = [
        ('a' as i8),
        ('b' as i8),
        ('c' as i8),
        ('d' as i8),
        ('e' as i8),
        ('f' as i8),
    ];
    let mut arr2: [i32; 6] = [5, 9, 12, 13, 16, 45];
    object!(
        data,
        (std_unique_ptr_chararrarr__std_default_delete_chararrarr__),
        |data| ({ make_unique_4(data.clone(), (size as usize),) })
    );
    object!(
        freq,
        (std_unique_ptr_intarrarr__std_default_delete_intarrarr__),
        |freq| ({ make_unique_3(freq.clone(), (size as usize),) })
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i < size) {
            'for_body: {
                ({
                    std_unique_ptr_chararrarr__std_default_delete_chararrarr__::operator_index(
                        LvalueRef::bind(data.as_pointer()),
                        (i as usize),
                    )
                })
                .as_pointer()
                .write(arr1[(i) as usize]);
                ({
                    std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                        LvalueRef::bind(freq.as_pointer()),
                        (i as usize),
                    )
                })
                .as_pointer()
                .write(arr2[(i) as usize]);
            }
            i.prefix_inc();
        }
    }
    object!(
        out,
        (std_unique_ptr_intarrarr__std_default_delete_intarrarr__),
        |out| ({
            HuffmanCodes_10(
                out.clone(),
                LvalueRef::bind(data.as_pointer()),
                LvalueRef::bind(freq.as_pointer()),
                size,
            )
        })
    );
    assert!(
        (((({
            std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                LvalueRef::bind(out.as_pointer()),
                0_usize,
            )
        })
        .as_pointer()
        .read())
            == 0)
            && ((({
                std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                    LvalueRef::bind(out.as_pointer()),
                    1_usize,
                )
            })
            .as_pointer()
            .read())
                == 100)
            && ((({
                std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                    LvalueRef::bind(out.as_pointer()),
                    2_usize,
                )
            })
            .as_pointer()
            .read())
                == 101)
            && ((({
                std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                    LvalueRef::bind(out.as_pointer()),
                    3_usize,
                )
            })
            .as_pointer()
            .read())
                == 1100)
            && ((({
                std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                    LvalueRef::bind(out.as_pointer()),
                    4_usize,
                )
            })
            .as_pointer()
            .read())
                == 1101)
            && ((({
                std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                    LvalueRef::bind(out.as_pointer()),
                    5_usize,
                )
            })
            .as_pointer()
            .read())
                == 111))
    );
    return 0;
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl MoveAssignable for std_unique_ptr_MinHeap__std_default_delete_MinHeap__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_MinHeap__std_default_delete_MinHeap__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_chararrarr__std_default_delete_chararrarr__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_chararrarr__std_default_delete_chararrarr__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_intarrarr__std_default_delete_intarrarr__::move_assign is never defined"
        )
    }
}
pub fn __cpp2rust_init_globals() {}
