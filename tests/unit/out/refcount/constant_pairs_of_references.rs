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
pub struct std_integer_sequence_unsigned_long__0__1_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_allocator_arg_t {}
impl std___cpp2rust_tuple_elements_0__int_ref__int_ref_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
        rest: LvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        let rest = rest.as_pointer();
        std___cpp2rust_tuple_elements_1__int_ref_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            LvalueRef::bind((rest).clone()),
        );
        field!(this, element).write((first).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_tuple_elements_0__int_ref__int_ref_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_tuple_elements_1__int_ref_,
    #[offset(8)]
    #[byte_size(8)]
    pub element: Ptr<i32>,
}
impl std___cpp2rust_tuple_elements_0__int_ref__int_ref_ {}
impl std___cpp2rust_tuple_elements_1__int_ref_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_2_>::default());
        field!(this, element).write((first).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_1__int_ref_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_2_,
    #[offset(0)]
    #[byte_size(8)]
    pub element: Ptr<i32>,
}
impl std___cpp2rust_tuple_elements_1__int_ref_ {}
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
impl std___cpp2rust_tuple_elements_0__int__int_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest: RvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        let rest = rest.as_pointer();
        std___cpp2rust_tuple_elements_1__int_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            RvalueRef::bind((rest).clone()),
        );
        field!(this, element).write(first.read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_0__int__int_ {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: std___cpp2rust_tuple_elements_1__int_,
    #[offset(4)]
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_0__int__int_ {}
impl std___cpp2rust_tuple_elements_1__int_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_2_>::default());
        field!(this, element).write(first.read());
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
impl std___cpp2rust_tuple_elements_1__int_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_elements_tag {}
pub fn __cpp2rust_element_0(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_1(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_2(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_1__int_ref_>>,
) -> LvalueRef<i32> {
    let elements = elements.const_cast();
    return LvalueRef::bind((field!(elements, element).cloned()).clone());
}
pub fn __cpp2rust_element_3(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__int_ref__int_ref_>>,
) -> LvalueRef<i32> {
    let elements = elements.const_cast();
    return LvalueRef::bind((field!(elements, element).cloned()).clone());
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_convert_tag {}
impl std_tuple_int_ref__int_ref_ {
    pub fn constructor_2_1(this: Ptr<Self>, values_0: LvalueRef<i32>, values_1: LvalueRef<i32>) {
        let values_0 = values_0.as_pointer();
        let values_1 = values_1.as_pointer();
        std___cpp2rust_tuple_elements_0__int_ref__int_ref_::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            LvalueRef::bind((values_0).clone()),
            LvalueRef::bind((values_1).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_int_ref__int_ref__unusable {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(16)]
pub struct std_tuple_int_ref__int_ref_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __elements: std___cpp2rust_tuple_elements_0__int_ref__int_ref_,
}
impl std_tuple_int_ref__int_ref_ {
    pub fn operator_assign_39_int_int(
        this: LvalueRef<Const<Self>>,
        other: RvalueRef<std_tuple_int__int_>,
    ) -> LvalueRef<Const<std_tuple_int_ref__int_ref_>> {
        let this = this.const_cast();
        let other = other.as_pointer();
        {
            std_tuple_int_ref__int_ref_::__assign_to_52_const_class_std_tuple_int_ref__int_ref__class_std_tuple_int__int__0_1 ( LvalueRef ::bind ( (this ).clone() ) , RvalueRef ::bind ( (other ).clone() ) , <std_integer_sequence_unsigned_long__0__1_ >::default() , )
        };
        return LvalueRef::bind((this).clone());
    }
    fn __assign_to_52_const_class_std_tuple_int_ref__int_ref__class_std_tuple_int__int__0_1(
        self_: LvalueRef<Const<std_tuple_int_ref__int_ref_>>,
        other: RvalueRef<std_tuple_int__int_>,
        mut _a2: std_integer_sequence_unsigned_long__0__1_,
    ) {
        let self_ = self_.const_cast();
        let other = other.as_pointer();
        {
            let __rhs = ({ get_4(RvalueRef::bind((other).clone())) })
                .as_pointer()
                .read();
            ({ get_5(LvalueRef::bind((self_).clone())) })
                .as_pointer()
                .write(__rhs);
            let __rhs = ({ get_6(RvalueRef::bind((other).clone())) })
                .as_pointer()
                .read();
            ({ get_7(LvalueRef::bind((self_).clone())) })
                .as_pointer()
                .write(__rhs)
        };
    }
}
impl std_tuple_int__int_ {
    pub fn constructor_3_1(this: Ptr<Self>, values_0: RvalueRef<i32>, values_1: RvalueRef<i32>) {
        let values_0 = values_0.as_pointer();
        let values_1 = values_1.as_pointer();
        std___cpp2rust_tuple_elements_0__int__int_::constructor_2_1(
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
pub struct std_tuple_int__int__unusable {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std_tuple_int__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __elements: std___cpp2rust_tuple_elements_0__int__int_,
}
pub fn get_7(t: LvalueRef<Const<std_tuple_int_ref__int_ref_>>) -> LvalueRef<i32> {
    let t = t.const_cast();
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
pub fn get_5(t: LvalueRef<Const<std_tuple_int_ref__int_ref_>>) -> LvalueRef<i32> {
    let t = t.const_cast();
    return LvalueRef::bind(
        ({ __cpp2rust_element_3(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_6(t: RvalueRef<std_tuple_int__int_>) -> RvalueRef<i32> {
    let t = t.as_pointer();
    return RvalueRef::bind(
        ({
            __cpp2rust_element_0(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_4(t: RvalueRef<std_tuple_int__int_>) -> RvalueRef<i32> {
    let t = t.as_pointer();
    return RvalueRef::bind(
        ({ __cpp2rust_element_1(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Proxy {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Ptr<i32>,
}
impl Proxy {
    pub fn operator_assign_1(this: LvalueRef<Const<Self>>, mut v: i32) -> LvalueRef<Const<Proxy>> {
        let this = this.const_cast();
        field!(this, p).cloned().write(v);
        return LvalueRef::bind((this).clone());
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<i32> = Rc::new(RefCell::new(1));
    let b: Value<i32> = Rc::new(RefCell::new(2));
    let r: Value<(Value<LvalueRef<i32>>, Value<LvalueRef<i32>>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((a.as_pointer()).bind_lvalue())),
        Rc::new(RefCell::new((b.as_pointer()).bind_lvalue())),
    )));
    {
        temporary!(__tmp_0: Value<(Value<i32>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_0 = Rc::new(RefCell::new((
                    Rc::new(RefCell::new(5)),
                    Rc::new(RefCell::new(6))
                )))
            );
            pair_operator_Equal_8(
                LvalueRef::bind(r.as_pointer()),
                RvalueRef::bind(__tmp_0.as_pointer()),
            )
        }
    };
    printf!(b"%d %d\n", *a.borrow(), *b.borrow());
    let c: Value<i32> = Rc::new(RefCell::new(7));
    let d: Value<i32> = Rc::new(RefCell::new(8));
    let q: Value<(Value<LvalueRef<i32>>, Value<LvalueRef<i32>>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((c.as_pointer()).bind_lvalue())),
        Rc::new(RefCell::new((d.as_pointer()).bind_lvalue())),
    )));
    {
        pair_operator_Equal_9(
            LvalueRef::bind(r.as_pointer()),
            LvalueRef::bind(q.as_pointer()),
        )
    };
    printf!(b"%d %d\n", *a.borrow(), *b.borrow());
    object!(
        t,
        std_tuple_int_ref__int_ref_::constructor_2_1(
            LvalueRef::bind(a.as_pointer()),
            LvalueRef::bind(b.as_pointer())
        )
    );
    {
        temporary!(__tmp_2: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<std_tuple_int__int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_1,
                std_tuple_int__int_::constructor_3_1(
                    __tmp_1.as_pointer(),
                    RvalueRef::bind(temporary!(__tmp_2 = Rc::new(RefCell::new(9)))),
                    RvalueRef::bind(temporary!(__tmp_3 = Rc::new(RefCell::new(10))))
                )
            );
            std_tuple_int_ref__int_ref_::operator_assign_39_int_int(
                LvalueRef::bind(t.as_pointer()),
                RvalueRef::bind(__tmp_1.as_pointer()),
            )
        }
    };
    printf!(b"%d %d\n", *a.borrow(), *b.borrow());
    let s: Value<(Value<Proxy>, Value<Proxy>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(Proxy {
            p: (a.as_pointer()),
        })),
        Rc::new(RefCell::new(Proxy {
            p: (b.as_pointer()),
        })),
    )));
    {
        temporary!(__tmp_4: Value<(Value<i32>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_4 = Rc::new(RefCell::new((
                    Rc::new(RefCell::new(11)),
                    Rc::new(RefCell::new(12))
                )))
            );
            pair_operator_Equal_10(
                LvalueRef::bind(s.as_pointer()),
                RvalueRef::bind(__tmp_4.as_pointer()),
            )
        }
    };
    printf!(b"%d %d\n", *a.borrow(), *b.borrow());
    {
        pair_swap_11(
            LvalueRef::bind(q.as_pointer()),
            LvalueRef::bind(r.as_pointer()),
        )
    };
    printf!(
        b"%d %d %d %d\n",
        *a.borrow(),
        *b.borrow(),
        *c.borrow(),
        *d.borrow()
    );
    0
}
pub fn pair_operator_Equal_9(
    self_: LvalueRef<Const<(Value<LvalueRef<i32>>, Value<LvalueRef<i32>>)>>,
    other: LvalueRef<Const<(Value<LvalueRef<i32>>, Value<LvalueRef<i32>>)>>,
) -> LvalueRef<Const<(Value<LvalueRef<i32>>, Value<LvalueRef<i32>>)>> {
    let self_ = self_.const_cast();
    let other = other.const_cast();
    (*self_.upgrade().deref())
        .0
        .borrow()
        .as_pointer()
        .write({ (*other.upgrade().deref()).0.borrow().as_pointer().read() });
    (*self_.upgrade().deref())
        .1
        .borrow()
        .as_pointer()
        .write({ (*other.upgrade().deref()).1.borrow().as_pointer().read() });
    return LvalueRef::bind((self_).clone());
}
pub fn pair_operator_Equal_8(
    self_: LvalueRef<Const<(Value<LvalueRef<i32>>, Value<LvalueRef<i32>>)>>,
    other: RvalueRef<(Value<i32>, Value<i32>)>,
) -> LvalueRef<Const<(Value<LvalueRef<i32>>, Value<LvalueRef<i32>>)>> {
    let self_ = self_.const_cast();
    let other = other.as_pointer();
    (*self_.upgrade().deref())
        .0
        .borrow()
        .as_pointer()
        .write({ *(*other.upgrade().deref()).0.borrow() });
    (*self_.upgrade().deref())
        .1
        .borrow()
        .as_pointer()
        .write({ *(*other.upgrade().deref()).1.borrow() });
    return LvalueRef::bind((self_).clone());
}
pub fn pair_operator_Equal_10(
    self_: LvalueRef<Const<(Value<Proxy>, Value<Proxy>)>>,
    other: RvalueRef<(Value<i32>, Value<i32>)>,
) -> LvalueRef<Const<(Value<Proxy>, Value<Proxy>)>> {
    let self_ = self_.const_cast();
    let other = other.as_pointer();
    Proxy::operator_assign_1(
        LvalueRef::bind({ (*self_.upgrade().deref()).0.as_pointer() }),
        { *(*other.upgrade().deref()).0.borrow() },
    );
    Proxy::operator_assign_1(
        LvalueRef::bind({ (*self_.upgrade().deref()).1.as_pointer() }),
        { *(*other.upgrade().deref()).1.borrow() },
    );
    return LvalueRef::bind((self_).clone());
}
pub fn pair_swap_11(
    self_: LvalueRef<Const<(Value<LvalueRef<i32>>, Value<LvalueRef<i32>>)>>,
    other: LvalueRef<Const<(Value<LvalueRef<i32>>, Value<LvalueRef<i32>>)>>,
) {
    let self_ = self_.const_cast();
    let other = other.const_cast();
    swap(
        ({ ((*self_.upgrade().deref()).0.borrow().as_pointer()).clone() }).bind_lvalue(),
        ({ ((*other.upgrade().deref()).0.borrow().as_pointer()).clone() }).bind_lvalue(),
    );
    swap(
        ({ ((*self_.upgrade().deref()).1.borrow().as_pointer()).clone() }).bind_lvalue(),
        ({ ((*other.upgrade().deref()).1.borrow().as_pointer()).clone() }).bind_lvalue(),
    );
}
impl CopyAssignable for std_tuple_int__int_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int__int_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__int_::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {}
