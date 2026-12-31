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
pub struct std_integer_sequence_unsigned_long__0__1__2_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_integer_sequence_unsigned_long__2__0_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_integer_sequence_int__0__1__2__3__4_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_integer_sequence_unsigned_long__0__1__2__3_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_integer_sequence_unsigned_long__0__1_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_allocator_arg_t {}
impl std___cpp2rust_tuple_elements_0__int__int__int_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest_2: RvalueRef<i32>,
        rest_3: RvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        let rest_2 = rest_2.as_pointer();
        let rest_3 = rest_3.as_pointer();
        std___cpp2rust_tuple_elements_1__int__int_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            RvalueRef::bind((rest_2).clone()),
            RvalueRef::bind((rest_3).clone()),
        );
        field!(this, element).write((first.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(12)]
pub struct std___cpp2rust_tuple_elements_0__int__int__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_tuple_elements_1__int__int_,
    #[offset(8)]
    pub element: i32,
}
impl Upcast<std___cpp2rust_tuple_elements_1__int__int_>
    for std___cpp2rust_tuple_elements_0__int__int__int_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__int__int__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__int__int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__int__int_>
    for std___cpp2rust_tuple_elements_1__int__int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__int__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int__int__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_0__int__int__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_0__int__int__int_,
                __base
            ))
        })
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2__int_>
    for std___cpp2rust_tuple_elements_0__int__int__int_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__int__int__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2__int_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__int__int_>
    for std___cpp2rust_tuple_elements_2__int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int__int__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_1__int__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_1__int__int_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_tuple_elements_0__int__int__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_0__int__int__int_,
                __base
            ))
        })
    }
}
impl Upcast<std___cpp2rust_tuple_elements_3_> for std___cpp2rust_tuple_elements_0__int__int__int_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__int__int__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_3_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__int__int_>
    for std___cpp2rust_tuple_elements_3_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_3_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int__int__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_2__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_2__int_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_tuple_elements_1__int__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_1__int__int_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_tuple_elements_0__int__int__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_0__int__int__int_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tuple_elements_0__int__int__int_ {}
impl std___cpp2rust_tuple_elements_1__int__int_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest: RvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        let rest = rest.as_pointer();
        std___cpp2rust_tuple_elements_2__int_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            RvalueRef::bind((rest).clone()),
        );
        field!(this, element).write((first.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_1__int__int_ {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: std___cpp2rust_tuple_elements_2__int_,
    #[offset(4)]
    pub element: i32,
}
impl Upcast<std___cpp2rust_tuple_elements_2__int_> for std___cpp2rust_tuple_elements_1__int__int_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__int__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2__int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__int__int_>
    for std___cpp2rust_tuple_elements_2__int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__int__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_1__int__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_1__int__int_,
                __base
            ))
        })
    }
}
impl Upcast<std___cpp2rust_tuple_elements_3_> for std___cpp2rust_tuple_elements_1__int__int_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__int__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_3_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__int__int_> for std___cpp2rust_tuple_elements_3_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_3_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__int__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_2__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_2__int_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_tuple_elements_1__int__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_1__int__int_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tuple_elements_1__int__int_ {}
impl std___cpp2rust_tuple_elements_2__int_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_3_>::default());
        field!(this, element).write((first.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std___cpp2rust_tuple_elements_2__int_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_3_,
    #[offset(0)]
    pub element: i32,
}
impl Upcast<std___cpp2rust_tuple_elements_3_> for std___cpp2rust_tuple_elements_2__int_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_3_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_2__int_> for std___cpp2rust_tuple_elements_3_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_3_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_2__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_2__int_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tuple_elements_2__int_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_elements_3_ {}
impl std___cpp2rust_tuple_elements_3_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_3_ {
    fn default() -> Self {
        { std___cpp2rust_tuple_elements_3_ {} }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_elements_tag {}
pub fn __cpp2rust_element_0(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_2__int_>>,
) -> LvalueRef<Const<i32>> {
    let elements = elements.const_cast();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_1(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_1__int__int_>>,
) -> LvalueRef<Const<i32>> {
    let elements = elements.const_cast();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_2(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__int__int__int_>>,
) -> LvalueRef<Const<i32>> {
    let elements = elements.const_cast();
    return LvalueRef::bind(field_ptr!(elements, element));
}
impl std_tuple_int__int__int_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        values_0: RvalueRef<i32>,
        values_1: RvalueRef<i32>,
        values_2: RvalueRef<i32>,
    ) {
        let values_0 = values_0.as_pointer();
        let values_1 = values_1.as_pointer();
        let values_2 = values_2.as_pointer();
        std___cpp2rust_tuple_elements_0__int__int__int_::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind((values_0).clone()),
            RvalueRef::bind((values_1).clone()),
            RvalueRef::bind((values_2).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(12)]
pub struct std_tuple_int__int__int_ {
    #[offset(0)]
    #[byte_size(12)]
    pub __elements: std___cpp2rust_tuple_elements_0__int__int__int_,
}
pub fn get_3(t: LvalueRef<Const<std_tuple_int__int__int_>>) -> LvalueRef<Const<i32>> {
    let t = t.const_cast();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_0(LvalueRef::bind(field_ptr!(
                field_ptr!(field_ptr!(t, __elements), __base),
                __base
            )))
        })
        .const_cast(),
    );
}
pub fn get_4(t: LvalueRef<Const<std_tuple_int__int__int_>>) -> LvalueRef<Const<i32>> {
    let t = t.const_cast();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_1(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .const_cast(),
    );
}
pub fn get_5(t: LvalueRef<Const<std_tuple_int__int__int_>>) -> LvalueRef<Const<i32>> {
    let t = t.const_cast();
    return LvalueRef::bind(
        ({ __cpp2rust_element_2(LvalueRef::bind(field_ptr!(t, __elements))) }).const_cast(),
    );
}
pub fn make_tuple_6(
    values_0: RvalueRef<i32>,
    values_1: RvalueRef<i32>,
    values_2: RvalueRef<i32>,
) -> std_tuple_int__int__int_ {
    let values_0 = values_0.as_pointer();
    let values_1 = values_1.as_pointer();
    let values_2 = values_2.as_pointer();
    return {
        let __v: Value<std_tuple_int__int__int_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_tuple_int__int__int_::constructor_3_1(
            __v.as_pointer(),
            RvalueRef::bind((values_0).clone()),
            RvalueRef::bind((values_1).clone()),
            RvalueRef::bind((values_2).clone()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn pr_7(
    t: LvalueRef<Const<std_tuple_int__int__int_>>,
    mut _a1: std_integer_sequence_unsigned_long__0__1__2_,
) {
    let t = t.const_cast();
    {
        (printf!(
            b"%d ",
            (({ get_5(LvalueRef::bind((t).clone()),) })
                .const_cast()
                .read())
        ));
        {
            (printf!(
                b"%d ",
                (({ get_4(LvalueRef::bind((t).clone()),) })
                    .const_cast()
                    .read())
            ));
            (printf!(
                b"%d ",
                (({ get_3(LvalueRef::bind((t).clone()),) })
                    .const_cast()
                    .read())
            ))
        }
    };
}
pub fn pr_8(
    t: LvalueRef<Const<std_tuple_int__int__int_>>,
    mut _a1: std_integer_sequence_unsigned_long__2__0_,
) {
    let t = t.const_cast();
    {
        (printf!(
            b"%d ",
            (({ get_3(LvalueRef::bind((t).clone()),) })
                .const_cast()
                .read())
        ));
        (printf!(
            b"%d ",
            (({ get_5(LvalueRef::bind((t).clone()),) })
                .const_cast()
                .read())
        ))
    };
}
pub fn pr_9(
    t: LvalueRef<Const<std_tuple_int__int__int_>>,
    mut _a1: std_integer_sequence_unsigned_long__0__1_,
) {
    let t = t.const_cast();
    {
        (printf!(
            b"%d ",
            (({ get_5(LvalueRef::bind((t).clone()),) })
                .const_cast()
                .read())
        ));
        (printf!(
            b"%d ",
            (({ get_4(LvalueRef::bind((t).clone()),) })
                .const_cast()
                .read())
        ))
    };
}
pub fn sum_10(mut _a0: std_integer_sequence_int__0__1__2__3__4_) -> i32 {
    return (0 + (1 + (2 + (3 + (4 + 0)))));
}
pub fn sq_11(__return: Ptr<Box<[i32]>>, mut _a0: std_integer_sequence_unsigned_long__0__1__2__3_) {
    __return.write(Box::<[i32]>::from(
        ([
            (((0_u64 as u64).wrapping_mul((0_u64 as u64))) as i32),
            (((1_u64 as u64).wrapping_mul((1_u64 as u64))) as i32),
            (((2_u64 as u64).wrapping_mul((2_u64 as u64))) as i32),
            (((3_u64 as u64).wrapping_mul((3_u64 as u64))) as i32),
        ]),
    ));
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let t: Value<std_tuple_int__int__int_> = Rc::new(RefCell::new({
        temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_0 = Rc::new(RefCell::new(1)));
            temporary!(__tmp_1 = Rc::new(RefCell::new(2)));
            temporary!(__tmp_2 = Rc::new(RefCell::new(3)));
            make_tuple_6(
                RvalueRef::bind(__tmp_0.as_pointer()),
                RvalueRef::bind(__tmp_1.as_pointer()),
                RvalueRef::bind(__tmp_2.as_pointer()),
            )
        })
    }));
    ({
        pr_7(
            LvalueRef::bind(t.as_pointer()),
            <std_integer_sequence_unsigned_long__0__1__2_>::default(),
        )
    });
    ({
        pr_8(
            LvalueRef::bind(t.as_pointer()),
            <std_integer_sequence_unsigned_long__2__0_>::default(),
        )
    });
    printf!(
        b"%d\n",
        ({ sum_10(<std_integer_sequence_int__0__1__2__3__4_>::default(),) })
    );
    object!(a, (Box<[i32]>), |a| ({
        sq_11(
            a.clone(),
            <std_integer_sequence_unsigned_long__0__1__2__3_>::default(),
        )
    }));
    printf!(b"%d\n", { (*a.borrow())[3_usize] });
    let mut s: std_integer_sequence_unsigned_long__0__1_ =
        <std_integer_sequence_unsigned_long__0__1_>::default();
    ({ pr_9(LvalueRef::bind(t.as_pointer()), s) });
    0
}
impl CopyAssignable for std_tuple_int__int__int_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__int__int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int__int__int_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__int__int_::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {}
