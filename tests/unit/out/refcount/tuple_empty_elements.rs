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
pub struct std_allocator_arg_t {}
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
pub struct std_default_delete_int_ {}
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
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_int__std_default_delete_int__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_int_ptr__std_default_delete_int___true_,
}
impl std_unique_ptr_int__std_default_delete_int__ {}
impl std___cpp2rust_tuple_elements_0__int__E__G_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest_2: RvalueRef<E>,
        rest_3: RvalueRef<G>,
    ) {
        let first = first.as_pointer();
        let rest_2 = rest_2.as_pointer();
        let rest_3 = rest_3.as_pointer();
        std___cpp2rust_tuple_elements_1__E__G_::constructor_2_1(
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
#[byte_size(4)]
pub struct std___cpp2rust_tuple_elements_0__int__E__G_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_1__E__G_,
    #[offset(0)]
    pub element: i32,
}
impl Upcast<std___cpp2rust_tuple_elements_1__E__G_>
    for std___cpp2rust_tuple_elements_0__int__E__G_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__int__E__G_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__E__G_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__E__G_>
    for std___cpp2rust_tuple_elements_1__E__G_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__E__G_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int__E__G_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_0__int__E__G_>(offset_of_field!(
                std___cpp2rust_tuple_elements_0__int__E__G_,
                __base
            ))
        })
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2__G_> for std___cpp2rust_tuple_elements_0__int__E__G_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__int__E__G_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2__G_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__E__G_> for std___cpp2rust_tuple_elements_2__G_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2__G_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int__E__G_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_1__E__G_>(offset_of_field!(
                std___cpp2rust_tuple_elements_1__E__G_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_tuple_elements_0__int__E__G_>(offset_of_field!(
                std___cpp2rust_tuple_elements_0__int__E__G_,
                __base
            ))
        })
    }
}
impl Upcast<std___cpp2rust_tuple_elements_3_> for std___cpp2rust_tuple_elements_0__int__E__G_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__int__E__G_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_3_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__E__G_> for std___cpp2rust_tuple_elements_3_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_3_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int__E__G_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_2__G_>(offset_of_field!(
                std___cpp2rust_tuple_elements_2__G_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_tuple_elements_1__E__G_>(offset_of_field!(
                std___cpp2rust_tuple_elements_1__E__G_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_tuple_elements_0__int__E__G_>(offset_of_field!(
                std___cpp2rust_tuple_elements_0__int__E__G_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tuple_elements_0__int__E__G_ {}
impl std___cpp2rust_tuple_elements_1__E__G_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<E>,
        rest: RvalueRef<G>,
    ) {
        let first = first.as_pointer();
        let rest = rest.as_pointer();
        std___cpp2rust_tuple_elements_2__G_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            RvalueRef::bind((rest).clone()),
        );
        field!(this, element).write((*first.upgrade().deref()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_elements_1__E__G_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_2__G_,
    #[offset(0)]
    #[byte_size(1)]
    pub element: E,
}
impl Upcast<std___cpp2rust_tuple_elements_2__G_> for std___cpp2rust_tuple_elements_1__E__G_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__E__G_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2__G_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__E__G_> for std___cpp2rust_tuple_elements_2__G_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2__G_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__E__G_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_1__E__G_>(offset_of_field!(
                std___cpp2rust_tuple_elements_1__E__G_,
                __base
            ))
        })
    }
}
impl Upcast<std___cpp2rust_tuple_elements_3_> for std___cpp2rust_tuple_elements_1__E__G_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__E__G_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_3_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__E__G_> for std___cpp2rust_tuple_elements_3_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_3_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__E__G_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_2__G_>(offset_of_field!(
                std___cpp2rust_tuple_elements_2__G_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_tuple_elements_1__E__G_>(offset_of_field!(
                std___cpp2rust_tuple_elements_1__E__G_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tuple_elements_1__E__G_ {}
impl std___cpp2rust_tuple_elements_2__G_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<G>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_3_>::default());
        field!(this, element).write((*first.upgrade().deref()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_elements_2__G_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_3_,
    #[offset(0)]
    #[byte_size(1)]
    pub element: G,
}
impl Upcast<std___cpp2rust_tuple_elements_3_> for std___cpp2rust_tuple_elements_2__G_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2__G_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_3_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_2__G_> for std___cpp2rust_tuple_elements_3_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_3_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2__G_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_2__G_>(offset_of_field!(
                std___cpp2rust_tuple_elements_2__G_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tuple_elements_2__G_ {}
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
impl std___cpp2rust_tuple_elements_0__E__int_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<E>,
        rest: RvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        let rest = rest.as_pointer();
        std___cpp2rust_tuple_elements_1__int_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            RvalueRef::bind((rest).clone()),
        );
        field!(this, element).write((*first.upgrade().deref()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std___cpp2rust_tuple_elements_0__E__int_ {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: std___cpp2rust_tuple_elements_1__int_,
    #[offset(0)]
    #[byte_size(1)]
    pub element: E,
}
impl Upcast<std___cpp2rust_tuple_elements_1__int_> for std___cpp2rust_tuple_elements_0__E__int_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__E__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__E__int_> for std___cpp2rust_tuple_elements_1__int_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__E__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_0__E__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_0__E__int_,
                __base
            ))
        })
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_0__E__int_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__E__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__E__int_> for std___cpp2rust_tuple_elements_2_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__E__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_1__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_1__int_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_tuple_elements_0__E__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_0__E__int_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tuple_elements_0__E__int_ {}
impl std___cpp2rust_tuple_elements_1__int_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_2_>::default());
        field!(this, element).write((first.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std___cpp2rust_tuple_elements_1__int_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_2_,
    #[offset(0)]
    pub element: i32,
}
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_1__int_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__int_> for std___cpp2rust_tuple_elements_2_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_1__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_1__int_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tuple_elements_1__int_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_elements_2_ {}
impl std___cpp2rust_tuple_elements_2_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_2_ {
    fn default() -> Self {
        { std___cpp2rust_tuple_elements_2_ {} }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_elements_tag {}
pub fn __cpp2rust_element_0(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__E__G_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_1(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__E__G_>,
) -> LvalueRef<E> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_2(
    elements: LvalueRef<std___cpp2rust_tuple_elements_2__G_>,
) -> LvalueRef<G> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_3(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_4(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__E__int_>,
) -> LvalueRef<E> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
impl std_tuple_int__E__G_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        values_0: RvalueRef<i32>,
        values_1: RvalueRef<E>,
        values_2: RvalueRef<G>,
    ) {
        let values_0 = values_0.as_pointer();
        let values_1 = values_1.as_pointer();
        let values_2 = values_2.as_pointer();
        std___cpp2rust_tuple_elements_0__int__E__G_::constructor_2_1(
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
#[derive(Copy, Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct std_tuple_int__E__G_ {
    #[offset(0)]
    #[byte_size(4)]
    pub __elements: std___cpp2rust_tuple_elements_0__int__E__G_,
}
impl std_tuple_E__int_ {
    pub fn constructor_3_1(this: Ptr<Self>, values_0: RvalueRef<E>, values_1: RvalueRef<i32>) {
        let values_0 = values_0.as_pointer();
        let values_1 = values_1.as_pointer();
        std___cpp2rust_tuple_elements_0__E__int_::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind((values_0).clone()),
            RvalueRef::bind((values_1).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct std_tuple_E__int_ {
    #[offset(0)]
    #[byte_size(4)]
    pub __elements: std___cpp2rust_tuple_elements_0__E__int_,
}
pub fn get_5(t: LvalueRef<std_tuple_int__E__G_>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_0(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_6(t: LvalueRef<std_tuple_E__int_>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_3(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_7(t: RvalueRef<std_tuple_int__E__G_>) -> RvalueRef<i32> {
    let t = t.as_pointer();
    return RvalueRef::bind(
        ({ __cpp2rust_element_0(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_8(t: RvalueRef<std_tuple_int__E__G_>) -> RvalueRef<E> {
    let t = t.as_pointer();
    return RvalueRef::bind(
        ({
            __cpp2rust_element_1(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_9(t: RvalueRef<std_tuple_int__E__G_>) -> RvalueRef<G> {
    let t = t.as_pointer();
    return RvalueRef::bind(
        ({
            __cpp2rust_element_2(LvalueRef::bind(field_ptr!(
                field_ptr!(field_ptr!(t, __elements), __base),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_10(t: LvalueRef<std_tuple_E__int_>) -> LvalueRef<E> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_4(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct E {}
impl E {
    pub fn f(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return 5;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct G {}
impl G {
    pub fn g(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return 6;
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(t, (std_tuple_int__E__G_), |t| {
        temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<E > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<G > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_tuple_int__E__G_::constructor_3_1(
            t.clone(),
            RvalueRef::bind(temporary!(__tmp_0 = Rc::new(RefCell::new(3)))),
            RvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(<E>::default())))),
            RvalueRef::bind(temporary!(__tmp_2 = Rc::new(RefCell::new(<G>::default())))),
        )
    });
    let __decomp_11: Value<std_tuple_int__E__G_> = Rc::new(RefCell::new((*t.borrow())));
    let a: Ptr<i32> = ({ get_7(RvalueRef::bind(__decomp_11.as_pointer())) }).as_pointer();
    let b: Ptr<E> = ({ get_8(RvalueRef::bind(__decomp_11.as_pointer())) }).as_pointer();
    let c: Ptr<G> = ({ get_9(RvalueRef::bind(__decomp_11.as_pointer())) }).as_pointer();
    ({ get_5(LvalueRef::bind(t.as_pointer())) })
        .as_pointer()
        .with_mut(|__v| __v.postfix_inc());
    printf!(
        b"%d %d %d %d %zu\n",
        (a.read()),
        ({ E::f(LvalueRef::bind((b).clone()),) }),
        ({ G::g(LvalueRef::bind((c).clone()),) }),
        (({ get_5(LvalueRef::bind(t.as_pointer()),) })
            .as_pointer()
            .read()),
        8usize
    );
    object!(u, (std_tuple_E__int_), |u| {
        temporary!(__tmp_3: Value<E > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_4: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_tuple_E__int_::constructor_3_1(
            u.clone(),
            RvalueRef::bind(temporary!(__tmp_3 = Rc::new(RefCell::new(<E>::default())))),
            RvalueRef::bind(temporary!(__tmp_4 = Rc::new(RefCell::new(8)))),
        )
    });
    printf!(
        b"%d\n",
        ((({ get_6(LvalueRef::bind(u.as_pointer()),) })
            .as_pointer()
            .read())
            + ({
                E::f(LvalueRef::bind(
                    ({ get_10(LvalueRef::bind(u.as_pointer())) }).as_pointer(),
                ))
            }))
    );
    return 0;
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl CopyAssignable for std_tuple_E__int_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_E__int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_E__int_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_E__int_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_int__E__G_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__E__G_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int__E__G_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__E__G_::move_assign is never defined")
    }
}
impl Destructible for std_unique_ptr_int__std_default_delete_int__ {
    fn destroy(this: LvalueRef<Self>) {
        unreachable!("std_unique_ptr_int__std_default_delete_int__::destroy is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_int__std_default_delete_int__::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {}
