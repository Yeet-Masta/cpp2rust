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
pub struct std_default_delete_int_ {}
impl std_default_delete_int_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<i32>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((::std::mem::size_of::<i32>() > 0_usize), "sizeof(T) > 0");;
        p.delete();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_SafePointer_ {}
impl std_default_delete_SafePointer_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<SafePointer>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((8usize > 0_usize), "sizeof(T) > 0");;
        {
            let __p = (p).clone();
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
pub struct std_default_delete_Pair_ {}
impl std_default_delete_Pair_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<Pair>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((8usize > 0_usize), "sizeof(T) > 0");;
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
pub struct std_default_delete_Pairarrarr_ {}
impl std_default_delete_Pairarrarr_ {
    pub fn operator_call_3_struct_Pair(this: LvalueRef<Const<Self>>, mut p: Ptr<Pair>) {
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
pub struct std_default_delete_std_basic_string_char_arrarr_ {}
impl std_default_delete_std_basic_string_char_arrarr_ {
    pub fn operator_call_3_class_std_basic_string_char_(
        this: LvalueRef<Const<Self>>,
        mut p: Ptr<Vec<i8>>,
    ) {
        let this = this.const_cast();
        const _: () = assert!((32usize > 0_usize), "sizeof(T) > 0");;
        {
            let __p = (p).clone();
            if !__p.is_null() {
                for __i in (0..__p.len()).rev() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p.offset(__i as isize)));
                }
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
pub struct std_default_delete_Point_ {}
impl std_default_delete_Point_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<Point>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((16usize > 0_usize), "sizeof(T) > 0");;
        p.delete();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_SelfPointer_ {}
impl std_default_delete_SelfPointer_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<SelfPointer>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((8usize > 0_usize), "sizeof(T) > 0");;
        p.delete();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_Incremented_ {}
impl std_default_delete_Incremented_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<Incremented>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((4usize > 0_usize), "sizeof(T) > 0");;
        p.delete();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_MoveCounter_ {}
impl std_default_delete_MoveCounter_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<MoveCounter>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((4usize > 0_usize), "sizeof(T) > 0");;
        p.delete();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_Text_ {}
impl std_default_delete_Text_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<Text>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((1usize > 0_usize), "sizeof(T) > 0");;
        p.delete();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_unsigned_long_ {}
impl std_default_delete_unsigned_long_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<u64>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((::std::mem::size_of::<u64>() > 0_usize), "sizeof(T) > 0");;
        p.delete();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_DestroyCounter_ {}
impl std_default_delete_DestroyCounter_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<DestroyCounter>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((8usize > 0_usize), "sizeof(T) > 0");;
        {
            let __p = (p).clone();
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<i32>,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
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
pub struct std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<i32>,
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<i32>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_int_> =
            Rc::new(RefCell::new(<std_default_delete_int_>::default()));
        std_default_delete_int_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
    pub fn __reset(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        let mut old: Ptr<i32> = field!(this, pointer_).cloned();
        field!(this, pointer_).write((p).clone());
        if !((old).is_null()) {
            ({
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(this.clone()),
                    (old).clone(),
                )
            });
        }
    }
    pub fn __assign_8_int_ptr_struct_std_default_delete_int__1(
        this: LvalueRef<Self>,
        mut p: Ptr<i32>,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
    ) {
        let this = this.as_pointer();
        let _a1 = _a1.as_pointer();
        ({
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__reset(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        });
    }
}
impl Default for std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    fn default() -> Self {
        {
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
                pointer_: Ptr::<i32>::null(),
            }
        }
    }
}
impl std___unique_ptr_data_SafePointer_ptr__std_default_delete_SafePointer___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<SafePointer>,
        _a1: LvalueRef<
            std___unique_ptr_data_SafePointer_ptr__std_default_delete_SafePointer___true_,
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
pub struct std___unique_ptr_data_SafePointer_ptr__std_default_delete_SafePointer___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<SafePointer>,
}
impl std___unique_ptr_data_SafePointer_ptr__std_default_delete_SafePointer___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<SafePointer>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<SafePointer>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_SafePointer_> =
            Rc::new(RefCell::new(<std_default_delete_SafePointer_>::default()));
        std_default_delete_SafePointer_::operator_call(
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
pub struct std___unique_ptr_data_Pair_ptr__std_default_delete_Pair___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Pair>,
}
impl std___unique_ptr_data_Pair_ptr__std_default_delete_Pair___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<Pair>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Pair>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_Pair_> =
            Rc::new(RefCell::new(<std_default_delete_Pair_>::default()));
        std_default_delete_Pair_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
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
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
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
    pub fn __reset(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        let mut old: Ptr<i32> = field!(this, pointer_).cloned();
        field!(this, pointer_).write((p).clone());
        if !((old).is_null()) {
            ({
                std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_::__destroy(
                    LvalueRef::bind(this.clone()),
                    (old).clone(),
                )
            });
        }
    }
}
impl Default for std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_ {
    fn default() -> Self {
        {
            std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_ {
                pointer_: Ptr::<i32>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_Pair_ptr__std_default_delete_Pairarrarr___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Pair>,
}
impl std___unique_ptr_data_Pair_ptr__std_default_delete_Pairarrarr___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<Pair>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Pair>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_Pairarrarr_> =
            Rc::new(RefCell::new(<std_default_delete_Pairarrarr_>::default()));
        std_default_delete_Pairarrarr_::operator_call_3_struct_Pair(
            LvalueRef::bind(deleter.as_pointer()),
            (p).clone(),
        );
    }
    pub fn __reset(this: LvalueRef<Self>, mut p: Ptr<Pair>) {
        let this = this.as_pointer();
        let mut old: Ptr<Pair> = field!(this, pointer_).cloned();
        field!(this, pointer_).write((p).clone());
        if !((old).is_null()) {
            ({
                std___unique_ptr_data_Pair_ptr__std_default_delete_Pairarrarr___true_::__destroy(
                    LvalueRef::bind(this.clone()),
                    (old).clone(),
                )
            });
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_std_basic_string_char__ptr__std_default_delete_std_basic_string_char_arrarr___true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Vec<i8>>,
}
impl std___unique_ptr_data_std_basic_string_char__ptr__std_default_delete_std_basic_string_char_arrarr___true_ { pub  fn constructor_2(this: Ptr<Self>, mut p: Ptr< Vec<i8> > , ) { field!(this, pointer_).write((p ).clone() ); } pub fn __destroy ( this: LvalueRef<Self> , mut p : Ptr< Vec<i8> > , ) { let this = this.as_pointer(); let deleter : Value<std_default_delete_std_basic_string_char_arrarr_ > = Rc::new(RefCell::new(<std_default_delete_std_basic_string_char_arrarr_ >::default() )) ;
;
;
std_default_delete_std_basic_string_char_arrarr_ :: operator_call_3_class_std_basic_string_char_ ( LvalueRef::bind(deleter .as_pointer() ) , (p ).clone() , ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_Point_ptr__std_default_delete_Point___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Point>,
}
impl std___unique_ptr_data_Point_ptr__std_default_delete_Point___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<Point>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Point>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_Point_> =
            Rc::new(RefCell::new(<std_default_delete_Point_>::default()));
        std_default_delete_Point_::operator_call(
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
pub struct std___unique_ptr_data_SelfPointer_ptr__std_default_delete_SelfPointer___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<SelfPointer>,
}
impl std___unique_ptr_data_SelfPointer_ptr__std_default_delete_SelfPointer___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<SelfPointer>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<SelfPointer>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_SelfPointer_> =
            Rc::new(RefCell::new(<std_default_delete_SelfPointer_>::default()));
        std_default_delete_SelfPointer_::operator_call(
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
pub struct std___unique_ptr_data_Incremented_ptr__std_default_delete_Incremented___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Incremented>,
}
impl std___unique_ptr_data_Incremented_ptr__std_default_delete_Incremented___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<Incremented>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Incremented>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_Incremented_> =
            Rc::new(RefCell::new(<std_default_delete_Incremented_>::default()));
        std_default_delete_Incremented_::operator_call(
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
pub struct std___unique_ptr_data_MoveCounter_ptr__std_default_delete_MoveCounter___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<MoveCounter>,
}
impl std___unique_ptr_data_MoveCounter_ptr__std_default_delete_MoveCounter___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<MoveCounter>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<MoveCounter>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_MoveCounter_> =
            Rc::new(RefCell::new(<std_default_delete_MoveCounter_>::default()));
        std_default_delete_MoveCounter_::operator_call(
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
pub struct std___unique_ptr_data_Text_ptr__std_default_delete_Text___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Text>,
}
impl std___unique_ptr_data_Text_ptr__std_default_delete_Text___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<Text>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Text>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_Text_> =
            Rc::new(RefCell::new(<std_default_delete_Text_>::default()));
        std_default_delete_Text_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<u64>,
}
impl std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<u64>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<u64>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_unsigned_long_> =
            Rc::new(RefCell::new(<std_default_delete_unsigned_long_>::default()));
        std_default_delete_unsigned_long_::operator_call(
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
pub struct std___unique_ptr_data_DestroyCounter_ptr__std_default_delete_DestroyCounter___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<DestroyCounter>,
}
impl std___unique_ptr_data_DestroyCounter_ptr__std_default_delete_DestroyCounter___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<DestroyCounter>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<DestroyCounter>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_DestroyCounter_> =
            Rc::new(RefCell::new(<std_default_delete_DestroyCounter_>::default()));
        std_default_delete_DestroyCounter_::operator_call(
            LvalueRef::bind(deleter.as_pointer()),
            (p).clone(),
        );
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn constructor_1_1(this: Ptr<Self>) {
        field!(this, data_)
            .write(<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>::default());
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn constructor_3_2(this: Ptr<Self>, mut p: Ptr<i32>) {
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_int__std_default_delete_int__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_int_ptr__std_default_delete_int___true_,
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_4_1(
            field_ptr!(this, data_),
            ({
                std_unique_ptr_int__std_default_delete_int__::release(LvalueRef::bind(
                    (other).clone(),
                ))
            }),
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(field!(this, data_), pointer_).cloned());
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((field!(field!(this, data_), pointer_).cloned()).is_null());
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        let mut p: Ptr<i32> = field!(field!(this, data_), pointer_).cloned();
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
        return p;
    }
    pub fn reset(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        ({
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__reset(
                LvalueRef::bind(field_ptr!(this, data_)),
                (p).clone(),
            )
        });
    }
}
impl Destructible for std_unique_ptr_int__std_default_delete_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            ({
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    field!(field!(this, data_), pointer_).cloned(),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
    }
}
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        ({
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__assign_8_int_ptr_struct_std_default_delete_int__1 ( LvalueRef::bind(field_ptr!(this , data_) ) , ( { std_unique_ptr_int__std_default_delete_int__::release ( LvalueRef::bind((other ).clone()) , ) } ) , LvalueRef ::bind ( field_ptr!(other , data_) ) , )
        });
        return LvalueRef::bind((this).clone());
    }
}
impl std_unique_ptr_SafePointer__std_default_delete_SafePointer__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<SafePointer>) {
        std___unique_ptr_data_SafePointer_ptr__std_default_delete_SafePointer___true_::constructor_2(field_ptr!(this, data_), (p ).clone() ) ;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_SafePointer__std_default_delete_SafePointer__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_SafePointer_ptr__std_default_delete_SafePointer___true_,
}
impl std_unique_ptr_SafePointer__std_default_delete_SafePointer__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_SafePointer__std_default_delete_SafePointer__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_SafePointer_ptr__std_default_delete_SafePointer___true_::constructor_4_1(field_ptr!(this, data_), ( { std_unique_ptr_SafePointer__std_default_delete_SafePointer__::release ( LvalueRef::bind((other ).clone()) , ) } ) , LvalueRef::bind(field_ptr!(other , data_) ), TrueType ) ;
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<SafePointer> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(field!(this, data_), pointer_).cloned());
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<SafePointer> {
        let this = this.as_pointer();
        let mut p: Ptr<SafePointer> = field!(field!(this, data_), pointer_).cloned();
        field!(field!(this, data_), pointer_).write(Ptr::<SafePointer>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_SafePointer__std_default_delete_SafePointer__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            ({
                std___unique_ptr_data_SafePointer_ptr__std_default_delete_SafePointer___true_::__destroy ( LvalueRef::bind(field_ptr!(this , data_) ) , field!(field!(this , data_), pointer_).cloned() , )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<SafePointer>::null());
    }
}
impl std_unique_ptr_Pair__std_default_delete_Pair__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Pair>) {
        std___unique_ptr_data_Pair_ptr__std_default_delete_Pair___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_Pair__std_default_delete_Pair__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_Pair_ptr__std_default_delete_Pair___true_,
}
impl std_unique_ptr_Pair__std_default_delete_Pair__ {
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Pair> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(field!(this, data_), pointer_).cloned());
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Pair> {
        let this = this.const_cast();
        return field!(field!(this, data_), pointer_).cloned();
    }
}
impl Destructible for std_unique_ptr_Pair__std_default_delete_Pair__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            ({
                std___unique_ptr_data_Pair_ptr__std_default_delete_Pair___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    field!(field!(this, data_), pointer_).cloned(),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Pair>::null());
    }
}
impl std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    pub fn constructor_1_1(this: Ptr<Self>) {
        field!(this, data_).write(
            <std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_>::default(),
        );
    }
}
impl std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    pub fn constructor_3_2(this: Ptr<Self>, mut p: Ptr<i32>) {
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
    pub fn operator_index(this: LvalueRef<Const<Self>>, mut i: usize) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(
            field!(field!(this, data_), pointer_)
                .cloned()
                .offset((i) as isize),
        );
    }
    pub fn get(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return field!(field!(this, data_), pointer_).cloned();
    }
    pub fn reset_20_int_ptr_void(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        ({
            std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_::__reset(
                LvalueRef::bind(field_ptr!(this, data_)),
                (p).clone(),
            )
        });
    }
}
impl Destructible for std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            ({
                std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    field!(field!(this, data_), pointer_).cloned(),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
    }
}
impl std_unique_ptr_Pairarrarr__std_default_delete_Pairarrarr__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Pair>) {
        std___unique_ptr_data_Pair_ptr__std_default_delete_Pairarrarr___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_Pairarrarr__std_default_delete_Pairarrarr__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_Pair_ptr__std_default_delete_Pairarrarr___true_,
}
impl std_unique_ptr_Pairarrarr__std_default_delete_Pairarrarr__ {
    pub fn operator_index(this: LvalueRef<Const<Self>>, mut i: usize) -> LvalueRef<Pair> {
        let this = this.const_cast();
        return LvalueRef::bind(
            field!(field!(this, data_), pointer_)
                .cloned()
                .offset((i) as isize),
        );
    }
    pub fn get(this: LvalueRef<Const<Self>>) -> Ptr<Pair> {
        let this = this.const_cast();
        return field!(field!(this, data_), pointer_).cloned();
    }
    pub fn reset_20_struct_Pair_ptr_void(this: LvalueRef<Self>, mut p: Ptr<Pair>) {
        let this = this.as_pointer();
        ({
            std___unique_ptr_data_Pair_ptr__std_default_delete_Pairarrarr___true_::__reset(
                LvalueRef::bind(field_ptr!(this, data_)),
                (p).clone(),
            )
        });
    }
}
impl Destructible for std_unique_ptr_Pairarrarr__std_default_delete_Pairarrarr__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            ({
                std___unique_ptr_data_Pair_ptr__std_default_delete_Pairarrarr___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    field!(field!(this, data_), pointer_).cloned(),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Pair>::null());
    }
}
impl
    std_unique_ptr_std_basic_string_char_arrarr__std_default_delete_std_basic_string_char_arrarr__
{
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Vec<i8>>) {
        std___unique_ptr_data_std_basic_string_char__ptr__std_default_delete_std_basic_string_char_arrarr___true_::constructor_2(field_ptr!(this, data_), (p ).clone() ) ;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_std_basic_string_char_arrarr__std_default_delete_std_basic_string_char_arrarr__ { #[offset(0)] #[byte_size(8)] data_ : std___unique_ptr_data_std_basic_string_char__ptr__std_default_delete_std_basic_string_char_arrarr___true_ , }
impl
    std_unique_ptr_std_basic_string_char_arrarr__std_default_delete_std_basic_string_char_arrarr__
{
    pub fn operator_index(this: LvalueRef<Const<Self>>, mut i: usize) -> LvalueRef<Vec<i8>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            field!(field!(this, data_), pointer_)
                .cloned()
                .offset((i) as isize),
        );
    }
}
impl Destructible for std_unique_ptr_std_basic_string_char_arrarr__std_default_delete_std_basic_string_char_arrarr__ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(field!(this , data_), pointer_).cloned() ).is_null() ) { ( { std___unique_ptr_data_std_basic_string_char__ptr__std_default_delete_std_basic_string_char_arrarr___true_::__destroy ( LvalueRef::bind(field_ptr!(this , data_) ) , field!(field!(this , data_), pointer_).cloned() , ) } ) ;
} field!(field!(this , data_), pointer_) .write( Ptr::<Vec<i8>>::null() ) ;
} }
impl std_unique_ptr_Point__std_default_delete_Point__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Point>) {
        std___unique_ptr_data_Point_ptr__std_default_delete_Point___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_Point__std_default_delete_Point__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_Point_ptr__std_default_delete_Point___true_,
}
impl std_unique_ptr_Point__std_default_delete_Point__ {
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Point> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(field!(this, data_), pointer_).cloned());
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Point> {
        let this = this.const_cast();
        return field!(field!(this, data_), pointer_).cloned();
    }
}
impl Destructible for std_unique_ptr_Point__std_default_delete_Point__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            ({
                std___unique_ptr_data_Point_ptr__std_default_delete_Point___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    field!(field!(this, data_), pointer_).cloned(),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Point>::null());
    }
}
impl std_unique_ptr_SelfPointer__std_default_delete_SelfPointer__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<SelfPointer>) {
        std___unique_ptr_data_SelfPointer_ptr__std_default_delete_SelfPointer___true_::constructor_2(field_ptr!(this, data_), (p ).clone() ) ;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_SelfPointer__std_default_delete_SelfPointer__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_SelfPointer_ptr__std_default_delete_SelfPointer___true_,
}
impl std_unique_ptr_SelfPointer__std_default_delete_SelfPointer__ {
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<SelfPointer> {
        let this = this.const_cast();
        return field!(field!(this, data_), pointer_).cloned();
    }
    pub fn get(this: LvalueRef<Const<Self>>) -> Ptr<SelfPointer> {
        let this = this.const_cast();
        return field!(field!(this, data_), pointer_).cloned();
    }
}
impl Destructible for std_unique_ptr_SelfPointer__std_default_delete_SelfPointer__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            ({
                std___unique_ptr_data_SelfPointer_ptr__std_default_delete_SelfPointer___true_::__destroy ( LvalueRef::bind(field_ptr!(this , data_) ) , field!(field!(this , data_), pointer_).cloned() , )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<SelfPointer>::null());
    }
}
impl std_unique_ptr_Incremented__std_default_delete_Incremented__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Incremented>) {
        std___unique_ptr_data_Incremented_ptr__std_default_delete_Incremented___true_::constructor_2(field_ptr!(this, data_), (p ).clone() ) ;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_Incremented__std_default_delete_Incremented__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_Incremented_ptr__std_default_delete_Incremented___true_,
}
impl std_unique_ptr_Incremented__std_default_delete_Incremented__ {
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Incremented> {
        let this = this.const_cast();
        return field!(field!(this, data_), pointer_).cloned();
    }
}
impl Destructible for std_unique_ptr_Incremented__std_default_delete_Incremented__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            ({
                std___unique_ptr_data_Incremented_ptr__std_default_delete_Incremented___true_::__destroy ( LvalueRef::bind(field_ptr!(this , data_) ) , field!(field!(this , data_), pointer_).cloned() , )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Incremented>::null());
    }
}
impl std_unique_ptr_MoveCounter__std_default_delete_MoveCounter__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<MoveCounter>) {
        std___unique_ptr_data_MoveCounter_ptr__std_default_delete_MoveCounter___true_::constructor_2(field_ptr!(this, data_), (p ).clone() ) ;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_MoveCounter__std_default_delete_MoveCounter__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_MoveCounter_ptr__std_default_delete_MoveCounter___true_,
}
impl std_unique_ptr_MoveCounter__std_default_delete_MoveCounter__ {
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<MoveCounter> {
        let this = this.const_cast();
        return field!(field!(this, data_), pointer_).cloned();
    }
}
impl Destructible for std_unique_ptr_MoveCounter__std_default_delete_MoveCounter__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            ({
                std___unique_ptr_data_MoveCounter_ptr__std_default_delete_MoveCounter___true_::__destroy ( LvalueRef::bind(field_ptr!(this , data_) ) , field!(field!(this , data_), pointer_).cloned() , )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<MoveCounter>::null());
    }
}
impl std_unique_ptr_Text__std_default_delete_Text__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Text>) {
        std___unique_ptr_data_Text_ptr__std_default_delete_Text___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_Text__std_default_delete_Text__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_Text_ptr__std_default_delete_Text___true_,
}
impl std_unique_ptr_Text__std_default_delete_Text__ {
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Text> {
        let this = this.const_cast();
        return field!(field!(this, data_), pointer_).cloned();
    }
}
impl Destructible for std_unique_ptr_Text__std_default_delete_Text__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            ({
                std___unique_ptr_data_Text_ptr__std_default_delete_Text___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    field!(field!(this, data_), pointer_).cloned(),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Text>::null());
    }
}
impl std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<u64>) {
        std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_::constructor_2(field_ptr!(this, data_), (p ).clone() ) ;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_,
}
impl std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__ {
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<u64> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(field!(this, data_), pointer_).cloned());
    }
}
impl Destructible for std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            ({
                std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_::__destroy ( LvalueRef::bind(field_ptr!(this , data_) ) , field!(field!(this , data_), pointer_).cloned() , )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<u64>::null());
    }
}
impl std_unique_ptr_DestroyCounter__std_default_delete_DestroyCounter__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<DestroyCounter>) {
        std___unique_ptr_data_DestroyCounter_ptr__std_default_delete_DestroyCounter___true_::constructor_2(field_ptr!(this, data_), (p ).clone() ) ;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_DestroyCounter__std_default_delete_DestroyCounter__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_DestroyCounter_ptr__std_default_delete_DestroyCounter___true_,
}
impl std_unique_ptr_DestroyCounter__std_default_delete_DestroyCounter__ {
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<DestroyCounter> {
        let this = this.const_cast();
        return field!(field!(this, data_), pointer_).cloned();
    }
}
impl Destructible for std_unique_ptr_DestroyCounter__std_default_delete_DestroyCounter__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            ({
                std___unique_ptr_data_DestroyCounter_ptr__std_default_delete_DestroyCounter___true_::__destroy ( LvalueRef::bind(field_ptr!(this , data_) ) , field!(field!(this , data_), pointer_).cloned() , )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<DestroyCounter>::null());
    }
}
pub fn operator_eq_0(
    p: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
    mut _a1: AnyPtr,
) -> bool {
    let p = p.const_cast();
    return !({
        std_unique_ptr_int__std_default_delete_int__::to_bool(LvalueRef::bind((p).clone()))
    });
}
pub fn make_unique_1(
    __return: Ptr<std_unique_ptr_int__std_default_delete_int__>,
    args: RvalueRef<i32>,
) {
    let args = args.as_pointer();
    std_unique_ptr_int__std_default_delete_int__::constructor_3_2(
        __return.clone(),
        Ptr::alloc((args.read())),
    );
    return;
}
pub fn make_unique_2(
    __return: Ptr<std_unique_ptr_Pair__std_default_delete_Pair__>,
    args: RvalueRef<Pair>,
) {
    let args = args.as_pointer();
    std_unique_ptr_Pair__std_default_delete_Pair__::constructor_3_1(__return.clone(), {
        Ptr::alloc((*args.upgrade().deref()))
    });
    return;
}
pub fn make_unique_3(
    __return: Ptr<std_unique_ptr_Point__std_default_delete_Point__>,
    args_0: RvalueRef<i32>,
    args_1: RvalueRef<i32>,
) {
    let args_0 = args_0.as_pointer();
    let args_1 = args_1.as_pointer();
    std_unique_ptr_Point__std_default_delete_Point__::constructor_3_1(__return.clone(), {
        let __p = Ptr::alloc(<Point as ZeroInitialization>::zero_init());
        Point::constructor_1(__p.clone(), (args_0.read()), (args_1.read()));
        __p
    });
    return;
}
pub fn make_unique_4(
    __return: Ptr<std_unique_ptr_Point__std_default_delete_Point__>,
    args_0: LvalueRef<i32>,
    args_1: LvalueRef<i32>,
) {
    let args_0 = args_0.as_pointer();
    let args_1 = args_1.as_pointer();
    std_unique_ptr_Point__std_default_delete_Point__::constructor_3_1(__return.clone(), {
        let __p = Ptr::alloc(<Point as ZeroInitialization>::zero_init());
        Point::constructor_1(__p.clone(), (args_0.read()), (args_1.read()));
        __p
    });
    return;
}
pub fn make_unique_5(
    __return: Ptr<std_unique_ptr_Point__std_default_delete_Point__>,
    args: LvalueRef<Point>,
) {
    let args = args.as_pointer();
    std_unique_ptr_Point__std_default_delete_Point__::constructor_3_1(__return.clone(), {
        Ptr::alloc((*args.upgrade().deref()))
    });
    return;
}
pub fn make_unique_6(
    __return: Ptr<std_unique_ptr_Point__std_default_delete_Point__>,
    args_0: LvalueRef<i32>,
    args_1: RvalueRef<i32>,
) {
    let args_0 = args_0.as_pointer();
    let args_1 = args_1.as_pointer();
    std_unique_ptr_Point__std_default_delete_Point__::constructor_3_1(__return.clone(), {
        let __p = Ptr::alloc(<Point as ZeroInitialization>::zero_init());
        Point::constructor_1(__p.clone(), (args_0.read()), (args_1.read()));
        __p
    });
    return;
}
pub fn make_unique_7(
    __return: Ptr<std_unique_ptr_SelfPointer__std_default_delete_SelfPointer__>,
    args: RvalueRef<i32>,
) {
    let args = args.as_pointer();
    std_unique_ptr_SelfPointer__std_default_delete_SelfPointer__::constructor_3_1(
        __return.clone(),
        {
            let __p = Ptr::alloc(<SelfPointer as ZeroInitialization>::zero_init());
            SelfPointer::constructor_1(__p.clone(), (args.read()));
            __p
        },
    );
    return;
}
pub fn make_unique_8(
    __return: Ptr<std_unique_ptr_Incremented__std_default_delete_Incremented__>,
    args: RvalueRef<i32>,
) {
    let args = args.as_pointer();
    std_unique_ptr_Incremented__std_default_delete_Incremented__::constructor_3_1(
        __return.clone(),
        {
            let __p = Ptr::alloc(<Incremented as ZeroInitialization>::zero_init());
            Incremented::constructor_1(__p.clone(), (args.read()));
            __p
        },
    );
    return;
}
pub fn make_unique_9(
    __return: Ptr<std_unique_ptr_MoveCounter__std_default_delete_MoveCounter__>,
    args: RvalueRef<i32>,
) {
    let args = args.as_pointer();
    std_unique_ptr_MoveCounter__std_default_delete_MoveCounter__::constructor_3_1(
        __return.clone(),
        {
            let __p = Ptr::alloc(<MoveCounter as ZeroInitialization>::zero_init());
            MoveCounter::constructor_1(__p.clone(), (args.read()));
            __p
        },
    );
    return;
}
pub fn make_unique_10(
    __return: Ptr<std_unique_ptr_MoveCounter__std_default_delete_MoveCounter__>,
    args: RvalueRef<MoveCounter>,
) {
    let args = args.as_pointer();
    std_unique_ptr_MoveCounter__std_default_delete_MoveCounter__::constructor_3_1(
        __return.clone(),
        {
            let __p = Ptr::alloc(<MoveCounter as ZeroInitialization>::zero_init());
            MoveCounter::constructor_2(__p.clone(), RvalueRef::bind((args).clone()));
            __p
        },
    );
    return;
}
pub fn make_unique_11(
    __return: Ptr<std_unique_ptr_Text__std_default_delete_Text__>,
    args: LvalueRef<Ptr<i8>>,
) {
    let args = args.as_pointer();
    std_unique_ptr_Text__std_default_delete_Text__::constructor_3_1(__return.clone(), {
        let __p = Ptr::alloc(<Text as ZeroInitialization>::zero_init());
        Text::constructor_1(__p.clone(), (args.read()));
        __p
    });
    return;
}
pub fn make_unique_12(
    __return: Ptr<std_unique_ptr_Text__std_default_delete_Text__>,
    args: LvalueRef<Ptr<i8>>,
) {
    let args = args.as_pointer();
    std_unique_ptr_Text__std_default_delete_Text__::constructor_3_1(__return.clone(), {
        let __p = Ptr::alloc(<Text as ZeroInitialization>::zero_init());
        Text::constructor_2(__p.clone(), (args.read()));
        __p
    });
    return;
}
pub fn make_unique_13(
    __return: Ptr<std_unique_ptr_Point__std_default_delete_Point__>,
    args_0: LvalueRef<u64>,
    args_1: LvalueRef<u64>,
) {
    let args_0 = args_0.as_pointer();
    let args_1 = args_1.as_pointer();
    std_unique_ptr_Point__std_default_delete_Point__::constructor_3_1(__return.clone(), {
        let __p = Ptr::alloc(<Point as ZeroInitialization>::zero_init());
        Point::constructor_1(
            __p.clone(),
            ((args_0.read()) as i32),
            ((args_1.read()) as i32),
        );
        __p
    });
    return;
}
pub fn make_unique_14(
    __return: Ptr<std_unique_ptr_MoveCounter__std_default_delete_MoveCounter__>,
    args: LvalueRef<u64>,
) {
    let args = args.as_pointer();
    std_unique_ptr_MoveCounter__std_default_delete_MoveCounter__::constructor_3_1(
        __return.clone(),
        {
            let __p = Ptr::alloc(<MoveCounter as ZeroInitialization>::zero_init());
            MoveCounter::constructor_1(__p.clone(), ((args.read()) as i32));
            __p
        },
    );
    return;
}
pub fn make_unique_15(
    __return: Ptr<std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__>,
    args: LvalueRef<u64>,
) {
    let args = args.as_pointer();
    std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__::constructor_3_1(
        __return.clone(),
        Ptr::alloc((args.read())),
    );
    return;
}
pub fn make_unique_16(
    __return: Ptr<std_unique_ptr_DestroyCounter__std_default_delete_DestroyCounter__>,
    args: RvalueRef<Ptr<i32>>,
) {
    let args = args.as_pointer();
    std_unique_ptr_DestroyCounter__std_default_delete_DestroyCounter__::constructor_3_1(
        __return.clone(),
        {
            let __p = Ptr::alloc(<DestroyCounter as ZeroInitialization>::zero_init());
            DestroyCounter::constructor_1(__p.clone(), (args.read()));
            __p
        },
    );
    return;
}
pub fn make_unique_17(
    __return: Ptr<std_unique_ptr_SafePointer__std_default_delete_SafePointer__>,
    args: RvalueRef<SafePointer>,
) {
    let args = args.as_pointer();
    std_unique_ptr_SafePointer__std_default_delete_SafePointer__::constructor_3_1(
        __return.clone(),
        {
            let __p = Ptr::alloc(<SafePointer as ZeroInitialization>::zero_init());
            SafePointer::constructor_3(__p.clone(), RvalueRef::bind((args).clone()));
            __p
        },
    );
    return;
}
pub fn make_unique_18(
    __return: Ptr<std_unique_ptr_Pairarrarr__std_default_delete_Pairarrarr__>,
    mut size: usize,
) {
    std_unique_ptr_Pairarrarr__std_default_delete_Pairarrarr__::constructor_3_1(
        __return.clone(),
        Ptr::alloc_array(
            (0..size)
                .map(|_| <Pair>::default())
                .collect::<Box<[Pair]>>(),
        ),
    );
    return;
}
pub fn make_unique_19(
    __return: Ptr< std_unique_ptr_std_basic_string_char_arrarr__std_default_delete_std_basic_string_char_arrarr__ >,
    mut size: usize,
) {
    std_unique_ptr_std_basic_string_char_arrarr__std_default_delete_std_basic_string_char_arrarr__::constructor_3_1(__return.clone(), Ptr::alloc_array((0..size ).map(|_| vec![0]).collect::<Box<[Vec<i8> ]>>()) ) ;
    return;
}
pub fn make_unique_20(
    __return: Ptr<std_unique_ptr_intarrarr__std_default_delete_intarrarr__>,
    mut size: usize,
) {
    std_unique_ptr_intarrarr__std_default_delete_intarrarr__::constructor_3_2(
        __return.clone(),
        Ptr::alloc_array((0..size).map(|_| 0_i32).collect::<Box<[i32]>>()),
    );
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(8)]
pub struct SafePointer {
    #[offset(0)]
    #[byte_size(8)]
    pub ptr: std_unique_ptr_int__std_default_delete_int__,
}
impl SafePointer {
    pub fn inc(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
                field_ptr!(this, ptr),
            ))
        })
        .as_pointer()
        .with_mut(|__v| {
            __v.prefix_inc();
        });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<SafePointer>) {
        let _a0 = _a0.as_pointer();
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            field_ptr!(this, ptr),
            RvalueRef::bind(field_ptr!(_a0, ptr)),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_unique_ptr_int__std_default_delete_int__::constructor_1_1(field_ptr!(this, ptr));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Pair {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
impl Pair {
    pub fn inc(this: LvalueRef<Self>, mut k: i32) {
        let this = this.as_pointer();
        {
            field!(this, x).with_mut(|__v| *__v = *__v + k)
        };
        {
            field!(this, y).with_mut(|__v| *__v = *__v + k)
        };
    }
}
pub fn DoStuffWithSafePointer_21(
    safe_ptr: LvalueRef<std_unique_ptr_SafePointer__std_default_delete_SafePointer__>,
) {
    let safe_ptr = safe_ptr.as_pointer();
    object!(x1, (std_unique_ptr_int__std_default_delete_int__), |x1| {
        temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_0 = Rc::new(RefCell::new(0)));
            make_unique_1(x1.clone(), RvalueRef::bind(__tmp_0.as_pointer()))
        })
    });
    object!(x2, (std_unique_ptr_int__std_default_delete_int__), |x2| {
        temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_1 = Rc::new(RefCell::new(0)));
            make_unique_1(x2.clone(), RvalueRef::bind(__tmp_1.as_pointer()))
        })
    });
    ({
        std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
            x2.as_pointer(),
        ))
    })
    .as_pointer()
    .write(1);
    assign!(x1 = RvalueRef(x2));
    let mut raw_ptr1: Ptr<i32> = (({
        std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
            x1.as_pointer(),
        ))
    })
    .as_pointer());
    raw_ptr1.with_mut(|__v| {
        __v.prefix_inc();
    });
    assign!(
        *field_ptr!(
            (({
                std_unique_ptr_SafePointer__std_default_delete_SafePointer__::operator_deref(
                    LvalueRef::bind((safe_ptr).clone()),
                )
            })
            .as_pointer()),
            ptr
        ) = RvalueRef(x1)
    );
    ({
        SafePointer::inc(LvalueRef::bind(
            (({
                std_unique_ptr_SafePointer__std_default_delete_SafePointer__::operator_deref(
                    LvalueRef::bind((safe_ptr).clone()),
                )
            })
            .as_pointer()),
        ))
    });
    ({
        SafePointer::inc(LvalueRef::bind(
            (({
                std_unique_ptr_SafePointer__std_default_delete_SafePointer__::operator_deref(
                    LvalueRef::bind((safe_ptr).clone()),
                )
            })
            .as_pointer()),
        ))
    });
    object!(x3, (std_unique_ptr_int__std_default_delete_int__), |x3| {
        temporary!(__tmp_2: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_2 = Rc::new(RefCell::new(10)));
            make_unique_1(x3.clone(), RvalueRef::bind(__tmp_2.as_pointer()))
        })
    });
    object!(x4, (std_unique_ptr_int__std_default_delete_int__), |x4| {
        temporary!(__tmp_3: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_3 = Rc::new(RefCell::new(20)));
            make_unique_1(x4.clone(), RvalueRef::bind(__tmp_3.as_pointer()))
        })
    });
    let __rhs = ((({
        std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
            x3.as_pointer(),
        ))
    })
    .as_pointer()
    .read())
        + (({
            std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
                x4.as_pointer(),
            ))
        })
        .as_pointer()
        .read()));
    ({
        std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
            x3.as_pointer(),
        ))
    })
    .as_pointer()
    .write(__rhs);
    assign!(x4 = RvalueRef(x3));
    let mut raw_ptr2: Ptr<i32> = (({
        std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
            x4.as_pointer(),
        ))
    })
    .as_pointer());
    {
        raw_ptr2.with_mut(|__v| *__v = *__v + 1)
    };
    object!(
        pair,
        (std_unique_ptr_Pair__std_default_delete_Pair__),
        |pair| {
            temporary!(__tmp_4: Value<Pair > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_4 = Rc::new(RefCell::new(Pair {
                        x: (raw_ptr2.read()),
                        y: 5,
                    }))
                );
                make_unique_2(pair.clone(), RvalueRef::bind(__tmp_4.as_pointer()))
            })
        }
    );
    ({
        Pair::inc(
            LvalueRef::bind(
                (({
                    std_unique_ptr_Pair__std_default_delete_Pair__::operator_deref(LvalueRef::bind(
                        pair.as_pointer(),
                    ))
                })
                .as_pointer()),
            ),
            10,
        )
    });
    let __rhs = ({
        ({
            ((( { std_unique_ptr_int__std_default_delete_int__ :: operator_deref ( LvalueRef::bind(field_ptr!(( (( { std_unique_ptr_SafePointer__std_default_delete_SafePointer__ :: operator_deref ( LvalueRef::bind((safe_ptr ).clone()) , ) } ) ).as_pointer() ) , ptr) ) , ) } ) ).as_pointer().read())
        } + {
            ({
                std_unique_ptr_Pair__std_default_delete_Pair__::operator_deref(LvalueRef::bind(
                    pair.as_pointer(),
                ))
            })
            .as_pointer()
            .with(|__s| (__s).x)
        })
    } + {
        ({
            std_unique_ptr_Pair__std_default_delete_Pair__::operator_deref(LvalueRef::bind(
                pair.as_pointer(),
            ))
        })
        .as_pointer()
        .with(|__s| (__s).y)
    });
    ({
        std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(field_ptr!(
            (({
                std_unique_ptr_SafePointer__std_default_delete_SafePointer__::operator_deref(
                    LvalueRef::bind((safe_ptr).clone()),
                )
            })
            .as_pointer()),
            ptr
        )))
    })
    .as_pointer()
    .write(__rhs);
}
pub fn Consume_22(
    safe_ptr: ParameterObject<std_unique_ptr_SafePointer__std_default_delete_SafePointer__>,
) -> i32 {
    let safe_ptr = safe_ptr.as_pointer();
    object!(
        x,
        std_unique_ptr_SafePointer__std_default_delete_SafePointer__::constructor_6(
            RvalueRef::bind((safe_ptr).clone())
        )
    );
    object!(
        p,
        std_unique_ptr_Pair__std_default_delete_Pair__::constructor_3_1(Ptr::alloc(
            <Pair>::default()
        ))
    );
    return ((({
        std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(field_ptr!(
            (({
                std_unique_ptr_SafePointer__std_default_delete_SafePointer__::operator_deref(
                    LvalueRef::bind(x.as_pointer()),
                )
            })
            .as_pointer()),
            ptr
        )))
    })
    .as_pointer()
    .read())
        + field!(
            ({
                std_unique_ptr_Pair__std_default_delete_Pair__::operator_arrow(LvalueRef::bind(
                    p.as_pointer(),
                ))
            }),
            x
        )
        .read());
}
pub fn RndStuff_23() {
    object!(
        x1,
        std_unique_ptr_intarrarr__std_default_delete_intarrarr__::constructor_1_1()
    );
    object!(
        x2,
        std_unique_ptr_intarrarr__std_default_delete_intarrarr__::constructor_3_2(
            Ptr::alloc_array((0..100_usize).map(|_| 0_i32).collect::<Box<[i32]>>())
        )
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i < 100) {
            'for_body: {
                ({
                    std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                        LvalueRef::bind(x2.as_pointer()),
                        (i as usize),
                    )
                })
                .as_pointer()
                .write(1);
            }
            i.prefix_inc();
        }
    }
    ({
        std_unique_ptr_intarrarr__std_default_delete_intarrarr__::reset_20_int_ptr_void(
            LvalueRef::bind(x2.as_pointer()),
            Ptr::alloc_array((0..200_usize).map(|_| 0_i32).collect::<Box<[i32]>>()),
        )
    });
    {
        let mut i: i32 = 0;
        'loop_: while (i < 200) {
            'for_body: {
                ({
                    std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                        LvalueRef::bind(x2.as_pointer()),
                        (i as usize),
                    )
                })
                .as_pointer()
                .write(2);
            }
            i.prefix_inc();
        }
    }
    let mut p2: Ptr<i32> = ({
        std_unique_ptr_intarrarr__std_default_delete_intarrarr__::get(LvalueRef::bind(
            x2.as_pointer(),
        ))
    });
    {
        let mut i: i32 = 0;
        'loop_: while (i < 200) {
            'for_body: {
                assert!(((elem!(p2, i).read()) == 2));
            }
            i.prefix_inc();
        }
    }
    object!(
        x3,
        (std_unique_ptr_Pairarrarr__std_default_delete_Pairarrarr__),
        |x3| ({ make_unique_18(x3.clone(), 10_usize,) })
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i < 10) {
            'for_body: {
                ({
                    std_unique_ptr_Pairarrarr__std_default_delete_Pairarrarr__::operator_index(
                        LvalueRef::bind(x3.as_pointer()),
                        (i as usize),
                    )
                })
                .as_pointer()
                .write(Pair { x: 1, y: 2 });
            }
            i.prefix_inc();
        }
    }
    let mut p3_0: Ptr<Pair> = ({
        std_unique_ptr_Pairarrarr__std_default_delete_Pairarrarr__::get(LvalueRef::bind(
            x3.as_pointer(),
        ))
    });
    {
        let mut i: i32 = 0;
        'loop_: while (i < 10) {
            'for_body: {
                assert!((field!(elem!(p3_0, i), x).read() == 1));
                assert!((field!(elem!(p3_0, i), y).read() == 2));
                ({
                    Pair::inc ( LvalueRef::bind((( { std_unique_ptr_Pairarrarr__std_default_delete_Pairarrarr__ :: operator_index ( LvalueRef::bind(x3 .as_pointer() ) , ( i as usize ) , ) } ) ).as_pointer() ) , 10 , )
                });
                assert!((field!(elem!(p3_0, i), x).read() == 11));
                assert!((field!(elem!(p3_0, i), y).read() == 12));
            }
            i.prefix_inc();
        }
    }
    ({
        std_unique_ptr_Pairarrarr__std_default_delete_Pairarrarr__::reset_20_struct_Pair_ptr_void(
            LvalueRef::bind(x3.as_pointer()),
            Ptr::alloc_array(
                (0..50_usize)
                    .map(|_| <Pair>::default())
                    .collect::<Box<[Pair]>>(),
            ),
        )
    });
    {
        let mut i: i32 = 0;
        'loop_: while (i < 50) {
            'for_body: {
                ({
                    std_unique_ptr_Pairarrarr__std_default_delete_Pairarrarr__::operator_index(
                        LvalueRef::bind(x3.as_pointer()),
                        (i as usize),
                    )
                })
                .as_pointer()
                .write(Pair {
                    x: -1_i32,
                    y: -2_i32,
                });
            }
            i.prefix_inc();
        }
    }
    let mut p3_1: Ptr<Pair> = ({
        std_unique_ptr_Pairarrarr__std_default_delete_Pairarrarr__::get(LvalueRef::bind(
            x3.as_pointer(),
        ))
    });
    assert!(({ (p3_0).clone() } != { (p3_1).clone() }));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 50) {
            'for_body: {
                assert!((field!(elem!(p3_1, i), x).read() == -1_i32));
                assert!((field!(elem!(p3_1, i), y).read() == -2_i32));
                ({
                    Pair::inc ( LvalueRef::bind((( { std_unique_ptr_Pairarrarr__std_default_delete_Pairarrarr__ :: operator_index ( LvalueRef::bind(x3 .as_pointer() ) , ( i as usize ) , ) } ) ).as_pointer() ) , - 10_i32 , )
                });
                assert!((field!(elem!(p3_1, i), x).read() == -11_i32));
                assert!((field!(elem!(p3_1, i), y).read() == -12_i32));
            }
            i.prefix_inc();
        }
    }
}
pub fn unique_ptr_that_wraps_container_24() {
    object!(v, (std_unique_ptr_std_basic_string_char_arrarr__std_default_delete_std_basic_string_char_arrarr__ ), |v| ( { make_unique_19 ( v.clone() , 2_usize , ) } ) );
    assert!(
        ({
            ( (((*(( { std_unique_ptr_std_basic_string_char_arrarr__std_default_delete_std_basic_string_char_arrarr__ :: operator_index ( LvalueRef::bind(v .as_pointer() ) , 0_usize , ) } ) ).as_pointer().upgrade().deref()) ).len() - 1) == 0_usize )
        })
    );
    assert!(
        ({
            ( (((*(( { std_unique_ptr_std_basic_string_char_arrarr__std_default_delete_std_basic_string_char_arrarr__ :: operator_index ( LvalueRef::bind(v .as_pointer() ) , 1_usize , ) } ) ).as_pointer().upgrade().deref()) ).len() - 1) == 0_usize )
        })
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Point {
    #[offset(0)]
    pub x: i32,
    #[offset(8)]
    pub y: i64,
}
impl Point {
    pub fn constructor_1(this: Ptr<Self>, mut a: i32, mut b: i32) {
        field!(this, x).write(a);
        field!(this, y).write((b as i64));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct SelfPointer {
    #[offset(0)]
    #[byte_size(8)]
    pub self_: Ptr<SelfPointer>,
}
impl SelfPointer {
    pub fn constructor_1(this: Ptr<Self>, mut _a0: i32) {
        field!(this, self_).write((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Incremented {
    #[offset(0)]
    pub n: i32,
}
impl Incremented {
    pub fn constructor_1(this: Ptr<Self>, mut a: i32) {
        field!(this, n).write(a);
        field!(this, n).with_mut(|__v| {
            __v.prefix_inc();
        });
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct MoveCounter {
    #[offset(0)]
    pub moves: i32,
}
impl MoveCounter {
    pub fn constructor_1(this: Ptr<Self>, mut a: i32) {
        field!(this, moves).write(a);
    }
    pub fn constructor_2(this: Ptr<Self>, o: RvalueRef<MoveCounter>) {
        let o = o.as_pointer();
        field!(this, moves).write((field!(o, moves).read() + 1));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct DestroyCounter {
    #[offset(0)]
    #[byte_size(8)]
    pub target: Ptr<i32>,
}
impl DestroyCounter {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<i32>) {
        field!(this, target).write((p).clone());
    }
}
impl Destructible for DestroyCounter {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, target).cloned().with_mut(|__v| {
            __v.prefix_inc();
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct Text {
    #[offset(0)]
    pub constant: bool,
}
impl Text {
    pub fn constructor_1(this: Ptr<Self>, mut s: Ptr<i8>) {
        field!(this, constant).write(false);
        field!(this, constant).write((s).is_null());
    }
    pub fn constructor_2(this: Ptr<Self>, mut s: Ptr<i8>) {
        field!(this, constant).write(false);
        field!(this, constant).write(!((s).is_null()));
    }
}
pub fn make_unique_constructors_25() {
    let k: Value<i32> = Rc::new(RefCell::new(5));
    object!(
        simple,
        (std_unique_ptr_Point__std_default_delete_Point__),
        |simple| {
            temporary!(__tmp_5: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_6: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_5 = Rc::new(RefCell::new(3)));
                temporary!(__tmp_6 = Rc::new(RefCell::new(4)));
                make_unique_3(
                    simple.clone(),
                    RvalueRef::bind(__tmp_5.as_pointer()),
                    RvalueRef::bind(__tmp_6.as_pointer()),
                )
            })
        }
    );
    object!(
        lvalues,
        (std_unique_ptr_Point__std_default_delete_Point__),
        |lvalues| ({
            make_unique_4(
                lvalues.clone(),
                LvalueRef::bind(k.as_pointer()),
                LvalueRef::bind(k.as_pointer()),
            )
        })
    );
    object!(
        copy,
        (std_unique_ptr_Point__std_default_delete_Point__),
        |copy| ({
            make_unique_5(
                copy.clone(),
                LvalueRef::bind(
                    ({
                        std_unique_ptr_Point__std_default_delete_Point__::operator_deref(
                            LvalueRef::bind(simple.as_pointer()),
                        )
                    })
                    .as_pointer(),
                ),
            )
        })
    );
    assert!(
        ((field!(
            ({
                std_unique_ptr_Point__std_default_delete_Point__::operator_arrow(LvalueRef::bind(
                    simple.as_pointer(),
                ))
            }),
            x
        )
        .read()
            == 3)
            && (field!(
                ({
                    std_unique_ptr_Point__std_default_delete_Point__::operator_arrow(
                        LvalueRef::bind(simple.as_pointer()),
                    )
                }),
                y
            )
            .read()
                == 4_i64))
    );
    assert!(
        ((field!(
            ({
                std_unique_ptr_Point__std_default_delete_Point__::operator_arrow(LvalueRef::bind(
                    lvalues.as_pointer(),
                ))
            }),
            x
        )
        .read()
            == 5)
            && (field!(
                ({
                    std_unique_ptr_Point__std_default_delete_Point__::operator_arrow(
                        LvalueRef::bind(lvalues.as_pointer()),
                    )
                }),
                y
            )
            .read()
                == 5_i64))
    );
    assert!(
        ((field!(
            ({
                std_unique_ptr_Point__std_default_delete_Point__::operator_arrow(LvalueRef::bind(
                    copy.as_pointer(),
                ))
            }),
            x
        )
        .read()
            == 3)
            && (field!(
                ({
                    std_unique_ptr_Point__std_default_delete_Point__::operator_arrow(
                        LvalueRef::bind(copy.as_pointer()),
                    )
                }),
                y
            )
            .read()
                == 4_i64))
    );
    object!(
        reads_last,
        (std_unique_ptr_Point__std_default_delete_Point__),
        |reads_last| {
            temporary!(__tmp_7: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_7 = Rc::new(RefCell::new((*k.borrow_mut()).postfix_inc())));
                make_unique_6(
                    reads_last.clone(),
                    LvalueRef::bind(k.as_pointer()),
                    RvalueRef::bind(__tmp_7.as_pointer()),
                )
            })
        }
    );
    assert!(
        ((field!(
            ({
                std_unique_ptr_Point__std_default_delete_Point__::operator_arrow(LvalueRef::bind(
                    reads_last.as_pointer(),
                ))
            }),
            x
        )
        .read()
            == 6)
            && (field!(
                ({
                    std_unique_ptr_Point__std_default_delete_Point__::operator_arrow(
                        LvalueRef::bind(reads_last.as_pointer()),
                    )
                }),
                y
            )
            .read()
                == 5_i64))
    );
    object!(
        self_,
        (std_unique_ptr_SelfPointer__std_default_delete_SelfPointer__),
        |self_| {
            temporary!(__tmp_8: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_8 = Rc::new(RefCell::new(1)));
                make_unique_7(self_.clone(), RvalueRef::bind(__tmp_8.as_pointer()))
            })
        }
    );
    assert!(
        ({
            field!(
                ({
                    std_unique_ptr_SelfPointer__std_default_delete_SelfPointer__::operator_arrow(
                        LvalueRef::bind(self_.as_pointer()),
                    )
                }),
                self_
            )
            .cloned()
        } == {
            ({
                std_unique_ptr_SelfPointer__std_default_delete_SelfPointer__::get(LvalueRef::bind(
                    self_.as_pointer(),
                ))
            })
        })
    );
    object!(
        body,
        (std_unique_ptr_Incremented__std_default_delete_Incremented__),
        |body| {
            temporary!(__tmp_9: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_9 = Rc::new(RefCell::new(1)));
                make_unique_8(body.clone(), RvalueRef::bind(__tmp_9.as_pointer()))
            })
        }
    );
    assert!(
        (field!(
            ({
                std_unique_ptr_Incremented__std_default_delete_Incremented__::operator_arrow(
                    LvalueRef::bind(body.as_pointer()),
                )
            }),
            n
        )
        .read()
            == 2)
    );
    object!(
        in_place,
        (std_unique_ptr_MoveCounter__std_default_delete_MoveCounter__),
        |in_place| {
            temporary!(__tmp_10: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_10 = Rc::new(RefCell::new(0)));
                make_unique_9(in_place.clone(), RvalueRef::bind(__tmp_10.as_pointer()))
            })
        }
    );
    object!(
        moved,
        (std_unique_ptr_MoveCounter__std_default_delete_MoveCounter__),
        |moved| {
            temporary!(__tmp_11: Value<MoveCounter > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_11,
                    MoveCounter::constructor_1(__tmp_11.as_pointer(), 0)
                );
                make_unique_10(moved.clone(), RvalueRef::bind(__tmp_11.as_pointer()))
            })
        }
    );
    assert!(
        ((field!(
            ({
                std_unique_ptr_MoveCounter__std_default_delete_MoveCounter__::operator_arrow(
                    LvalueRef::bind(in_place.as_pointer()),
                )
            }),
            moves
        )
        .read()
            == 0)
            && (field!(
                ({
                    std_unique_ptr_MoveCounter__std_default_delete_MoveCounter__::operator_arrow(
                        LvalueRef::bind(moved.as_pointer()),
                    )
                }),
                moves
            )
            .read()
                == 1))
    );
    let buffer: Value<Box<[i8]>> = Rc::new(RefCell::new(i8::array_from_literal(b"a\0")));
    let text: Value<Ptr<i8>> = Rc::new(RefCell::new(buffer.decay()));
    let constant_text: Value<Ptr<i8>> = Rc::new(RefCell::new(buffer.decay()));
    {
        temporary!(__tmp_12: Value<std_unique_ptr_Text__std_default_delete_Text__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (!(field!(
                ({
                    std_unique_ptr_Text__std_default_delete_Text__::operator_arrow(LvalueRef::bind(
                        temporary!(
                            __tmp_12,
                            ({
                                make_unique_11(
                                    __tmp_12.as_pointer(),
                                    LvalueRef::bind(text.as_pointer()),
                                )
                            })
                        ),
                    ))
                }),
                constant
            )
            .read()))
        )
    };
    {
        temporary!(__tmp_13: Value<std_unique_ptr_Text__std_default_delete_Text__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (field!(
                ({
                    std_unique_ptr_Text__std_default_delete_Text__::operator_arrow(LvalueRef::bind(
                        temporary!(
                            __tmp_13,
                            ({
                                make_unique_12(
                                    __tmp_13.as_pointer(),
                                    LvalueRef::bind(constant_text.as_pointer()),
                                )
                            })
                        ),
                    ))
                }),
                constant
            )
            .read())
        )
    };
    let size: Value<usize> = Rc::new(RefCell::new(6_usize));
    object!(
        from_size,
        (std_unique_ptr_Point__std_default_delete_Point__),
        |from_size| ({
            make_unique_13(
                from_size.clone(),
                LvalueRef::bind((size.as_pointer()).reinterpret_cast::<u64>()),
                LvalueRef::bind((size.as_pointer()).reinterpret_cast::<u64>()),
            )
        })
    );
    object!(
        moves,
        (std_unique_ptr_MoveCounter__std_default_delete_MoveCounter__),
        |moves| ({
            make_unique_14(
                moves.clone(),
                LvalueRef::bind((size.as_pointer()).reinterpret_cast::<u64>()),
            )
        })
    );
    object!(
        scalar,
        (std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__),
        |scalar| ({
            make_unique_15(
                scalar.clone(),
                LvalueRef::bind((size.as_pointer()).reinterpret_cast::<u64>()),
            )
        })
    );
    object!(
        array,
        (std_unique_ptr_intarrarr__std_default_delete_intarrarr__),
        |array| ({ make_unique_20(array.clone(), { (*size.borrow()) },) })
    );
    assert!(
        ((field!(
            ({
                std_unique_ptr_Point__std_default_delete_Point__::operator_arrow(LvalueRef::bind(
                    from_size.as_pointer(),
                ))
            }),
            y
        )
        .read()
            == 6_i64)
            && (field!(
                ({
                    std_unique_ptr_MoveCounter__std_default_delete_MoveCounter__::operator_arrow(
                        LvalueRef::bind(moves.as_pointer()),
                    )
                }),
                moves
            )
            .read()
                == 6)
            && ((({
                std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__::operator_deref(
                    LvalueRef::bind(scalar.as_pointer()),
                )
            })
            .as_pointer()
            .read())
                == 6_u64))
    );
    assert!(
        ((({
            std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                LvalueRef::bind(array.as_pointer()),
                { (*size.borrow()).wrapping_sub(1_usize) },
            )
        })
        .as_pointer()
        .read())
            == 0)
    );
    let destroyed: Value<i32> = Rc::new(RefCell::new(0));
    object!(
        counter,
        (std_unique_ptr_DestroyCounter__std_default_delete_DestroyCounter__),
        |counter| {
            temporary!(__tmp_14: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_14 = Rc::new(RefCell::new((destroyed.as_pointer()))));
                make_unique_16(counter.clone(), RvalueRef::bind(__tmp_14.as_pointer()))
            })
        }
    );
    assert!(
        ({
            ((*destroyed.borrow()) == 0)
                && ({
                    field!(( { std_unique_ptr_DestroyCounter__std_default_delete_DestroyCounter__ :: operator_arrow ( LvalueRef::bind(counter .as_pointer() ) , ) } ) , target).cloned()
                } == { (destroyed.as_pointer()) })
        })
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(x, (std_unique_ptr_int__std_default_delete_int__), |x| {
        temporary!(__tmp_15: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_15 = Rc::new(RefCell::new(0)));
            make_unique_1(x.clone(), RvalueRef::bind(__tmp_15.as_pointer()))
        })
    });
    object!(
        safe_ptr,
        (std_unique_ptr_SafePointer__std_default_delete_SafePointer__),
        |safe_ptr| {
            temporary!(__tmp_16: Value<SafePointer > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_16, {
                    std_unique_ptr_int__std_default_delete_int__::constructor_6(
                        field_ptr!(__tmp_16.as_pointer(), ptr),
                        RvalueRef::bind(x.as_pointer()),
                    );
                });
                make_unique_17(safe_ptr.clone(), RvalueRef::bind(__tmp_16.as_pointer()))
            })
        }
    );
    ({ DoStuffWithSafePointer_21(LvalueRef::bind(safe_ptr.as_pointer())) });
    {
        temporary!(__tmp_17: Value<std_unique_ptr_SafePointer__std_default_delete_SafePointer__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(
                    __tmp_17,
                    std_unique_ptr_SafePointer__std_default_delete_SafePointer__::constructor_6(
                        __tmp_17.as_pointer(),
                        RvalueRef::bind(safe_ptr.as_pointer())
                    )
                );
                Consume_22(ParameterObject::bind(__tmp_17.as_pointer()))
            }) == 60)
        )
    };
    object!(
        p,
        std_unique_ptr_int__std_default_delete_int__::constructor_3_2(Ptr::alloc(1))
    );
    ({
        std_unique_ptr_int__std_default_delete_int__::reset(
            LvalueRef::bind(p.as_pointer()),
            Ptr::alloc(2),
        )
    });
    assert!(
        ((({
            std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
                p.as_pointer(),
            ))
        })
        .as_pointer()
        .read())
            == 2)
    );
    ({
        std_unique_ptr_int__std_default_delete_int__::reset(
            LvalueRef::bind(p.as_pointer()),
            Ptr::<i32>::null(),
        )
    });
    assert!(({ operator_eq_0(LvalueRef::bind(p.as_pointer()), Ptr::<()>::null().to_any(),) }));
    ({ unique_ptr_that_wraps_container_24() });
    ({ make_unique_constructors_25() });
    return 0;
}
impl MoveAssignable for std_unique_ptr_DestroyCounter__std_default_delete_DestroyCounter__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_DestroyCounter__std_default_delete_DestroyCounter__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_Incremented__std_default_delete_Incremented__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_Incremented__std_default_delete_Incremented__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_MoveCounter__std_default_delete_MoveCounter__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_MoveCounter__std_default_delete_MoveCounter__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_Pair__std_default_delete_Pair__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_Pair__std_default_delete_Pair__::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_Pairarrarr__std_default_delete_Pairarrarr__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_Pairarrarr__std_default_delete_Pairarrarr__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_Point__std_default_delete_Point__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_Point__std_default_delete_Point__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_SafePointer__std_default_delete_SafePointer__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_SafePointer__std_default_delete_SafePointer__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_SelfPointer__std_default_delete_SelfPointer__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_SelfPointer__std_default_delete_SelfPointer__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_Text__std_default_delete_Text__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_Text__std_default_delete_Text__::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_intarrarr__std_default_delete_intarrarr__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_std_basic_string_char_arrarr__std_default_delete_std_basic_string_char_arrarr__ { fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_unique_ptr_std_basic_string_char_arrarr__std_default_delete_std_basic_string_char_arrarr__::move_assign is never defined") } }
impl MoveAssignable for std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__::move_assign is never defined"
        )
    }
}
pub fn __cpp2rust_init_globals() {}
