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
pub struct std_reverse_iterator_const_char_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<i8>,
}
impl std_reverse_iterator_const_char_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_char_ptr_ {
    type DifferenceType = isize;
    type ValueType = i8;
    type Pointer = Ptr<i8>;
    type Reference = LvalueRef<Const<i8>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_list_iterator_std_basic_string_char___false_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__
{
    type DifferenceType = isize;
    type ValueType = Vec<i8>;
    type Pointer = Ptr<Vec<i8>>;
    type Reference = LvalueRef<Vec<i8>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char___true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_list_iterator_std_basic_string_char___true_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char___true__
{
    type DifferenceType = isize;
    type ValueType = Vec<i8>;
    type Pointer = Ptr<Vec<i8>>;
    type Reference = LvalueRef<Const<Vec<i8>>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn begin_0(arr_: Ptr<Vec<i8>>) -> Ptr<Vec<i8>> {
    return (arr_).clone();
}
pub fn end_1(arr_: Ptr<Vec<i8>>) -> Ptr<Vec<i8>> {
    return arr_.offset((2_u64) as isize);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_allocator_arg_t {}
pub fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    args: LvalueRef<Vec<i8>>,
) -> Ptr<std___cpp2rust_list_node_std_basic_string_char__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(
                <std___cpp2rust_list_node_std_basic_string_char__ as ZeroInitialization>::zero_init(
                ),
            );
            std___cpp2rust_list_node_std_basic_string_char__::constructor_1_1(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_3(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    mut object: Ptr<std___cpp2rust_list_node_std_basic_string_char__>,
) {
    let allocator = allocator.const_cast();
    {
        {
            let __p = (object).clone();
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
#[byte_size(16)]
pub struct std_basic_string_view_char__std_char_traits_char__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i8>,
    #[offset(8)]
    size_: usize,
}
impl std_basic_string_view_char__std_char_traits_char__ {
    pub fn constructor_3(this: Ptr<Self>, mut chars: Ptr<i8>, mut n: usize) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write(n);
    }
    pub fn constructor_4(this: Ptr<Self>, mut chars: Ptr<i8>) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write({
            std_basic_string_view_char__std_char_traits_char__::__length((chars).clone())
        });
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn data(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
    pub fn compare_28(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_char__std_char_traits_char__,
    ) -> i32 {
        let this = this.const_cast();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < field!(this, size_).read()) && (i < other.size_) {
                'for_body: {
                    if {
                        char_traits_lt_5(
                            LvalueRef::bind(field!(this, data_).cloned().offset((i) as isize)),
                            LvalueRef::bind(other.data_.offset((i) as isize)),
                        )
                    } {
                        return -1_i32;
                    }
                    if {
                        char_traits_lt_5(
                            LvalueRef::bind(other.data_.offset((i) as isize)),
                            LvalueRef::bind(field!(this, data_).cloned().offset((i) as isize)),
                        )
                    } {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if field!(this, size_).read() < other.size_ {
            -1_i32
        } else {
            if field!(this, size_).read() > other.size_ {
                1
            } else {
                0
            }
        };
    }
    fn __length(mut chars: Ptr<i8>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_0: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_0 = Rc::new(RefCell::new(0_i8)));
                char_traits_eq_6(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_0.as_pointer()),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
}
pub fn operator_eq_7(
    a: std_basic_string_view_char__std_char_traits_char__,
    b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    let a: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(a));
    let b: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(b));
    return (({
        std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(a.as_pointer()))
    }) == ({
        std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(b.as_pointer()))
    })) && (({
        std_basic_string_view_char__std_char_traits_char__::compare_28(
            LvalueRef::bind(a.as_pointer()),
            { (*b.borrow()).clone() },
        )
    }) == 0);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_list_link {
    #[offset(0)]
    #[byte_size(8)]
    pub next: Ptr<std___cpp2rust_list_link>,
    #[offset(8)]
    #[byte_size(8)]
    pub previous: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_link {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_list_link {
    fn default() -> Self {
        {
            std___cpp2rust_list_link {
                next: Ptr::<std___cpp2rust_list_link>::null(),
                previous: Ptr::<std___cpp2rust_list_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_list_node_std_basic_string_char__ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Vec<i8>>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_list_link>::default());
        field!(this, value).write((*args.upgrade().deref()).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct std___cpp2rust_list_node_std_basic_string_char__ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_list_link,
    #[offset(16)]
    #[byte_size(32)]
    pub value: Vec<i8>,
}
impl std___cpp2rust_list_node_std_basic_string_char__ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_list_node_std_basic_string_char__>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base.clone() });
        field!(this, value)
            .write(field!(_a0, value).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_list_iterator_std_basic_string_char___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_std_basic_string_char___false_ {
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_list_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Vec<i8>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            field_ref!(
                (field!(this, __link_).cloned()).map_non_null(|__p| {
                    __p.derived_ptr::<std___cpp2rust_list_node_std_basic_string_char__>(
                        offset_of_field!(std___cpp2rust_list_node_std_basic_string_char__, __base),
                    )
                }),
                value
            )
            .as_pointer(),
        );
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_std_basic_string_char___false_> {
        let this = this.as_pointer();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_std_basic_string_char___false_ {
    type DifferenceType = isize;
    type ValueType = Vec<i8>;
    type Pointer = Ptr<Vec<i8>>;
    type Reference = LvalueRef<Vec<i8>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl std___cpp2rust_list_iterator_std_basic_string_char___true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char___false_>>,
    ) {
        let other = other.const_cast();
        field!(this, __link_).write(field!(other, __link_).cloned());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_list_iterator_std_basic_string_char___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_std_basic_string_char___true_ {}
impl IteratorTraits for std___cpp2rust_list_iterator_std_basic_string_char___true_ {
    type DifferenceType = isize;
    type ValueType = Vec<i8>;
    type Pointer = Ptr<Vec<i8>>;
    type Reference = LvalueRef<Const<Vec<i8>>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_eq_9(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char___false_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } == { field!(b, __link_).cloned() };
}
pub fn operator_ne_10(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char___false_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
impl std_list_std_basic_string_char___std_allocator_std_basic_string_char___ {
    pub fn constructor_5_1(
        this: Ptr<Self>,
        first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
        last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
        allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    ) {
        let first = first.as_pointer();
        let last = last.as_pointer();
        let allocator = allocator.const_cast();
        field!(this, end_).write(Ptr::alloc(<std___cpp2rust_list_link>::default()));
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(Default::default());
        {
            std_list_std_basic_string_char___std_allocator_std_basic_string_char___::__reset(
                LvalueRef::bind(this.clone()),
            )
        };
        {
            temporary!(__tmp_1: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_2: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_3: Value<std___cpp2rust_list_iterator_std_basic_string_char___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = this.clone();
                temporary!(
                    __tmp_1,
                    Constructor::construct(
                        __tmp_1.as_pointer(),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_2,
                    Constructor::construct(
                        __tmp_2.as_pointer(),
                        (((last).clone()).bind_lvalue_const(),)
                    )
                );
                std_list_std_basic_string_char___std_allocator_std_basic_string_char___::insert_52_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______0 ( LvalueRef::bind(__object) , { let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_basic_string_char___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_3 = Rc::new(RefCell::new(  { std_list_std_basic_string_char___std_allocator_std_basic_string_char___::end_22 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ParameterObject::bind(__tmp_1.as_pointer()) , ParameterObject::bind(__tmp_2.as_pointer()) , )
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std_list_std_basic_string_char___std_allocator_std_basic_string_char___ {
    #[offset(0)]
    #[byte_size(8)]
    end_: Ptr<std___cpp2rust_list_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    allocator_: CxxAllocator<Vec<i8>>,
}
impl std_list_std_basic_string_char___std_allocator_std_basic_string_char___ {
    pub fn begin_19(
        this: LvalueRef<Self>,
    ) -> std___cpp2rust_list_iterator_std_basic_string_char___false_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char___false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_std_basic_string_char___false_::constructor_2(
                __v.as_pointer(),
                field!(field!(this, end_).cloned(), next).cloned(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn end_22(
        this: LvalueRef<Self>,
    ) -> std___cpp2rust_list_iterator_std_basic_string_char___false_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char___false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_std_basic_string_char___false_::constructor_2(
                __v.as_pointer(),
                field!(this, end_).cloned(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let mut link: Ptr<std___cpp2rust_list_link> =
            field!(field!(this, end_).cloned(), next).cloned();
        'loop_: while { (link).clone() } != { field!(this, end_).cloned() } {
            let mut next: Ptr<std___cpp2rust_list_link> = field!(link, next).cloned();
            {
                std_list_std_basic_string_char___std_allocator_std_basic_string_char___::__delete(
                    LvalueRef::bind(this.clone()),
                    (link).map_non_null(|__p| {
                        __p.derived_ptr::<std___cpp2rust_list_node_std_basic_string_char__>(
                            offset_of_field!(
                                std___cpp2rust_list_node_std_basic_string_char__,
                                __base
                            ),
                        )
                    }),
                )
            };
            link = (next).clone();
        }
        ({
            std_list_std_basic_string_char___std_allocator_std_basic_string_char___::__reset(
                LvalueRef::bind(this.clone()),
            )
        });
    }
    fn __delete(
        this: LvalueRef<Self>,
        mut node: Ptr<std___cpp2rust_list_node_std_basic_string_char__>,
    ) {
        let this = this.as_pointer();
        {
            __cpp2rust_delete_3(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (node).clone(),
            )
        };
    }
    fn __reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, end_).cloned(), next).write(field!(this, end_).cloned());
        field!(field!(this, end_).cloned(), previous).write(field!(this, end_).cloned());
        field!(this, size_).write(0_usize);
    }
    fn __link(
        this: LvalueRef<Self>,
        mut next: Ptr<std___cpp2rust_list_link>,
        mut link: Ptr<std___cpp2rust_list_link>,
    ) -> std___cpp2rust_list_iterator_std_basic_string_char___false_ {
        let this = this.as_pointer();
        field!(link, next).write((next).clone());
        field!(link, previous).write(field!(next, previous).cloned());
        field!(field!(next, previous).cloned(), next).write((link).clone());
        field!(next, previous).write((link).clone());
        field!(this, size_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return {
            let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char___false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_std_basic_string_char___false_::constructor_2(
                __v.as_pointer(),
                (link).clone(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn insert_52_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_std_basic_string_char___true_,
        first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
        last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    ) -> std___cpp2rust_list_iterator_std_basic_string_char___false_ {
        let first = first.as_pointer();
        let last = last.as_pointer();
        let this = this.as_pointer();
        let mut before: Ptr<std___cpp2rust_list_link> = field!(position.__link_, previous).cloned();
        'loop_: while NotEqualComparable::is_not_equal(
            ((first).clone()).bind_lvalue_const(),
            ((last).clone()).bind_lvalue_const(),
        ) {
            {
                std_list_std_basic_string_char___std_allocator_std_basic_string_char___::__link ( LvalueRef::bind(this.clone()) , (position . __link_ ).clone() , (  { std_list_std_basic_string_char___std_allocator_std_basic_string_char___::__new_75_class_std_basic_string_char__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (Indirection::indirection(((first ).clone()).bind_lvalue_const())).as_pointer() ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) , )
            };
            PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
        }
        return {
            let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char___false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_std_basic_string_char___false_::constructor_2(
                __v.as_pointer(),
                field!(before, next).cloned(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __new_75_class_std_basic_string_char__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Vec<i8>>,
    ) -> Ptr<std___cpp2rust_list_node_std_basic_string_char__> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return {
            __cpp2rust_new_node_2(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind((args).clone()),
            )
        };
    }
}
impl Destructible for std_list_std_basic_string_char___std_allocator_std_basic_string_char___ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_list_std_basic_string_char___std_allocator_std_basic_string_char___::clear(
                LvalueRef::bind(this.clone()),
            )
        };
        field!(this, end_).cloned().delete();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
pub fn operator_eq_11(p: LvalueRef<Const<P>>, mut x: i32) -> bool {
    let p = p.const_cast();
    return { field!(p, a).read() } == { x };
}
pub fn operator_eq_12(p: LvalueRef<Const<P>>, q: LvalueRef<Const<P>>) -> bool {
    let p = p.const_cast();
    let q = q.const_cast();
    return ({ field!(p, a).read() } == { field!(q, a).read() })
        && ({ field!(p, b).read() } == { field!(q, b).read() });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct P {
    #[offset(0)]
    pub a: i32,
    #[offset(4)]
    pub b: i32,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(mut v, CxxVector<Vec<i8>>, |v| {
        temporary!(__tmp_4: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        CxxVector::construct(
            v,
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                temporary!(
                    __tmp_4 = Rc::new(RefCell::new(Box::<[_]>::from([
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
                        {
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"c")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        },
                    ])))
                )
                .decay(),
                3,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    {
        temporary!(__tmp_9: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_10: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_8: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_13: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_14: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                {
                    let mut __tmp_6 = {
                        (match (
                            temporary!(__tmp_8, {
                                temporary!(__tmp_9 = Rc::new(RefCell::new((v).begin())));
                                temporary!(__tmp_10 = Rc::new(RefCell::new((v).end())));
                                find_13(
                                    __tmp_8.as_pointer(),
                                    ParameterObject::bind(__tmp_9.as_pointer()),
                                    ParameterObject::bind(__tmp_10.as_pointer()),
                                    Ptr::<i8>::from_string_literal(b"b"),
                                )
                            }),
                            (Rc::new(RefCell::new((v).begin()))).as_pointer(),
                        ) {
                            (__tmp_7, __tmp_11) => {
                                let __r: Value<isize> = Rc::new(RefCell::new(0));
                                Subtraction::subtraction(
                                    __r.as_pointer(),
                                    ((__tmp_7).clone()).bind_lvalue_const(),
                                    ((__tmp_11).clone()).bind_lvalue_const(),
                                );
                                __r.as_pointer().read()
                            }
                        }) as i64
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_6));
                    libcc2rs::cout()
                },
                {
                    ({
                        temporary!(__tmp_13 = Rc::new(RefCell::new((v).begin())));
                        temporary!(__tmp_14 = Rc::new(RefCell::new((v).end())));
                        count_14(
                            ParameterObject::bind(__tmp_13.as_pointer()),
                            ParameterObject::bind(__tmp_14.as_pointer()),
                            Ptr::<i8>::from_string_literal(b"c"),
                        )
                    }) as i64
                },
            ) {
                (__tmp_5, mut __tmp_12) => {
                    __tmp_5.with_mut(|__v: &mut Stream| __v.put(__tmp_12));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    object!(
        l,
        std_list_std_basic_string_char___std_allocator_std_basic_string_char___,
        |l| {
            temporary!(__tmp_15: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_16: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_17: Value<CxxAllocator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_list_std_basic_string_char___std_allocator_std_basic_string_char___::constructor_5_1(
                l.clone(),
                ParameterObject::bind(temporary!(__tmp_15 = Rc::new(RefCell::new((v).begin())))),
                ParameterObject::bind(temporary!(__tmp_16 = Rc::new(RefCell::new((v).end())))),
                LvalueRef::bind(temporary!(
                    __tmp_17 = Rc::new(RefCell::new(CxxAllocator::zero_init()))
                )),
            )
        }
    );
    {
        temporary!(__tmp_20: Value<std___cpp2rust_list_iterator_std_basic_string_char___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_23: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_22: Value<std___cpp2rust_list_iterator_std_basic_string_char___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_24: Value<std___cpp2rust_list_iterator_std_basic_string_char___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                {
                    let mut __tmp_19 = {
                        ( *(  { std___cpp2rust_list_iterator_std_basic_string_char___false_ :: operator_deref ( LvalueRef::bind(temporary!(__tmp_20 = Rc::new(RefCell::new(  { find_15 (   { std_list_std_basic_string_char___std_allocator_std_basic_string_char___::begin_19 ( LvalueRef::bind(l .as_pointer() ) , ) }   ,   { std_list_std_basic_string_char___std_allocator_std_basic_string_char___::end_22 ( LvalueRef::bind(l .as_pointer() ) , ) }   , Ptr::<i8 >::from_string_literal(b"c" ) , ) }   )))) , ) }   ).as_pointer().upgrade().deref()  ).clone()
                    };
                    libcc2rs::cout()
                        .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_19)));
                    libcc2rs::cout()
                },
                {
                    {
                        temporary!(
                            __tmp_22 = Rc::new(RefCell::new({
                                temporary!(__tmp_23, std_basic_string_view_char__std_char_traits_char__::constructor_4(__tmp_23.as_pointer(), Ptr::<i8 >::from_string_literal(b"zz" ) ) );
                                find_16(
                                    {
                                        std_list_std_basic_string_char___std_allocator_std_basic_string_char___::begin_19 ( LvalueRef::bind(l .as_pointer() ) , )
                                    },
                                    {
                                        std_list_std_basic_string_char___std_allocator_std_basic_string_char___::end_22 ( LvalueRef::bind(l .as_pointer() ) , )
                                    },
                                    LvalueRef::bind(__tmp_23.as_pointer()),
                                )
                            }))
                        );
                        temporary!(
                            __tmp_24 = Rc::new(RefCell::new({
                                std_list_std_basic_string_char___std_allocator_std_basic_string_char___::end_22 ( LvalueRef::bind(l .as_pointer() ) , )
                            }))
                        );
                        operator_eq_9(
                            LvalueRef::bind(__tmp_22.as_pointer()),
                            LvalueRef::bind(__tmp_24.as_pointer()),
                        )
                    }
                },
            ) {
                (__tmp_18, mut __tmp_21) => {
                    __tmp_18.with_mut(|__v: &mut Stream| __v.put(__tmp_21));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    let k: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::from_string_literal(b"b")));
    {
        temporary!(__tmp_27: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_28: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_26: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            {
                let mut __tmp_25 = {
                    (*(Indirection::indirection(
                        (temporary!(__tmp_26, {
                            temporary!(__tmp_27 = Rc::new(RefCell::new((v).begin())));
                            temporary!(__tmp_28 = Rc::new(RefCell::new((v).end())));
                            find_17(
                                __tmp_26.as_pointer(),
                                ParameterObject::bind(__tmp_27.as_pointer()),
                                ParameterObject::bind(__tmp_28.as_pointer()),
                                LvalueRef::bind(k.as_pointer()),
                            )
                        }))
                        .bind_lvalue_const(),
                    ))
                    .as_pointer()
                    .upgrade()
                    .deref())
                    .clone()
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_25)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    object!(mut ps, CxxVector<P>, |ps| CxxVector::construct(
        ps,
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([
                P { a: 1, b: 2 },
                P { a: 3, b: 4 },
            ]))))
            .decay(),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_32: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_33: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_34: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_31: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_37: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_38: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_39: Value<P > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_36: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                {
                    let mut __tmp_30 = {
                        field!(
                            Indirection::indirection(
                                (temporary!(__tmp_31, {
                                    temporary!(__tmp_32 = Rc::new(RefCell::new((ps).begin())));
                                    temporary!(__tmp_33 = Rc::new(RefCell::new((ps).end())));
                                    temporary!(__tmp_34 = Rc::new(RefCell::new(3)));
                                    find_18(
                                        __tmp_31.as_pointer(),
                                        ParameterObject::bind(__tmp_32.as_pointer()),
                                        ParameterObject::bind(__tmp_33.as_pointer()),
                                        LvalueRef::bind(__tmp_34.as_pointer()),
                                    )
                                }))
                                .bind_lvalue_const()
                            )
                            .as_pointer(),
                            b
                        )
                        .read()
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_30));
                    libcc2rs::cout()
                },
                {
                    Cpp17EqualityComparable::is_equal(
                        (temporary!(__tmp_36, {
                            temporary!(__tmp_39 = Rc::new(RefCell::new(P { a: 3, b: 5 })));
                            {
                                let __it =
                                    (temporary!(__tmp_37 = Rc::new(RefCell::new((ps).begin()))))
                                        .bind_parameter_object();
                                let __last =
                                    (temporary!(__tmp_38 = Rc::new(RefCell::new((ps).end()))))
                                        .bind_parameter_object();
                                let __value = <P>::reference_from(
                                    (__tmp_39.as_pointer()).bind_lvalue_const(),
                                );
                                while NotEqualComparable::is_not_equal(
                                    __it.as_pointer().bind_lvalue_const(),
                                    __last.as_pointer().bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                    __value.clone(),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        __it.as_pointer().bind_lvalue(),
                                    );
                                }
                                Constructor::construct(
                                    __tmp_36.as_pointer(),
                                    (__it.as_pointer().bind_rvalue(),),
                                );
                            }
                        }))
                        .bind_lvalue_const(),
                        ((Rc::new(RefCell::new((ps).end()))).as_pointer()).bind_lvalue_const(),
                    )
                },
            ) {
                (__tmp_29, mut __tmp_35) => {
                    __tmp_29.with_mut(|__v: &mut Stream| __v.put(__tmp_35));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    object!(mut n, CxxVector<i64>, |n| CxxVector::construct(
        n,
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([1_i64, 2_i64, 3_i64,])))).decay(),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_44: Value<RandomAccessIterator<i64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_45: Value<RandomAccessIterator<i64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_46: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_43: Value<RandomAccessIterator<i64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_50: Value<RandomAccessIterator<i64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_51: Value<RandomAccessIterator<i64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_52: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_49: Value<RandomAccessIterator<i64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                {
                    let mut __tmp_41 = {
                        (match (
                            temporary!(__tmp_43, {
                                temporary!(__tmp_44 = Rc::new(RefCell::new((n).begin())));
                                temporary!(__tmp_45 = Rc::new(RefCell::new((n).end())));
                                temporary!(__tmp_46 = Rc::new(RefCell::new(2)));
                                find_19(
                                    __tmp_43.as_pointer(),
                                    ParameterObject::bind(__tmp_44.as_pointer()),
                                    ParameterObject::bind(__tmp_45.as_pointer()),
                                    LvalueRef::bind(__tmp_46.as_pointer()),
                                )
                            }),
                            (Rc::new(RefCell::new((n).begin()))).as_pointer(),
                        ) {
                            (__tmp_42, __tmp_47) => {
                                let __r: Value<isize> = Rc::new(RefCell::new(0));
                                Subtraction::subtraction(
                                    __r.as_pointer(),
                                    ((__tmp_42).clone()).bind_lvalue_const(),
                                    ((__tmp_47).clone()).bind_lvalue_const(),
                                );
                                __r.as_pointer().read()
                            }
                        }) as i64
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_41));
                    libcc2rs::cout()
                },
                {
                    Cpp17EqualityComparable::is_equal(
                        (temporary!(__tmp_49, {
                            temporary!(__tmp_50 = Rc::new(RefCell::new((n).begin())));
                            temporary!(__tmp_51 = Rc::new(RefCell::new((n).end())));
                            temporary!(__tmp_52 = Rc::new(RefCell::new(2.5_f64)));
                            find_20(
                                __tmp_49.as_pointer(),
                                ParameterObject::bind(__tmp_50.as_pointer()),
                                ParameterObject::bind(__tmp_51.as_pointer()),
                                LvalueRef::bind(__tmp_52.as_pointer()),
                            )
                        }))
                        .bind_lvalue_const(),
                        ((Rc::new(RefCell::new((n).end()))).as_pointer()).bind_lvalue_const(),
                    )
                },
            ) {
                (__tmp_40, mut __tmp_48) => {
                    __tmp_40.with_mut(|__v: &mut Stream| __v.put(__tmp_48));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    let arr: Value<Box<[Vec<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"x")).to_c_bytes();
            __bytes.push(0);
            __bytes
        },
        {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"y")).to_c_bytes();
            __bytes.push(0);
            __bytes
        },
    ])));
    let _dtor_arr = DestroyGuard::new(&arr);
    {
        {
            let mut __tmp_53 = {
                (({
                    find_21(
                        { begin_0(arr.decay()) },
                        { end_1(arr.decay()) },
                        Ptr::<i8>::from_string_literal(b"y"),
                    )
                }) - arr.decay()) as i64
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_53));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    let buf: Value<Box<[i8]>> = Rc::new(RefCell::new(i8::array_from_literal(b"hello\0")));
    {
        temporary!(__tmp_55: Value<Ptr< i8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_56: Value<Ptr< i8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            {
                let mut __tmp_54 = {
                    ({
                        let __v: Value<Ptr<i8>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        {
                            let __it = (temporary!(__tmp_55 = Rc::new(RefCell::new(buf.decay()))))
                                .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_56 = Rc::new(RefCell::new(buf.decay().offset((5) as isize)))
                            ))
                            .bind_parameter_object();
                            let __value = <i8>::reference_from('l' as i8);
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
                                __v.as_pointer(),
                                (__it.as_pointer().bind_rvalue(),),
                            );
                        };
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    } - buf.decay()) as i64
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_54));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    0
}
pub fn find_13(
    __return: Ptr<RandomAccessIterator<Vec<i8>>>,
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    value: Ptr<i8>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    'loop_: while (NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && (!(match (
        (Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer(),
    ) {
        (__tmp_57,) => (value).with_c_str(|__s| {
            (*__tmp_57.upgrade().deref())[..(*__tmp_57.upgrade().deref()).len().saturating_sub(1)]
                == *__s
        }),
    })) {
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct(__return.clone(), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn find_15(
    first: std___cpp2rust_list_iterator_std_basic_string_char___false_,
    last: std___cpp2rust_list_iterator_std_basic_string_char___false_,
    value: Ptr<i8>,
) -> std___cpp2rust_list_iterator_std_basic_string_char___false_ {
    let first: Value<std___cpp2rust_list_iterator_std_basic_string_char___false_> =
        Rc::new(RefCell::new(first));
    let last: Value<std___cpp2rust_list_iterator_std_basic_string_char___false_> =
        Rc::new(RefCell::new(last));
    'loop_: while ({
        operator_ne_10(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    }) && (!(match (({
        std___cpp2rust_list_iterator_std_basic_string_char___false_::operator_deref(
            LvalueRef::bind(first.as_pointer()),
        )
    })
    .as_pointer(),)
    {
        (__tmp_58,) => (value).with_c_str(|__s| {
            (*__tmp_58.upgrade().deref())[..(*__tmp_58.upgrade().deref()).len().saturating_sub(1)]
                == *__s
        }),
    })) {
        std___cpp2rust_list_iterator_std_basic_string_char___false_::operator_inc_6(
            LvalueRef::bind(first.as_pointer()),
        );
    }
    return (*first.borrow()).clone();
}
pub fn find_16(
    first: std___cpp2rust_list_iterator_std_basic_string_char___false_,
    last: std___cpp2rust_list_iterator_std_basic_string_char___false_,
    value: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
) -> std___cpp2rust_list_iterator_std_basic_string_char___false_ {
    let value = value.const_cast();
    let first: Value<std___cpp2rust_list_iterator_std_basic_string_char___false_> =
        Rc::new(RefCell::new(first));
    let last: Value<std___cpp2rust_list_iterator_std_basic_string_char___false_> =
        Rc::new(RefCell::new(last));
    'loop_: while ({
        operator_ne_10(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    }) && (!({
        operator_eq_7(
            {
                basic_string_convert_22(LvalueRef::bind(
                    ({
                        std___cpp2rust_list_iterator_std_basic_string_char___false_::operator_deref(
                            LvalueRef::bind(first.as_pointer()),
                        )
                    })
                    .as_pointer(),
                ))
            },
            value.read(),
        )
    })) {
        std___cpp2rust_list_iterator_std_basic_string_char___false_::operator_inc_6(
            LvalueRef::bind(first.as_pointer()),
        );
    }
    return (*first.borrow()).clone();
}
pub fn find_17(
    __return: Ptr<RandomAccessIterator<Vec<i8>>>,
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    value: LvalueRef<Const<Ptr<i8>>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    'loop_: while (NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && (!(match (
        (Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer(),
    ) {
        (__tmp_59,) => (value.read()).with_c_str(|__s| {
            (*__tmp_59.upgrade().deref())[..(*__tmp_59.upgrade().deref()).len().saturating_sub(1)]
                == *__s
        }),
    })) {
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct(__return.clone(), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn find_18(
    __return: Ptr<RandomAccessIterator<P>>,
    first: ParameterObject<RandomAccessIterator<P>>,
    last: ParameterObject<RandomAccessIterator<P>>,
    value: LvalueRef<Const<i32>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    'loop_: while (NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && (!({
        operator_eq_11(
            LvalueRef::bind(
                (Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer(),
            ),
            value.read(),
        )
    })) {
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct(__return.clone(), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn find_19(
    __return: Ptr<RandomAccessIterator<i64>>,
    first: ParameterObject<RandomAccessIterator<i64>>,
    last: ParameterObject<RandomAccessIterator<i64>>,
    value: LvalueRef<Const<i32>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    'loop_: while (NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && (!({
        (Indirection::indirection(((first).clone()).bind_lvalue_const()))
            .as_pointer()
            .read()
    } == { (value.read()) as i64 }))
    {
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct(__return.clone(), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn find_20(
    __return: Ptr<RandomAccessIterator<i64>>,
    first: ParameterObject<RandomAccessIterator<i64>>,
    last: ParameterObject<RandomAccessIterator<i64>>,
    value: LvalueRef<Const<f64>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    'loop_: while (NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && (!({
        ((Indirection::indirection(((first).clone()).bind_lvalue_const()))
            .as_pointer()
            .read()) as f64
    } == { value.read() }))
    {
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct(__return.clone(), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn find_21(mut first: Ptr<Vec<i8>>, mut last: Ptr<Vec<i8>>, value: Ptr<i8>) -> Ptr<Vec<i8>> {
    'loop_: while ({ (first).clone() } != { (last).clone() })
        && (!((value).with_c_str(|__s| {
            (*first.upgrade().deref())[..(*first.upgrade().deref()).len().saturating_sub(1)] == *__s
        })))
    {
        first.prefix_inc();
    }
    return first;
}
pub fn count_14(
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    value: Ptr<i8>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let mut n: isize = 0_isize;
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if match (
                (Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer(),
            ) {
                (__tmp_60,) => (value).with_c_str(|__s| {
                    (*__tmp_60.upgrade().deref())
                        [..(*__tmp_60.upgrade().deref()).len().saturating_sub(1)]
                        == *__s
                }),
            } {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return n;
}
pub fn allocator_allocate_23(
    self_: LvalueRef<CxxAllocator<P>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<P> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<P> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_24(
    self_: LvalueRef<CxxAllocator<i64>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i64> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i64> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_25(
    self_: LvalueRef<CxxAllocator<Vec<i8>>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<Vec<i8>> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<Vec<i8>> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_26(_a0: LvalueRef<Const<CxxAllocator<P>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(8usize as u64)
        as usize;
}
pub fn allocator_max_size_27(_a0: LvalueRef<Const<CxxAllocator<i64>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i64>() as u64) as usize;
}
pub fn allocator_max_size_28(_a0: LvalueRef<Const<CxxAllocator<Vec<i8>>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(32usize as u64)
        as usize;
}
pub fn allocator_construct_29(
    _a0: LvalueRef<CxxAllocator<Vec<i8>>>,
    mut object: Ptr<Vec<i8>>,
    args: LvalueRef<Const<Vec<i8>>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Vec<i8>>();
        (__p.clone()).write({ (*args.upgrade().deref()).clone() });
        __p
    };
}
pub fn allocator_construct_30(
    _a0: LvalueRef<CxxAllocator<P>>,
    mut object: Ptr<P>,
    args: LvalueRef<Const<P>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<P>();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_construct_31(
    _a0: LvalueRef<CxxAllocator<i64>>,
    mut object: Ptr<i64>,
    args: LvalueRef<Const<i64>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i64>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_32(
    _a0: LvalueRef<CxxAllocator<Vec<i8>>>,
    mut object: Ptr<Vec<i8>>,
    args: RvalueRef<Vec<i8>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Vec<i8>>();
        (__p.clone()).write(args.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        __p
    };
}
pub fn allocator_construct_33(
    _a0: LvalueRef<CxxAllocator<P>>,
    mut object: Ptr<P>,
    args: RvalueRef<P>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<P>();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_construct_34(
    _a0: LvalueRef<CxxAllocator<i64>>,
    mut object: Ptr<i64>,
    args: RvalueRef<i64>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i64>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_destroy_35(_a0: LvalueRef<CxxAllocator<P>>, mut object: Ptr<P>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_36(_a0: LvalueRef<CxxAllocator<i64>>, mut object: Ptr<i64>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_37(_a0: LvalueRef<CxxAllocator<Vec<i8>>>, mut object: Ptr<Vec<i8>>) {
    let _a0 = _a0.as_pointer();
    Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
}
pub fn basic_string_convert_22(
    self_: LvalueRef<Const<Vec<i8>>>,
) -> std_basic_string_view_char__std_char_traits_char__ {
    let self_ = self_.const_cast();
    return {
        let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_basic_string_view_char__std_char_traits_char__::constructor_3(
            __v.as_pointer(),
            self_.decay(),
            { (*self_.upgrade().deref()).len() - 1 },
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn char_traits_eq_6(a: LvalueRef<Const<i8>>, b: LvalueRef<Const<i8>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { (a.read()) as i32 } == { (b.read()) as i32 };
}
pub fn char_traits_lt_5(a: LvalueRef<Const<i8>>, b: LvalueRef<Const<i8>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return { ((a.read()) as u8) as i32 } < { ((b.read()) as u8) as i32 };
    }
    panic!("ub: non-void function does not return a value")
}
impl Cpp17EqualityComparable<Self, LvalueRef<Self>, LvalueRef<Const<Self>>> for P {
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Self>, b: LvalueRef<Const<Self>>) {
        let a = a.as_pointer();
        let b = b.const_cast();
        __return
            .write({ operator_eq_12(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for P {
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
impl CopyAssignable for std_list_std_basic_string_char___std_allocator_std_basic_string_char___ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_list_std_basic_string_char___std_allocator_std_basic_string_char___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_list_std_basic_string_char___std_allocator_std_basic_string_char___ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_list_std_basic_string_char___std_allocator_std_basic_string_char___::move_assign is never defined"
        )
    }
}
pub fn __cpp2rust_init_globals() {}
