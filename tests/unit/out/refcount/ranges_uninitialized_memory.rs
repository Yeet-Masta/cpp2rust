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
pub struct std_ranges___access__Begin {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__End {}
libcc2rs::shared_static!(
    pub static begin_0: Value<std_ranges___access__Begin> =
        Rc::new(RefCell::new(<std_ranges___access__Begin>::default()));
);
libcc2rs::shared_static!(
    pub static end_1: Value<std_ranges___access__End> =
        Rc::new(RefCell::new(<std_ranges___access__End>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___advance_fn {}
libcc2rs::shared_static!(
    pub static advance_2: Value<std_ranges___advance_fn> =
        Rc::new(RefCell::new(<std_ranges___advance_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___next_fn {}
libcc2rs::shared_static!(
    pub static next_3: Value<std_ranges___next_fn> =
        Rc::new(RefCell::new(<std_ranges___next_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_in_out_result___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_basic_string_char__std_char_traits_char___std_allocator_char___ptr_
{
    #[offset(0)]
    #[byte_size(8)]
    pub in_: RandomAccessIterator<Vec<i8>>,
    #[offset(8)]
    #[byte_size(8)]
    pub out: Ptr<Vec<i8>>,
}
impl std_ranges_in_out_result___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_basic_string_char__std_char_traits_char___std_allocator_char___ptr_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, in_).write(RandomAccessIterator::default() ); field!(this, out).write(Ptr::<Vec<i8>>::null() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___copy_fn {}
libcc2rs::shared_static!(
    pub static copy_4: Value<std_ranges___copy_fn> =
        Rc::new(RefCell::new(<std_ranges___copy_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___copy_n_fn {}
libcc2rs::shared_static!(
    pub static copy_n_5: Value<std_ranges___copy_n_fn> =
        Rc::new(RefCell::new(<std_ranges___copy_n_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___fill_n_fn {}
libcc2rs::shared_static!(
    pub static fill_n_6: Value<std_ranges___fill_n_fn> =
        Rc::new(RefCell::new(<std_ranges___fill_n_fn>::default()));
);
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
pub struct std_default_delete_Agg_ {}
impl std_default_delete_Agg_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<Agg>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((48usize > 0_usize), "sizeof(T) > 0");;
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
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_Agg_ptr__std_default_delete_Agg___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Agg>,
}
impl std___unique_ptr_data_Agg_ptr__std_default_delete_Agg___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<Agg>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Agg>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_Agg_> =
            Rc::new(RefCell::new(<std_default_delete_Agg_>::default()));
        std_default_delete_Agg_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
}
impl std_unique_ptr_Agg__std_default_delete_Agg__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Agg>) {
        std___unique_ptr_data_Agg_ptr__std_default_delete_Agg___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_Agg__std_default_delete_Agg__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_Agg_ptr__std_default_delete_Agg___true_,
}
impl std_unique_ptr_Agg__std_default_delete_Agg__ {
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Agg> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.pointer_.clone());
    }
}
impl Destructible for std_unique_ptr_Agg__std_default_delete_Agg__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_Agg_ptr__std_default_delete_Agg___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Agg>::null());
    }
}
pub fn make_unique_7(
    __return: Ptr<std_unique_ptr_Agg__std_default_delete_Agg__>,
    args: RvalueRef<Agg>,
) {
    let args = args.as_pointer();
    std_unique_ptr_Agg__std_default_delete_Agg__::constructor_3_1(__return.clone(), {
        let __p = Ptr::alloc(<Agg as ZeroInitialization>::zero_init());
        Agg::constructor_3(__p.clone(), RvalueRef::bind((args).clone()));
        __p
    });
    return;
}
pub fn __voidify_8(obj_: LvalueRef<Vec<i8>>) -> AnyPtr {
    let obj_ = obj_.as_pointer();
    return ((obj_).clone()).to_any();
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___destroy_fn {}
impl std_ranges___destroy_fn {
    pub fn operator_call_1_class_std_basic_string_char__ptr_class_std_basic_string_char__ptr(
        this: LvalueRef<Const<Self>>,
        mut first_: Ptr<Vec<i8>>,
        mut last_: Ptr<Vec<i8>>,
    ) -> Ptr<Vec<i8>> {
        let this = this.const_cast();
        {
            'loop_: while ({ (first_).clone() } != { (last_).clone() }) {
                'for_body: {
                    std_ranges___destroy_at_fn::operator_call_1_class_std_basic_string_char_(
                        LvalueRef::bind(destroy_at_9.with(|v| v.as_pointer())),
                        ((first_).clone()),
                    );
                }
                first_.prefix_inc();
            }
            return first_;
        }
        panic!("ub: non-void function does not return a value")
    }
}
libcc2rs::shared_static!(
    pub static destroy_10: Value<std_ranges___destroy_fn> =
        Rc::new(RefCell::new(<std_ranges___destroy_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct std_ranges___detail__DestroyGuard_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr_
{
    #[offset(0)]
    #[byte_size(8)]
    _M_first: Ptr<Vec<i8>>,
    #[offset(8)]
    #[byte_size(8)]
    _M_cur: Ptr<Ptr<Vec<i8>>>,
}
impl std_ranges___detail__DestroyGuard_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr_ { pub  fn constructor_1(this: Ptr<Self>, iter_: LvalueRef<Const<Ptr< Vec<i8> > >>, ) { let iter_ = iter_.const_cast(); field!(this, _M_first).write((iter_.read()) ); field!(this, _M_cur).write(((iter_ ).clone()) ); } pub fn release ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this , _M_cur) .write( Ptr::<Ptr< Vec<i8> >>::null() ) ;
} }
impl Destructible for std_ranges___detail__DestroyGuard_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . _M_cur .clone()) ).is_null() ) { std_ranges___destroy_fn :: operator_call_1_class_std_basic_string_char__ptr_class_std_basic_string_char__ptr ( LvalueRef::bind(destroy_10.with(|v| v.as_pointer()) ) , this .with(|__s| __s . _M_first .clone()) , ( this .with(|__s| __s . _M_cur .clone()) .read() ) , ) ;
} } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___uninitialized_default_construct_fn {}
impl std_ranges___uninitialized_default_construct_fn {
    pub fn operator_call_1_class_std_basic_string_char__ptr_class_std_basic_string_char__ptr(
        this: LvalueRef<Const<Self>>,
        first_: Ptr<Vec<i8>>,
        mut last_: Ptr<Vec<i8>>,
    ) -> Ptr<Vec<i8>> {
        let this = this.const_cast();
        let first_: Value<Ptr<Vec<i8>>> = Rc::new(RefCell::new(first_));
        {
            object!(guard_, std_ranges___detail__DestroyGuard_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr_::constructor_1(LvalueRef::bind(first_ .as_pointer() )));
            'loop_: while ({ (*first_.borrow()).clone() } != { (last_).clone() }) {
                'for_body: {
                    {
                        let __p =
                            ({ __voidify_8(LvalueRef::bind({ (*first_.borrow()).clone() })) })
                                .reinterpret_cast::<Vec<i8>>();
                        (__p.clone()).write(vec![0]);
                        __p
                    };
                }
                (*first_.borrow_mut()).prefix_inc();
            }
            ({
                std_ranges___detail__DestroyGuard_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr_::release ( LvalueRef::bind(guard_ .as_pointer() ) , )
            });
            return (*first_.borrow()).clone();
        }
        panic!("ub: non-void function does not return a value")
    }
}
libcc2rs::shared_static!(
    pub static uninitialized_default_construct_11: Value<
        std_ranges___uninitialized_default_construct_fn,
    > = Rc::new(RefCell::new(
        <std_ranges___uninitialized_default_construct_fn>::default(),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___uninitialized_copy_fn {}
impl std_ranges___uninitialized_copy_fn {
    pub fn operator_call_1_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______class_std_basic_string_char__ptr_class_std_basic_string_char__ptr ( this: LvalueRef<Const<Self>> , ifirst_ : ParameterObject<RandomAccessIterator<Vec<i8>> > , ilast_ : ParameterObject<RandomAccessIterator<Vec<i8>> > , ofirst_ : Ptr< Vec<i8> > , mut olast_ : Ptr< Vec<i8> > , ) -> std_ranges_in_out_result___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_basic_string_char__std_char_traits_char___std_allocator_char___ptr_{
        let ifirst_ = ifirst_.as_pointer();
        let ilast_ = ilast_.as_pointer();
        let this = this.const_cast();
        let ofirst_: Value<Ptr<Vec<i8>>> = Rc::new(RefCell::new(ofirst_));
        {
            object!(guard_, std_ranges___detail__DestroyGuard_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr_::constructor_1(LvalueRef::bind(ofirst_ .as_pointer() )));
            'loop_: while (NotEqualComparable::is_not_equal(
                ((ifirst_).clone()).bind_lvalue_const(),
                ((ilast_).clone()).bind_lvalue_const(),
            )) && ({ (*ofirst_.borrow()).clone() } != { (olast_).clone() })
            {
                'for_body: {
                    {
                        let __p =
                            ({ __voidify_8(LvalueRef::bind({ (*ofirst_.borrow()).clone() })) })
                                .reinterpret_cast::<Vec<i8>>();
                        (__p.clone()).write({
                            (*(Indirection::indirection(((ifirst_).clone()).bind_lvalue_const()))
                                .as_pointer()
                                .upgrade()
                                .deref())
                            .clone()
                        });
                        __p
                    };
                }
                {
                    (*ofirst_.borrow_mut()).prefix_inc();
                    &(PrefixIncrement::prefix_increment(((ifirst_).clone()).bind_lvalue())
                        .as_pointer())
                };
            }
            ({
                std_ranges___detail__DestroyGuard_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr_::release ( LvalueRef::bind(guard_ .as_pointer() ) , )
            });
            return {
                let __v: Value<std_ranges_in_out_result___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_basic_string_char__std_char_traits_char___std_allocator_char___ptr_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                {
                    Constructor::construct(
                        (field_ptr!(__v.as_pointer(), in_)),
                        (((ifirst_).clone()).bind_rvalue(),),
                    );
                    (field_ptr!(__v.as_pointer(), out)).write((*ofirst_.borrow()).clone());
                };
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        }
        panic!("ub: non-void function does not return a value")
    }
}
libcc2rs::shared_static!(
    pub static uninitialized_copy_12: Value<std_ranges___uninitialized_copy_fn> =
        Rc::new(RefCell::new(<std_ranges___uninitialized_copy_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___uninitialized_fill_n_fn {}
impl std_ranges___uninitialized_fill_n_fn {
    pub fn operator_call_1_class_std_basic_string_char__ptr_chararr3arr(
        this: LvalueRef<Const<Self>>,
        first_: Ptr<Vec<i8>>,
        mut n_: isize,
        x_: Ptr<i8>,
    ) -> Ptr<Vec<i8>> {
        let this = this.const_cast();
        let first_: Value<Ptr<Vec<i8>>> = Rc::new(RefCell::new(first_));
        {
            object!(guard_, std_ranges___detail__DestroyGuard_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr_::constructor_1(LvalueRef::bind(first_ .as_pointer() )));
            'loop_: while (n_ > 0_isize) {
                'for_body: {
                    {
                        let __p =
                            ({ __voidify_8(LvalueRef::bind({ (*first_.borrow()).clone() })) })
                                .reinterpret_cast::<Vec<i8>>();
                        (__p.clone()).write({
                            let mut __bytes = (x_).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        });
                        __p
                    };
                }
                {
                    (*first_.borrow_mut()).prefix_inc();
                    &(n_.prefix_dec())
                };
            }
            ({
                std_ranges___detail__DestroyGuard_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr_::release ( LvalueRef::bind(guard_ .as_pointer() ) , )
            });
            return (*first_.borrow()).clone();
        }
        panic!("ub: non-void function does not return a value")
    }
}
libcc2rs::shared_static!(
    pub static uninitialized_fill_n_13: Value<std_ranges___uninitialized_fill_n_fn> = Rc::new(
        RefCell::new(<std_ranges___uninitialized_fill_n_fn>::default()),
    );
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___construct_at_fn {}
impl std_ranges___construct_at_fn {
    pub fn operator_call_1_class_std_basic_string_char__int_char(
        this: LvalueRef<Const<Self>>,
        mut location_: Ptr<Vec<i8>>,
        args__1: RvalueRef<i32>,
        args__2: RvalueRef<i8>,
    ) -> Ptr<Vec<i8>> {
        let this = this.const_cast();
        let args__1 = args__1.as_pointer();
        let args__2 = args__2.as_pointer();
        return ({
            construct_at_14(
                location_,
                RvalueRef::bind((args__1).clone()),
                RvalueRef::bind((args__2).clone()),
            )
        });
    }
}
libcc2rs::shared_static!(
    pub static construct_at_15: Value<std_ranges___construct_at_fn> =
        Rc::new(RefCell::new(<std_ranges___construct_at_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___destroy_at_fn {}
impl std_ranges___destroy_at_fn {
    pub fn operator_call_1_class_std_basic_string_char_(
        this: LvalueRef<Const<Self>>,
        mut location_: Ptr<Vec<i8>>,
    ) {
        let this = this.const_cast();
        {
            Destructible::destroy(ReferenceBinding::bind_lvalue((location_).clone()));
        }
    }
}
libcc2rs::shared_static!(
    pub static destroy_at_9: Value<std_ranges___destroy_at_fn> =
        Rc::new(RefCell::new(<std_ranges___destroy_at_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___destroy_n_fn {}
impl std_ranges___destroy_n_fn {
    pub fn operator_call_1_class_std_basic_string_char__ptr(
        this: LvalueRef<Const<Self>>,
        mut first_: Ptr<Vec<i8>>,
        mut n_: isize,
    ) -> Ptr<Vec<i8>> {
        let this = this.const_cast();
        {
            'loop_: while (n_ > 0_isize) {
                'for_body: {
                    std_ranges___destroy_at_fn::operator_call_1_class_std_basic_string_char_(
                        LvalueRef::bind(destroy_at_9.with(|v| v.as_pointer())),
                        ((first_).clone()),
                    );
                }
                {
                    first_.prefix_inc();
                    &(n_.prefix_dec())
                };
            }
            return first_;
        }
        panic!("ub: non-void function does not return a value")
    }
}
libcc2rs::shared_static!(
    pub static destroy_n_16: Value<std_ranges___destroy_n_fn> =
        Rc::new(RefCell::new(<std_ranges___destroy_n_fn>::default()));
);
libcc2rs::shared_static!(
    pub static elements_17: Value<std_ranges_views__Elements_0_> =
        Rc::new(RefCell::new(<std_ranges_views__Elements_0_>::default()));
);
libcc2rs::shared_static!(
    pub static elements_18: Value<std_ranges_views__Elements_1_> =
        Rc::new(RefCell::new(<std_ranges_views__Elements_1_>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct N {
    #[offset(0)]
    #[byte_size(32)]
    pub s: Vec<i8>,
}
impl N {
    pub fn constructor_1(this: Ptr<Self>, mut c: Ptr<i8>) {
        field!(this, s).write({
            let mut __bytes = (c).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
    }
    pub fn constructor_2(this: Ptr<Self>) {
        field!(this, s).write({
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"d")).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<N>) {
        let _a0 = _a0.as_pointer();
        field!(this, s).write(field!(_a0, s).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct Agg {
    #[offset(0)]
    pub a: i32,
    #[offset(8)]
    #[byte_size(32)]
    pub b: Vec<i8>,
    #[offset(40)]
    pub c: i32,
}
impl Agg {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Agg>) {
        let _a0 = _a0.as_pointer();
        field!(this, a).write({ (*_a0.upgrade().deref()).a });
        field!(this, b).write(field!(_a0, b).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        field!(this, c).write({ (*_a0.upgrade().deref()).c });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, a).write(0_i32);
        field!(this, b).write({
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"dflt")).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        field!(this, c).write((this.with(|__s| __s.a) + 1));
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let raw_: Value<Box<[u8]>> =
        Rc::new(RefCell::new((0..128).map(|_| 0_u8).collect::<Box<[u8]>>()));
    let mut p: Ptr<Vec<i8>> = raw_.decay().reinterpret_cast::<Vec<i8>>();
    object!(mut v, (CxxVector<Vec<i8>>), |v| {
        temporary!(__tmp_0: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        CxxVector::construct(
            (v),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (temporary!(
                    __tmp_0 = Rc::new(RefCell::new(Box::<[_]>::from([
                        {
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        },
                        {
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"bb")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        },
                        {
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"ccc")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        },
                    ])))
                )
                .decay()),
                3,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    let mut r : std_ranges_in_out_result___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_basic_string_char__std_char_traits_char___std_allocator_char___ptr_ = { temporary!(__tmp_1: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_2: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_1 = Rc::new(RefCell::new((v ).begin() ))); temporary!(__tmp_2 = Rc::new(RefCell::new((v ).end() ))); std_ranges___uninitialized_copy_fn :: operator_call_1_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______class_std_basic_string_char__ptr_class_std_basic_string_char__ptr ( LvalueRef::bind(uninitialized_copy_12.with(|v| v.as_pointer()) ) , ParameterObject::bind(__tmp_1.as_pointer()) , ParameterObject::bind(__tmp_2.as_pointer()) , (p ).clone() , p . offset ( ( 4 ) as isize ) , ) } ) } ;
    printf!(b"%td\n", ((r.out).clone() - (p).clone()) as i64);
    {
        temporary!(__tmp_3: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_4: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_3 = Rc::new(RefCell::new(3)));
            temporary!(__tmp_4 = Rc::new(RefCell::new(('z' as i8))));
            std_ranges___construct_at_fn::operator_call_1_class_std_basic_string_char__int_char(
                LvalueRef::bind(construct_at_15.with(|v| v.as_pointer())),
                p.offset((3) as isize),
                RvalueRef::bind(__tmp_3.as_pointer()),
                RvalueRef::bind(__tmp_4.as_pointer()),
            )
        })
    };
    {
        let mut i: i32 = 0;
        'loop_: while (i < 4) {
            'for_body: {
                printf!(b"%s ", (p.offset((i) as isize).decay()));
            }
            i.prefix_inc();
        }
    }
    std_ranges___destroy_fn :: operator_call_1_class_std_basic_string_char__ptr_class_std_basic_string_char__ptr ( LvalueRef::bind(destroy_10.with(|v| v.as_pointer()) ) , (p ).clone() , p . offset ( ( 4 ) as isize ) , ) ;
    std_ranges___uninitialized_fill_n_fn :: operator_call_1_class_std_basic_string_char__ptr_chararr3arr ( LvalueRef::bind(uninitialized_fill_n_13.with(|v| v.as_pointer()) ) , (p ).clone() , 2_isize , Ptr::<i8 >::from_string_literal(b"ff" ) , ) ;
    printf!(b"%s\n", (p.offset((1) as isize).decay()));
    std_ranges___destroy_n_fn::operator_call_1_class_std_basic_string_char__ptr(
        LvalueRef::bind(destroy_n_16.with(|v| v.as_pointer())),
        (p).clone(),
        2_isize,
    );
    std_ranges___uninitialized_default_construct_fn :: operator_call_1_class_std_basic_string_char__ptr_class_std_basic_string_char__ptr ( LvalueRef::bind(uninitialized_default_construct_11.with(|v| v.as_pointer()) ) , (p ).clone() , p . offset ( ( 2 ) as isize ) , ) ;
    printf!(b"[%s]\n", (p.offset((0) as isize).decay()));
    std_ranges___destroy_at_fn::operator_call_1_class_std_basic_string_char_(
        LvalueRef::bind(destroy_at_9.with(|v| v.as_pointer())),
        (p).clone(),
    );
    std_ranges___destroy_at_fn::operator_call_1_class_std_basic_string_char_(
        LvalueRef::bind(destroy_at_9.with(|v| v.as_pointer())),
        p.offset((1) as isize),
    );
    object!(x, (Agg), |x| {
        (field_ptr!(x.clone(), a)).write(4);
        (field_ptr!(x.clone(), b)).write({
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"dflt")).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        {
            let (__field, this) = (field_ptr!(x.clone(), c), x.clone());
            (__field.clone()).write((this.with(|__s| __s.a) + 1));
        }
    });
    object!(y, (Agg), |y| {
        (field_ptr!(y.clone(), a)).write(1);
        (field_ptr!(y.clone(), b)).write({
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"q")).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        {
            let (__field, this) = (field_ptr!(y.clone(), c), y.clone());
            (__field.clone()).write((this.with(|__s| __s.a) + 1));
        }
    });
    printf!(
        b"%d %s %d %s %d\n",
        { (*x.borrow()).c },
        (field_ref!(x.as_pointer(), b).decay()),
        { (*y.borrow()).a },
        (field_ref!(y.as_pointer(), b).decay()),
        { (*y.borrow()).c }
    );
    object!(q, (std_unique_ptr_Agg__std_default_delete_Agg__), |q| {
        temporary!(__tmp_5: Value<Agg > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_5, {
                (field_ptr!(__tmp_5.as_pointer(), a)).write(2);
                (field_ptr!(__tmp_5.as_pointer(), b)).write({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"dflt")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                });
                {
                    let (__field, this) =
                        (field_ptr!(__tmp_5.as_pointer(), c), __tmp_5.as_pointer());
                    (__field.clone()).write((this.with(|__s| __s.a) + 1));
                }
            });
            make_unique_7(q.clone(), RvalueRef::bind(__tmp_5.as_pointer()))
        })
    });
    printf!(
        b"%d\n",
        ({
            std_unique_ptr_Agg__std_default_delete_Agg__::operator_arrow(LvalueRef::bind(
                q.as_pointer(),
            ))
        })
        .with(|__s| __s.c)
    );
    return 0;
}
pub fn raw_address_19(object: LvalueRef<Vec<i8>>) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn construct_at_14(
    mut location: Ptr<Vec<i8>>,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<i8>,
) -> Ptr<Vec<i8>> {
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = ({ raw_address_19(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<Vec<i8>>();
            (__p.clone()).write(
                vec![(args_2.read()); ((args_1.read()) as usize) as usize]
                    .iter()
                    .cloned()
                    .chain(std::iter::once(0))
                    .collect::<Vec<_>>(),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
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
impl MoveAssignable for std_unique_ptr_Agg__std_default_delete_Agg__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_Agg__std_default_delete_Agg__::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = begin_0.with(|_| ());
    let _ = end_1.with(|_| ());
    let _ = advance_2.with(|_| ());
    let _ = next_3.with(|_| ());
    let _ = copy_4.with(|_| ());
    let _ = copy_n_5.with(|_| ());
    let _ = fill_n_6.with(|_| ());
    let _ = destroy_10.with(|_| ());
    let _ = uninitialized_default_construct_11.with(|_| ());
    let _ = uninitialized_copy_12.with(|_| ());
    let _ = uninitialized_fill_n_13.with(|_| ());
    let _ = construct_at_15.with(|_| ());
    let _ = destroy_at_9.with(|_| ());
    let _ = destroy_n_16.with(|_| ());
    let _ = elements_17.with(|_| ());
    let _ = elements_18.with(|_| ());
}
