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
pub struct std_default_sentinel_t {}
thread_local!(
    pub static default_sentinel_0: Value<std_default_sentinel_t> =
        Rc::new(RefCell::new(<std_default_sentinel_t>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_int_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<i32>,
}
impl std_reverse_iterator_int_ptr_ {}
impl IteratorTraits for std_reverse_iterator_int_ptr_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
thread_local!(
    pub static in_place_index_1: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
thread_local!(
    pub static disable_sized_range_2: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static enable_borrowed_range_3: Value<bool> = Rc::new(RefCell::new(true));
);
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
        const _: () = assert!(::std::mem::size_of::<i32>() > 0_usize, "sizeof(T) > 0");;
        p.delete();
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
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<i32>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_int_> =
            Rc::new(RefCell::new(<std_default_delete_int_>::default()));
        std_default_delete_int_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<i32>) {
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_2(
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
pub struct std_unique_ptr_int__std_default_delete_int__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_int_ptr__std_default_delete_int___true_,
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return field!(field!(this, data_), pointer_).cloned();
    }
}
impl Destructible for std_unique_ptr_int__std_default_delete_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    field!(field!(this, data_), pointer_).cloned(),
                )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
    }
}
pub fn make_unique_4(
    __return: Ptr<std_unique_ptr_int__std_default_delete_int__>,
    args: RvalueRef<i32>,
) {
    let args = args.as_pointer();
    std_unique_ptr_int__std_default_delete_int__::constructor_3_1(
        __return.clone(),
        Ptr::alloc(args.read()),
    );
    return;
}
thread_local!(
    pub static dynamic_extent_5: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
impl std_span_int__18446744073709551615_ {
    pub fn constructor_2_1(this: Ptr<Self>, mut first: Ptr<i32>, mut count: usize) {
        field!(this, data_).write(if count == 0_usize {
            Ptr::<i32>::null()
        } else {
            { to_address_6((first).clone()) }
        });
        field!(this, size_).write(count);
        {
            std_span_int__18446744073709551615_::__check(count)
        };
    }
}
impl std_span_int__18446744073709551615_ {
    pub fn constructor_3_2(this: Ptr<Self>, mut first: Ptr<i32>, mut last: Ptr<i32>) {
        field!(this, data_).write(if { (first).clone() } == { (last).clone() } {
            Ptr::<i32>::null()
        } else {
            { to_address_6((first).clone()) }
        });
        field!(this, size_).write((((last).clone() - (first).clone()) as i64) as usize);
        {
            std_span_int__18446744073709551615_::__check(field!(this, size_).read())
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_span_int__18446744073709551615_ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i32>,
    #[offset(8)]
    size_: usize,
}
impl std_span_int__18446744073709551615_ {
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn back(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({
                std_span_int__18446744073709551615_::operator_index(
                    LvalueRef::bind((this).clone()),
                    (field!(this, size_).read()).wrapping_sub(1_usize),
                )
            })
            .as_pointer(),
        );
    }
    pub fn operator_index(this: LvalueRef<Const<Self>>, mut i: usize) -> LvalueRef<i32> {
        let this = this.const_cast();
        if i >= field!(this, size_).read() {
            std::process::abort();
        }
        return LvalueRef::bind(field!(this, data_).cloned().offset((i) as isize));
    }
    pub fn data(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
    pub fn begin(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
    pub fn end(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return field!(this, data_)
            .cloned()
            .offset((field!(this, size_).read()) as isize);
    }
    fn __check(mut count: usize) {
        {}
    }
}
impl std_span_int__18446744073709551615_ {}
impl std_span_int__18446744073709551615_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views__Counted {}
impl std_ranges_views__Counted {
    pub fn operator_call_1_int_ptr(
        this: LvalueRef<Const<Self>>,
        mut i_: Ptr<i32>,
        mut n_: isize,
    ) -> std_span_int__18446744073709551615_ {
        let this = this.const_cast();
        {
            return {
                let __v: Value<std_span_int__18446744073709551615_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_span_int__18446744073709551615_::constructor_2_1(
                    __v.as_pointer(),
                    { __to_address_8((i_).clone()) },
                    n_ as usize,
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___(
        this: LvalueRef<Const<Self>>,
        i_: ParameterObject<RandomAccessIterator<i32>>,
        mut n_: i64,
    ) -> std_span_int__18446744073709551615_ {
        let i_ = i_.as_pointer();
        let this = this.const_cast();
        {
            return {
                let __v: Value<std_span_int__18446744073709551615_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_span_int__18446744073709551615_::constructor_2_1(
                    __v.as_pointer(),
                    { __normal_iterator_std___to_address_9(LvalueRef::bind((i_).clone())) },
                    n_ as usize,
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        }
        panic!("ub: non-void function does not return a value")
    }
}
thread_local!(
    pub static counted_10: Value<std_ranges_views__Counted> =
        Rc::new(RefCell::new(<std_ranges_views__Counted>::default()));
);
thread_local!(
    pub static elements_11: Value<std_ranges_views__Elements_0_> =
        Rc::new(RefCell::new(<std_ranges_views__Elements_0_>::default()));
);
thread_local!(
    pub static elements_12: Value<std_ranges_views__Elements_1_> =
        Rc::new(RefCell::new(<std_ranges_views__Elements_1_>::default()));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let x: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3, 4, 5])));
    object!(
        r,
        std_span_int__18446744073709551615_::constructor_3_2(
            x.decay(),
            x.decay().offset((5) as isize)
        )
    );
    let v: Value<std_span_int__18446744073709551615_> = Rc::new(RefCell::new({
        std_ranges_views__Counted::operator_call_1_int_ptr(
            LvalueRef::bind(counted_10.with(|v| v.as_pointer())),
            { std_span_int__18446744073709551615_::begin(LvalueRef::bind(r.as_pointer())) },
            4_isize,
        )
    }));
    printf!(
        b"%zu %d\n",
        { std_span_int__18446744073709551615_::size(LvalueRef::bind(v.as_pointer()),) },
        ({ std_span_int__18446744073709551615_::back(LvalueRef::bind(v.as_pointer()),) })
            .as_pointer()
            .read()
    );
    object!(mut w, CxxVector<i32>, |w| CxxVector::construct(
        w,
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([5, 6,])))).decay(),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_1: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_0: Value<std_span_int__18446744073709551615_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!( b"%d\n" ,  (  { std_span_int__18446744073709551615_::back ( LvalueRef::bind(temporary!(__tmp_0 = Rc::new(RefCell::new(  { let __object = counted_10.with(|v| v.as_pointer()) ; temporary!(__tmp_1 = Rc::new(RefCell::new((w ).begin() ))); std_ranges_views__Counted :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(__object) , ParameterObject::bind(__tmp_1.as_pointer()) , 2_i64 , ) }   )))) , ) }   ).as_pointer().read()  )
    };
    printf!(
        b"%d\n",
        ({
            to_address_6({
                std_span_int__18446744073709551615_::begin(LvalueRef::bind(r.as_pointer()))
            })
        })
        .read()
    );
    let s: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"abc")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_s = DestroyGuard::new(&s);
    {
        temporary!(__tmp_2: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(b"%s\n", {
            temporary!(__tmp_2 = Rc::new(RefCell::new(RandomAccessIterator::Vec(s.decay()))));
            to_address_13(LvalueRef::bind(__tmp_2.as_pointer()))
        })
    };
    object!(p, std_unique_ptr_int__std_default_delete_int__, |p| {
        temporary!(__tmp_3: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_3 = Rc::new(RefCell::new(4)));
            make_unique_4(p.clone(), RvalueRef::bind(__tmp_3.as_pointer()))
        }
    });
    printf!(
        b"%d\n",
        ({ to_address_14(LvalueRef::bind(p.as_pointer()),) }).read()
    );
    0
}
pub fn to_address_6(mut p: Ptr<i32>) -> Ptr<i32> {
    return p;
}
pub fn to_address_15(mut p: Ptr<i8>) -> Ptr<i8> {
    return p;
}
pub fn to_address_13(p: LvalueRef<Const<RandomAccessIterator<i8>>>) -> Ptr<i8> {
    let p = p.const_cast();
    {
        return {
            to_address_15(Indirection::indirection(((p).clone()).bind_lvalue_const()).as_pointer())
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn to_address_14(
    p: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
) -> Ptr<i32> {
    let p = p.const_cast();
    {
        return {
            to_address_6({
                std_unique_ptr_int__std_default_delete_int__::operator_arrow(LvalueRef::bind(
                    (p).clone(),
                ))
            })
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __to_address_8(mut p: Ptr<i32>) -> Ptr<i32> {
    return p;
}
pub fn __normal_iterator_std___to_address_9(
    it: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> Ptr<i32> {
    let it = it.const_cast();
    return (Indirection::indirection(((it).clone()).bind_lvalue_const())).as_pointer();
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
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_int__std_default_delete_int__::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = default_sentinel_0.with(|_| ());
    let _ = in_place_index_1.with(|_| ());
    let _ = disable_sized_range_2.with(|_| ());
    let _ = enable_borrowed_range_3.with(|_| ());
    let _ = dynamic_extent_5.with(|_| ());
    let _ = counted_10.with(|_| ());
    let _ = elements_11.with(|_| ());
    let _ = elements_12.with(|_| ());
}
