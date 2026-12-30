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
pub struct std_default_delete_Temporary_ {}
impl std_default_delete_Temporary_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<Temporary>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((12usize > 0_usize), "sizeof(T) > 0");;
        p.delete();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_Nested_ {}
impl std_default_delete_Nested_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<Nested>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((12usize > 0_usize), "sizeof(T) > 0");;
        p.delete();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary___ {}
impl std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary___ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        mut p: Ptr<std_unique_ptr_Temporary__std_default_delete_Temporary__>,
    ) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((8usize > 0_usize), "sizeof(T) > 0");;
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
pub struct std_default_delete_Noncopy_ {}
impl std_default_delete_Noncopy_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<Noncopy>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((4usize > 0_usize), "sizeof(T) > 0");;
        p.delete();
    }
}
impl std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<Temporary>,
        _a1: LvalueRef<std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_>,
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
pub struct std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Temporary>,
}
impl std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<Temporary>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Temporary>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_Temporary_> =
            Rc::new(RefCell::new(<std_default_delete_Temporary_>::default()));
        std_default_delete_Temporary_::operator_call(
            LvalueRef::bind(deleter.as_pointer()),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_Nested_ptr__std_default_delete_Nested___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Nested>,
}
impl std___unique_ptr_data_Nested_ptr__std_default_delete_Nested___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<Nested>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Nested>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_Nested_> =
            Rc::new(RefCell::new(<std_default_delete_Nested_>::default()));
        std_default_delete_Nested_::operator_call(
            LvalueRef::bind(deleter.as_pointer()),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_std_unique_ptr_Temporary__std_default_delete_Temporary___ptr__std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary_____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<std_unique_ptr_Temporary__std_default_delete_Temporary__>,
}
impl std___unique_ptr_data_std_unique_ptr_Temporary__std_default_delete_Temporary___ptr__std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary_____true_ { pub fn constructor_2 ( this: Ptr<Self> , mut p: Ptr< std_unique_ptr_Temporary__std_default_delete_Temporary__ > , ) { field!(this, pointer_).write((p ).clone() ); } pub fn __destroy ( this: LvalueRef<Self> , mut p : Ptr< std_unique_ptr_Temporary__std_default_delete_Temporary__ > , ) { let this = this.as_pointer(); let deleter : Value<std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary___ > = Rc::new(RefCell::new(<std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary___ >::default() )) ;
;
;
std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary___ :: operator_call ( LvalueRef::bind(deleter .as_pointer() ) , (p ).clone() , ) ;
} }
impl std___unique_ptr_data_Noncopy_ptr__std_default_delete_Noncopy___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<Noncopy>,
        _a1: LvalueRef<std___unique_ptr_data_Noncopy_ptr__std_default_delete_Noncopy___true_>,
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
pub struct std___unique_ptr_data_Noncopy_ptr__std_default_delete_Noncopy___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Noncopy>,
}
impl std___unique_ptr_data_Noncopy_ptr__std_default_delete_Noncopy___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<Noncopy>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Noncopy>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_Noncopy_> =
            Rc::new(RefCell::new(<std_default_delete_Noncopy_>::default()));
        std_default_delete_Noncopy_::operator_call(
            LvalueRef::bind(deleter.as_pointer()),
            (p).clone(),
        );
    }
}
impl std_unique_ptr_Temporary__std_default_delete_Temporary__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Temporary>) {
        std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_Temporary__std_default_delete_Temporary__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_,
}
impl std_unique_ptr_Temporary__std_default_delete_Temporary__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_Temporary__std_default_delete_Temporary__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_::constructor_4_1(
            field_ptr!(this, data_),
            ({
                std_unique_ptr_Temporary__std_default_delete_Temporary__::release(LvalueRef::bind(
                    (other).clone(),
                ))
            }),
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Temporary> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.data_.pointer_.clone()));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Temporary> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.pointer_.clone());
    }
    pub fn get(this: LvalueRef<Const<Self>>) -> Ptr<Temporary> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.pointer_.clone());
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<Temporary> {
        let this = this.as_pointer();
        let mut p: Ptr<Temporary> = this.with(|__s| __s.data_.pointer_.clone());
        field!(field!(this, data_), pointer_).write(Ptr::<Temporary>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_Temporary__std_default_delete_Temporary__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_Temporary_ptr__std_default_delete_Temporary___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Temporary>::null());
    }
}
impl std_unique_ptr_Nested__std_default_delete_Nested__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Nested>) {
        std___unique_ptr_data_Nested_ptr__std_default_delete_Nested___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_Nested__std_default_delete_Nested__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_Nested_ptr__std_default_delete_Nested___true_,
}
impl std_unique_ptr_Nested__std_default_delete_Nested__ {
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Nested> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.pointer_.clone());
    }
}
impl Destructible for std_unique_ptr_Nested__std_default_delete_Nested__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_Nested_ptr__std_default_delete_Nested___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Nested>::null());
    }
}
impl std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____ { pub fn constructor_3_1 ( this: Ptr<Self> , mut p: Ptr< std_unique_ptr_Temporary__std_default_delete_Temporary__ > , ) { std___unique_ptr_data_std_unique_ptr_Temporary__std_default_delete_Temporary___ptr__std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary_____true_::constructor_2(field_ptr!(this, data_), (p ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____ { #[offset(0)] #[byte_size(8)] data_ : std___unique_ptr_data_std_unique_ptr_Temporary__std_default_delete_Temporary___ptr__std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary_____true_ , }
impl std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____ { pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<std_unique_ptr_Temporary__std_default_delete_Temporary__ > { let this = this.const_cast(); return LvalueRef ::bind ( this .with(|__s| __s . data_ . pointer_ .clone()) ) ;
} }
impl Destructible for std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . data_ . pointer_ .clone()) ).is_null() ) { ( { std___unique_ptr_data_std_unique_ptr_Temporary__std_default_delete_Temporary___ptr__std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary_____true_ :: __destroy ( LvalueRef::bind(field_ptr!(this , data_) ) , this .with(|__s| __s . data_ . pointer_ .clone()) , ) } ) ;
} field!(field!(this , data_), pointer_) .write( Ptr::<std_unique_ptr_Temporary__std_default_delete_Temporary__>::null() ) ;
} }
impl std_unique_ptr_Noncopy__std_default_delete_Noncopy__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Noncopy>) {
        std___unique_ptr_data_Noncopy_ptr__std_default_delete_Noncopy___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_Noncopy__std_default_delete_Noncopy__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_Noncopy_ptr__std_default_delete_Noncopy___true_,
}
impl std_unique_ptr_Noncopy__std_default_delete_Noncopy__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_Noncopy_ptr__std_default_delete_Noncopy___true_::constructor_4_1(
            field_ptr!(this, data_),
            ({
                std_unique_ptr_Noncopy__std_default_delete_Noncopy__::release(LvalueRef::bind(
                    (other).clone(),
                ))
            }),
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Noncopy> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.pointer_.clone());
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<Noncopy> {
        let this = this.as_pointer();
        let mut p: Ptr<Noncopy> = this.with(|__s| __s.data_.pointer_.clone());
        field!(field!(this, data_), pointer_).write(Ptr::<Noncopy>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_Noncopy__std_default_delete_Noncopy__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_Noncopy_ptr__std_default_delete_Noncopy___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Noncopy>::null());
    }
}
pub fn make_unique_0(__return: Ptr<std_unique_ptr_Temporary__std_default_delete_Temporary__>) {
    std_unique_ptr_Temporary__std_default_delete_Temporary__::constructor_3_1(__return.clone(), {
        let __p = Ptr::alloc(<Temporary>::zero_init());
        Temporary::constructor_1(__p.clone());
        __p
    });
    return;
}
pub fn make_unique_1(__return: Ptr<std_unique_ptr_Nested__std_default_delete_Nested__>) {
    std_unique_ptr_Nested__std_default_delete_Nested__::constructor_3_1(__return.clone(), {
        let __p = Ptr::alloc(<Nested>::zero_init());
        Nested::constructor_1(__p.clone());
        __p
    });
    return;
}
pub fn make_unique_2(
    __return: Ptr< std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____ >,
    args: RvalueRef<std_unique_ptr_Temporary__std_default_delete_Temporary__>,
) {
    let args = args.as_pointer();
    std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____::constructor_3_1(__return.clone(), { let __p = Ptr::alloc(<std_unique_ptr_Temporary__std_default_delete_Temporary__ >::zero_init()); std_unique_ptr_Temporary__std_default_delete_Temporary__::constructor_6(__p.clone(), RvalueRef::bind((args ).clone() )) ;
__p } ) ;
    return;
}
pub fn make_unique_3(__return: Ptr<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>) {
    std_unique_ptr_Noncopy__std_default_delete_Noncopy__::constructor_3_1(
        __return.clone(),
        Ptr::alloc(<Noncopy>::default()),
    );
    return;
}
thread_local!(
    pub static made_4: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static visits_5: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Item {
    #[offset(0)]
    pub value: i32,
}
impl Item {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, counter: LvalueRef<i32>, mut amount: i32) {
        let counter = counter.as_pointer();
        field!(this, value).write({
            {
                counter.with_mut(|__v| *__v = *__v + amount)
            };
            (counter.read())
        });
        (*made_4.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl Default for Item {
    fn default() -> Self {
        { Item { value: 0 } }
    }
}
pub fn receiver_6(
    m: LvalueRef<Map<i32, (Value<i32>, Value<Item>)>>,
) -> LvalueRef<Map<i32, (Value<i32>, Value<Item>)>> {
    let m = m.as_pointer();
    (*visits_5.with(Value::clone).borrow_mut()).prefix_inc();
    return LvalueRef::bind((m).clone());
}
pub fn place_7(n: LvalueRef<i32>) -> LvalueRef<i32> {
    let n = n.as_pointer();
    (*visits_5.with(Value::clone).borrow_mut()).prefix_inc();
    return LvalueRef::bind((n).clone());
}
thread_local!(
    pub static temporary_calls_8: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(12)]
pub struct Temporary {
    #[offset(0)]
    pub n: i32,
    #[offset(4)]
    #[byte_size(8)]
    #[array_len(2)]
    pub data: Box<[i32]>,
}
impl Temporary {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, n).write(5);
        field!(this, data).write(Box::<[_]>::from([6, 7]));
        (*temporary_calls_8.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(12)]
pub struct Nested {
    #[offset(0)]
    #[byte_size(12)]
    pub inner: Temporary,
}
impl Nested {
    pub fn constructor_1(this: Ptr<Self>) {
        Temporary::constructor_1(field_ptr!(this, inner));
    }
}
pub fn make_temporary_9() -> Temporary {
    return {
        let __v: Value<Temporary> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Temporary::constructor_1(__v.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn make_nested_10() -> Nested {
    return {
        let __v: Value<Nested> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Nested::constructor_1(__v.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(8)]
pub struct Owner {
    #[offset(0)]
    #[byte_size(8)]
    pub ptr: std_unique_ptr_Temporary__std_default_delete_Temporary__,
}
impl Owner {
    pub fn constructor_1(this: Ptr<Self>) {
        ({ make_unique_0(field_ptr!(this, ptr)) });
    }
    pub fn value(this: LvalueRef<Self>) -> LvalueRef<Const<i32>> {
        let this = this.as_pointer();
        return LvalueRef::bind(field_ptr!(
            ({
                std_unique_ptr_Temporary__std_default_delete_Temporary__::operator_arrow(
                    LvalueRef::bind(field_ptr!(this, ptr)),
                )
            }),
            n
        ));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<Owner>) {
        let _a0 = _a0.as_pointer();
        std_unique_ptr_Temporary__std_default_delete_Temporary__::constructor_6(
            field_ptr!(this, ptr),
            RvalueRef::bind(field_ptr!(_a0, ptr)),
        );
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct Noncopy {
    #[offset(0)]
    pub n: i32,
}
impl Noncopy {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Noncopy {
    fn default() -> Self {
        { Noncopy { n: 5 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Held {
    #[offset(0)]
    #[byte_size(8)]
    pub ptr: Ptr<i32>,
}
impl Held {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, n: LvalueRef<Const<i32>>) {
        let n = n.const_cast();
        field!(this, ptr).write((n).clone());
    }
    pub fn constructor_3(this: Ptr<Self>, n: Ptr<i32>, mut _a1: i32) {
        field!(this, ptr).write((n).clone());
    }
}
impl Default for Held {
    fn default() -> Self {
        {
            Held {
                ptr: Ptr::<i32>::null(),
            }
        }
    }
}
thread_local!(
    pub static global_values_11: Value<Map<i32, (Value<i32>, Value<i32>)>> = {
        let __static: Value<Map<i32, (Value<i32>, Value<i32>)>> = Rc::new(RefCell::new(Map::new()));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                global_values_11.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
thread_local!(
    pub static global_key_12: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static conditional_key_13: Value<i32> = Rc::new(RefCell::new(1));
);
thread_local!(
    pub static owned_key_14: Value<i32> = Rc::new(RefCell::new(2));
);
thread_local!(
    pub static global_a_15: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static global_b_16: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static global_choose_17: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static global_temporary_18: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        let __args = { ({ make_temporary_9() }).n };
        let (__it, __inserted) = Map::try_emplace(
            (global_values_11.with(|v| v.as_pointer()))
                .bind_lvalue()
                .as_pointer(),
            (global_key_12.with(|rc| *rc.borrow())),
            || map_emplace_constructed::<i32, CxxAllocator<(Value<i32>, Value<i32>)>, _, _>(__args),
        );
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
    }));
);
thread_local!(
    pub static global_conditional_19: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        let __args = {
            if global_choose_17.with(|rc| *rc.borrow()) {
                (*(*global_a_15.with(Value::clone).borrow_mut()).prefix_inc())
            } else {
                (*(*global_b_16.with(Value::clone).borrow_mut()).prefix_inc())
            }
        };
        let (__it, __inserted) = Map::try_emplace(
            (global_values_11.with(|v| v.as_pointer()))
                .bind_lvalue()
                .as_pointer(),
            (conditional_key_13.with(|rc| *rc.borrow())),
            || map_emplace_constructed::<i32, CxxAllocator<(Value<i32>, Value<i32>)>, _, _>(__args),
        );
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
    }));
);
thread_local!(
    pub static global_owned_20: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        temporary!(__tmp_0: Value<std_unique_ptr_Temporary__std_default_delete_Temporary__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __args = ({
                std_unique_ptr_Temporary__std_default_delete_Temporary__::operator_arrow(
                    LvalueRef::bind(temporary!(
                        __tmp_0,
                        ({ make_unique_0(__tmp_0.as_pointer(),) })
                    )),
                )
            })
            .with(|__s| __s.n);
            let (__it, __inserted) = Map::try_emplace(
                (global_values_11.with(|v| v.as_pointer()))
                    .bind_lvalue()
                    .as_pointer(),
                (owned_key_14.with(|rc| *rc.borrow())),
                || {
                    map_emplace_constructed::<i32, CxxAllocator<(Value<i32>, Value<i32>)>, _, _>(
                        __args,
                    )
                },
            );
            (
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            )
        }
    }));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    assert!(
        ({
            (*(*global_temporary_18.with(Value::clone).borrow())
                .1
                .borrow())
                && ((*(*Indirection::indirection(
                    ({
                        (*global_temporary_18.with(Value::clone).borrow())
                            .0
                            .as_pointer()
                    })
                    .bind_lvalue_const(),
                )
                .as_pointer()
                .upgrade()
                .deref())
                .1
                .borrow())
                    == 5)
        })
    );
    assert!(
        ({
            (*(*global_owned_20.with(Value::clone).borrow()).1.borrow())
                && ((*(*Indirection::indirection(
                    ({
                        (*global_owned_20.with(Value::clone).borrow())
                            .0
                            .as_pointer()
                    })
                    .bind_lvalue_const(),
                )
                .as_pointer()
                .upgrade()
                .deref())
                .1
                .borrow())
                    == 5)
        })
    );
    assert!(
        ({
            (((*(*global_conditional_19.with(Value::clone).borrow())
                .1
                .borrow())
                && ((*(*Indirection::indirection(
                    ({
                        (*global_conditional_19.with(Value::clone).borrow())
                            .0
                            .as_pointer()
                    })
                    .bind_lvalue_const(),
                )
                .as_pointer()
                .upgrade()
                .deref())
                .1
                .borrow())
                    == 1))
                && (global_a_15.with(|rc| *rc.borrow()) == 0))
                && (global_b_16.with(|rc| *rc.borrow()) == 1)
        })
    );
    let m: Value<Map<i32, (Value<i32>, Value<Item>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_m = DestroyGuard::new(&m);
    let mut key: i32 = 0;
    let counter: Value<i32> = Rc::new(RefCell::new(0));
    {
        temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __args = (
                <LvalueRef<i32>>::bind(counter.as_pointer()),
                <RvalueRef<i32>>::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(3)))),
            );
            let (__it, __inserted) =
                Map::try_emplace((m.as_pointer()).bind_lvalue().as_pointer(), (key), || {
                    map_emplace_constructed::<Item, CxxAllocator<(Value<i32>, Value<Item>)>, _, _>(
                        __args,
                    )
                });
            (
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            )
        }
    };
    made_4.with(|rc| *rc.borrow_mut() = 0);
    let hit: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<Item>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        temporary!(__tmp_3: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __args = (
                <LvalueRef<i32>>::bind({
                    let __tmp_2 = ({ place_7(LvalueRef::bind(counter.as_pointer())) }).as_pointer();
                    __tmp_2.with_mut(|__v| {
                        __v.prefix_inc();
                    });
                    __tmp_2
                }),
                <RvalueRef<i32>>::bind(temporary!(__tmp_3 = Rc::new(RefCell::new(2)))),
            );
            let (__it, __inserted) = Map::try_emplace(
                (({ receiver_6(LvalueRef::bind(m.as_pointer())) }).as_pointer())
                    .bind_lvalue()
                    .as_pointer(),
                (key),
                || {
                    map_emplace_constructed::<Item, CxxAllocator<(Value<i32>, Value<Item>)>, _, _>(
                        __args,
                    )
                },
            );
            (
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            )
        }
    }));
    assert!(
        ({
            ((((*counter.borrow()) == 4) && (made_4.with(|rc| *rc.borrow()) == 0))
                && (visits_5.with(|rc| *rc.borrow()) == 2))
                && (!(*(*hit.borrow()).1.borrow()))
        })
    );
    key.prefix_inc();
    let inserted: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<Item>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        temporary!(__tmp_5: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __args = (
                <LvalueRef<i32>>::bind({
                    let __tmp_4 = counter.as_pointer();
                    __tmp_4.with_mut(|__v| {
                        __v.prefix_inc();
                    });
                    __tmp_4
                }),
                <RvalueRef<i32>>::bind(temporary!(__tmp_5 = Rc::new(RefCell::new(2)))),
            );
            let (__it, __inserted) =
                Map::try_emplace((m.as_pointer()).bind_lvalue().as_pointer(), (key), || {
                    map_emplace_constructed::<Item, CxxAllocator<(Value<i32>, Value<Item>)>, _, _>(
                        __args,
                    )
                });
            (
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            )
        }
    }));
    assert!(
        ({
            (((*counter.borrow()) == 7) && (made_4.with(|rc| *rc.borrow()) == 1))
                && (*(*inserted.borrow()).1.borrow())
        })
    );
    let assigned: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<Item>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        temporary!(__tmp_8: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __args = (
                <LvalueRef<i32>>::bind(match ({ 9 }, counter.as_pointer()) {
                    (__tmp_7, __tmp_6) => {
                        __tmp_6.write(__tmp_7);
                        __tmp_6
                    }
                }),
                <RvalueRef<i32>>::bind(temporary!(__tmp_8 = Rc::new(RefCell::new(2)))),
            );
            let (__it, __inserted) =
                Map::try_emplace((m.as_pointer()).bind_lvalue().as_pointer(), (key), || {
                    map_emplace_constructed::<Item, CxxAllocator<(Value<i32>, Value<Item>)>, _, _>(
                        __args,
                    )
                });
            (
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            )
        }
    }));
    assert!(
        ({
            (((*counter.borrow()) == 9) && (made_4.with(|rc| *rc.borrow()) == 1))
                && (!(*(*assigned.borrow()).1.borrow()))
        })
    );
    key.prefix_inc();
    let compound: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<Item>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        temporary!(__tmp_11: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __args = (
                <LvalueRef<i32>>::bind(match ({ 4 }, counter.as_pointer()) {
                    (__tmp_10, __tmp_9) => {
                        __tmp_9.with_mut(|__v| *__v = (*__v) + __tmp_10);
                        __tmp_9
                    }
                }),
                <RvalueRef<i32>>::bind(temporary!(__tmp_11 = Rc::new(RefCell::new(2)))),
            );
            let (__it, __inserted) =
                Map::try_emplace((m.as_pointer()).bind_lvalue().as_pointer(), (key), || {
                    map_emplace_constructed::<Item, CxxAllocator<(Value<i32>, Value<Item>)>, _, _>(
                        __args,
                    )
                });
            (
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            )
        }
    }));
    assert!(
        ({
            (((*counter.borrow()) == 15) && (made_4.with(|rc| *rc.borrow()) == 2))
                && (*(*compound.borrow()).1.borrow())
        })
    );
    assert!(
        ({
            (Indirection::indirection(
                ({ (*inserted.borrow()).0.as_pointer() }).bind_lvalue_const(),
            )
            .as_pointer()
            .with(|__s| (*(__s).1.borrow()).value)
                == 7)
                && (Indirection::indirection(
                    ({ (*compound.borrow()).0.as_pointer() }).bind_lvalue_const(),
                )
                .as_pointer()
                .with(|__s| (*(__s).1.borrow()).value)
                    == 15)
        })
    );
    let array: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([0, 0])));
    let mut index: i32 = 0;
    key.prefix_inc();
    {
        temporary!(__tmp_13: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __args = (
                <LvalueRef<i32>>::bind({
                    let __tmp_12 = array.decay().offset(index.postfix_inc());
                    __tmp_12.with_mut(|__v| {
                        __v.prefix_inc();
                    });
                    __tmp_12
                }),
                <RvalueRef<i32>>::bind(temporary!(__tmp_13 = Rc::new(RefCell::new(3)))),
            );
            let (__it, __inserted) =
                Map::try_emplace((m.as_pointer()).bind_lvalue().as_pointer(), (key), || {
                    map_emplace_constructed::<Item, CxxAllocator<(Value<i32>, Value<Item>)>, _, _>(
                        __args,
                    )
                });
            (
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            )
        }
    };
    assert!(
        ({
            ((index == 1) && ((*array.borrow())[(0) as usize] == 4))
                && (made_4.with(|rc| *rc.borrow()) == 3)
        })
    );
    key.prefix_inc();
    {
        temporary!(__tmp_16: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __args = (
                <LvalueRef<i32>>::bind(match ({ 5 }, array.decay().offset(index.postfix_inc())) {
                    (__tmp_15, __tmp_14) => {
                        __tmp_14.write(__tmp_15);
                        __tmp_14
                    }
                }),
                <RvalueRef<i32>>::bind(temporary!(__tmp_16 = Rc::new(RefCell::new(3)))),
            );
            let (__it, __inserted) =
                Map::try_emplace((m.as_pointer()).bind_lvalue().as_pointer(), (key), || {
                    map_emplace_constructed::<Item, CxxAllocator<(Value<i32>, Value<Item>)>, _, _>(
                        __args,
                    )
                });
            (
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            )
        }
    };
    assert!(
        ({
            ((index == 2) && ((*array.borrow())[(1) as usize] == 8))
                && (made_4.with(|rc| *rc.borrow()) == 4)
        })
    );
    {
        temporary!(__tmp_19: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __args = (
                <LvalueRef<i32>>::bind({
                    match ({ ((*counter.borrow()) + 1) }, counter.as_pointer()) {
                        (__tmp_18, __tmp_17) => {
                            __tmp_17.write(__tmp_18);
                            __tmp_17
                        }
                    }
                }),
                <RvalueRef<i32>>::bind(temporary!(__tmp_19 = Rc::new(RefCell::new(3)))),
            );
            let (__it, __inserted) =
                Map::try_emplace((m.as_pointer()).bind_lvalue().as_pointer(), (key), || {
                    map_emplace_constructed::<Item, CxxAllocator<(Value<i32>, Value<Item>)>, _, _>(
                        __args,
                    )
                });
            (
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            )
        }
    };
    assert!(({ ((*counter.borrow()) == 16) && (made_4.with(|rc| *rc.borrow()) == 4) }));
    let a: Value<i32> = Rc::new(RefCell::new(0));
    let b: Value<i32> = Rc::new(RefCell::new(0));
    let mut choose: bool = false;
    {
        temporary!(__tmp_22: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __args = (
                <LvalueRef<i32>>::bind(if choose {
                    ({
                        let __tmp_20 = a.as_pointer();
                        __tmp_20.with_mut(|__v| {
                            __v.prefix_inc();
                        });
                        __tmp_20
                    })
                } else {
                    ({
                        let __tmp_21 = b.as_pointer();
                        __tmp_21.with_mut(|__v| {
                            __v.prefix_inc();
                        });
                        __tmp_21
                    })
                }),
                <RvalueRef<i32>>::bind(temporary!(__tmp_22 = Rc::new(RefCell::new(3)))),
            );
            let (__it, __inserted) =
                Map::try_emplace((m.as_pointer()).bind_lvalue().as_pointer(), (key), || {
                    map_emplace_constructed::<Item, CxxAllocator<(Value<i32>, Value<Item>)>, _, _>(
                        __args,
                    )
                });
            (
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            )
        }
    };
    assert!(
        ({
            (((*a.borrow()) == 0) && ((*b.borrow()) == 1)) && (made_4.with(|rc| *rc.borrow()) == 4)
        })
    );
    choose = true;
    {
        temporary!(__tmp_25: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __args = (
                <LvalueRef<i32>>::bind(if choose {
                    ({
                        let __tmp_23 = a.as_pointer();
                        __tmp_23.with_mut(|__v| {
                            __v.prefix_inc();
                        });
                        __tmp_23
                    })
                } else {
                    ({
                        let __tmp_24 = b.as_pointer();
                        __tmp_24.with_mut(|__v| {
                            __v.prefix_inc();
                        });
                        __tmp_24
                    })
                }),
                <RvalueRef<i32>>::bind(temporary!(__tmp_25 = Rc::new(RefCell::new(3)))),
            );
            let (__it, __inserted) =
                Map::try_emplace((m.as_pointer()).bind_lvalue().as_pointer(), (key), || {
                    map_emplace_constructed::<Item, CxxAllocator<(Value<i32>, Value<Item>)>, _, _>(
                        __args,
                    )
                });
            (
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            )
        }
    };
    assert!(
        ({
            (((*a.borrow()) == 1) && ((*b.borrow()) == 1)) && (made_4.with(|rc| *rc.borrow()) == 4)
        })
    );
    {
        temporary!(__tmp_26: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __args = (
                <LvalueRef<i32>>::bind({
                    {
                        (*counter.borrow_mut()).postfix_inc();
                        counter.as_pointer()
                    }
                }),
                <RvalueRef<i32>>::bind(temporary!(__tmp_26 = Rc::new(RefCell::new(3)))),
            );
            let (__it, __inserted) =
                Map::try_emplace((m.as_pointer()).bind_lvalue().as_pointer(), (key), || {
                    map_emplace_constructed::<Item, CxxAllocator<(Value<i32>, Value<Item>)>, _, _>(
                        __args,
                    )
                });
            (
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            )
        }
    };
    assert!(({ ((*counter.borrow()) == 17) && (made_4.with(|rc| *rc.borrow()) == 4) }));
    let unsigned_map: Value<Map<i32, (Value<i32>, Value<u32>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_unsigned_map = DestroyGuard::new(&unsigned_map);
    let mut n: u32 = !0_u32;
    let wrapped: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<u32>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        let __args = {
            n = { (n).wrapping_add(1_u32) };
            n
        };
        let (__it, __inserted) = Map::try_emplace(
            (unsigned_map.as_pointer()).bind_lvalue().as_pointer(),
            (key),
            || map_emplace_constructed::<u32, CxxAllocator<(Value<i32>, Value<u32>)>, _, _>(__args),
        );
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
    }));
    assert!(
        ({
            (n == 0_u32)
                && ((*(*Indirection::indirection(
                    ({ (*wrapped.borrow()).0.as_pointer() }).bind_lvalue_const(),
                )
                .as_pointer()
                .upgrade()
                .deref())
                .1
                .borrow())
                    == 0_u32)
        })
    );
    let mut bytes: [u8; 2] = [255_u8, 0_u8];
    index = 0;
    key.prefix_inc();
    let narrowed: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<u32>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        let __args = ({
            match ({ 2 }, &mut (bytes[(index.postfix_inc()) as usize])) {
                (__tmp_27, __tmp_28) => {
                    (*__tmp_28) = (((*__tmp_28) as i32) + __tmp_27) as u8;
                    (*__tmp_28)
                }
            }
        } as u32);
        let (__it, __inserted) = Map::try_emplace(
            (unsigned_map.as_pointer()).bind_lvalue().as_pointer(),
            (key),
            || map_emplace_constructed::<u32, CxxAllocator<(Value<i32>, Value<u32>)>, _, _>(__args),
        );
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
    }));
    assert!(
        ({
            ((index == 1) && ((bytes[(0) as usize] as i32) == 1))
                && ((*(*Indirection::indirection(
                    ({ (*narrowed.borrow()).0.as_pointer() }).bind_lvalue_const(),
                )
                .as_pointer()
                .upgrade()
                .deref())
                .1
                .borrow())
                    == 1_u32)
        })
    );
    let changed: Value<Map<i32, (Value<i32>, Value<i32>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_changed = DestroyGuard::new(&changed);
    ({ (*changed.borrow_mut()).subscript((key), || 0_i32) }).write(10);
    let mut effects: i32 = 0;
    let erased: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        let __args = {
            Map::erase_key((changed.as_pointer()), (key));
            (*effects.prefix_inc())
        };
        let (__it, __inserted) = Map::try_emplace(
            (changed.as_pointer()).bind_lvalue().as_pointer(),
            (key),
            || map_emplace_constructed::<i32, CxxAllocator<(Value<i32>, Value<i32>)>, _, _>(__args),
        );
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
    }));
    assert!(
        ({
            ((effects == 1) && (*(*erased.borrow()).1.borrow()))
                && ((*(*Indirection::indirection(
                    ({ (*erased.borrow()).0.as_pointer() }).bind_lvalue_const(),
                )
                .as_pointer()
                .upgrade()
                .deref())
                .1
                .borrow())
                    == 1)
        })
    );
    let updated: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        let __args = {
            ({ (*changed.borrow_mut()).subscript((key), || 0_i32) }).with_mut(|__v| {
                __v.prefix_inc();
            });
            (*effects.prefix_inc())
        };
        let (__it, __inserted) = Map::try_emplace(
            (changed.as_pointer()).bind_lvalue().as_pointer(),
            (key),
            || map_emplace_constructed::<i32, CxxAllocator<(Value<i32>, Value<i32>)>, _, _>(__args),
        );
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
    }));
    assert!(
        ({
            ((effects == 2) && (!(*(*updated.borrow()).1.borrow())))
                && ((*(*Indirection::indirection(
                    ({ (*updated.borrow()).0.as_pointer() }).bind_lvalue_const(),
                )
                .as_pointer()
                .upgrade()
                .deref())
                .1
                .borrow())
                    == 2)
        })
    );
    let pointers: Value<Map<i32, (Value<i32>, Value<Ptr<i32>>)>> =
        Rc::new(RefCell::new(Map::new()));
    let _dtor_pointers = DestroyGuard::new(&pointers);
    let mut p: Ptr<i32> = array.decay();
    let pointer: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<Ptr<i32>>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        let __args = {
            p += 1;
            (p).clone()
        };
        let (__it, __inserted) = Map::try_emplace(
            (pointers.as_pointer()).bind_lvalue().as_pointer(),
            (key),
            || {
                map_emplace_constructed::<Ptr<i32>, CxxAllocator<(Value<i32>, Value<Ptr<i32>>)>, _, _>(
                    __args,
                )
            },
        );
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
    }));
    assert!(
        ({
            ({ (p).clone() } == { array.decay().offset((1) as isize) })
                && ({
                    (*(*Indirection::indirection(
                        ({ (*pointer.borrow()).0.as_pointer() }).bind_lvalue_const(),
                    )
                    .as_pointer()
                    .upgrade()
                    .deref())
                    .1
                    .borrow())
                    .clone()
                } == { (p).clone() })
        })
    );
    {
        let mut hit: i32 = 0;
        'loop_: while (hit < 2) {
            'for_body: {
                let values: Value<Map<i32, (Value<i32>, Value<i32>)>> =
                    Rc::new(RefCell::new(Map::new()));
                let _dtor_values = DestroyGuard::new(&values);
                let keys: Value<Box<[i32]>> =
                    Rc::new(RefCell::new(Box::<[_]>::from([0, 1, 2, 3, 4, 5])));
                if (hit != 0) {
                    {
                        let __begin3: Value<Ptr<i32>> = Rc::new(RefCell::new(keys.decay()));
                        let __end3: Value<Ptr<i32>> =
                            Rc::new(RefCell::new(keys.decay().offset((6_i64) as isize)));
                        'loop_: for _ in Iterator::new(
                            (__begin3.as_pointer()).bind_lvalue(),
                            (__end3.as_pointer()).bind_lvalue_const(),
                        ) {
                            let mut k: i32 = ((*__begin3.borrow()).read());
                            ({ (*values.borrow_mut()).subscript((k), || 0_i32) }).write(42);
                        }
                    }
                }
                let mut moved: i32 = 0;
                let mut forwarded: i32 = 0;
                let mut xvalue: i32 = 0;
                let mut lvalue: i32 = 0;
                let mut assigned: i32 = 0;
                let nested: Value<i32> = Rc::new(RefCell::new(0));
                let r0: Value<(
                    Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                    Value<bool>,
                )> = Rc::new(RefCell::new({
                    let __args = (*moved.prefix_inc());
                    let (__it, __inserted) = Map::try_emplace(
                        (values.as_pointer()).bind_lvalue().as_pointer(),
                        ({ (*keys.borrow())[(0) as usize] }),
                        || {
                            map_emplace_constructed::<
                                i32,
                                CxxAllocator<(Value<i32>, Value<i32>)>,
                                _,
                                _,
                            >(__args)
                        },
                    );
                    (
                        Rc::new(RefCell::new(__it)),
                        Rc::new(RefCell::new(__inserted)),
                    )
                }));
                let r1: Value<(
                    Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                    Value<bool>,
                )> = Rc::new(RefCell::new({
                    let __args = (*forwarded.prefix_inc());
                    let (__it, __inserted) = Map::try_emplace(
                        (values.as_pointer()).bind_lvalue().as_pointer(),
                        ({ (*keys.borrow())[(1) as usize] }),
                        || {
                            map_emplace_constructed::<
                                i32,
                                CxxAllocator<(Value<i32>, Value<i32>)>,
                                _,
                                _,
                            >(__args)
                        },
                    );
                    (
                        Rc::new(RefCell::new(__it)),
                        Rc::new(RefCell::new(__inserted)),
                    )
                }));
                let r2: Value<(
                    Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                    Value<bool>,
                )> = Rc::new(RefCell::new({
                    let __args = (*xvalue.prefix_inc());
                    let (__it, __inserted) = Map::try_emplace(
                        (values.as_pointer()).bind_lvalue().as_pointer(),
                        ({ (*keys.borrow())[(2) as usize] }),
                        || {
                            map_emplace_constructed::<
                                i32,
                                CxxAllocator<(Value<i32>, Value<i32>)>,
                                _,
                                _,
                            >(__args)
                        },
                    );
                    (
                        Rc::new(RefCell::new(__it)),
                        Rc::new(RefCell::new(__inserted)),
                    )
                }));
                let r3: Value<(
                    Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                    Value<bool>,
                )> = Rc::new(RefCell::new({
                    let __args = (*lvalue.prefix_inc());
                    let (__it, __inserted) = Map::try_emplace(
                        (values.as_pointer()).bind_lvalue().as_pointer(),
                        ({ (*keys.borrow())[(3) as usize] }),
                        || {
                            map_emplace_constructed::<
                                i32,
                                CxxAllocator<(Value<i32>, Value<i32>)>,
                                _,
                                _,
                            >(__args)
                        },
                    );
                    (
                        Rc::new(RefCell::new(__it)),
                        Rc::new(RefCell::new(__inserted)),
                    )
                }));
                let r4: Value<(
                    Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                    Value<bool>,
                )> = Rc::new(RefCell::new({
                    let __args = {
                        assigned = 5;
                        assigned
                    };
                    let (__it, __inserted) = Map::try_emplace(
                        (values.as_pointer()).bind_lvalue().as_pointer(),
                        ({ (*keys.borrow())[(4) as usize] }),
                        || {
                            map_emplace_constructed::<
                                i32,
                                CxxAllocator<(Value<i32>, Value<i32>)>,
                                _,
                                _,
                            >(__args)
                        },
                    );
                    (
                        Rc::new(RefCell::new(__it)),
                        Rc::new(RefCell::new(__inserted)),
                    )
                }));
                let r5: Value<(
                    Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                    Value<bool>,
                )> = Rc::new(RefCell::new({
                    let __args = {
                        {
                            (*nested.borrow_mut()) += 1;
                            (*nested.borrow())
                        }
                    };
                    let (__it, __inserted) = Map::try_emplace(
                        (values.as_pointer()).bind_lvalue().as_pointer(),
                        ({ (*keys.borrow())[(5) as usize] }),
                        || {
                            map_emplace_constructed::<
                                i32,
                                CxxAllocator<(Value<i32>, Value<i32>)>,
                                _,
                                _,
                            >(__args)
                        },
                    );
                    (
                        Rc::new(RefCell::new(__it)),
                        Rc::new(RefCell::new(__inserted)),
                    )
                }));
                assert!(
                    ({
                        (((((moved == 1) && (forwarded == 1)) && (xvalue == 1)) && (lvalue == 1))
                            && (assigned == 5))
                            && ((*nested.borrow()) == 1)
                    })
                );
                assert!(
                    ({
                        (((((((*(*r0.borrow()).1.borrow()) as i32) == (!(hit != 0) as i32))
                            && (((*(*r1.borrow()).1.borrow()) as i32) == (!(hit != 0) as i32)))
                            && (((*(*r2.borrow()).1.borrow()) as i32) == (!(hit != 0) as i32)))
                            && (((*(*r3.borrow()).1.borrow()) as i32) == (!(hit != 0) as i32)))
                            && (((*(*r4.borrow()).1.borrow()) as i32) == (!(hit != 0) as i32)))
                            && (((*(*r5.borrow()).1.borrow()) as i32) == (!(hit != 0) as i32))
                    })
                );
                {
                    let __begin2: Value<Ptr<i32>> = Rc::new(RefCell::new(keys.decay()));
                    let __end2: Value<Ptr<i32>> =
                        Rc::new(RefCell::new(keys.decay().offset((6_i64) as isize)));
                    'loop_: for _ in Iterator::new(
                        (__begin2.as_pointer()).bind_lvalue(),
                        (__end2.as_pointer()).bind_lvalue_const(),
                    ) {
                        let mut k: i32 = ((*__begin2.borrow()).read());
                        assert!(
                            ((({ (*values.borrow_mut()).subscript((k), || 0_i32) }).read())
                                == (if (hit != 0) {
                                    42
                                } else {
                                    if (k == 4) { 5 } else { 1 }
                                }))
                        );
                    }
                }
            }
            hit.prefix_inc();
        }
    }
    {
        let mut hit: i32 = 0;
        'loop_: while (hit < 2) {
            'for_body: {
                {
                    let mut choose: i32 = 0;
                    'loop_: while (choose < 2) {
                        'for_body: {
                            let selected: Value<Map<i32, (Value<i32>, Value<Item>)>> =
                                Rc::new(RefCell::new(Map::new()));
                            let _dtor_selected = DestroyGuard::new(&selected);
                            let keys: Value<Box<[i32]>> =
                                Rc::new(RefCell::new(Box::<[_]>::from([0, 1, 2])));
                            if (hit != 0) {
                                {
                                    let __begin4: Value<Ptr<i32>> =
                                        Rc::new(RefCell::new(keys.decay()));
                                    let __end4: Value<Ptr<i32>> = Rc::new(RefCell::new(
                                        keys.decay().offset((3_i64) as isize),
                                    ));
                                    'loop_: for _ in Iterator::new(
                                        (__begin4.as_pointer()).bind_lvalue(),
                                        (__end4.as_pointer()).bind_lvalue_const(),
                                    ) {
                                        let mut k: i32 = ((*__begin4.borrow()).read());
                                        field!(
                                            ({
                                                (*selected.borrow_mut()).subscript((k), || {
                                                    <Item>::default_constructed()
                                                })
                                            }),
                                            value
                                        )
                                        .write(42);
                                    }
                                }
                            }
                            let a: Value<i32> = Rc::new(RefCell::new(0));
                            let b: Value<i32> = Rc::new(RefCell::new(0));
                            let c: Value<i32> = Rc::new(RefCell::new(0));
                            let d: Value<i32> = Rc::new(RefCell::new(0));
                            let e: Value<i32> = Rc::new(RefCell::new(0));
                            let f: Value<i32> = Rc::new(RefCell::new(0));
                            let prefix: Value<(
                                Value<BidirectionalIterator<(Value<i32>, Value<Item>)>>,
                                Value<bool>,
                            )> = Rc::new(RefCell::new({
                                temporary!(__tmp_31: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                {
                                    let __args = (
                                        <LvalueRef<i32>>::bind(if (choose != 0) {
                                            ({
                                                let __tmp_29 = a.as_pointer();
                                                __tmp_29.with_mut(|__v| {
                                                    __v.prefix_inc();
                                                });
                                                __tmp_29
                                            })
                                        } else {
                                            ({
                                                let __tmp_30 = b.as_pointer();
                                                __tmp_30.with_mut(|__v| {
                                                    __v.prefix_inc();
                                                });
                                                __tmp_30
                                            })
                                        }),
                                        <RvalueRef<i32>>::bind(temporary!(
                                            __tmp_31 = Rc::new(RefCell::new(2))
                                        )),
                                    );
                                    let (__it, __inserted) = Map::try_emplace(
                                        (selected.as_pointer()).bind_lvalue().as_pointer(),
                                        ({ (*keys.borrow())[(0) as usize] }),
                                        || {
                                            map_emplace_constructed::<
                                                Item,
                                                CxxAllocator<(Value<i32>, Value<Item>)>,
                                                _,
                                                _,
                                            >(__args)
                                        },
                                    );
                                    (
                                        Rc::new(RefCell::new(__it)),
                                        Rc::new(RefCell::new(__inserted)),
                                    )
                                }
                            }));
                            let assignment: Value<(
                                Value<BidirectionalIterator<(Value<i32>, Value<Item>)>>,
                                Value<bool>,
                            )> = Rc::new(RefCell::new({
                                temporary!(__tmp_36: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                {
                                    let __args = (
                                        <LvalueRef<i32>>::bind(if (choose != 0) {
                                            (match ({ 5 }, c.as_pointer()) {
                                                (__tmp_33, __tmp_32) => {
                                                    __tmp_32.write(__tmp_33);
                                                    __tmp_32
                                                }
                                            })
                                        } else {
                                            (match ({ 6 }, d.as_pointer()) {
                                                (__tmp_35, __tmp_34) => {
                                                    __tmp_34.write(__tmp_35);
                                                    __tmp_34
                                                }
                                            })
                                        }),
                                        <RvalueRef<i32>>::bind(temporary!(
                                            __tmp_36 = Rc::new(RefCell::new(2))
                                        )),
                                    );
                                    let (__it, __inserted) = Map::try_emplace(
                                        (selected.as_pointer()).bind_lvalue().as_pointer(),
                                        ({ (*keys.borrow())[(1) as usize] }),
                                        || {
                                            map_emplace_constructed::<
                                                Item,
                                                CxxAllocator<(Value<i32>, Value<Item>)>,
                                                _,
                                                _,
                                            >(__args)
                                        },
                                    );
                                    (
                                        Rc::new(RefCell::new(__it)),
                                        Rc::new(RefCell::new(__inserted)),
                                    )
                                }
                            }));
                            let compound: Value<(
                                Value<BidirectionalIterator<(Value<i32>, Value<Item>)>>,
                                Value<bool>,
                            )> = Rc::new(RefCell::new({
                                temporary!(__tmp_41: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                {
                                    let __args = (
                                        <LvalueRef<i32>>::bind(if (choose != 0) {
                                            (match ({ 1 }, e.as_pointer()) {
                                                (__tmp_38, __tmp_37) => {
                                                    __tmp_37
                                                        .with_mut(|__v| *__v = (*__v) + __tmp_38);
                                                    __tmp_37
                                                }
                                            })
                                        } else {
                                            (match ({ 2 }, f.as_pointer()) {
                                                (__tmp_40, __tmp_39) => {
                                                    __tmp_39
                                                        .with_mut(|__v| *__v = (*__v) + __tmp_40);
                                                    __tmp_39
                                                }
                                            })
                                        }),
                                        <RvalueRef<i32>>::bind(temporary!(
                                            __tmp_41 = Rc::new(RefCell::new(2))
                                        )),
                                    );
                                    let (__it, __inserted) = Map::try_emplace(
                                        (selected.as_pointer()).bind_lvalue().as_pointer(),
                                        ({ (*keys.borrow())[(2) as usize] }),
                                        || {
                                            map_emplace_constructed::<
                                                Item,
                                                CxxAllocator<(Value<i32>, Value<Item>)>,
                                                _,
                                                _,
                                            >(__args)
                                        },
                                    );
                                    (
                                        Rc::new(RefCell::new(__it)),
                                        Rc::new(RefCell::new(__inserted)),
                                    )
                                }
                            }));
                            assert!(
                                ({
                                    ((*a.borrow())
                                        == (if (choose != 0) {
                                            (if (hit != 0) { 1 } else { 3 })
                                        } else {
                                            0
                                        }))
                                        && ((*b.borrow())
                                            == (if (choose != 0) {
                                                0
                                            } else {
                                                (if (hit != 0) { 1 } else { 3 })
                                            }))
                                })
                            );
                            assert!(
                                ({
                                    ((*c.borrow())
                                        == (if (choose != 0) {
                                            (if (hit != 0) { 5 } else { 7 })
                                        } else {
                                            0
                                        }))
                                        && ((*d.borrow())
                                            == (if (choose != 0) {
                                                0
                                            } else {
                                                (if (hit != 0) { 6 } else { 8 })
                                            }))
                                })
                            );
                            assert!(
                                ({
                                    ((*e.borrow())
                                        == (if (choose != 0) {
                                            (if (hit != 0) { 1 } else { 3 })
                                        } else {
                                            0
                                        }))
                                        && ((*f.borrow())
                                            == (if (choose != 0) {
                                                0
                                            } else {
                                                (if (hit != 0) { 2 } else { 4 })
                                            }))
                                })
                            );
                            assert!(
                                ({
                                    ((((*(*prefix.borrow()).1.borrow()) as i32)
                                        == (!(hit != 0) as i32))
                                        && (((*(*assignment.borrow()).1.borrow()) as i32)
                                            == (!(hit != 0) as i32)))
                                        && (((*(*compound.borrow()).1.borrow()) as i32)
                                            == (!(hit != 0) as i32))
                                })
                            );
                            assert!(
                                ({
                                    (Indirection::indirection(
                                        ({ (*prefix.borrow()).0.as_pointer() }).bind_lvalue_const(),
                                    )
                                    .as_pointer()
                                    .with(|__s| (*(__s).1.borrow()).value)
                                        == (if (hit != 0) { 42 } else { 3 }))
                                })
                            );
                            assert!(
                                ({
                                    (Indirection::indirection(
                                        ({ (*assignment.borrow()).0.as_pointer() })
                                            .bind_lvalue_const(),
                                    )
                                    .as_pointer()
                                    .with(|__s| (*(__s).1.borrow()).value)
                                        == (if (hit != 0) {
                                            42
                                        } else {
                                            if (choose != 0) { 7 } else { 8 }
                                        }))
                                })
                            );
                            assert!(
                                ({
                                    (Indirection::indirection(
                                        ({ (*compound.borrow()).0.as_pointer() })
                                            .bind_lvalue_const(),
                                    )
                                    .as_pointer()
                                    .with(|__s| (*(__s).1.borrow()).value)
                                        == (if (hit != 0) {
                                            42
                                        } else {
                                            if (choose != 0) { 3 } else { 4 }
                                        }))
                                })
                            );
                        }
                        choose.prefix_inc();
                    }
                }
                let values: Value<Map<i32, (Value<i32>, Value<i32>)>> =
                    Rc::new(RefCell::new(Map::new()));
                let _dtor_values = DestroyGuard::new(&values);
                let keys: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([0, 1, 2])));
                if (hit != 0) {
                    {
                        let __begin3: Value<Ptr<i32>> = Rc::new(RefCell::new(keys.decay()));
                        let __end3: Value<Ptr<i32>> =
                            Rc::new(RefCell::new(keys.decay().offset((3_i64) as isize)));
                        'loop_: for _ in Iterator::new(
                            (__begin3.as_pointer()).bind_lvalue(),
                            (__end3.as_pointer()).bind_lvalue_const(),
                        ) {
                            let mut k: i32 = ((*__begin3.borrow()).read());
                            ({ (*values.borrow_mut()).subscript((k), || 0_i32) }).write(42);
                        }
                    }
                }
                let mut before: i32 = temporary_calls_8.with(|rc| *rc.borrow());
                let mut index: i32 = 0;
                let member: Value<(
                    Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                    Value<bool>,
                )> = Rc::new(RefCell::new({
                    let __args = { ({ make_temporary_9() }).n };
                    let (__it, __inserted) = Map::try_emplace(
                        (values.as_pointer()).bind_lvalue().as_pointer(),
                        ({ (*keys.borrow())[(0) as usize] }),
                        || {
                            map_emplace_constructed::<
                                i32,
                                CxxAllocator<(Value<i32>, Value<i32>)>,
                                _,
                                _,
                            >(__args)
                        },
                    );
                    (
                        Rc::new(RefCell::new(__it)),
                        Rc::new(RefCell::new(__inserted)),
                    )
                }));
                let nested: Value<(
                    Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                    Value<bool>,
                )> = Rc::new(RefCell::new({
                    let __args = { ({ make_nested_10() }).inner.n };
                    let (__it, __inserted) = Map::try_emplace(
                        (values.as_pointer()).bind_lvalue().as_pointer(),
                        ({ (*keys.borrow())[(1) as usize] }),
                        || {
                            map_emplace_constructed::<
                                i32,
                                CxxAllocator<(Value<i32>, Value<i32>)>,
                                _,
                                _,
                            >(__args)
                        },
                    );
                    (
                        Rc::new(RefCell::new(__it)),
                        Rc::new(RefCell::new(__inserted)),
                    )
                }));
                let element: Value<(
                    Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                    Value<bool>,
                )> = Rc::new(RefCell::new({
                    temporary!(__tmp_42: Value<Temporary > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __args = (array_elem!(
                            temporary!(__tmp_42 = Rc::new(RefCell::new(({ make_temporary_9() })))),
                            data,
                            index.postfix_inc()
                        )
                        .read());
                        let (__it, __inserted) = Map::try_emplace(
                            (values.as_pointer()).bind_lvalue().as_pointer(),
                            ({ (*keys.borrow())[(2) as usize] }),
                            || {
                                map_emplace_constructed::<
                                    i32,
                                    CxxAllocator<(Value<i32>, Value<i32>)>,
                                    _,
                                    _,
                                >(__args)
                            },
                        );
                        (
                            Rc::new(RefCell::new(__it)),
                            Rc::new(RefCell::new(__inserted)),
                        )
                    }
                }));
                assert!(
                    ((temporary_calls_8.with(|rc| *rc.borrow()) == (before + 3)) && (index == 1))
                );
                assert!(
                    ({
                        ((((*(*member.borrow()).1.borrow()) as i32) == (!(hit != 0) as i32))
                            && (((*(*nested.borrow()).1.borrow()) as i32) == (!(hit != 0) as i32)))
                            && (((*(*element.borrow()).1.borrow()) as i32) == (!(hit != 0) as i32))
                    })
                );
                assert!(
                    ({
                        (((*(*Indirection::indirection(
                            ({ (*member.borrow()).0.as_pointer() }).bind_lvalue_const(),
                        )
                        .as_pointer()
                        .upgrade()
                        .deref())
                        .1
                        .borrow())
                            == (if (hit != 0) { 42 } else { 5 }))
                            && ((*(*Indirection::indirection(
                                ({ (*nested.borrow()).0.as_pointer() }).bind_lvalue_const(),
                            )
                            .as_pointer()
                            .upgrade()
                            .deref())
                            .1
                            .borrow())
                                == (if (hit != 0) { 42 } else { 5 })))
                            && ((*(*Indirection::indirection(
                                ({ (*element.borrow()).0.as_pointer() }).bind_lvalue_const(),
                            )
                            .as_pointer()
                            .upgrade()
                            .deref())
                            .1
                            .borrow())
                                == (if (hit != 0) { 42 } else { 6 }))
                    })
                );
                {
                    let mut choose: i32 = 0;
                    'loop_: while (choose < 2) {
                        'for_body: {
                            let references: Value<Map<i32, (Value<i32>, Value<Held>)>> =
                                Rc::new(RefCell::new(Map::new()));
                            let _dtor_references = DestroyGuard::new(&references);
                            let ordinary: Value<i32> = Rc::new(RefCell::new(9));
                            if (hit != 0) {
                                {
                                    let __args = (<LvalueRef<i32>>::bind(ordinary.as_pointer()),);
                                    let (__it, __inserted) = Map::try_emplace(
                                        (references.as_pointer()).bind_lvalue().as_pointer(),
                                        (key),
                                        || {
                                            map_emplace_constructed::<
                                                Held,
                                                CxxAllocator<(Value<i32>, Value<Held>)>,
                                                _,
                                                _,
                                            >(__args)
                                        },
                                    );
                                    (
                                        Rc::new(RefCell::new(__it)),
                                        Rc::new(RefCell::new(__inserted)),
                                    )
                                };
                            }
                            before = temporary_calls_8.with(|rc| *rc.borrow());
                            index = 0;
                            let mut value: i32 = 0;
                            {
                                temporary!(__tmp_44: Value<Nested > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                temporary!(__tmp_46: Value<Temporary > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                {
                                    {
                                        let __args = (<RvalueRef<i32>>::bind(if (choose != 0) {
                                            (match temporary!(
                                                __tmp_44 =
                                                    Rc::new(RefCell::new(({ make_nested_10() })))
                                            ) {
                                                __tmp_43 => {
                                                    field_ptr!(field_ptr!(__tmp_43, inner), n)
                                                }
                                            })
                                        } else {
                                            (match temporary!(
                                                __tmp_46 =
                                                    Rc::new(RefCell::new(({ make_temporary_9() })))
                                            ) {
                                                __tmp_45 => array_field_ptr!(__tmp_45, data),
                                            })
                                            .offset((index.postfix_inc()) as isize)
                                        }),);
                                        let (__it, __inserted) = Map::try_emplace(
                                            (references.as_pointer()).bind_lvalue().as_pointer(),
                                            (key),
                                            || {
                                                map_emplace_constructed::<
                                                    Held,
                                                    CxxAllocator<(Value<i32>, Value<Held>)>,
                                                    _,
                                                    _,
                                                >(
                                                    __args
                                                )
                                            },
                                        );
                                        (
                                            Rc::new(RefCell::new(__it)),
                                            Rc::new(RefCell::new(__inserted)),
                                        )
                                    };
                                    value = (({
                                        (*references.borrow_mut())
                                            .subscript((key), || <Held>::default_constructed())
                                    })
                                    .with(|__s| __s.ptr.clone())
                                    .read())
                                }
                            };
                            assert!(
                                ((temporary_calls_8.with(|rc| *rc.borrow()) == (before + 1))
                                    && (index == (if (choose != 0) { 0 } else { 1 })))
                            );
                            assert!(
                                (value
                                    == (if (hit != 0) {
                                        9
                                    } else {
                                        if (choose != 0) { 5 } else { 6 }
                                    }))
                            );
                            let arrays: Value<Map<i32, (Value<i32>, Value<Held>)>> =
                                Rc::new(RefCell::new(Map::new()));
                            let _dtor_arrays = DestroyGuard::new(&arrays);
                            let ordinary_array: Value<Box<[i32]>> =
                                Rc::new(RefCell::new(Box::<[_]>::from([9, 10])));
                            if (hit != 0) {
                                {
                                    let __args = {
                                        let __v: Value<Held> =
                                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                        Held::constructor_3(
                                            __v.as_pointer(),
                                            ordinary_array.decay(),
                                            0,
                                        );
                                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                    };
                                    let (__it, __inserted) = Map::try_emplace(
                                        (arrays.as_pointer()).bind_lvalue().as_pointer(),
                                        (key),
                                        || {
                                            map_emplace_constructed::<
                                                Held,
                                                CxxAllocator<(Value<i32>, Value<Held>)>,
                                                _,
                                                _,
                                            >(__args)
                                        },
                                    );
                                    (
                                        Rc::new(RefCell::new(__it)),
                                        Rc::new(RefCell::new(__inserted)),
                                    )
                                };
                            }
                            before = temporary_calls_8.with(|rc| *rc.borrow());
                            {
                                temporary!(__tmp_48: Value<Nested > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                temporary!(__tmp_50: Value<Temporary > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                temporary!(__tmp_51: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                {
                                    {
                                        let __args = (
                                            if (choose != 0) {
                                                (match temporary!(
                                                    __tmp_48 = Rc::new(RefCell::new(
                                                        ({ make_nested_10() })
                                                    ))
                                                ) {
                                                    __tmp_47 => array_field_ptr!(
                                                        field_ptr!(__tmp_47, inner),
                                                        data
                                                    ),
                                                })
                                            } else {
                                                (match temporary!(
                                                    __tmp_50 = Rc::new(RefCell::new(
                                                        ({ make_temporary_9() })
                                                    ))
                                                ) {
                                                    __tmp_49 => array_field_ptr!(__tmp_49, data),
                                                })
                                            },
                                            <RvalueRef<i32>>::bind(temporary!(
                                                __tmp_51 = Rc::new(RefCell::new(0))
                                            )),
                                        );
                                        let (__it, __inserted) = Map::try_emplace(
                                            (arrays.as_pointer()).bind_lvalue().as_pointer(),
                                            (key),
                                            || {
                                                map_emplace_constructed::<
                                                    Held,
                                                    CxxAllocator<(Value<i32>, Value<Held>)>,
                                                    _,
                                                    _,
                                                >(
                                                    __args
                                                )
                                            },
                                        );
                                        (
                                            Rc::new(RefCell::new(__it)),
                                            Rc::new(RefCell::new(__inserted)),
                                        )
                                    };
                                    value = (elem!(
                                        ({
                                            (*arrays.borrow_mut())
                                                .subscript((key), || <Held>::default_constructed())
                                        })
                                        .with(|__s| __s.ptr.clone()),
                                        1
                                    )
                                    .read())
                                }
                            };
                            assert!(
                                ((temporary_calls_8.with(|rc| *rc.borrow()) == (before + 1))
                                    && (value == (if (hit != 0) { 10 } else { 7 })))
                            );
                        }
                        choose.prefix_inc();
                    }
                }
            }
            hit.prefix_inc();
        }
    }
    {
        let mut hit: i32 = 0;
        'loop_: while (hit < 2) {
            'for_body: {
                let values: Value<Map<i32, (Value<i32>, Value<i32>)>> =
                    Rc::new(RefCell::new(Map::new()));
                let _dtor_values = DestroyGuard::new(&values);
                let keys: Value<Box<[i32]>> =
                    Rc::new(RefCell::new(Box::<[_]>::from([0, 1, 2, 3, 4, 5])));
                if (hit != 0) {
                    {
                        let __begin3: Value<Ptr<i32>> = Rc::new(RefCell::new(keys.decay()));
                        let __end3: Value<Ptr<i32>> =
                            Rc::new(RefCell::new(keys.decay().offset((6_i64) as isize)));
                        'loop_: for _ in Iterator::new(
                            (__begin3.as_pointer()).bind_lvalue(),
                            (__end3.as_pointer()).bind_lvalue_const(),
                        ) {
                            let mut k: i32 = ((*__begin3.borrow()).read());
                            ({ (*values.borrow_mut()).subscript((k), || 0_i32) }).write(42);
                        }
                    }
                }
                let mut before: i32 = temporary_calls_8.with(|rc| *rc.borrow());
                let mut index: i32 = 0;
                let arrow: Value<(
                    Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                    Value<bool>,
                )> = Rc::new(RefCell::new({
                    temporary!(__tmp_52: Value<std_unique_ptr_Temporary__std_default_delete_Temporary__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __args = ( { std_unique_ptr_Temporary__std_default_delete_Temporary__ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_52, ( { make_unique_0 ( __tmp_52.as_pointer() , ) } ) )) , ) } ) .with(|__s| __s . n ) ;
                        let (__it, __inserted) = Map::try_emplace(
                            (values.as_pointer()).bind_lvalue().as_pointer(),
                            ({ (*keys.borrow())[(0) as usize] }),
                            || {
                                map_emplace_constructed::<
                                    i32,
                                    CxxAllocator<(Value<i32>, Value<i32>)>,
                                    _,
                                    _,
                                >(__args)
                            },
                        );
                        (
                            Rc::new(RefCell::new(__it)),
                            Rc::new(RefCell::new(__inserted)),
                        )
                    }
                }));
                let nested: Value<(
                    Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                    Value<bool>,
                )> = Rc::new(RefCell::new({
                    temporary!(__tmp_53: Value<std_unique_ptr_Nested__std_default_delete_Nested__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __args = ({
                            std_unique_ptr_Nested__std_default_delete_Nested__::operator_arrow(
                                LvalueRef::bind(temporary!(
                                    __tmp_53,
                                    ({ make_unique_1(__tmp_53.as_pointer(),) })
                                )),
                            )
                        })
                        .with(|__s| __s.inner.n);
                        let (__it, __inserted) = Map::try_emplace(
                            (values.as_pointer()).bind_lvalue().as_pointer(),
                            ({ (*keys.borrow())[(1) as usize] }),
                            || {
                                map_emplace_constructed::<
                                    i32,
                                    CxxAllocator<(Value<i32>, Value<i32>)>,
                                    _,
                                    _,
                                >(__args)
                            },
                        );
                        (
                            Rc::new(RefCell::new(__it)),
                            Rc::new(RefCell::new(__inserted)),
                        )
                    }
                }));
                let element: Value<(
                    Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                    Value<bool>,
                )> = Rc::new(RefCell::new({
                    temporary!(__tmp_54: Value<std_unique_ptr_Temporary__std_default_delete_Temporary__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __args = ( array_elem!(( { std_unique_ptr_Temporary__std_default_delete_Temporary__ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_54, ( { make_unique_0 ( __tmp_54.as_pointer() , ) } ) )) , ) } ) , data, index . postfix_inc () ) .read() ) ;
                        let (__it, __inserted) = Map::try_emplace(
                            (values.as_pointer()).bind_lvalue().as_pointer(),
                            ({ (*keys.borrow())[(2) as usize] }),
                            || {
                                map_emplace_constructed::<
                                    i32,
                                    CxxAllocator<(Value<i32>, Value<i32>)>,
                                    _,
                                    _,
                                >(__args)
                            },
                        );
                        (
                            Rc::new(RefCell::new(__it)),
                            Rc::new(RefCell::new(__inserted)),
                        )
                    }
                }));
                let get: Value<(
                    Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                    Value<bool>,
                )> = Rc::new(RefCell::new({
                    temporary!(__tmp_55: Value<std_unique_ptr_Temporary__std_default_delete_Temporary__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __args = ({
                            std_unique_ptr_Temporary__std_default_delete_Temporary__::get(
                                LvalueRef::bind(temporary!(
                                    __tmp_55,
                                    ({ make_unique_0(__tmp_55.as_pointer(),) })
                                )),
                            )
                        })
                        .with(|__s| __s.n);
                        let (__it, __inserted) = Map::try_emplace(
                            (values.as_pointer()).bind_lvalue().as_pointer(),
                            ({ (*keys.borrow())[(3) as usize] }),
                            || {
                                map_emplace_constructed::<
                                    i32,
                                    CxxAllocator<(Value<i32>, Value<i32>)>,
                                    _,
                                    _,
                                >(__args)
                            },
                        );
                        (
                            Rc::new(RefCell::new(__it)),
                            Rc::new(RefCell::new(__inserted)),
                        )
                    }
                }));
                let deref: Value<(
                    Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                    Value<bool>,
                )> = Rc::new(RefCell::new({
                    temporary!(__tmp_56: Value<std_unique_ptr_Temporary__std_default_delete_Temporary__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __args = (( { std_unique_ptr_Temporary__std_default_delete_Temporary__ :: operator_deref ( LvalueRef::bind(temporary!(__tmp_56, ( { make_unique_0 ( __tmp_56.as_pointer() , ) } ) )) , ) } ) ).as_pointer().with(|__s| ( __s ) . n ) ;
                        let (__it, __inserted) = Map::try_emplace(
                            (values.as_pointer()).bind_lvalue().as_pointer(),
                            ({ (*keys.borrow())[(4) as usize] }),
                            || {
                                map_emplace_constructed::<
                                    i32,
                                    CxxAllocator<(Value<i32>, Value<i32>)>,
                                    _,
                                    _,
                                >(__args)
                            },
                        );
                        (
                            Rc::new(RefCell::new(__it)),
                            Rc::new(RefCell::new(__inserted)),
                        )
                    }
                }));
                let indirect: Value<(
                    Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                    Value<bool>,
                )> = Rc::new(RefCell::new({
                    temporary!(__tmp_58: Value<std_unique_ptr_Temporary__std_default_delete_Temporary__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_57: Value<std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __args = (( { std_unique_ptr_Temporary__std_default_delete_Temporary__ :: operator_deref ( LvalueRef::bind((( { std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____ :: operator_deref ( LvalueRef::bind(temporary!(__tmp_57, ( { temporary!(__tmp_58, ( { make_unique_0 ( __tmp_58.as_pointer() , ) } ) ); make_unique_2 ( __tmp_57.as_pointer() , RvalueRef ::bind ( __tmp_58.as_pointer() ) , ) } ) )) , ) } ) ).as_pointer() ) , ) } ) ).as_pointer().with(|__s| ( __s ) . n ) ;
                        let (__it, __inserted) = Map::try_emplace(
                            (values.as_pointer()).bind_lvalue().as_pointer(),
                            ({ (*keys.borrow())[(5) as usize] }),
                            || {
                                map_emplace_constructed::<
                                    i32,
                                    CxxAllocator<(Value<i32>, Value<i32>)>,
                                    _,
                                    _,
                                >(__args)
                            },
                        );
                        (
                            Rc::new(RefCell::new(__it)),
                            Rc::new(RefCell::new(__inserted)),
                        )
                    }
                }));
                assert!(
                    ((temporary_calls_8.with(|rc| *rc.borrow()) == (before + 6)) && (index == 1))
                );
                assert!(
                    ({
                        (((((((*(*arrow.borrow()).1.borrow()) as i32) == (!(hit != 0) as i32))
                            && (((*(*nested.borrow()).1.borrow()) as i32)
                                == (!(hit != 0) as i32)))
                            && (((*(*element.borrow()).1.borrow()) as i32)
                                == (!(hit != 0) as i32)))
                            && (((*(*get.borrow()).1.borrow()) as i32) == (!(hit != 0) as i32)))
                            && (((*(*deref.borrow()).1.borrow()) as i32) == (!(hit != 0) as i32)))
                            && (((*(*indirect.borrow()).1.borrow()) as i32) == (!(hit != 0) as i32))
                    })
                );
                {
                    let __begin2: Value<Ptr<i32>> = Rc::new(RefCell::new(keys.decay()));
                    let __end2: Value<Ptr<i32>> =
                        Rc::new(RefCell::new(keys.decay().offset((6_i64) as isize)));
                    'loop_: for _ in Iterator::new(
                        (__begin2.as_pointer()).bind_lvalue(),
                        (__end2.as_pointer()).bind_lvalue_const(),
                    ) {
                        let mut k: i32 = ((*__begin2.borrow()).read());
                        assert!(
                            ((({ (*values.borrow_mut()).subscript((k), || 0_i32) }).read())
                                == (if (hit != 0) {
                                    42
                                } else {
                                    if (k == 2) { 6 } else { 5 }
                                }))
                        );
                    }
                }
                {
                    let mut choose: i32 = 0;
                    'loop_: while (choose < 2) {
                        'for_body: {
                            let references: Value<Map<i32, (Value<i32>, Value<Held>)>> =
                                Rc::new(RefCell::new(Map::new()));
                            let _dtor_references = DestroyGuard::new(&references);
                            let ordinary: Value<i32> = Rc::new(RefCell::new(9));
                            if (hit != 0) {
                                {
                                    let __args = (<LvalueRef<i32>>::bind(ordinary.as_pointer()),);
                                    let (__it, __inserted) = Map::try_emplace(
                                        (references.as_pointer()).bind_lvalue().as_pointer(),
                                        (key),
                                        || {
                                            map_emplace_constructed::<
                                                Held,
                                                CxxAllocator<(Value<i32>, Value<Held>)>,
                                                _,
                                                _,
                                            >(__args)
                                        },
                                    );
                                    (
                                        Rc::new(RefCell::new(__it)),
                                        Rc::new(RefCell::new(__inserted)),
                                    )
                                };
                            }
                            before = temporary_calls_8.with(|rc| *rc.borrow());
                            index = 0;
                            let mut value: i32 = 0;
                            {
                                temporary!(__tmp_59: Value<std_unique_ptr_Temporary__std_default_delete_Temporary__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                temporary!(__tmp_60: Value<std_unique_ptr_Temporary__std_default_delete_Temporary__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                {
                                    {
                                        let __args = (<LvalueRef<i32>>::bind(if (choose != 0) {
                                            (field_ptr!(
                                                ({
                                                    std_unique_ptr_Temporary__std_default_delete_Temporary__ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_59, ( { make_unique_0 ( __tmp_59.as_pointer() , ) } ) )) , )
                                                }),
                                                n
                                            ))
                                        } else {
                                            ( array_field_ptr!(( { std_unique_ptr_Temporary__std_default_delete_Temporary__ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_60, ( { make_unique_0 ( __tmp_60.as_pointer() , ) } ) )) , ) } ) , data) . offset ( ( index . postfix_inc () ) as isize ) )
                                        }),);
                                        let (__it, __inserted) = Map::try_emplace(
                                            (references.as_pointer()).bind_lvalue().as_pointer(),
                                            (key),
                                            || {
                                                map_emplace_constructed::<
                                                    Held,
                                                    CxxAllocator<(Value<i32>, Value<Held>)>,
                                                    _,
                                                    _,
                                                >(
                                                    __args
                                                )
                                            },
                                        );
                                        (
                                            Rc::new(RefCell::new(__it)),
                                            Rc::new(RefCell::new(__inserted)),
                                        )
                                    };
                                    value = (({
                                        (*references.borrow_mut())
                                            .subscript((key), || <Held>::default_constructed())
                                    })
                                    .with(|__s| __s.ptr.clone())
                                    .read())
                                }
                            };
                            assert!(
                                ((temporary_calls_8.with(|rc| *rc.borrow()) == (before + 1))
                                    && (index == (if (choose != 0) { 0 } else { 1 })))
                            );
                            assert!(
                                (value
                                    == (if (hit != 0) {
                                        9
                                    } else {
                                        if (choose != 0) { 5 } else { 6 }
                                    }))
                            );
                            let owners: Value<Map<i32, (Value<i32>, Value<Held>)>> =
                                Rc::new(RefCell::new(Map::new()));
                            let _dtor_owners = DestroyGuard::new(&owners);
                            {
                                temporary!(__tmp_61: Value<Owner > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                {
                                    {
                                        let __args = (<LvalueRef<Const<i32>>>::bind(
                                            ({
                                                Owner::value(LvalueRef::bind(temporary!(
                                                    __tmp_61,
                                                    Owner::constructor_1(__tmp_61.as_pointer())
                                                )))
                                            })
                                            .const_cast(),
                                        ),);
                                        let (__it, __inserted) = Map::try_emplace(
                                            (owners.as_pointer()).bind_lvalue().as_pointer(),
                                            (key),
                                            || {
                                                map_emplace_constructed::<
                                                    Held,
                                                    CxxAllocator<(Value<i32>, Value<Held>)>,
                                                    _,
                                                    _,
                                                >(
                                                    __args
                                                )
                                            },
                                        );
                                        (
                                            Rc::new(RefCell::new(__it)),
                                            Rc::new(RefCell::new(__inserted)),
                                        )
                                    };
                                    value = (({
                                        (*owners.borrow_mut())
                                            .subscript((key), || <Held>::default_constructed())
                                    })
                                    .with(|__s| __s.ptr.clone())
                                    .read())
                                }
                            };
                            assert!((value == 5));
                        }
                        choose.prefix_inc();
                    }
                }
            }
            hit.prefix_inc();
        }
    }
    let move_only: Value<
        Map<
            i32,
            (
                Value<i32>,
                Value<(
                    Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>,
                    Value<i32>,
                )>,
            ),
        >,
    > = Rc::new(RefCell::new(Map::new()));
    let _dtor_move_only = DestroyGuard::new(&move_only);
    let move_new: Value<(
        Value<
            BidirectionalIterator<(
                Value<i32>,
                Value<(
                    Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>,
                    Value<i32>,
                )>,
            )>,
        >,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        temporary!(__tmp_62: Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_63: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __args = (
                <RvalueRef<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>>::bind(
                    temporary!(__tmp_62, ({ make_unique_3(__tmp_62.as_pointer(),) })),
                ),
                <RvalueRef<i32>>::bind(temporary!(__tmp_63 = Rc::new(RefCell::new(7)))),
            );
            let (__it, __inserted) = Map::try_emplace(
                (move_only.as_pointer()).bind_lvalue().as_pointer(),
                (key),
                || {
                    map_emplace_constructed::<
                        (
                            Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>,
                            Value<i32>,
                        ),
                        CxxAllocator<(
                            Value<i32>,
                            Value<(
                                Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>,
                                Value<i32>,
                            )>,
                        )>,
                        _,
                        _,
                    >(__args)
                },
            );
            (
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            )
        }
    }));
    let move_hit: Value<(
        Value<
            BidirectionalIterator<(
                Value<i32>,
                Value<(
                    Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>,
                    Value<i32>,
                )>,
            )>,
        >,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        temporary!(__tmp_64: Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_65: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __args = (
                <RvalueRef<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>>::bind(
                    temporary!(__tmp_64, ({ make_unique_3(__tmp_64.as_pointer(),) })),
                ),
                <RvalueRef<i32>>::bind(temporary!(__tmp_65 = Rc::new(RefCell::new(9)))),
            );
            let (__it, __inserted) = Map::try_emplace(
                (move_only.as_pointer()).bind_lvalue().as_pointer(),
                (key),
                || {
                    map_emplace_constructed::<
                        (
                            Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>,
                            Value<i32>,
                        ),
                        CxxAllocator<(
                            Value<i32>,
                            Value<(
                                Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>,
                                Value<i32>,
                            )>,
                        )>,
                        _,
                        _,
                    >(__args)
                },
            );
            (
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            )
        }
    }));
    assert!(({ (*(*move_new.borrow()).1.borrow()) && (!(*(*move_hit.borrow()).1.borrow())) }));
    assert!(
        ({
            (({
                std_unique_ptr_Noncopy__std_default_delete_Noncopy__::operator_arrow(
                    LvalueRef::bind({
                        (*(*Indirection::indirection(
                            ({ (*move_new.borrow()).0.as_pointer() }).bind_lvalue_const(),
                        )
                        .as_pointer()
                        .upgrade()
                        .deref())
                        .1
                        .borrow())
                        .0
                        .as_pointer()
                    }),
                )
            })
            .with(|__s| __s.n)
                == 5)
                && ((*(*(*Indirection::indirection(
                    ({ (*move_hit.borrow()).0.as_pointer() }).bind_lvalue_const(),
                )
                .as_pointer()
                .upgrade()
                .deref())
                .1
                .borrow())
                .1
                .borrow())
                    == 7)
        })
    );
    let strings: Value<Map<i32, (Value<i32>, Value<Vec<i8>>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_strings = DestroyGuard::new(&strings);
    let text: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"value")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_text = DestroyGuard::new(&text);
    {
        let __args = (Ptr::<i8>::from_string_literal(b"original"),);
        let (__it, __inserted) = Map::try_emplace(
            (strings.as_pointer()).bind_lvalue().as_pointer(),
            (key),
            || {
                map_emplace_constructed::<Vec<i8>, CxxAllocator<(Value<i32>, Value<Vec<i8>>)>, _, _>(
                    __args,
                )
            },
        );
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
    };
    let string_hit: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<Vec<i8>>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        let __args = (<RvalueRef<Vec<i8>>>::bind({
            {
                (*visits_5.with(Value::clone).borrow_mut()).prefix_inc();
                text.as_pointer()
            }
        }),);
        let (__it, __inserted) = Map::try_emplace(
            (strings.as_pointer()).bind_lvalue().as_pointer(),
            (key),
            || {
                map_emplace_constructed::<Vec<i8>, CxxAllocator<(Value<i32>, Value<Vec<i8>>)>, _, _>(
                    __args,
                )
            },
        );
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
    }));
    assert!(
        ({
            ((visits_5.with(|rc| *rc.borrow()) == 3) && (!(*(*string_hit.borrow()).1.borrow())))
                && ((Ptr::<i8>::from_string_literal(b"value")).with_c_str(|__s| {
                    (*text.borrow())[..(*text.borrow()).len().saturating_sub(1)] == *__s
                }))
        })
    );
    key.prefix_inc();
    let string_new: Value<(
        Value<BidirectionalIterator<(Value<i32>, Value<Vec<i8>>)>>,
        Value<bool>,
    )> = Rc::new(RefCell::new({
        let __args = (<RvalueRef<Vec<i8>>>::bind({
            {
                (*visits_5.with(Value::clone).borrow_mut()).prefix_inc();
                text.as_pointer()
            }
        }),);
        let (__it, __inserted) = Map::try_emplace(
            (strings.as_pointer()).bind_lvalue().as_pointer(),
            (key),
            || {
                map_emplace_constructed::<Vec<i8>, CxxAllocator<(Value<i32>, Value<Vec<i8>>)>, _, _>(
                    __args,
                )
            },
        );
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
    }));
    assert!(
        ({
            ((visits_5.with(|rc| *rc.borrow()) == 4) && (*(*string_new.borrow()).1.borrow()))
                && (match ((*Indirection::indirection(
                    ({ (*string_new.borrow()).0.as_pointer() }).bind_lvalue_const(),
                )
                .as_pointer()
                .upgrade()
                .deref())
                .1
                .as_pointer(),)
                {
                    (__tmp_66,) => (Ptr::<i8>::from_string_literal(b"value")).with_c_str(|__s| {
                        (*__tmp_66.upgrade().deref())
                            [..(*__tmp_66.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    }),
                })
        })
    );
    return 0;
}
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(Value<i32>, Value<Self>)>,
        (LvalueRef<i32>, RvalueRef<i32>),
        OrphanRuleMarker,
    > for Item
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<(Value<i32>, Value<Self>)>>,
        p: Ptr<Self>,
        __args: (LvalueRef<i32>, RvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        let a = a.as_pointer();
        let args_2 = args_2.as_pointer();
        let args_3 = args_3.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            Item::constructor_2(
                __p.clone(),
                LvalueRef::bind((args_2).clone()),
                (args_3.read()),
            );
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(Value<i32>, Value<Self>)>,
        (LvalueRef<i32>,),
        OrphanRuleMarker,
    > for Held
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<(Value<i32>, Value<Self>)>>,
        p: Ptr<Self>,
        __args: (LvalueRef<i32>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            Held::constructor_2(__p.clone(), LvalueRef::bind((args).clone()));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(Value<i32>, Value<Self>)>,
        (RvalueRef<i32>,),
        OrphanRuleMarker,
    > for Held
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<(Value<i32>, Value<Self>)>>,
        p: Ptr<Self>,
        __args: (RvalueRef<i32>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            Held::constructor_2(__p.clone(), LvalueRef::bind((args).clone()));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(Value<i32>, Value<Self>)>,
        (Ptr<i32>, RvalueRef<i32>),
        OrphanRuleMarker,
    > for Held
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<(Value<i32>, Value<Self>)>>,
        p: Ptr<Self>,
        __args: (Ptr<i32>, RvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        let a = a.as_pointer();
        let args_3 = args_3.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            Held::constructor_3(__p.clone(), (args_2).clone(), (args_3.read()));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(Value<i32>, Value<Self>)>,
        (LvalueRef<Const<i32>>,),
        OrphanRuleMarker,
    > for Held
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<(Value<i32>, Value<Self>)>>,
        p: Ptr<Self>,
        __args: (LvalueRef<Const<i32>>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.const_cast();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            Held::constructor_2(__p.clone(), LvalueRef::bind((args).clone()));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(
            Value<i32>,
            Value<(
                Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>,
                Value<i32>,
            )>,
        )>,
        (
            RvalueRef<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>,
            RvalueRef<i32>,
        ),
        OrphanRuleMarker,
    >
    for (
        Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>,
        Value<i32>,
    )
{
    fn emplace_construct(
        a: LvalueRef<
            CxxAllocator<(
                Value<i32>,
                Value<(
                    Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>,
                    Value<i32>,
                )>,
            )>,
        >,
        p: Ptr<(
            Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>,
            Value<i32>,
        )>,
        __args: (
            RvalueRef<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>,
            RvalueRef<i32>,
        ),
    ) {
        let (args_2, args_3) = __args;
        let a = a.as_pointer();
        let args_2 = args_2.as_pointer();
        let args_3 = args_3.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<(
                Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__>,
                Value<i32>,
            )>();
            (__p.clone()).write((
                Rc::new(RefCell::new(
                    ({
                        let __v: Value<std_unique_ptr_Noncopy__std_default_delete_Noncopy__> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std_unique_ptr_Noncopy__std_default_delete_Noncopy__::constructor_6(
                            __v.as_pointer(),
                            RvalueRef::bind((args_2).clone()),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    }),
                )),
                Rc::new(RefCell::new((args_3.read()))),
            ));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(Value<i32>, Value<Vec<i8>>)>,
        (Ptr<i8>,),
        OrphanRuleMarker,
    > for Vec<i8>
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>,
        p: Ptr<Vec<i8>>,
        __args: (Ptr<i8>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Vec<i8>>();
            (__p.clone()).write({
                let mut __bytes = (args).to_c_bytes();
                __bytes.push(0);
                __bytes
            });
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(Value<i32>, Value<Vec<i8>>)>,
        (RvalueRef<Vec<i8>>,),
        OrphanRuleMarker,
    > for Vec<i8>
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>,
        p: Ptr<Vec<i8>>,
        __args: (RvalueRef<Vec<i8>>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Vec<i8>>();
            (__p.clone()).write(args.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
            __p
        });
    }
}
impl Constructor<()> for Item {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<()> for Held {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl MoveAssignable for std_unique_ptr_Nested__std_default_delete_Nested__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_Nested__std_default_delete_Nested__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_Noncopy__std_default_delete_Noncopy__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_Noncopy__std_default_delete_Noncopy__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_Temporary__std_default_delete_Temporary__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_Temporary__std_default_delete_Temporary__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____ { fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_unique_ptr_std_unique_ptr_Temporary__std_default_delete_Temporary____std_default_delete_std_unique_ptr_Temporary__std_default_delete_Temporary____::move_assign is never defined") } }
pub fn __cpp2rust_init_globals() {
    let _ = made_4.with(|_| ());
    let _ = visits_5.with(|_| ());
    let _ = temporary_calls_8.with(|_| ());
    let _ = global_values_11.with(|_| ());
    let _ = global_key_12.with(|_| ());
    let _ = conditional_key_13.with(|_| ());
    let _ = owned_key_14.with(|_| ());
    let _ = global_a_15.with(|_| ());
    let _ = global_b_16.with(|_| ());
    let _ = global_choose_17.with(|_| ());
    let _ = global_temporary_18.with(|_| ());
    let _ = global_conditional_19.with(|_| ());
    let _ = global_owned_20.with(|_| ());
}
