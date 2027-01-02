extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static in_place_index_0: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_identity {}
impl std_identity {
    pub fn operator_call_1_char_ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<i8>,
    ) -> LvalueRef<i8> {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        return LvalueRef::bind((t_).clone());
    }
}
thread_local!(
    pub static disable_sized_range_1: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static enable_borrowed_range_2: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static enable_borrowed_range_3: Value<bool> = Rc::new(RefCell::new(true));
);
pub fn __to_unsigned_like_4(mut t_: i64) -> u64 {
    return t_ as u64;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__Begin {}
impl std_ranges___access__Begin {
    fn _S_noexcept_1_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_common_view_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char________ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_common_view_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char________ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char______ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i8>>,
        t_: LvalueRef<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ >,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                {
                    std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind((t_ ).clone()) , __return.clone() , )
                };
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char______ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i8>>,
        t_: LvalueRef<Const<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ >>,
    ) {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                {
                    std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind((t_ ).clone()) , __return.clone() , )
                };
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_common_view_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char________ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i8>>,
        t_: LvalueRef<std_ranges_common_view_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ >,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                {
                    std_ranges_common_view_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__::begin_5 ( LvalueRef::bind((t_ ).clone()) , __return.clone() , )
                };
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_common_view_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char________ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i8>>,
        t_: LvalueRef<Const<std_ranges_common_view_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ >>,
    ) {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                {
                    std_ranges_common_view_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__::begin_6 ( LvalueRef::bind((t_ ).clone()) , __return.clone() , )
                };
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__End {}
impl std_ranges___access__End {
    fn _S_noexcept_1_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_common_view_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char________ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_common_view_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char________ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char______ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i8>>,
        t_: LvalueRef<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ >,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                {
                    std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::end ( LvalueRef::bind((t_ ).clone()) , __return.clone() , )
                };
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char______ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i8>>,
        t_: LvalueRef<Const<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ >>,
    ) {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                {
                    std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::end ( LvalueRef::bind((t_ ).clone()) , __return.clone() , )
                };
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_common_view_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char________ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i8>>,
        t_: LvalueRef<std_ranges_common_view_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ >,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                {
                    std_ranges_common_view_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__::end_7 ( LvalueRef::bind((t_ ).clone()) , __return.clone() , )
                };
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_common_view_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char________ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i8>>,
        t_: LvalueRef<Const<std_ranges_common_view_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ >>,
    ) {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                {
                    std_ranges_common_view_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__::end_8 ( LvalueRef::bind((t_ ).clone()) , __return.clone() , )
                };
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__Size {}
impl std_ranges___access__Size {
    fn _S_noexcept_1_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char______ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ >,
    ) -> u64 {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::size ( LvalueRef::bind((t_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char______ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ >>,
    ) -> u64 {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return {
                    std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::size ( LvalueRef::bind((t_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__Empty {}
thread_local!(
    pub static begin_5: Value<std_ranges___access__Begin> =
        Rc::new(RefCell::new(<std_ranges___access__Begin>::default()));
);
thread_local!(
    pub static end_6: Value<std_ranges___access__End> =
        Rc::new(RefCell::new(<std_ranges___access__End>::default()));
);
thread_local!(
    pub static size_7: Value<std_ranges___access__Size> =
        Rc::new(RefCell::new(<std_ranges___access__Size>::default()));
);
thread_local!(
    pub static empty_8: Value<std_ranges___access__Empty> =
        Rc::new(RefCell::new(<std_ranges___access__Empty>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_common_view_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized___
{}
thread_local!(
    pub static enable_view_9: Value<bool> = Rc::new(RefCell::new((false) || (true)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___advance_fn {}
thread_local!(
    pub static advance_10: Value<std_ranges___advance_fn> =
        Rc::new(RefCell::new(<std_ranges___advance_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___prev_fn {}
thread_local!(
    pub static prev_11: Value<std_ranges___prev_fn> =
        Rc::new(RefCell::new(<std_ranges___prev_fn>::default()));
);
pub fn __invoke_12(f: LvalueRef<std_identity>, args: LvalueRef<i8>) -> LvalueRef<i8> {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return LvalueRef::bind(
            ({
                std_identity::operator_call_1_char_ref(
                    LvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub type std_ranges_subrange_kind = bool;
pub const std_ranges_subrange_kind_unsized: std_ranges_subrange_kind = false;
pub const std_ranges_subrange_kind_sized: std_ranges_subrange_kind = true;
impl std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ { pub  fn constructor_2_1(this: Ptr<Self>, i_: ParameterObject<RandomAccessIterator<i8> >, s_: ParameterObject<RandomAccessIterator<i8> >, ) { let i_ = i_.as_pointer(); let s_ = s_.as_pointer(); field!(this, __base).write(<std_ranges_view_interface_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ >::default() ); Constructor::construct( field_ptr!(this, _M_begin) , (((i_ ).clone()).bind_rvalue(),)) ;
Constructor::construct( field_ptr!(this, _M_end) , (((s_ ).clone()).bind_lvalue_const(),)) ;
std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____Size_unsigned_long__false_::constructor_1(field_ptr!(this, _M_size), 0_u64 ) ;
} }
thread_local!(
    static _S_store_size_13: Value<bool> = Rc::new(RefCell::new(
        (((true) as std_ranges_subrange_kind) == std_ranges_subrange_kind_sized) && (!(true)),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____Size_unsigned_long__false_
{}
impl std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____Size_unsigned_long__false_ { pub  fn constructor_1(this: Ptr<Self>, mut _a0: u64 , ) { } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ , #[offset(0)] #[byte_size(8)] _M_begin : RandomAccessIterator<i8> , #[offset(8)] #[byte_size(8)] _M_end : RandomAccessIterator<i8> , #[offset(0)] #[byte_size(1)] _M_size : std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____Size_unsigned_long__false_ , }
impl std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, __base).write(<std_ranges_view_interface_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ >::default() ); field!(this, _M_begin).write(RandomAccessIterator::default() ); field!(this, _M_end).write(RandomAccessIterator::default() ); std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____Size_unsigned_long__false_::constructor_1(field_ptr!(this, _M_size), 0_u64 ) ;
} pub fn begin_8 ( this: LvalueRef<Const<Self>> , __return: Ptr< RandomAccessIterator<i8> > , ) { let this = this.const_cast(); Constructor::construct( __return.clone() , ((field_ptr!(this , _M_begin) ).bind_lvalue_const(),)) ;
return ;
;
} pub fn end ( this: LvalueRef<Const<Self>> , __return: Ptr< RandomAccessIterator<i8> > , ) { let this = this.const_cast(); Constructor::construct( __return.clone() , ((field_ptr!(this , _M_end) ).bind_lvalue_const(),)) ;
return ;
;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> u64 { let this = this.const_cast(); { return   { __to_unsigned_like_4 (   ( ( { __normal_iterator_operator_Minus_14 ( LvalueRef ::bind ( field_ptr!(this , _M_end) ) , LvalueRef ::bind ( field_ptr!(this , _M_begin) ) , ) } ) as i64 ) as i64   , ) }   ;
} panic!("ub: non-void function does not return a value") } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___find_fn {}
impl std_ranges___find_fn {
    pub fn operator_call_1_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char____class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char____char_struct_std_identity(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i8>>,
        first_: ParameterObject<RandomAccessIterator<i8>>,
        last_: ParameterObject<RandomAccessIterator<i8>>,
        value_: LvalueRef<Const<i8>>,
        proj_: std_identity,
    ) {
        let first_ = first_.as_pointer();
        let last_ = last_.as_pointer();
        let this = this.const_cast();
        let value_ = value_.const_cast();
        let proj_: Value<std_identity> = Rc::new(RefCell::new(proj_));
        'loop_: while (NotEqualComparable::is_not_equal(
            ((first_).clone()).bind_lvalue_const(),
            ((last_).clone()).bind_lvalue_const(),
        )) && (!({
            (({
                __invoke_12(
                    LvalueRef::bind(proj_.as_pointer()),
                    LvalueRef::bind(
                        (Indirection::indirection(((first_).clone()).bind_lvalue_const()))
                            .as_pointer(),
                    ),
                )
            })
            .as_pointer()
            .read()) as i32
        } == { (value_.read()) as i32 }))
        {
            PrefixIncrement::prefix_increment(((first_).clone()).bind_lvalue()).as_pointer();
        }
        Constructor::construct(__return.clone(), (((first_).clone()).bind_rvalue(),));
        return;
    }
    pub fn operator_call_2_class_std_ranges_common_view_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char________ref_char_struct_std_identity(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i8>>,
        r_: LvalueRef<std_ranges_common_view_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ >,
        value_: LvalueRef<Const<i8>>,
        mut proj_: std_identity,
    ) {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        let value_ = value_.const_cast();
        {
            temporary!(__tmp_0: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_1: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = (this).clone();
                temporary!(__tmp_0, std_ranges___access__Begin :: operator_call_2_class_std_ranges_common_view_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char________ref ( LvalueRef::bind(begin_5.with(|v| v.as_pointer()) ) , __tmp_0.as_pointer() , LvalueRef ::bind ( (r_ ).clone() ) , ) );
                temporary!(__tmp_1, std_ranges___access__End :: operator_call_2_class_std_ranges_common_view_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char________ref ( LvalueRef::bind(end_6.with(|v| v.as_pointer()) ) , __tmp_1.as_pointer() , LvalueRef ::bind ( (r_ ).clone() ) , ) );
                std_ranges___find_fn :: operator_call_1_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char____class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char____char_struct_std_identity ( LvalueRef::bind(__object) , __return.clone() , ParameterObject::bind(__tmp_0.as_pointer()) , ParameterObject::bind(__tmp_1.as_pointer()) , LvalueRef ::bind ( (value_ ).clone() ) , proj_ , )
            }
        };
        return;
    }
}
thread_local!(
    pub static find_15: Value<std_ranges___find_fn> =
        Rc::new(RefCell::new(<std_ranges___find_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__All_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__Common_ {}pub fn operator_bitor_16 ( r_: LvalueRef<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ >, self__: LvalueRef<Const<std_ranges_views__Common >>, ) -> std_ranges_common_view_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__{
    let r_ = r_.as_pointer();
    let self__ = self__.const_cast();
    return {
        std_ranges_views__Common :: operator_call_1_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char______ref ( LvalueRef::bind((self__ ).clone()) , LvalueRef ::bind ( (r_ ).clone() ) , )
    };
}
thread_local!(
    pub static _S_has_simple_call_op_17: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views__All {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__All_,
}
impl std_ranges_views__All {
    pub fn _S_noexcept_1_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char______ref()
    -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_2_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char______ref ( this: LvalueRef<Const<Self>> , r_: LvalueRef<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ >, ) -> std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_{
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            return (*r_.upgrade().deref()).clone();
        }
        panic!("ub: non-void function does not return a value")
    }
}
thread_local!(
    pub static all_18: Value<std_ranges_views__All> =
        Rc::new(RefCell::new(<std_ranges_views__All>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_common_view_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_common_view_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized___ , #[offset(0)] #[byte_size(16)] _M_base : std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ , }
impl std_ranges_common_view_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, __base).write(<std_ranges_view_interface_std_ranges_common_view_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized___ >::default() ); std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::constructor_1(field_ptr!(this, _M_base)) ;
} pub  fn constructor_2(this: Ptr<Self>, mut r_: std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ , ) { field!(this, __base).write(<std_ranges_view_interface_std_ranges_common_view_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized___ >::default() ); field!(this, _M_base).write((r_ ).clone() ); } pub fn begin_5 ( this: LvalueRef<Self> , __return: Ptr< RandomAccessIterator<i8> > , ) { let this = this.as_pointer(); { std_ranges___access__Begin :: operator_call_2_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char______ref ( LvalueRef::bind(begin_5.with(|v| v.as_pointer()) ) , __return.clone() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn begin_6 ( this: LvalueRef<Const<Self>> , __return: Ptr< RandomAccessIterator<i8> > , ) { let this = this.const_cast(); { std_ranges___access__Begin :: operator_call_2_const_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char______ref ( LvalueRef::bind(begin_5.with(|v| v.as_pointer()) ) , __return.clone() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn end_7 ( this: LvalueRef<Self> , __return: Ptr< RandomAccessIterator<i8> > , ) { let this = this.as_pointer(); { { temporary!(__tmp_3: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));match (temporary!(__tmp_3, std_ranges___access__Begin :: operator_call_2_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char______ref ( LvalueRef::bind(begin_5.with(|v| v.as_pointer()) ) , __tmp_3.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) ),) { (tmp_2_,) => { {let __n: Value<isize> = Rc::new(RefCell::new(   ( { std_ranges___access__Size :: operator_call_2_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char______ref ( LvalueRef::bind(size_7.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) } ) as isize    )); Addition::addition( __return.clone() , ((tmp_2_ ).clone()).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const())} } } } ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn end_8 ( this: LvalueRef<Const<Self>> , __return: Ptr< RandomAccessIterator<i8> > , ) { let this = this.const_cast(); { { temporary!(__tmp_5: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));match (temporary!(__tmp_5, std_ranges___access__Begin :: operator_call_2_const_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char______ref ( LvalueRef::bind(begin_5.with(|v| v.as_pointer()) ) , __tmp_5.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) ),) { (tmp_4_,) => { {let __n: Value<isize> = Rc::new(RefCell::new(   ( { std_ranges___access__Size :: operator_call_2_const_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char______ref ( LvalueRef::bind(size_7.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) } ) as isize    )); Addition::addition( __return.clone() , ((tmp_4_ ).clone()).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const())} } } } ;
return ;
;
} panic!("ub: non-void function does not return a value") } }
thread_local!(
    pub static _S_has_simple_call_op_19: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views__Common {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__Common_,
}
impl std_ranges_views__Common {
    pub fn operator_call_1_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char______ref ( this: LvalueRef<Const<Self>> , r_: LvalueRef<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ >, ) -> std_ranges_common_view_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__{
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            return {
                let __v: Value<std_ranges_common_view_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_ranges_common_view_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__::constructor_2(__v.as_pointer(), { ( *r_.upgrade().deref()  ).clone()  }) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        }
        panic!("ub: non-void function does not return a value")
    }
}
thread_local!(
    pub static common_20: Value<std_ranges_views__Common> =
        Rc::new(RefCell::new(<std_ranges_views__Common>::default()));
);
thread_local!(
    pub static elements_21: Value<std_ranges_views__Elements_0_> =
        Rc::new(RefCell::new(<std_ranges_views__Elements_0_>::default()));
);
thread_local!(
    pub static elements_22: Value<std_ranges_views__Elements_1_> =
        Rc::new(RefCell::new(<std_ranges_views__Elements_1_>::default()));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let s: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"0123456789")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_s = DestroyGuard::new(&s);
    object!(r,  std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_  , |r| { temporary!(__tmp_6: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_7: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::constructor_2_1(r.clone(), ParameterObject::bind(temporary!(__tmp_6 = Rc::new(RefCell::new(RandomAccessIterator::Vec( s .decay()  ) )))) , ParameterObject::bind(temporary!(__tmp_7 = Rc::new(RefCell::new(RandomAccessIterator::Vec((s .decay() ).to_last()) )))) )  });
    let c : Value<std_ranges_common_view_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ > = Rc::new(RefCell::new(  { operator_bitor_16 ( LvalueRef ::bind ( r .as_pointer() ) , LvalueRef ::bind ( common_20.with(|v| v.as_pointer()) ) , ) }   )) ;
    object!(pos2, RandomAccessIterator<i8>, |pos2| {
        temporary!(__tmp_8: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_8 = Rc::new(RefCell::new('2' as i8)));
            std_ranges___find_fn :: operator_call_2_class_std_ranges_common_view_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char________ref_char_struct_std_identity ( LvalueRef::bind(find_15.with(|v| v.as_pointer()) ) , pos2.clone() , LvalueRef ::bind ( c .as_pointer() ) , LvalueRef ::bind ( __tmp_8.as_pointer() ) , <std_identity >::default() , )
        }
    });
    printf!(
        b"%c\n",
        ((Indirection::indirection((pos2.as_pointer()).bind_lvalue_const()))
            .as_pointer()
            .read()) as i32
    );
    0
}
pub fn __normal_iterator_operator_Minus_14(
    a: LvalueRef<Const<RandomAccessIterator<i8>>>,
    b: LvalueRef<Const<RandomAccessIterator<i8>>>,
) -> isize {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_10: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_11,
                Constructor::construct(__tmp_11.as_pointer(), (((a).clone()).bind_lvalue_const(),))
            );
            match (temporary!(
                __tmp_10,
                Constructor::construct(__tmp_10.as_pointer(), (((b).clone()).bind_lvalue_const(),))
            ),)
            {
                (__tmp_9,) => {
                    let __r: Value<isize> = Rc::new(RefCell::new(0));
                    Subtraction::subtraction(
                        __r.as_pointer(),
                        (__tmp_11.as_pointer()).bind_lvalue_const(),
                        ((__tmp_9).clone()).bind_lvalue_const(),
                    );
                    __r.as_pointer().read()
                }
            }
        }
    };
}
#[derive(
    Clone,
    Copy,
    Default,
    ByteRepr,
    VaArg,
    FnPtrArg,
    ZeroInitialization,
    Destructible,
    TriviallyDestructible,
)]
#[byte_size(1)]
pub struct std_ranges_views__Elements_1_;
#[derive(
    Clone,
    Copy,
    Default,
    ByteRepr,
    VaArg,
    FnPtrArg,
    ZeroInitialization,
    Destructible,
    TriviallyDestructible,
)]
#[byte_size(1)]
pub struct std_ranges_views__Elements_0_;
#[derive(
    Clone,
    Copy,
    Default,
    ByteRepr,
    VaArg,
    FnPtrArg,
    ZeroInitialization,
    Destructible,
    TriviallyDestructible,
)]
#[byte_size(1)]
pub struct std_in_place_index_t_0_;
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_0.with(|_| ());
    let _ = disable_sized_range_1.with(|_| ());
    let _ = enable_borrowed_range_2.with(|_| ());
    let _ = enable_borrowed_range_3.with(|_| ());
    let _ = begin_5.with(|_| ());
    let _ = end_6.with(|_| ());
    let _ = size_7.with(|_| ());
    let _ = empty_8.with(|_| ());
    let _ = enable_view_9.with(|_| ());
    let _ = advance_10.with(|_| ());
    let _ = prev_11.with(|_| ());
    let _ = _S_store_size_13.with(|_| ());
    let _ = find_15.with(|_| ());
    let _ = _S_has_simple_call_op_17.with(|_| ());
    let _ = all_18.with(|_| ());
    let _ = _S_has_simple_call_op_19.with(|_| ());
    let _ = common_20.with(|_| ());
    let _ = elements_21.with(|_| ());
    let _ = elements_22.with(|_| ());
}
