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
pub struct std_piecewise_construct_t {}
thread_local!(
    pub static piecewise_construct_0: Value<std_piecewise_construct_t> =
        Rc::new(RefCell::new(<std_piecewise_construct_t>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_allocator_arg_t {}
impl std___cpp2rust_tuple_elements_0__int_refref__char_refref_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest: RvalueRef<i8>,
    ) {
        let first = first.as_pointer();
        let rest = rest.as_pointer();
        std___cpp2rust_tuple_elements_1__char_refref_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            RvalueRef::bind((rest).clone()),
        );
        field!(this, element).write((first).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(16)]
pub struct std___cpp2rust_tuple_elements_0__int_refref__char_refref_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_tuple_elements_1__char_refref_,
    #[offset(8)]
    #[byte_size(8)]
    pub element: Ptr<i32>,
}
impl std___cpp2rust_tuple_elements_0__int_refref__char_refref_ {
    pub fn constructor_7(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0__int_refref__char_refref_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_1__char_refref_::constructor_7(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(this, element).write(({ (*_a0.upgrade().deref()).element.clone() }).clone());
    }
}
impl std___cpp2rust_tuple_elements_1__char_refref_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i8>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_2_>::default());
        field!(this, element).write((first).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_1__char_refref_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_2_,
    #[offset(0)]
    #[byte_size(8)]
    pub element: Ptr<i8>,
}
impl std___cpp2rust_tuple_elements_1__char_refref_ {
    pub fn constructor_7(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_1__char_refref_>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base });
        field!(this, element).write(({ (*_a0.upgrade().deref()).element.clone() }).clone());
    }
}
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
impl std___cpp2rust_tuple_elements_0__int_refref_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_1_>::default());
        field!(this, element).write((first).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_0__int_refref_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_1_,
    #[offset(0)]
    #[byte_size(8)]
    pub element: Ptr<i32>,
}
impl std___cpp2rust_tuple_elements_0__int_refref_ {
    pub fn constructor_7(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0__int_refref_>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base });
        field!(this, element).write(({ (*_a0.upgrade().deref()).element.clone() }).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_elements_1_ {}
impl std___cpp2rust_tuple_elements_1_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_1_ {
    fn default() -> Self {
        { std___cpp2rust_tuple_elements_1_ {} }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_elements_tag {}
pub fn __cpp2rust_element_1(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int_refref__char_refref_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind((field!(elements, element).cloned()).clone());
}
pub fn __cpp2rust_element_2(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__char_refref_>,
) -> LvalueRef<i8> {
    let elements = elements.as_pointer();
    return LvalueRef::bind((field!(elements, element).cloned()).clone());
}
pub fn __cpp2rust_element_3(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int_refref_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind((field!(elements, element).cloned()).clone());
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_convert_tag {}
impl std_tuple_int_refref__char_refref_ {
    pub fn constructor_3_1(this: Ptr<Self>, values_0: RvalueRef<i32>, values_1: RvalueRef<i8>) {
        let values_0 = values_0.as_pointer();
        let values_1 = values_1.as_pointer();
        std___cpp2rust_tuple_elements_0__int_refref__char_refref_::constructor_2_1(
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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_int_refref__char_refref__unusable {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(16)]
pub struct std_tuple_int_refref__char_refref_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __elements: std___cpp2rust_tuple_elements_0__int_refref__char_refref_,
}
impl std_tuple_int_refref__char_refref_ {
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_tuple_int_refref__char_refref_>) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_0__int_refref__char_refref_::constructor_7(
            field_ptr!(this, __elements),
            RvalueRef::bind(field_ptr!(_a0, __elements)),
        );
    }
}
impl std_tuple_int_refref_ {
    pub fn constructor_3_1(this: Ptr<Self>, values: RvalueRef<i32>) {
        let values = values.as_pointer();
        std___cpp2rust_tuple_elements_0__int_refref_::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind((values).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_int_refref__unusable {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std_tuple_int_refref_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __elements: std___cpp2rust_tuple_elements_0__int_refref_,
}
impl std_tuple_int_refref_ {
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_tuple_int_refref_>) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_0__int_refref_::constructor_7(
            field_ptr!(this, __elements),
            RvalueRef::bind(field_ptr!(_a0, __elements)),
        );
    }
}
pub fn get_4(t: LvalueRef<std_tuple_int_refref__char_refref_>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_1(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_5(t: LvalueRef<std_tuple_int_refref__char_refref_>) -> LvalueRef<i8> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_2(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_6(t: LvalueRef<std_tuple_int_refref_>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_3(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn forward_as_tuple_7(
    values_0: RvalueRef<i32>,
    values_1: RvalueRef<i8>,
) -> std_tuple_int_refref__char_refref_ {
    let values_0 = values_0.as_pointer();
    let values_1 = values_1.as_pointer();
    return {
        let __v: Value<std_tuple_int_refref__char_refref_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_tuple_int_refref__char_refref_::constructor_3_1(
            __v.as_pointer(),
            RvalueRef::bind((values_0).clone()),
            RvalueRef::bind((values_1).clone()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn forward_as_tuple_8(values: RvalueRef<i32>) -> std_tuple_int_refref_ {
    let values = values.as_pointer();
    return {
        let __v: Value<std_tuple_int_refref_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_tuple_int_refref_::constructor_3_1(__v.as_pointer(), RvalueRef::bind((values).clone()));
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(
        mut y,
        CxxVector<(Value<Vec<i8>>, Value<CxxVector<i32>>)>,
        |y| CxxVector::construct(y, ())
    );
    {
        temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::emplace_back(
            &mut y,
            (
                <LvalueRef<Const<std_piecewise_construct_t>>>::bind(
                    piecewise_construct_0.with(|v| v.as_pointer()),
                ),
                <RvalueRef<std_tuple_int_refref__char_refref_>>::bind(
                    (Rc::new(RefCell::new({
                        temporary!(__tmp_0 = Rc::new(RefCell::new(2)));
                        temporary!(__tmp_1 = Rc::new(RefCell::new('z' as i8)));
                        forward_as_tuple_7(
                            RvalueRef::bind(__tmp_0.as_pointer()),
                            RvalueRef::bind(__tmp_1.as_pointer()),
                        )
                    })))
                    .as_pointer(),
                ),
                <RvalueRef<std_tuple_int_refref_>>::bind(
                    (Rc::new(RefCell::new({
                        temporary!(__tmp_2 = Rc::new(RefCell::new(4)));
                        forward_as_tuple_8(RvalueRef::bind(__tmp_2.as_pointer()))
                    })))
                    .as_pointer(),
                ),
            ),
        )
    };
    printf!(
        b"%s %zu\n",
        { (*(y).element(0_usize).upgrade().deref()).0.decay() },
        (*(*(y).element(0_usize).upgrade().deref()).1.borrow()).size()
    );
    0
}
pub fn allocator_allocate_9(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_10(
    self_: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<CxxVector<i32>>)>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<(Value<Vec<i8>>, Value<CxxVector<i32>>)> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<(Value<Vec<i8>>, Value<CxxVector<i32>>)> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn allocator_max_size_11(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub fn allocator_max_size_12(
    _a0: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<CxxVector<i32>>)>>>,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(56usize as u64)
        as usize;
}
pub fn allocator_construct_13(
    _a0: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<CxxVector<i32>>)>>,
    mut object: Ptr<(Value<Vec<i8>>, Value<CxxVector<i32>>)>,
    args: RvalueRef<(Value<Vec<i8>>, Value<CxxVector<i32>>)>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<(Value<Vec<i8>>, Value<CxxVector<i32>>)>();
        Constructor::construct(__p.clone(), (((args).clone()).bind_rvalue(),));
        __p
    };
}
pub fn allocator_construct_14(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(0_i32);
        __p
    };
}
pub fn allocator_destroy_15(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_16(
    _a0: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<CxxVector<i32>>)>>,
    mut object: Ptr<(Value<Vec<i8>>, Value<CxxVector<i32>>)>,
) {
    let _a0 = _a0.as_pointer();
    Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct cpp2rust_library_pair_indexes_0__1_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct cpp2rust_library_pair_indexes_0_ {}
pub fn pair_piecewise_17(
    __return: Ptr<(Value<Vec<i8>>, Value<CxxVector<i32>>)>,
    first: LvalueRef<std_tuple_int_refref__char_refref_>,
    second: LvalueRef<std_tuple_int_refref_>,
    mut _a2: cpp2rust_library_pair_indexes_0__1_,
    mut _a3: cpp2rust_library_pair_indexes_0_,
) {
    let first = first.as_pointer();
    let second = second.as_pointer();
    {
        ((__return.clone()).with(|__p| __p.0.as_pointer())).write({
            let mut __tmp_3 = {
                (({ get_4(LvalueRef::bind((first).clone())) })
                    .as_pointer()
                    .read()) as usize
            };
            vec![
                ({ get_5(LvalueRef::bind((first).clone()),) })
                    .as_pointer()
                    .read();
                (__tmp_3) as usize
            ]
            .iter()
            .cloned()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>()
        });
        CxxVector::construct(
            (__return.clone()).with(|__p| __p.1.as_pointer()),
            ((({ get_6(LvalueRef::bind((second).clone())) })
                .as_pointer()
                .read()) as usize,),
        );
    };
    return;
}
pub fn pair_construct_18(
    __return: Ptr<(Value<Vec<i8>>, Value<CxxVector<i32>>)>,
    mut _a0: std_piecewise_construct_t,
    first: std_tuple_int_refref__char_refref_,
    second: std_tuple_int_refref_,
) {
    let first: Value<std_tuple_int_refref__char_refref_> = Rc::new(RefCell::new(first));
    let second: Value<std_tuple_int_refref_> = Rc::new(RefCell::new(second));
    {
        pair_piecewise_17(
            __return.clone(),
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(second.as_pointer()),
            <cpp2rust_library_pair_indexes_0__1_>::default(),
            <cpp2rust_library_pair_indexes_0_>::default(),
        )
    };
    return;
}
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(Value<Vec<i8>>, Value<CxxVector<i32>>)>,
        (
            LvalueRef<Const<std_piecewise_construct_t>>,
            RvalueRef<std_tuple_int_refref__char_refref_>,
            RvalueRef<std_tuple_int_refref_>,
        ),
        OrphanRuleMarker,
    > for (Value<Vec<i8>>, Value<CxxVector<i32>>)
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<CxxVector<i32>>)>>,
        p: Ptr<(Value<Vec<i8>>, Value<CxxVector<i32>>)>,
        __args: (
            LvalueRef<Const<std_piecewise_construct_t>>,
            RvalueRef<std_tuple_int_refref__char_refref_>,
            RvalueRef<std_tuple_int_refref_>,
        ),
    ) {
        let (args_2, args_3, args_4) = __args;
        let a = a.as_pointer();
        let args_2 = args_2.const_cast();
        let args_3 = args_3.as_pointer();
        let args_4 = args_4.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<(Value<Vec<i8>>, Value<CxxVector<i32>>)>();
            {
                pair_construct_18(
                    __p.clone(),
                    args_2.read(),
                    {
                        let __v: Value<std_tuple_int_refref__char_refref_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std_tuple_int_refref__char_refref_::constructor_5(
                            __v.as_pointer(),
                            RvalueRef::bind((args_3).clone()),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    {
                        let __v: Value<std_tuple_int_refref_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std_tuple_int_refref_::constructor_5(
                            __v.as_pointer(),
                            RvalueRef::bind((args_4).clone()),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                )
            };
            __p
        });
    }
}
impl CopyAssignable for std_tuple_int_refref_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_refref_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int_refref_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_refref_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_int_refref__char_refref_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_refref__char_refref_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int_refref__char_refref_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_refref__char_refref_::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = piecewise_construct_0.with(|_| ());
}
