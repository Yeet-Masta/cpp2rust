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
pub fn __cpp2rust_new_node_0(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> Ptr<std___cpp2rust_forward_node_int_> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p =
                Ptr::alloc(<std___cpp2rust_forward_node_int_ as ZeroInitialization>::zero_init());
            std___cpp2rust_forward_node_int_::constructor_1_1(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_forward_node_int_> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p =
                Ptr::alloc(<std___cpp2rust_forward_node_int_ as ZeroInitialization>::zero_init());
            std___cpp2rust_forward_node_int_::constructor_1_2(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
) -> Ptr<std___cpp2rust_forward_node_int_> {
    let allocator = allocator.const_cast();
    {
        return {
            let __p =
                Ptr::alloc(<std___cpp2rust_forward_node_int_ as ZeroInitialization>::zero_init());
            std___cpp2rust_forward_node_int_::constructor_1_3(__p.clone());
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_3(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<i8>,
) -> Ptr<
    std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___,
> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___  as ZeroInitialization>::zero_init());
            std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1_1(__p.clone(), RvalueRef::bind((args_1 ).clone() ), RvalueRef::bind((args_2 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_4(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    args: RvalueRef<Vec<i8>>,
) -> Ptr<
    std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___,
> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___  as ZeroInitialization>::zero_init());
            std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1_2(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_5(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    args: LvalueRef<Const<Vec<i8>>>,
) -> Ptr<
    std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___,
> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___  as ZeroInitialization>::zero_init());
            std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1_3(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_6(
    allocator: LvalueRef<Const<CxxAllocator<D>>>,
    args: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_forward_node_D_> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p =
                Ptr::alloc(<std___cpp2rust_forward_node_D_ as ZeroInitialization>::zero_init());
            std___cpp2rust_forward_node_D_::constructor_1_1(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_7(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    mut object: Ptr<std___cpp2rust_forward_node_int_>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_delete_8(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    mut object : Ptr< std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
) {
    let allocator = allocator.const_cast();
    {
        {
            let __p = object;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
pub fn __cpp2rust_delete_9(
    allocator: LvalueRef<Const<CxxAllocator<D>>>,
    mut object: Ptr<std___cpp2rust_forward_node_D_>,
) {
    let allocator = allocator.const_cast();
    {
        {
            let __p = object;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
pub fn __cpp2rust_copied_10(
    __return: Ptr<CxxAllocator<i32>>,
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_11(
    a: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    b: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_12(
    a: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    b: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_13(
    allocator: LvalueRef<CxxAllocator<Vec<i8>>>,
    other: LvalueRef<CxxAllocator<Vec<i8>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_replaces_allocator_14(
    a: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    b: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copy_allocator_15(
    allocator: LvalueRef<CxxAllocator<Vec<i8>>>,
    other: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_swap_allocators_16(
    a: LvalueRef<CxxAllocator<Vec<i8>>>,
    b: LvalueRef<CxxAllocator<Vec<i8>>>,
) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    {}
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_equal_to_int_ {}
impl std_equal_to_int_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return ({ (a.read()) } == { (b.read()) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_less_int_ {}
impl std_less_int_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return ({ (a.read()) } < { (b.read()) });
    }
}
pub fn __cpp2rust_equal_17(
    a: LvalueRef<Const<std_forward_list_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_forward_list_int__std_allocator_int__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    let i: Value<std___cpp2rust_forward_iterator_int__true_> = Rc::new(RefCell::new(
        ({ std_forward_list_int__std_allocator_int__::begin_23(LvalueRef::bind((a).clone())) }),
    ));
    let j: Value<std___cpp2rust_forward_iterator_int__true_> = Rc::new(RefCell::new(
        ({ std_forward_list_int__std_allocator_int__::begin_23(LvalueRef::bind((b).clone())) }),
    ));
    'loop_: while {
        temporary!(__tmp_0: Value<std___cpp2rust_forward_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<std___cpp2rust_forward_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (!({
            temporary!(
                __tmp_0 = Rc::new(RefCell::new(
                    ({
                        std_forward_list_int__std_allocator_int__::end_26(LvalueRef::bind(
                            (a).clone(),
                        ))
                    })
                ))
            );
            operator_eq_18(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_0.as_pointer()),
            )
        })) && (!({
            temporary!(
                __tmp_1 = Rc::new(RefCell::new(
                    ({
                        std_forward_list_int__std_allocator_int__::end_26(LvalueRef::bind(
                            (b).clone(),
                        ))
                    })
                ))
            );
            operator_eq_18(
                LvalueRef::bind(j.as_pointer()),
                LvalueRef::bind(__tmp_1.as_pointer()),
            )
        }))
    } {
        if !((({
            std___cpp2rust_forward_iterator_int__true_::operator_deref(LvalueRef::bind(
                i.as_pointer(),
            ))
        })
        .const_cast()
        .read())
            == (({
                std___cpp2rust_forward_iterator_int__true_::operator_deref(LvalueRef::bind(
                    j.as_pointer(),
                ))
            })
            .const_cast()
            .read()))
        {
            return false;
        }
        std___cpp2rust_forward_iterator_int__true_::operator_inc_6(LvalueRef::bind(i.as_pointer()));
        std___cpp2rust_forward_iterator_int__true_::operator_inc_6(LvalueRef::bind(j.as_pointer()));
    }
    return {
        temporary!(__tmp_2: Value<std___cpp2rust_forward_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<std___cpp2rust_forward_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_2 = Rc::new(RefCell::new(
                    ({
                        std_forward_list_int__std_allocator_int__::end_26(LvalueRef::bind(
                            (a).clone(),
                        ))
                    })
                ))
            );
            operator_eq_18(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_2.as_pointer()),
            )
        }) && ({
            temporary!(
                __tmp_3 = Rc::new(RefCell::new(
                    ({
                        std_forward_list_int__std_allocator_int__::end_26(LvalueRef::bind(
                            (b).clone(),
                        ))
                    })
                ))
            );
            operator_eq_18(
                LvalueRef::bind(j.as_pointer()),
                LvalueRef::bind(__tmp_3.as_pointer()),
            )
        })
    };
}
pub fn __cpp2rust_three_way_19(
    a: LvalueRef<Const<i32>>,
    b: LvalueRef<Const<i32>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(a.read()), &(b.read())));
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_compare_20(
    a: LvalueRef<Const<std_forward_list_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_forward_list_int__std_allocator_int__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    let i: Value<std___cpp2rust_forward_iterator_int__true_> = Rc::new(RefCell::new(
        ({ std_forward_list_int__std_allocator_int__::begin_23(LvalueRef::bind((a).clone())) }),
    ));
    let j: Value<std___cpp2rust_forward_iterator_int__true_> = Rc::new(RefCell::new(
        ({ std_forward_list_int__std_allocator_int__::begin_23(LvalueRef::bind((b).clone())) }),
    ));
    'loop_: while {
        temporary!(__tmp_4: Value<std___cpp2rust_forward_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<std___cpp2rust_forward_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (!({
            temporary!(
                __tmp_4 = Rc::new(RefCell::new(
                    ({
                        std_forward_list_int__std_allocator_int__::end_26(LvalueRef::bind(
                            (a).clone(),
                        ))
                    })
                ))
            );
            operator_eq_18(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_4.as_pointer()),
            )
        })) && (!({
            temporary!(
                __tmp_5 = Rc::new(RefCell::new(
                    ({
                        std_forward_list_int__std_allocator_int__::end_26(LvalueRef::bind(
                            (b).clone(),
                        ))
                    })
                ))
            );
            operator_eq_18(
                LvalueRef::bind(j.as_pointer()),
                LvalueRef::bind(__tmp_5.as_pointer()),
            )
        }))
    } {
        let order: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new(
            ({
                __cpp2rust_three_way_19(
                    LvalueRef::bind(
                        ({
                            std___cpp2rust_forward_iterator_int__true_::operator_deref(
                                LvalueRef::bind(i.as_pointer()),
                            )
                        })
                        .const_cast(),
                    ),
                    LvalueRef::bind(
                        ({
                            std___cpp2rust_forward_iterator_int__true_::operator_deref(
                                LvalueRef::bind(j.as_pointer()),
                            )
                        })
                        .const_cast(),
                    ),
                )
            }),
        ));
        if !(libcc2rs::is_eq(({ (*order.borrow()) }))) {
            return (*order.borrow());
        }
        std___cpp2rust_forward_iterator_int__true_::operator_inc_6(LvalueRef::bind(i.as_pointer()));
        std___cpp2rust_forward_iterator_int__true_::operator_inc_6(LvalueRef::bind(j.as_pointer()));
    }
    return if {
        temporary!(__tmp_6: Value<std___cpp2rust_forward_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        !({
            temporary!(
                __tmp_6 = Rc::new(RefCell::new(
                    ({
                        std_forward_list_int__std_allocator_int__::end_26(LvalueRef::bind(
                            (a).clone(),
                        ))
                    })
                ))
            );
            operator_eq_18(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_6.as_pointer()),
            )
        })
    } {
        (*libcc2rs::strong_ordering_greater().upgrade().deref())
    } else {
        if {
            temporary!(__tmp_7: Value<std___cpp2rust_forward_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(
                    __tmp_7 = Rc::new(RefCell::new(
                        ({
                            std_forward_list_int__std_allocator_int__::end_26(LvalueRef::bind(
                                (b).clone(),
                            ))
                        })
                    ))
                );
                operator_eq_18(
                    LvalueRef::bind(j.as_pointer()),
                    LvalueRef::bind(__tmp_7.as_pointer()),
                )
            })
        } {
            (*libcc2rs::strong_ordering_less().upgrade().deref())
        } else {
            (*libcc2rs::strong_ordering_equal().upgrade().deref())
        }
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_forward_link {
    #[offset(0)]
    #[byte_size(8)]
    pub next: Ptr<std___cpp2rust_forward_link>,
}
impl std___cpp2rust_forward_link {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_forward_link {
    fn default() -> Self {
        {
            std___cpp2rust_forward_link {
                next: Ptr::<std___cpp2rust_forward_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_forward_node_int_ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<i32>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_forward_link>::default());
        field!(this, value).write((args.read()));
    }
}
impl std___cpp2rust_forward_node_int_ {
    pub fn constructor_1_2(this: Ptr<Self>, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_forward_link>::default());
        field!(this, value).write((args.read()));
    }
}
impl std___cpp2rust_forward_node_int_ {
    pub fn constructor_1_3(this: Ptr<Self>) {
        field!(this, __base).write(<std___cpp2rust_forward_link>::default());
        field!(this, value).write(0_i32);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_forward_node_int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_forward_link,
    #[offset(8)]
    pub value: i32,
}
impl Upcast<std___cpp2rust_forward_link> for std___cpp2rust_forward_node_int_ {
    fn upcast(__p: Ptr<std___cpp2rust_forward_node_int_>) -> Ptr<std___cpp2rust_forward_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_forward_node_int_> for std___cpp2rust_forward_link {
    fn downcast(__p: Ptr<std___cpp2rust_forward_link>) -> Ptr<std___cpp2rust_forward_node_int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_forward_node_int_>(offset_of_field!(
                std___cpp2rust_forward_node_int_,
                __base
            ))
        })
    }
}
impl
    std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    pub fn constructor_1_1(this: Ptr<Self>, args_0: RvalueRef<i32>, args_1: RvalueRef<i8>) {
        let args_0 = args_0.as_pointer();
        let args_1 = args_1.as_pointer();
        field!(this, __base).write(<std___cpp2rust_forward_link>::default());
        field!(this, value).write(
            vec![(args_1.read()); ((args_0.read()) as usize) as usize]
                .iter()
                .cloned()
                .chain(std::iter::once(0))
                .collect::<Vec<_>>(),
        );
    }
}
impl
    std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    pub fn constructor_1_2(this: Ptr<Self>, args: RvalueRef<Vec<i8>>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_forward_link>::default());
        field!(this, value).write(args.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
}
impl
    std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    pub fn constructor_1_3(this: Ptr<Self>, args: LvalueRef<Const<Vec<i8>>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_forward_link>::default());
        field!(this, value).write((*args.upgrade().deref()).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_forward_link,
    #[offset(8)]
    #[byte_size(32)]
    pub value: Vec<i8>,
}
impl Upcast<std___cpp2rust_forward_link> for std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ {  fn upcast(__p: Ptr< std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ > ) -> Ptr< std___cpp2rust_forward_link >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___> for std___cpp2rust_forward_link {  fn downcast(__p: Ptr< std___cpp2rust_forward_link > ) -> Ptr< std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))) } }
impl
    std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write(((*_a0.upgrade().deref()).__base).clone());
        field!(this, value)
            .write(field!(_a0, value).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
}
impl std___cpp2rust_forward_node_D_ {
    pub fn constructor_1_1(this: Ptr<Self>, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_forward_link>::default());
        D::constructor_1(field_ptr!(this, value), (args.read()));
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(16)]
pub struct std___cpp2rust_forward_node_D_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_forward_link,
    #[offset(8)]
    #[byte_size(4)]
    pub value: D,
}
impl Upcast<std___cpp2rust_forward_link> for std___cpp2rust_forward_node_D_ {
    fn upcast(__p: Ptr<std___cpp2rust_forward_node_D_>) -> Ptr<std___cpp2rust_forward_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_forward_node_D_> for std___cpp2rust_forward_link {
    fn downcast(__p: Ptr<std___cpp2rust_forward_link>) -> Ptr<std___cpp2rust_forward_node_D_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_forward_node_D_>(offset_of_field!(
                std___cpp2rust_forward_node_D_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_forward_node_D_ {
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_forward_node_D_>>) {
        let _a0 = _a0.const_cast();
        field!(this, __base).write(((*_a0.upgrade().deref()).__base).clone());
        D::constructor_2(
            field_ptr!(this, value),
            LvalueRef::bind(field_ptr!(_a0, value)),
        );
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_forward_node_D_>) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write(((*_a0.upgrade().deref()).__base).clone());
        D::constructor_2(
            field_ptr!(this, value),
            LvalueRef::bind(field_ptr!(_a0, value)),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_forward_iterator_int__false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_forward_link>,
}
impl std___cpp2rust_forward_iterator_int__false_ {
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_forward_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_forward_node_int_>(offset_of_field!(
                    std___cpp2rust_forward_node_int_,
                    __base
                ))
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_forward_iterator_int__false_> {
        let this = this.as_pointer();
        field!(this, __link_).write(
            this.with(|__s| __s.__link_.clone())
                .with(|__s| __s.next.clone()),
        );
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_forward_iterator_int__false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_forward_iterator_int__false_ =
            (*this.upgrade().deref()).clone();
        field!(this, __link_).write(
            this.with(|__s| __s.__link_.clone())
                .with(|__s| __s.next.clone()),
        );
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_forward_iterator_int__false_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = ForwardIteratorTag;
}
impl std___cpp2rust_forward_iterator_int__true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_forward_iterator_int__false_>>,
    ) {
        let other = other.const_cast();
        field!(this, __link_).write(other.with(|__s| __s.__link_.clone()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_forward_iterator_int__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_forward_link>,
}
impl std___cpp2rust_forward_iterator_int__true_ {
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_forward_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_forward_node_int_>(offset_of_field!(
                    std___cpp2rust_forward_node_int_,
                    __base
                ))
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_forward_iterator_int__true_> {
        let this = this.as_pointer();
        field!(this, __link_).write(
            this.with(|__s| __s.__link_.clone())
                .with(|__s| __s.next.clone()),
        );
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std___cpp2rust_forward_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = ForwardIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_forward_link>,
}
impl std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_forward_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Vec<i8> > { let this = this.const_cast(); return LvalueRef ::bind ( field_ref!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))) , value).as_pointer() ) ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > { let this = this.as_pointer(); field!(this , __link_) .write( this .with(|__s| __s . __link_ .clone()) .with(|__s| __s . next .clone()) ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = this.as_pointer(); let mut old : std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ = (( * this .upgrade().deref() ) ).clone() ;
;
;
field!(this , __link_) .write( this .with(|__s| __s . __link_ .clone()) .with(|__s| __s . next .clone()) ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { type DifferenceType = isize ; type ValueType = Vec<i8> ; type Pointer = Ptr< Vec<i8> > ; type Reference = LvalueRef<Vec<i8> >; type IteratorCategory = ForwardIteratorTag ; }
impl std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { pub  fn constructor_3_1(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ >>, ) { let other = other.const_cast(); field!(this, __link_).write(other.with(|__s| __s . __link_ .clone()) ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_forward_link>,
}
impl std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_forward_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<Vec<i8> >> { let this = this.const_cast(); return LvalueRef ::bind ( field_ref!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))) , value).as_pointer() ) ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > { let this = this.as_pointer(); field!(this , __link_) .write( this .with(|__s| __s . __link_ .clone()) .with(|__s| __s . next .clone()) ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { type DifferenceType = isize ; type ValueType = Vec<i8> ; type Pointer = Ptr< Vec<i8> > ; type Reference = LvalueRef<Const<Vec<i8> >>; type IteratorCategory = ForwardIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_forward_iterator_D__false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_forward_link>,
}
impl std___cpp2rust_forward_iterator_D__false_ {
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_forward_link>) {
        field!(this, __link_).write((link).clone());
    }
}
impl IteratorTraits for std___cpp2rust_forward_iterator_D__false_ {
    type DifferenceType = isize;
    type ValueType = D;
    type Pointer = Ptr<D>;
    type Reference = LvalueRef<D>;
    type IteratorCategory = ForwardIteratorTag;
}
impl std___cpp2rust_forward_iterator_D__true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_forward_iterator_D__false_>>,
    ) {
        let other = other.const_cast();
        field!(this, __link_).write(other.with(|__s| __s.__link_.clone()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_forward_iterator_D__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_forward_link>,
}
impl std___cpp2rust_forward_iterator_D__true_ {}
impl IteratorTraits for std___cpp2rust_forward_iterator_D__true_ {
    type DifferenceType = isize;
    type ValueType = D;
    type Pointer = Ptr<D>;
    type Reference = LvalueRef<Const<D>>;
    type IteratorCategory = ForwardIteratorTag;
}
pub fn operator_eq_21(
    a: LvalueRef<Const<std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_eq_18(
    a: LvalueRef<Const<std___cpp2rust_forward_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_forward_iterator_int__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_eq_22(
    a: LvalueRef<Const<std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >>,
    b: LvalueRef<Const<std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_forward_list_int__std_allocator_int__ {
    #[offset(0)]
    #[byte_size(8)]
    head_: Ptr<std___cpp2rust_forward_link>,
    #[offset(8)]
    #[byte_size(1)]
    allocator_: CxxAllocator<i32>,
}
impl std_forward_list_int__std_allocator_int__ {
    pub fn constructor_2(this: Ptr<Self>, allocator: LvalueRef<Const<CxxAllocator<i32>>>) {
        let allocator = allocator.const_cast();
        field!(this, head_).write(Ptr::alloc(<std___cpp2rust_forward_link>::default()));
        field!(this, allocator_).write(Default::default());
    }
    pub fn constructor_6(
        this: Ptr<Self>,
        values: ParameterObject<CxxInitializerList<i32>>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let values = values.as_pointer();
        let allocator = allocator.const_cast();
        field!(this, head_).write(Ptr::alloc(<std___cpp2rust_forward_link>::default()));
        field!(this, allocator_).write(Default::default());
        {
            temporary!(__tmp_8: Value<std___cpp2rust_forward_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_forward_list_int__std_allocator_int__::insert_after_40_const_int_ptr_0(
                    LvalueRef::bind(this.clone()),
                    {
                        let __v: Value<std___cpp2rust_forward_iterator_int__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_8 = Rc::new(RefCell::new(
                                    ({
                                        std_forward_list_int__std_allocator_int__::before_begin_19(
                                            LvalueRef::bind(this.clone()),
                                        )
                                    })
                                ))
                            )),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    ({ (*values.upgrade().deref()).begin() }),
                    ({ (*values.upgrade().deref()).end() }),
                )
            })
        };
    }
    pub fn constructor_7(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_forward_list_int__std_allocator_int__>>,
    ) {
        let other = other.const_cast();
        field!(this, head_).write(Ptr::alloc(<std___cpp2rust_forward_link>::default()));
        ({
            __cpp2rust_copied_10(
                field_ptr!(this, allocator_),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        });
        {
            temporary!(__tmp_9: Value<std___cpp2rust_forward_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_forward_list_int__std_allocator_int__::insert_after_40_class_std___cpp2rust_forward_iterator_int__true__0 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_forward_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_forward_iterator_int__true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_9 = Rc::new(RefCell::new(( { std_forward_list_int__std_allocator_int__::before_begin_19 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std_forward_list_int__std_allocator_int__::begin_23 ( LvalueRef::bind((other ).clone()) , ) } ) , ( { std_forward_list_int__std_allocator_int__::end_26 ( LvalueRef::bind((other ).clone()) , ) } ) , )
            })
        };
    }
    pub fn assign_16(this: LvalueRef<Self>, mut count: usize, value: LvalueRef<Const<i32>>) {
        let this = this.as_pointer();
        let value = value.const_cast();
        let before: Value<std___cpp2rust_forward_iterator_int__false_> = Rc::new(RefCell::new(
            ({
                std_forward_list_int__std_allocator_int__::before_begin_19(LvalueRef::bind(
                    this.clone(),
                ))
            }),
        ));
        'loop_: while (!(({ (*before.borrow()).__link_.clone() }.with(|__s| __s.next.clone()))
            .is_null()))
            && (count > 0_usize)
        {
            std___cpp2rust_forward_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                before.as_pointer(),
            ));
            ({
                std___cpp2rust_forward_iterator_int__false_::operator_deref(LvalueRef::bind(
                    before.as_pointer(),
                ))
            })
            .as_pointer()
            .write((value.read()));
            count.prefix_dec();
        }
        if (count > 0_usize) {
            ({
                std_forward_list_int__std_allocator_int__::insert_after_39(
                    LvalueRef::bind(this.clone()),
                    {
                        let __v: Value<std___cpp2rust_forward_iterator_int__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(before.as_pointer()),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    count,
                    LvalueRef::bind((value).clone()),
                )
            });
        } else {
            {
                temporary!(__tmp_10: Value<std___cpp2rust_forward_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    std_forward_list_int__std_allocator_int__::erase_after_43(
                        LvalueRef::bind(this.clone()),
                        {
                            let __v: Value<std___cpp2rust_forward_iterator_int__true_> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                                __v.as_pointer(),
                                LvalueRef::bind(before.as_pointer()),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        },
                        {
                            let __v: Value<std___cpp2rust_forward_iterator_int__true_> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                                __v.as_pointer(),
                                LvalueRef::bind(temporary!(
                                    __tmp_10 = Rc::new(RefCell::new(
                                        ({
                                            std_forward_list_int__std_allocator_int__::end_25(
                                                LvalueRef::bind(this.clone()),
                                            )
                                        })
                                    ))
                                )),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        },
                    )
                })
            };
        }
    }
    pub fn before_begin_19(this: LvalueRef<Self>) -> std___cpp2rust_forward_iterator_int__false_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_forward_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_forward_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                this.with(|__s| __s.head_.clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn begin_22(this: LvalueRef<Self>) -> std___cpp2rust_forward_iterator_int__false_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_forward_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_forward_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                this.with(|__s| __s.head_.clone())
                    .with(|__s| __s.next.clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn begin_23(this: LvalueRef<Const<Self>>) -> std___cpp2rust_forward_iterator_int__true_ {
        let this = this.const_cast();
        return {
            let __v: Value<std___cpp2rust_forward_iterator_int__true_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_forward_iterator_int__true_::constructor_2(
                __v.as_pointer(),
                this.with(|__s| __s.head_.clone())
                    .with(|__s| __s.next.clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn end_25(this: LvalueRef<Self>) -> std___cpp2rust_forward_iterator_int__false_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_forward_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_forward_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                Ptr::<std___cpp2rust_forward_link>::null(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn end_26(this: LvalueRef<Const<Self>>) -> std___cpp2rust_forward_iterator_int__true_ {
        let this = this.const_cast();
        return {
            let __v: Value<std___cpp2rust_forward_iterator_int__true_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_forward_iterator_int__true_::constructor_2(
                __v.as_pointer(),
                Ptr::<std___cpp2rust_forward_link>::null(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (this
            .with(|__s| __s.head_.clone())
            .with(|__s| __s.next.clone()))
        .is_null();
    }
    pub fn front_30(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        return LvalueRef::bind(field_ptr!(
            (this
                .with(|__s| __s.head_.clone())
                .with(|__s| __s.next.clone()))
            .map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_forward_node_int_>(
                offset_of_field!(std___cpp2rust_forward_node_int_, __base)
            )),
            value
        ));
    }
    pub fn push_front_33(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        ({
            std_forward_list_int__std_allocator_int__::__link(
                this.with(|__s| __s.head_.clone()),
                ({
                    std_forward_list_int__std_allocator_int__::__new_65_int(
                        LvalueRef::bind(this.clone()),
                        RvalueRef::bind((value).clone()),
                    )
                })
                .map_non_null(|__p| field_ptr!(__p, __base)),
            )
        });
    }
    pub fn insert_after_39(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_forward_iterator_int__true_,
        mut count: usize,
        value: LvalueRef<Const<i32>>,
    ) -> std___cpp2rust_forward_iterator_int__false_ {
        let this = this.as_pointer();
        let value = value.const_cast();
        object!(
            last,
            std___cpp2rust_forward_iterator_int__false_::constructor_2((position.__link_).clone())
        );
        'loop_: while (count > 0_usize) {
            'for_body: {
                MoveAssignable::move_assign((last .as_pointer() ).bind_lvalue(), ((Rc::new(RefCell::new(( { std_forward_list_int__std_allocator_int__::__link ( { (*last.borrow()) . __link_ .clone() } , (( { std_forward_list_int__std_allocator_int__::__new_65_const_int_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ))).as_pointer()).bind_rvalue()).as_pointer() ;
            }
            count.prefix_dec();
        }
        return (*last.borrow()).clone();
    }
    pub fn insert_after_41(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_forward_iterator_int__true_,
        values: ParameterObject<CxxInitializerList<i32>>,
    ) -> std___cpp2rust_forward_iterator_int__false_ {
        let values = values.as_pointer();
        let this = this.as_pointer();
        return ({
            std_forward_list_int__std_allocator_int__::insert_after_40_const_int_ptr_0(
                LvalueRef::bind(this.clone()),
                position,
                ({ (*values.upgrade().deref()).begin() }),
                ({ (*values.upgrade().deref()).end() }),
            )
        });
    }
    pub fn erase_after_42(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_forward_iterator_int__true_,
    ) -> std___cpp2rust_forward_iterator_int__false_ {
        let this = this.as_pointer();
        ({
            std_forward_list_int__std_allocator_int__::__delete(
                LvalueRef::bind(this.clone()),
                ({
                    std_forward_list_int__std_allocator_int__::__unlink_after(
                        (position.__link_).clone(),
                    )
                }),
            )
        });
        return {
            let __v: Value<std___cpp2rust_forward_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_forward_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                position.__link_.with(|__s| __s.next.clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn erase_after_43(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_forward_iterator_int__true_,
        mut last: std___cpp2rust_forward_iterator_int__true_,
    ) -> std___cpp2rust_forward_iterator_int__false_ {
        let this = this.as_pointer();
        'loop_: while ({ first.__link_.with(|__s| __s.next.clone()) } != { (last.__link_).clone() })
        {
            ({
                std_forward_list_int__std_allocator_int__::__delete(
                    LvalueRef::bind(this.clone()),
                    ({
                        std_forward_list_int__std_allocator_int__::__unlink_after(
                            (first.__link_).clone(),
                        )
                    }),
                )
            });
        }
        return {
            let __v: Value<std___cpp2rust_forward_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_forward_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                (last.__link_).clone(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn resize_44(this: LvalueRef<Self>, mut count: usize) {
        let this = this.as_pointer();
        let before: Value<std___cpp2rust_forward_iterator_int__false_> = Rc::new(RefCell::new(
            ({
                std_forward_list_int__std_allocator_int__::before_begin_19(LvalueRef::bind(
                    this.clone(),
                ))
            }),
        ));
        'loop_: while (!(({ (*before.borrow()).__link_.clone() }.with(|__s| __s.next.clone()))
            .is_null()))
            && (count > 0_usize)
        {
            std___cpp2rust_forward_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                before.as_pointer(),
            ));
            count.prefix_dec();
        }
        {
            temporary!(__tmp_11: Value<std___cpp2rust_forward_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_forward_list_int__std_allocator_int__::erase_after_43(
                    LvalueRef::bind(this.clone()),
                    {
                        let __v: Value<std___cpp2rust_forward_iterator_int__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(before.as_pointer()),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    {
                        let __v: Value<std___cpp2rust_forward_iterator_int__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_11 = Rc::new(RefCell::new(
                                    ({
                                        std_forward_list_int__std_allocator_int__::end_25(
                                            LvalueRef::bind(this.clone()),
                                        )
                                    })
                                ))
                            )),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                )
            })
        };
        'loop_: while (count > 0_usize) {
            'for_body: {
                MoveAssignable::move_assign(
                    (before.as_pointer()).bind_lvalue(),
                    ((Rc::new(RefCell::new(
                        ({
                            std_forward_list_int__std_allocator_int__::emplace_after_36(
                                LvalueRef::bind(this.clone()),
                                {
                                    let __v: Value<std___cpp2rust_forward_iterator_int__true_> =
                                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                                        __v.as_pointer(),
                                        LvalueRef::bind(before.as_pointer()),
                                    );
                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                },
                            )
                        }),
                    )))
                    .as_pointer())
                    .bind_rvalue(),
                )
                .as_pointer();
            }
            count.prefix_dec();
        }
    }
    pub fn resize_45(this: LvalueRef<Self>, mut count: usize, value: LvalueRef<Const<i32>>) {
        let this = this.as_pointer();
        let value = value.const_cast();
        let before: Value<std___cpp2rust_forward_iterator_int__false_> = Rc::new(RefCell::new(
            ({
                std_forward_list_int__std_allocator_int__::before_begin_19(LvalueRef::bind(
                    this.clone(),
                ))
            }),
        ));
        'loop_: while (!(({ (*before.borrow()).__link_.clone() }.with(|__s| __s.next.clone()))
            .is_null()))
            && (count > 0_usize)
        {
            std___cpp2rust_forward_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                before.as_pointer(),
            ));
            count.prefix_dec();
        }
        {
            temporary!(__tmp_12: Value<std___cpp2rust_forward_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_forward_list_int__std_allocator_int__::erase_after_43(
                    LvalueRef::bind(this.clone()),
                    {
                        let __v: Value<std___cpp2rust_forward_iterator_int__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(before.as_pointer()),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    {
                        let __v: Value<std___cpp2rust_forward_iterator_int__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_12 = Rc::new(RefCell::new(
                                    ({
                                        std_forward_list_int__std_allocator_int__::end_25(
                                            LvalueRef::bind(this.clone()),
                                        )
                                    })
                                ))
                            )),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                )
            })
        };
        ({
            std_forward_list_int__std_allocator_int__::insert_after_39(
                LvalueRef::bind(this.clone()),
                {
                    let __v: Value<std___cpp2rust_forward_iterator_int__true_> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                        __v.as_pointer(),
                        LvalueRef::bind(before.as_pointer()),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                count,
                LvalueRef::bind((value).clone()),
            )
        });
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_13: Value<std___cpp2rust_forward_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_14: Value<std___cpp2rust_forward_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_forward_list_int__std_allocator_int__::erase_after_43(
                    LvalueRef::bind(this.clone()),
                    {
                        let __v: Value<std___cpp2rust_forward_iterator_int__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_13 = Rc::new(RefCell::new(
                                    ({
                                        std_forward_list_int__std_allocator_int__::before_begin_19(
                                            LvalueRef::bind(this.clone()),
                                        )
                                    })
                                ))
                            )),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    {
                        let __v: Value<std___cpp2rust_forward_iterator_int__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_14 = Rc::new(RefCell::new(
                                    ({
                                        std_forward_list_int__std_allocator_int__::end_25(
                                            LvalueRef::bind(this.clone()),
                                        )
                                    })
                                ))
                            )),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                )
            })
        };
    }
    pub fn splice_after_48(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_forward_iterator_int__true_,
        other: LvalueRef<std_forward_list_int__std_allocator_int__>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            temporary!(__tmp_15: Value<std___cpp2rust_forward_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_16: Value<std___cpp2rust_forward_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_forward_list_int__std_allocator_int__::splice_after_52(
                    LvalueRef::bind(this.clone()),
                    (position).clone(),
                    LvalueRef::bind((other).clone()),
                    {
                        let __v: Value<std___cpp2rust_forward_iterator_int__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_15 = Rc::new(RefCell::new(
                                    ({
                                        std_forward_list_int__std_allocator_int__::before_begin_19(
                                            LvalueRef::bind((other).clone()),
                                        )
                                    })
                                ))
                            )),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    {
                        let __v: Value<std___cpp2rust_forward_iterator_int__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_16 = Rc::new(RefCell::new(
                                    ({
                                        std_forward_list_int__std_allocator_int__::end_25(
                                            LvalueRef::bind((other).clone()),
                                        )
                                    })
                                ))
                            )),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                )
            })
        };
    }
    pub fn splice_after_52(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_forward_iterator_int__true_,
        _a1: LvalueRef<std_forward_list_int__std_allocator_int__>,
        mut before: std___cpp2rust_forward_iterator_int__true_,
        mut last: std___cpp2rust_forward_iterator_int__true_,
    ) {
        let this = this.as_pointer();
        let _a1 = _a1.as_pointer();
        if ({ (position.__link_).clone() } == { (before.__link_).clone() }) {
            return;
        }
        let mut link: Ptr<std___cpp2rust_forward_link> = (position.__link_).clone();
        'loop_: while ({ before.__link_.with(|__s| __s.next.clone()) } != {
            (last.__link_).clone()
        }) {
            link = {
                ({
                    std_forward_list_int__std_allocator_int__::__link(
                        (link).clone(),
                        ({
                            std_forward_list_int__std_allocator_int__::__unlink_after(
                                (before.__link_).clone(),
                            )
                        })
                        .map_non_null(|__p| field_ptr!(__p, __base)),
                    )
                })
                .__link_
                .clone()
            };
        }
    }
    pub fn remove(this: LvalueRef<Self>, value: LvalueRef<Const<i32>>) -> usize {
        let this = this.as_pointer();
        let value = value.const_cast();
        object!(
            removed,
            std_forward_list_int__std_allocator_int__::constructor_2(LvalueRef::bind(field_ptr!(
                this, allocator_
            )))
        );
        let mut count: usize = 0_usize;
        let mut before: Ptr<std___cpp2rust_forward_link> = this.with(|__s| __s.head_.clone());
        'loop_: while !((before.with(|__s| __s.next.clone())).is_null()) {
            if ({
                (before.with(|__s| __s.next.clone()))
                    .map_non_null(|__p| {
                        __p.derived_ptr::<std___cpp2rust_forward_node_int_>(offset_of_field!(
                            std___cpp2rust_forward_node_int_,
                            __base
                        ))
                    })
                    .with(|__s| __s.value)
            } == { (value.read()) })
            {
                ({
                    std_forward_list_int__std_allocator_int__::__link(
                        { (*removed.borrow()).head_.clone() },
                        ({
                            std_forward_list_int__std_allocator_int__::__unlink_after(
                                (before).clone(),
                            )
                        })
                        .map_non_null(|__p| field_ptr!(__p, __base)),
                    )
                });
                count.prefix_inc();
            } else {
                before = before.with(|__s| __s.next.clone());
            }
        }
        return (count as usize);
    }
    pub fn unique(this: LvalueRef<Self>) -> usize {
        let this = this.as_pointer();
        return ({
            std_forward_list_int__std_allocator_int__::unique_57_struct_std_equal_to_int_(
                LvalueRef::bind(this.clone()),
                <std_equal_to_int_>::default(),
            )
        });
    }
    pub fn sort(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std_forward_list_int__std_allocator_int__::sort_63_struct_std_less_int_(
                LvalueRef::bind(this.clone()),
                <std_less_int_>::default(),
            )
        });
    }
    pub fn reverse(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let mut reversed: Ptr<std___cpp2rust_forward_link> =
            Ptr::<std___cpp2rust_forward_link>::null();
        let mut link: Ptr<std___cpp2rust_forward_link> = this
            .with(|__s| __s.head_.clone())
            .with(|__s| __s.next.clone());
        'loop_: while !((link).is_null()) {
            let mut next: Ptr<std___cpp2rust_forward_link> = link.with(|__s| __s.next.clone());
            field!(link, next).write((reversed).clone());
            reversed = (link).clone();
            link = (next).clone();
        }
        field!(this.with(|__s| __s.head_.clone()), next).write((reversed).clone());
    }
    fn __delete(this: LvalueRef<Self>, mut node: Ptr<std___cpp2rust_forward_node_int_>) {
        let this = this.as_pointer();
        ({
            __cpp2rust_delete_7(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (node).clone(),
            )
        });
    }
    fn __link(
        mut before: Ptr<std___cpp2rust_forward_link>,
        mut link: Ptr<std___cpp2rust_forward_link>,
    ) -> std___cpp2rust_forward_iterator_int__false_ {
        field!(link, next).write(before.with(|__s| __s.next.clone()));
        field!(before, next).write((link).clone());
        return {
            let __v: Value<std___cpp2rust_forward_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_forward_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                (link).clone(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __unlink_after(
        mut before: Ptr<std___cpp2rust_forward_link>,
    ) -> Ptr<std___cpp2rust_forward_node_int_> {
        let mut link: Ptr<std___cpp2rust_forward_link> = before.with(|__s| __s.next.clone());
        field!(before, next).write(link.with(|__s| __s.next.clone()));
        return (link).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_forward_node_int_>(offset_of_field!(
                std___cpp2rust_forward_node_int_,
                __base
            ))
        });
    }
    pub fn emplace_after_36(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_forward_iterator_int__true_,
    ) -> std___cpp2rust_forward_iterator_int__false_ {
        let this = this.as_pointer();
        return ({
            std_forward_list_int__std_allocator_int__::__link(
                (position.__link_).clone(),
                ({
                    std_forward_list_int__std_allocator_int__::__new_65(LvalueRef::bind(
                        this.clone(),
                    ))
                })
                .map_non_null(|__p| field_ptr!(__p, __base)),
            )
        });
    }
    pub fn insert_after_40_const_int_ptr_0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_forward_iterator_int__true_,
        mut first: Ptr<i32>,
        mut last: Ptr<i32>,
    ) -> std___cpp2rust_forward_iterator_int__false_ {
        let this = this.as_pointer();
        object!(
            inserted,
            std___cpp2rust_forward_iterator_int__false_::constructor_2((position.__link_).clone())
        );
        'loop_: while ({ (first).clone() } != { (last).clone() }) {
            MoveAssignable::move_assign(
                (inserted.as_pointer()).bind_lvalue(),
                ((Rc::new(RefCell::new(
                    ({
                        std_forward_list_int__std_allocator_int__::__link(
                            { (*inserted.borrow()).__link_.clone() },
                            ({
                                std_forward_list_int__std_allocator_int__::__new_65_const_int_ref(
                                    LvalueRef::bind(this.clone()),
                                    LvalueRef::bind((first).clone()),
                                )
                            })
                            .map_non_null(|__p| field_ptr!(__p, __base)),
                        )
                    }),
                )))
                .as_pointer())
                .bind_rvalue(),
            )
            .as_pointer();
            first.prefix_inc();
        }
        return (*inserted.borrow()).clone();
    }
    pub fn insert_after_40_class_std___cpp2rust_forward_iterator_int__true__0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_forward_iterator_int__true_,
        first: std___cpp2rust_forward_iterator_int__true_,
        last: std___cpp2rust_forward_iterator_int__true_,
    ) -> std___cpp2rust_forward_iterator_int__false_ {
        let this = this.as_pointer();
        let first: Value<std___cpp2rust_forward_iterator_int__true_> = Rc::new(RefCell::new(first));
        let last: Value<std___cpp2rust_forward_iterator_int__true_> = Rc::new(RefCell::new(last));
        object!(
            inserted,
            std___cpp2rust_forward_iterator_int__false_::constructor_2((position.__link_).clone())
        );
        'loop_: while !({
            operator_eq_18(
                LvalueRef::bind(first.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        }) {
            MoveAssignable::move_assign((inserted .as_pointer() ).bind_lvalue(), ((Rc::new(RefCell::new(( { std_forward_list_int__std_allocator_int__::__link ( { (*inserted.borrow()) . __link_ .clone() } , (( { std_forward_list_int__std_allocator_int__::__new_65_const_int_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_forward_iterator_int__true_ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , ) } ) ).const_cast() ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ))).as_pointer()).bind_rvalue()).as_pointer() ;
            std___cpp2rust_forward_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                first.as_pointer(),
            ));
        }
        return (*inserted.borrow()).clone();
    }
    pub fn remove_if_55_class__lambda_at_forward_list_cpp_35_43_(
        this: LvalueRef<Self>,
        pred: FnPtr<fn(i32) -> bool>,
    ) -> usize {
        let this = this.as_pointer();
        let pred: Value<FnPtr<fn(i32) -> bool>> = Rc::new(RefCell::new(pred));
        object!(
            removed,
            std_forward_list_int__std_allocator_int__::constructor_2(LvalueRef::bind(field_ptr!(
                this, allocator_
            )))
        );
        let mut count: usize = 0_usize;
        let mut before: Ptr<std___cpp2rust_forward_link> = this.with(|__s| __s.head_.clone());
        'loop_: while !((before.with(|__s| __s.next.clone())).is_null()) {
            if ({
                (*pred.borrow()).call(
                    (before.with(|__s| __s.next.clone()))
                        .map_non_null(|__p| {
                            __p.derived_ptr::<std___cpp2rust_forward_node_int_>(offset_of_field!(
                                std___cpp2rust_forward_node_int_,
                                __base
                            ))
                        })
                        .with(|__s| __s.value),
                )
            }) {
                ({
                    std_forward_list_int__std_allocator_int__::__link(
                        { (*removed.borrow()).head_.clone() },
                        ({
                            std_forward_list_int__std_allocator_int__::__unlink_after(
                                (before).clone(),
                            )
                        })
                        .map_non_null(|__p| field_ptr!(__p, __base)),
                    )
                });
                count.prefix_inc();
            } else {
                before = before.with(|__s| __s.next.clone());
            }
        }
        return (count as usize);
    }
    pub fn unique_57_struct_std_equal_to_int_(
        this: LvalueRef<Self>,
        pred: std_equal_to_int_,
    ) -> usize {
        let this = this.as_pointer();
        let pred: Value<std_equal_to_int_> = Rc::new(RefCell::new(pred));
        object!(
            removed,
            std_forward_list_int__std_allocator_int__::constructor_2(LvalueRef::bind(field_ptr!(
                this, allocator_
            )))
        );
        let mut count: usize = 0_usize;
        let mut kept: Ptr<std___cpp2rust_forward_link> = this
            .with(|__s| __s.head_.clone())
            .with(|__s| __s.next.clone());
        'loop_: while (!((kept).is_null())) && (!((kept.with(|__s| __s.next.clone())).is_null())) {
            if ({
                std_equal_to_int_::operator_call(
                    LvalueRef::bind(pred.as_pointer()),
                    LvalueRef::bind(field_ptr!(
                        (kept).map_non_null(|__p| __p
                            .derived_ptr::<std___cpp2rust_forward_node_int_>(offset_of_field!(
                                std___cpp2rust_forward_node_int_,
                                __base
                            ))),
                        value
                    )),
                    LvalueRef::bind(field_ptr!(
                        (kept.with(|__s| __s.next.clone())).map_non_null(|__p| {
                            __p.derived_ptr::<std___cpp2rust_forward_node_int_>(offset_of_field!(
                                std___cpp2rust_forward_node_int_,
                                __base
                            ))
                        }),
                        value
                    )),
                )
            }) {
                ({
                    std_forward_list_int__std_allocator_int__::__link(
                        { (*removed.borrow()).head_.clone() },
                        ({
                            std_forward_list_int__std_allocator_int__::__unlink_after(
                                (kept).clone(),
                            )
                        })
                        .map_non_null(|__p| field_ptr!(__p, __base)),
                    )
                });
                count.prefix_inc();
            } else {
                kept = kept.with(|__s| __s.next.clone());
            }
        }
        return (count as usize);
    }
    pub fn merge_60_struct_std_less_int_(
        this: LvalueRef<Self>,
        other: LvalueRef<std_forward_list_int__std_allocator_int__>,
        compare: std_less_int_,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        let compare: Value<std_less_int_> = Rc::new(RefCell::new(compare));
        if (this == (other)) {
            return;
        }
        let mut before: Ptr<std___cpp2rust_forward_link> = this.with(|__s| __s.head_.clone());
        'loop_: while (!((before.with(|__s| __s.next.clone())).is_null()))
            && (!({
                std_forward_list_int__std_allocator_int__::empty(LvalueRef::bind((other).clone()))
            }))
        {
            if ({
                std_less_int_::operator_call(
                    LvalueRef::bind(compare.as_pointer()),
                    LvalueRef::bind(
                        ({
                            std_forward_list_int__std_allocator_int__::front_30(LvalueRef::bind(
                                (other).clone(),
                            ))
                        })
                        .as_pointer(),
                    ),
                    LvalueRef::bind(field_ptr!(
                        (before.with(|__s| __s.next.clone())).map_non_null(|__p| {
                            __p.derived_ptr::<std___cpp2rust_forward_node_int_>(offset_of_field!(
                                std___cpp2rust_forward_node_int_,
                                __base
                            ))
                        }),
                        value
                    )),
                )
            }) {
                ({
                    std_forward_list_int__std_allocator_int__::__link(
                        (before).clone(),
                        ({
                            std_forward_list_int__std_allocator_int__::__unlink_after(
                                other.with(|__s| __s.head_.clone()),
                            )
                        })
                        .map_non_null(|__p| field_ptr!(__p, __base)),
                    )
                });
            }
            before = before.with(|__s| __s.next.clone());
        }
        {
            temporary!(__tmp_17: Value<std___cpp2rust_forward_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_forward_list_int__std_allocator_int__::splice_after_48(
                    LvalueRef::bind(this.clone()),
                    {
                        let __v: Value<std___cpp2rust_forward_iterator_int__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_17,
                                std___cpp2rust_forward_iterator_int__false_::constructor_2(
                                    __tmp_17.as_pointer(),
                                    (before).clone()
                                )
                            )),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    LvalueRef::bind((other).clone()),
                )
            })
        };
    }
    pub fn merge_60_class__lambda_at_forward_list_cpp_29_45_(
        this: LvalueRef<Self>,
        other: LvalueRef<std_forward_list_int__std_allocator_int__>,
        compare: FnPtr<fn(i32, i32) -> bool>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        let compare: Value<FnPtr<fn(i32, i32) -> bool>> = Rc::new(RefCell::new(compare));
        if (this == (other)) {
            return;
        }
        let mut before: Ptr<std___cpp2rust_forward_link> = this.with(|__s| __s.head_.clone());
        'loop_: while (!((before.with(|__s| __s.next.clone())).is_null()))
            && (!({
                std_forward_list_int__std_allocator_int__::empty(LvalueRef::bind((other).clone()))
            }))
        {
            if ({
                (*compare.borrow()).call(
                    (({
                        std_forward_list_int__std_allocator_int__::front_30(LvalueRef::bind(
                            (other).clone(),
                        ))
                    })
                    .as_pointer()
                    .read()),
                    (before.with(|__s| __s.next.clone()))
                        .map_non_null(|__p| {
                            __p.derived_ptr::<std___cpp2rust_forward_node_int_>(offset_of_field!(
                                std___cpp2rust_forward_node_int_,
                                __base
                            ))
                        })
                        .with(|__s| __s.value),
                )
            }) {
                ({
                    std_forward_list_int__std_allocator_int__::__link(
                        (before).clone(),
                        ({
                            std_forward_list_int__std_allocator_int__::__unlink_after(
                                other.with(|__s| __s.head_.clone()),
                            )
                        })
                        .map_non_null(|__p| field_ptr!(__p, __base)),
                    )
                });
            }
            before = before.with(|__s| __s.next.clone());
        }
        {
            temporary!(__tmp_18: Value<std___cpp2rust_forward_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_forward_list_int__std_allocator_int__::splice_after_48(
                    LvalueRef::bind(this.clone()),
                    {
                        let __v: Value<std___cpp2rust_forward_iterator_int__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_18,
                                std___cpp2rust_forward_iterator_int__false_::constructor_2(
                                    __tmp_18.as_pointer(),
                                    (before).clone()
                                )
                            )),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    LvalueRef::bind((other).clone()),
                )
            })
        };
    }
    pub fn merge_61_class__lambda_at_forward_list_cpp_29_45_(
        this: LvalueRef<Self>,
        other: RvalueRef<std_forward_list_int__std_allocator_int__>,
        compare: FnPtr<fn(i32, i32) -> bool>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        let compare: Value<FnPtr<fn(i32, i32) -> bool>> = Rc::new(RefCell::new(compare));
        ({
            std_forward_list_int__std_allocator_int__::merge_60_class__lambda_at_forward_list_cpp_29_45_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , { (*compare.borrow()) .copy_from()  } , )
        });
    }
    pub fn sort_63_struct_std_less_int_(this: LvalueRef<Self>, mut compare: std_less_int_) {
        let this = this.as_pointer();
        let mut count: usize = 0_usize;
        {
            let mut link: Ptr<std___cpp2rust_forward_link> = this
                .with(|__s| __s.head_.clone())
                .with(|__s| __s.next.clone());
            'loop_: while !((link).is_null()) {
                'for_body: {
                    count.prefix_inc();
                }
                link = link.with(|__s| __s.next.clone());
            }
        }
        if (count < 2_usize) {
            return;
        }
        let mut middle: Ptr<std___cpp2rust_forward_link> = this.with(|__s| __s.head_.clone());
        {
            let mut i: usize = (count).wrapping_div(2_usize);
            'loop_: while (i > 0_usize) {
                'for_body: {
                    middle = middle.with(|__s| __s.next.clone());
                }
                i.prefix_dec();
            }
        }
        object!(
            half,
            std_forward_list_int__std_allocator_int__::constructor_2(LvalueRef::bind(field_ptr!(
                this, allocator_
            )))
        );
        field!({ (*half.borrow()).head_.clone() }, next).write(middle.with(|__s| __s.next.clone()));
        field!(middle, next).write(Ptr::<std___cpp2rust_forward_link>::null());
        ({
            std_forward_list_int__std_allocator_int__::sort_63_struct_std_less_int_(
                LvalueRef::bind(this.clone()),
                compare,
            )
        });
        ({
            std_forward_list_int__std_allocator_int__::sort_63_struct_std_less_int_(
                LvalueRef::bind(half.as_pointer()),
                compare,
            )
        });
        ({
            std_forward_list_int__std_allocator_int__::merge_60_struct_std_less_int_(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind(half.as_pointer()),
                compare,
            )
        });
    }
    fn __new_65_const_int_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<i32>>,
    ) -> Ptr<std___cpp2rust_forward_node_int_> {
        let this = this.as_pointer();
        let args = args.const_cast();
        return ({
            __cpp2rust_new_node_0(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind((args).clone()),
            )
        });
    }
    fn __new_65_int(
        this: LvalueRef<Self>,
        args: RvalueRef<i32>,
    ) -> Ptr<std___cpp2rust_forward_node_int_> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return ({
            __cpp2rust_new_node_1(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                RvalueRef::bind((args).clone()),
            )
        });
    }
    fn __new_65(this: LvalueRef<Self>) -> Ptr<std___cpp2rust_forward_node_int_> {
        let this = this.as_pointer();
        return ({ __cpp2rust_new_node_2(LvalueRef::bind(field_ptr!(this, allocator_))) });
    }
}
impl Destructible for std_forward_list_int__std_allocator_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std_forward_list_int__std_allocator_int__::clear(LvalueRef::bind(this.clone())) });
        this.with(|__s| __s.head_.clone()).delete();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____
{
    #[offset(0)]
    #[byte_size(8)]
    head_: Ptr<std___cpp2rust_forward_link>,
    #[offset(8)]
    #[byte_size(1)]
    allocator_: CxxAllocator<Vec<i8>>,
}
impl std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, head_).write(Ptr::alloc( <std___cpp2rust_forward_link >::default() ) ); field!(this, allocator_).write(CxxAllocator::zero_init() ); } pub  fn constructor_9(this: Ptr<Self>, other: RvalueRef<std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let other = other.as_pointer(); field!(this, head_).write(other.with(|__s| __s . head_ .clone()) ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_forward_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
} pub fn before_begin_19 ( this: LvalueRef<Self> , ) -> std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . head_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn begin_22 ( this: LvalueRef<Self> , ) -> std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn begin_23 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = this.const_cast(); return { let __v: Value<std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_2(__v.as_pointer(), this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_25 ( this: LvalueRef<Self> , ) -> std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_forward_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_26 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = this.const_cast(); return { let __v: Value<std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_forward_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn empty ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return ( this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ).is_null() ;
} pub fn front_30 ( this: LvalueRef<Self> , ) -> LvalueRef<Vec<i8> > { let this = this.as_pointer(); return LvalueRef ::bind ( field_ref!((this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))) , value).as_pointer() ) ;
} pub fn push_front_33 ( this: LvalueRef<Self> , value: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let value = value.as_pointer(); ( { std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__link ( this .with(|__s| __s . head_ .clone()) , (( { std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__new_65_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
} pub fn erase_after_43 ( this: LvalueRef<Self> , mut first : std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , mut last : std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , ) -> std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = this.as_pointer(); 'loop_: while ({ first . __link_ .with(|__s| __s . next .clone())  } != { (last . __link_ ).clone() }) { ( { std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__delete ( LvalueRef::bind(this.clone()) , ( { std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__unlink_after ( (first . __link_ ).clone() , ) } ) , ) } ) ;
} return { let __v: Value<std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2(__v.as_pointer(), (last . __link_ ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); { temporary!(__tmp_19: Value<std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_20: Value<std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::erase_after_43 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_19 = Rc::new(RefCell::new(( { std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::before_begin_19 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , { let __v: Value<std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_20 = Rc::new(RefCell::new(( { std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_25 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ) } ) } ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
( { __cpp2rust_swap_allocators_16 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
} fn __delete ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ > , ) { let this = this.as_pointer(); ( { __cpp2rust_delete_8 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_11 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
;
return ;
;
} let mut last : Ptr< std___cpp2rust_forward_link > = this .with(|__s| __s . head_ .clone()) ;
;
;
{ let position : Value<std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(( { std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_22 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_21: Value<std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! ( ( { temporary!(__tmp_21 = Rc::new(RefCell::new(( { std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_25 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_eq_21 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_21.as_pointer() ) , ) } ) ) } { 'for_body: { last = { ( { std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__link ( (last ).clone() , (( { std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__new_65_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) . __link_ .clone() } ;
} std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __link ( mut before : Ptr< std___cpp2rust_forward_link > , mut link : Ptr< std___cpp2rust_forward_link > , ) -> std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { field!(link , next) .write( before .with(|__s| __s . next .clone()) ) ;
field!(before , next) .write( (link ).clone() ) ;
return { let __v: Value<std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2(__v.as_pointer(), (link ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __unlink_after ( mut before : Ptr< std___cpp2rust_forward_link > , ) -> Ptr< std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ > { let mut link : Ptr< std___cpp2rust_forward_link > = before .with(|__s| __s . next .clone()) ;
;
;
field!(before , next) .write( link .with(|__s| __s . next .clone()) ) ;
return (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))) ;
} pub fn assign_15_class_std___cpp2rust_forward_iterator_class_std_basic_string_char___true__0 ( this: LvalueRef<Self> , first : std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , last : std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , ) { let this = this.as_pointer(); let first : Value<std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >  = Rc::new(RefCell::new(first)) ;
let last : Value<std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >  = Rc::new(RefCell::new(last)) ;
let before : Value<std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(( { std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::before_begin_19 ( LvalueRef::bind(this.clone()) , ) } ) )) ;
;
;
'loop_: while ( ! ( ( { (*before.borrow()) . __link_ .clone() } .with(|__s| __s . next .clone()) ).is_null() ) ) && ( ! ( ( { operator_eq_22 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( last .as_pointer() ) , ) } ) ) ) { std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_inc_6 ( LvalueRef::bind(before .as_pointer() ) , ) ;
match ((( { std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_deref ( LvalueRef::bind(before .as_pointer() ) , ) } ) ).as_pointer() , (( { std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , ) } ) ).const_cast() ,) { (__tmp_22, __tmp_23,) => { {__tmp_22 .write( ({ ((*__tmp_23.upgrade().deref()) ).clone() }) ) ;
} } } ;
std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_6 ( LvalueRef::bind(first .as_pointer() ) , ) ;
} if ( { operator_eq_22 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( last .as_pointer() ) , ) } ) { { temporary!(__tmp_24: Value<std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::erase_after_43 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(before .as_pointer() )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , { let __v: Value<std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_24 = Rc::new(RefCell::new(( { std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_25 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ) } ) } ;
} else { ( { std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::insert_after_40_class_std___cpp2rust_forward_iterator_class_std_basic_string_char___true__0 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(before .as_pointer() )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , { ((*first.borrow()) ).clone()  } , { ((*last.borrow()) ).clone()  } , ) } ) ;
} } pub fn emplace_front_34_int_char ( this: LvalueRef<Self> , args_0: RvalueRef<i32 >, args_1: RvalueRef<i8 >, ) -> LvalueRef<Vec<i8> > { let this = this.as_pointer(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); ( { std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__link ( this .with(|__s| __s . head_ .clone()) , (( { std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__new_65_int_char ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
return LvalueRef ::bind ( (( { std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::front_30 ( LvalueRef::bind(this.clone()) , ) } ) ).as_pointer() ) ;
} pub fn insert_after_40_class_std___cpp2rust_forward_iterator_class_std_basic_string_char___true__0 ( this: LvalueRef<Self> , mut position : std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , first : std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , last : std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , ) -> std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = this.as_pointer(); let first : Value<std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >  = Rc::new(RefCell::new(first)) ;
let last : Value<std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >  = Rc::new(RefCell::new(last)) ;
object!(inserted, std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2((position . __link_ ).clone() )); ;
;
'loop_: while ! ( ( { operator_eq_22 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( last .as_pointer() ) , ) } ) ) { MoveAssignable::move_assign((inserted .as_pointer() ).bind_lvalue(), ((Rc::new(RefCell::new(( { std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__link ( { (*inserted.borrow()) . __link_ .clone() } , (( { std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__new_65_const_class_std_basic_string_char__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , ) } ) ).const_cast() ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ))).as_pointer()).bind_rvalue()).as_pointer() ;
std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_6 ( LvalueRef::bind(first .as_pointer() ) , ) ;
} return ((*inserted.borrow()) ).clone() ;
} fn __new_65_int_char ( this: LvalueRef<Self> , args_0: RvalueRef<i32 >, args_1: RvalueRef<i8 >, ) -> Ptr< std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ > { let this = this.as_pointer(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return ( { __cpp2rust_new_node_3 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ;
} fn __new_65_class_std_basic_string_char_ ( this: LvalueRef<Self> , args: RvalueRef<Vec<i8> >, ) -> Ptr< std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ > { let this = this.as_pointer(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_4 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_65_const_class_std_basic_string_char__ref ( this: LvalueRef<Self> , args: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_forward_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ > { let this = this.as_pointer(); let args = args.const_cast(); return ( { __cpp2rust_new_node_5 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} }
impl Destructible for std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
this .with(|__s| __s . head_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>, ) -> LvalueRef<std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { if ( { __cpp2rust_replaces_allocator_14 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
} ( { __cpp2rust_copy_allocator_15 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::assign_15_class_std___cpp2rust_forward_iterator_class_std_basic_string_char___true__0 ( LvalueRef::bind(this.clone()) , ( { std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_23 ( LvalueRef::bind((other ).clone()) , ) } ) , ( { std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_26 ( LvalueRef::bind((other ).clone()) , ) } ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) -> LvalueRef<std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_12 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_13 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
} else { ( { std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_forward_list_D__std_allocator_D__ {
    #[offset(0)]
    #[byte_size(8)]
    head_: Ptr<std___cpp2rust_forward_link>,
    #[offset(8)]
    #[byte_size(1)]
    allocator_: CxxAllocator<D>,
}
impl std_forward_list_D__std_allocator_D__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, head_).write(Ptr::alloc(<std___cpp2rust_forward_link>::default()));
        field!(this, allocator_).write(CxxAllocator::zero_init());
    }
    pub fn before_begin_19(this: LvalueRef<Self>) -> std___cpp2rust_forward_iterator_D__false_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_forward_iterator_D__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_forward_iterator_D__false_::constructor_2(
                __v.as_pointer(),
                this.with(|__s| __s.head_.clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn begin_22(this: LvalueRef<Self>) -> std___cpp2rust_forward_iterator_D__false_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_forward_iterator_D__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_forward_iterator_D__false_::constructor_2(
                __v.as_pointer(),
                this.with(|__s| __s.head_.clone())
                    .with(|__s| __s.next.clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn end_25(this: LvalueRef<Self>) -> std___cpp2rust_forward_iterator_D__false_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_forward_iterator_D__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_forward_iterator_D__false_::constructor_2(
                __v.as_pointer(),
                Ptr::<std___cpp2rust_forward_link>::null(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn front_30(this: LvalueRef<Self>) -> LvalueRef<D> {
        let this = this.as_pointer();
        return LvalueRef::bind(field_ptr!(
            (this
                .with(|__s| __s.head_.clone())
                .with(|__s| __s.next.clone()))
            .map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_forward_node_D_>(
                offset_of_field!(std___cpp2rust_forward_node_D_, __base)
            )),
            value
        ));
    }
    pub fn pop_front(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std_forward_list_D__std_allocator_D__::__delete(
                LvalueRef::bind(this.clone()),
                ({
                    std_forward_list_D__std_allocator_D__::__unlink_after(
                        this.with(|__s| __s.head_.clone()),
                    )
                }),
            )
        });
    }
    pub fn erase_after_43(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_forward_iterator_D__true_,
        mut last: std___cpp2rust_forward_iterator_D__true_,
    ) -> std___cpp2rust_forward_iterator_D__false_ {
        let this = this.as_pointer();
        'loop_: while ({ first.__link_.with(|__s| __s.next.clone()) } != { (last.__link_).clone() })
        {
            ({
                std_forward_list_D__std_allocator_D__::__delete(
                    LvalueRef::bind(this.clone()),
                    ({
                        std_forward_list_D__std_allocator_D__::__unlink_after(
                            (first.__link_).clone(),
                        )
                    }),
                )
            });
        }
        return {
            let __v: Value<std___cpp2rust_forward_iterator_D__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_forward_iterator_D__false_::constructor_2(
                __v.as_pointer(),
                (last.__link_).clone(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_25: Value<std___cpp2rust_forward_iterator_D__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_26: Value<std___cpp2rust_forward_iterator_D__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_forward_list_D__std_allocator_D__::erase_after_43(
                    LvalueRef::bind(this.clone()),
                    {
                        let __v: Value<std___cpp2rust_forward_iterator_D__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_forward_iterator_D__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_25 = Rc::new(RefCell::new(
                                    ({
                                        std_forward_list_D__std_allocator_D__::before_begin_19(
                                            LvalueRef::bind(this.clone()),
                                        )
                                    })
                                ))
                            )),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    {
                        let __v: Value<std___cpp2rust_forward_iterator_D__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_forward_iterator_D__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_26 = Rc::new(RefCell::new(
                                    ({
                                        std_forward_list_D__std_allocator_D__::end_25(
                                            LvalueRef::bind(this.clone()),
                                        )
                                    })
                                ))
                            )),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                )
            })
        };
    }
    fn __delete(this: LvalueRef<Self>, mut node: Ptr<std___cpp2rust_forward_node_D_>) {
        let this = this.as_pointer();
        ({
            __cpp2rust_delete_9(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (node).clone(),
            )
        });
    }
    fn __link(
        mut before: Ptr<std___cpp2rust_forward_link>,
        mut link: Ptr<std___cpp2rust_forward_link>,
    ) -> std___cpp2rust_forward_iterator_D__false_ {
        field!(link, next).write(before.with(|__s| __s.next.clone()));
        field!(before, next).write((link).clone());
        return {
            let __v: Value<std___cpp2rust_forward_iterator_D__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_forward_iterator_D__false_::constructor_2(
                __v.as_pointer(),
                (link).clone(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __unlink_after(
        mut before: Ptr<std___cpp2rust_forward_link>,
    ) -> Ptr<std___cpp2rust_forward_node_D_> {
        let mut link: Ptr<std___cpp2rust_forward_link> = before.with(|__s| __s.next.clone());
        field!(before, next).write(link.with(|__s| __s.next.clone()));
        return (link).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_forward_node_D_>(offset_of_field!(
                std___cpp2rust_forward_node_D_,
                __base
            ))
        });
    }
    pub fn emplace_front_34_int(this: LvalueRef<Self>, args: RvalueRef<i32>) -> LvalueRef<D> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        ({
            std_forward_list_D__std_allocator_D__::__link(
                this.with(|__s| __s.head_.clone()),
                ({
                    std_forward_list_D__std_allocator_D__::__new_65_int(
                        LvalueRef::bind(this.clone()),
                        RvalueRef::bind((args).clone()),
                    )
                })
                .map_non_null(|__p| field_ptr!(__p, __base)),
            )
        });
        return LvalueRef::bind(
            ({ std_forward_list_D__std_allocator_D__::front_30(LvalueRef::bind(this.clone())) })
                .as_pointer(),
        );
    }
    pub fn emplace_after_36_int(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_forward_iterator_D__true_,
        args: RvalueRef<i32>,
    ) -> std___cpp2rust_forward_iterator_D__false_ {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return ({
            std_forward_list_D__std_allocator_D__::__link(
                (position.__link_).clone(),
                ({
                    std_forward_list_D__std_allocator_D__::__new_65_int(
                        LvalueRef::bind(this.clone()),
                        RvalueRef::bind((args).clone()),
                    )
                })
                .map_non_null(|__p| field_ptr!(__p, __base)),
            )
        });
    }
    fn __new_65_int(
        this: LvalueRef<Self>,
        args: RvalueRef<i32>,
    ) -> Ptr<std___cpp2rust_forward_node_D_> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return ({
            __cpp2rust_new_node_6(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                RvalueRef::bind((args).clone()),
            )
        });
    }
}
impl Destructible for std_forward_list_D__std_allocator_D__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std_forward_list_D__std_allocator_D__::clear(LvalueRef::bind(this.clone())) });
        this.with(|__s| __s.head_.clone()).delete();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
pub fn operator_eq_23(
    a: LvalueRef<Const<std_forward_list_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_forward_list_int__std_allocator_int__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ __cpp2rust_equal_17(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
}
pub fn operator_cmp_24(
    a: LvalueRef<Const<std_forward_list_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_forward_list_int__std_allocator_int__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ __cpp2rust_compare_20(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
}
pub fn swap_25(
    a: LvalueRef<std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >,
    b: LvalueRef<std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >,
) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    ({
        std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::swap ( LvalueRef::bind((a ).clone()) , LvalueRef ::bind ( (b ).clone() ) , )
    });
}
pub fn erase_if_26(
    container: LvalueRef<std_forward_list_int__std_allocator_int__>,
    pred: FnPtr<fn(i32) -> bool>,
) -> usize {
    let container = container.as_pointer();
    let pred: Value<FnPtr<fn(i32) -> bool>> = Rc::new(RefCell::new(pred));
    let mut count: usize = 0_usize;
    let before: Value<std___cpp2rust_forward_iterator_int__false_> = Rc::new(RefCell::new(
        ({
            std_forward_list_int__std_allocator_int__::before_begin_19(LvalueRef::bind(
                (container).clone(),
            ))
        }),
    ));
    'loop_: while !(({ (*before.borrow()).__link_.clone() }.with(|__s| __s.next.clone())).is_null())
    {
        let position: Value<std___cpp2rust_forward_iterator_int__false_> =
            Rc::new(RefCell::new((*before.borrow()).clone()));
        std___cpp2rust_forward_iterator_int__false_::operator_inc_6(LvalueRef::bind(
            position.as_pointer(),
        ));
        if ({
            (*pred.borrow()).call(
                (({
                    std___cpp2rust_forward_iterator_int__false_::operator_deref(LvalueRef::bind(
                        position.as_pointer(),
                    ))
                })
                .as_pointer()
                .read()),
            )
        }) {
            ({
                std_forward_list_int__std_allocator_int__::erase_after_42(
                    LvalueRef::bind((container).clone()),
                    {
                        let __v: Value<std___cpp2rust_forward_iterator_int__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(before.as_pointer()),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                )
            });
            count.prefix_inc();
        } else {
            CopyAssignable::copy_assign(
                (before.as_pointer()).bind_lvalue(),
                (position.as_pointer()).bind_lvalue_const(),
            )
            .as_pointer();
        }
    }
    return count;
}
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
pub fn show_27(l: LvalueRef<Const<std_forward_list_int__std_allocator_int__>>) {
    let l = l.const_cast();
    {
        let __begin0: Value<std___cpp2rust_forward_iterator_int__true_> = Rc::new(RefCell::new(
            ({ std_forward_list_int__std_allocator_int__::begin_23(LvalueRef::bind((l).clone())) }),
        ));
        let __end0: Value<std___cpp2rust_forward_iterator_int__true_> = Rc::new(RefCell::new(
            ({ std_forward_list_int__std_allocator_int__::end_26(LvalueRef::bind((l).clone())) }),
        ));
        'loop_: while !({
            operator_eq_18(
                LvalueRef::bind(__begin0.as_pointer()),
                LvalueRef::bind(__end0.as_pointer()),
            )
        }) {
            'for_body: {
                let x: Ptr<i32> = ({
                    std___cpp2rust_forward_iterator_int__true_::operator_deref(LvalueRef::bind(
                        __begin0.as_pointer(),
                    ))
                })
                .const_cast();
                {
                    {
                        let mut __tmp_27 = { (x.read()) };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_27)));
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                    }
                };
            }
            std___cpp2rust_forward_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                __begin0.as_pointer(),
            ));
        }
    }
    {
        let __bytes = (Ptr::<i8>::from_string_literal(b"|\n")).to_c_u8_bytes();
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
    };
}
pub fn show_28(
    l: LvalueRef<Const<std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) {
    let l = l.const_cast();
    {
        let __begin0 : Value<std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(( { std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_23 ( LvalueRef::bind((l ).clone()) , ) } ) )) ;
        let __end0 : Value<std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(( { std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_26 ( LvalueRef::bind((l ).clone()) , ) } ) )) ;
        'loop_: while !({
            operator_eq_22(
                LvalueRef::bind(__begin0.as_pointer()),
                LvalueRef::bind(__end0.as_pointer()),
            )
        }) {
            'for_body: {
                let x : Ptr< Vec<i8> > = (( { std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(__begin0 .as_pointer() ) , ) } ) ).const_cast() ;
                {
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| {
                            __v.put_str(&string_bytes((&(*x.upgrade().deref()))))
                        });
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                    }
                };
            }
            std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_6 ( LvalueRef::bind(__begin0 .as_pointer() ) , ) ;
        }
    }
    {
        let __bytes = (Ptr::<i8>::from_string_literal(b"|\n")).to_c_u8_bytes();
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
    };
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct D {
    #[offset(0)]
    pub id: i32,
}
impl D {
    pub fn constructor_1(this: Ptr<Self>, mut i: i32) {
        field!(this, id).write(i);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<D>>) {
        let o = o.const_cast();
        field!(this, id).write(o.with(|__s| __s.id));
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('c' as i8)));
        };
    }
}
impl Destructible for D {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('~' as i8)));
            };
            {
                let mut __tmp_28 = { this.with(|__s| __s.id) };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_28)));
            }
        };
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, (std_forward_list_int__std_allocator_int__), |a| {
        temporary!(__tmp_30: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_29: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_31: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_forward_list_int__std_allocator_int__::constructor_6(
            a.clone(),
            ParameterObject::bind(temporary!(
                __tmp_29 = Rc::new(RefCell::new(CxxInitializerList::new(
                    (temporary!(__tmp_30 = Rc::new(RefCell::new(Box::<[_]>::from([3, 1, 2,]))))
                        .decay()),
                    3
                )))
            )),
            LvalueRef::bind(temporary!(
                __tmp_31 = Rc::new(RefCell::new(CxxAllocator::zero_init()))
            )),
        )
    });
    ({ show_27(LvalueRef::bind(a.as_pointer())) });
    {
        temporary!(__tmp_32: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_32 = Rc::new(RefCell::new(9)));
            std_forward_list_int__std_allocator_int__::push_front_33(
                LvalueRef::bind(a.as_pointer()),
                RvalueRef::bind(__tmp_32.as_pointer()),
            )
        })
    };
    ({ std_forward_list_int__std_allocator_int__::sort(LvalueRef::bind(a.as_pointer())) });
    ({ show_27(LvalueRef::bind(a.as_pointer())) });
    ({ std_forward_list_int__std_allocator_int__::reverse(LvalueRef::bind(a.as_pointer())) });
    ({ show_27(LvalueRef::bind(a.as_pointer())) });
    object!(
        b,
        std_forward_list_int__std_allocator_int__::constructor_7(LvalueRef::bind(a.as_pointer()))
    );
    {
        temporary!(__tmp_35: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_34: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_36: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_33: Value<std_forward_list_int__std_allocator_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_33,
                std_forward_list_int__std_allocator_int__::constructor_6(
                    __tmp_33.as_pointer(),
                    ParameterObject::bind(temporary!(
                        __tmp_34 = Rc::new(RefCell::new(CxxInitializerList::new(
                            (temporary!(
                                __tmp_35 = Rc::new(RefCell::new(Box::<[_]>::from([100, 200,])))
                            )
                            .decay()),
                            2
                        )))
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_36 = Rc::new(RefCell::new(CxxAllocator::zero_init()))
                    ))
                )
            );
            std_forward_list_int__std_allocator_int__::merge_61_class__lambda_at_forward_list_cpp_29_45_ ( LvalueRef::bind(b .as_pointer() ) , RvalueRef ::bind ( __tmp_33.as_pointer() ) , FnPtr::<fn(i32 ,i32 ,) -> bool >::new ( | mut x : i32 , mut y : i32 , | -> bool { { return ( x > y ) ;
} } ) , )
        })
    };
    ({ show_27(LvalueRef::bind(b.as_pointer())) });
    let it: Value<std___cpp2rust_forward_iterator_int__false_> = Rc::new(RefCell::new({
        temporary!(__tmp_38: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_37: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_39: Value<std___cpp2rust_forward_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_37 = Rc::new(RefCell::new(CxxInitializerList::new(
                    (temporary!(__tmp_38 = Rc::new(RefCell::new(Box::<[_]>::from([7, 7, 8,]))))
                        .decay()),
                    3
                )))
            );
            std_forward_list_int__std_allocator_int__::insert_after_41(
                LvalueRef::bind(a.as_pointer()),
                {
                    let __v: Value<std___cpp2rust_forward_iterator_int__true_> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                        __v.as_pointer(),
                        LvalueRef::bind(temporary!(
                            __tmp_39 = Rc::new(RefCell::new(
                                ({
                                    std_forward_list_int__std_allocator_int__::before_begin_19(
                                        LvalueRef::bind(a.as_pointer()),
                                    )
                                })
                            ))
                        )),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                ParameterObject::bind(__tmp_37.as_pointer()),
            )
        })
    }));
    {
        {
            let mut __tmp_40 = {
                (({
                    std___cpp2rust_forward_iterator_int__false_::operator_deref(LvalueRef::bind(
                        it.as_pointer(),
                    ))
                })
                .as_pointer()
                .read())
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_40)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    {
        {
            let mut __tmp_41 = {
                (({
                    std_forward_list_int__std_allocator_int__::unique(LvalueRef::bind(
                        a.as_pointer(),
                    ))
                }) as u64)
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_41)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    ({ show_27(LvalueRef::bind(a.as_pointer())) });
    {
        temporary!(__tmp_44: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                {
                    let mut __tmp_43 = {
                        (({
                            temporary!(__tmp_44 = Rc::new(RefCell::new(7)));
                            std_forward_list_int__std_allocator_int__::remove(
                                LvalueRef::bind(a.as_pointer()),
                                LvalueRef::bind(__tmp_44.as_pointer()),
                            )
                        }) as u64)
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_43)));
                    libcc2rs::cout()
                },
                {
                    (({
                        std_forward_list_int__std_allocator_int__::remove_if_55_class__lambda_at_forward_list_cpp_35_43_ ( LvalueRef::bind(a .as_pointer() ) , FnPtr::<fn(i32 ,) -> bool >::new ( | mut x : i32 , | -> bool { { return ( x > 8 ) ;
} } ) , )
                    }) as u64)
                },
            ) {
                (__tmp_42, mut __tmp_45) => {
                    __tmp_42.with_mut(|__v: &mut Stream| __v.put((__tmp_45)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    ({ show_27(LvalueRef::bind(a.as_pointer())) });
    {
        temporary!(__tmp_46: Value<std___cpp2rust_forward_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_47: Value<std___cpp2rust_forward_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_48: Value<std___cpp2rust_forward_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            std_forward_list_int__std_allocator_int__::splice_after_52(
                LvalueRef::bind(a.as_pointer()),
                {
                    let __v: Value<std___cpp2rust_forward_iterator_int__true_> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                        __v.as_pointer(),
                        LvalueRef::bind(temporary!(
                            __tmp_46 = Rc::new(RefCell::new(
                                ({
                                    std_forward_list_int__std_allocator_int__::before_begin_19(
                                        LvalueRef::bind(a.as_pointer()),
                                    )
                                })
                            ))
                        )),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                LvalueRef::bind(b.as_pointer()),
                {
                    let __v: Value<std___cpp2rust_forward_iterator_int__true_> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                        __v.as_pointer(),
                        LvalueRef::bind(temporary!(
                            __tmp_47 = Rc::new(RefCell::new(
                                ({
                                    std_forward_list_int__std_allocator_int__::before_begin_19(
                                        LvalueRef::bind(b.as_pointer()),
                                    )
                                })
                            ))
                        )),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                {
                    let __v: Value<std___cpp2rust_forward_iterator_int__true_> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                        __v.as_pointer(),
                        LvalueRef::bind(temporary!(
                            __tmp_48 = Rc::new(RefCell::new(
                                ({
                                    next_29(
                                        ({
                                            std_forward_list_int__std_allocator_int__::begin_22(
                                                LvalueRef::bind(b.as_pointer()),
                                            )
                                        }),
                                        2_isize,
                                    )
                                })
                            ))
                        )),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        })
    };
    ({ show_27(LvalueRef::bind(a.as_pointer())) });
    ({ show_27(LvalueRef::bind(b.as_pointer())) });
    {
        temporary!(__tmp_49: Value<std___cpp2rust_forward_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            std_forward_list_int__std_allocator_int__::splice_after_48(
                LvalueRef::bind(a.as_pointer()),
                {
                    let __v: Value<std___cpp2rust_forward_iterator_int__true_> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                        __v.as_pointer(),
                        LvalueRef::bind(temporary!(
                            __tmp_49 = Rc::new(RefCell::new(
                                ({
                                    std_forward_list_int__std_allocator_int__::begin_22(
                                        LvalueRef::bind(a.as_pointer()),
                                    )
                                })
                            ))
                        )),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                LvalueRef::bind(b.as_pointer()),
            )
        })
    };
    ({ show_27(LvalueRef::bind(a.as_pointer())) });
    {
        match (
            match (
                match (
                    {
                        let mut __tmp_53 = {
                            ({
                                std_forward_list_int__std_allocator_int__::empty(LvalueRef::bind(
                                    b.as_pointer(),
                                ))
                            })
                        };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_53)));
                        libcc2rs::cout()
                    },
                    {
                        ({
                            operator_eq_23(
                                LvalueRef::bind(a.as_pointer()),
                                LvalueRef::bind(b.as_pointer()),
                            )
                        })
                    },
                ) {
                    (__tmp_52, mut __tmp_54) => {
                        __tmp_52.with_mut(|__v: &mut Stream| __v.put((__tmp_54)));
                        (__tmp_52).clone()
                    }
                },
                {
                    (libcc2rs::is_lt(
                        ({
                            operator_cmp_24(
                                LvalueRef::bind(a.as_pointer()),
                                LvalueRef::bind(b.as_pointer()),
                            )
                        }),
                    ))
                },
            ) {
                (__tmp_51, mut __tmp_55) => {
                    __tmp_51.with_mut(|__v: &mut Stream| __v.put((__tmp_55)));
                    (__tmp_51).clone()
                }
            },
            {
                (libcc2rs::is_lt(
                    ({
                        operator_cmp_24(
                            LvalueRef::bind(b.as_pointer()),
                            LvalueRef::bind(a.as_pointer()),
                        )
                    }),
                ))
            },
        ) {
            (__tmp_50, mut __tmp_56) => {
                __tmp_50.with_mut(|__v: &mut Stream| __v.put((__tmp_56)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    ({
        std_forward_list_int__std_allocator_int__::resize_44(
            LvalueRef::bind(a.as_pointer()),
            2_usize,
        )
    });
    {
        temporary!(__tmp_57: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_57 = Rc::new(RefCell::new(5)));
            std_forward_list_int__std_allocator_int__::resize_45(
                LvalueRef::bind(a.as_pointer()),
                4_usize,
                LvalueRef::bind(__tmp_57.as_pointer()),
            )
        })
    };
    ({ show_27(LvalueRef::bind(a.as_pointer())) });
    {
        temporary!(__tmp_58: Value<std___cpp2rust_forward_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            std_forward_list_int__std_allocator_int__::erase_after_42(
                LvalueRef::bind(a.as_pointer()),
                {
                    let __v: Value<std___cpp2rust_forward_iterator_int__true_> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                        __v.as_pointer(),
                        LvalueRef::bind(temporary!(
                            __tmp_58 = Rc::new(RefCell::new(
                                ({
                                    std_forward_list_int__std_allocator_int__::begin_22(
                                        LvalueRef::bind(a.as_pointer()),
                                    )
                                })
                            ))
                        )),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        })
    };
    ({ show_27(LvalueRef::bind(a.as_pointer())) });
    {
        temporary!(__tmp_59: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_59 = Rc::new(RefCell::new(6)));
            std_forward_list_int__std_allocator_int__::assign_16(
                LvalueRef::bind(a.as_pointer()),
                3_usize,
                LvalueRef::bind(__tmp_59.as_pointer()),
            )
        })
    };
    ({ show_27(LvalueRef::bind(a.as_pointer())) });
    {
        match (
            {
                let mut __tmp_61 = {
                    (({
                        erase_if_26(
                            LvalueRef::bind(a.as_pointer()),
                            FnPtr::<fn(i32) -> bool>::new(|mut _a0: i32| -> bool {
                                {
                                    return true;
                                }
                            }),
                        )
                    }) as u64)
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_61)));
                libcc2rs::cout()
            },
            {
                ({
                    std_forward_list_int__std_allocator_int__::empty(LvalueRef::bind(
                        a.as_pointer(),
                    ))
                })
            },
        ) {
            (__tmp_60, mut __tmp_62) => {
                __tmp_60.with_mut(|__v: &mut Stream| __v.put((__tmp_62)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    object!(s, std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_1());
    {
        temporary!(__tmp_63: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_64: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_63 = Rc::new(RefCell::new(3)));
            temporary!(__tmp_64 = Rc::new(RefCell::new(('x' as i8))));
            std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::emplace_front_34_int_char ( LvalueRef::bind(s .as_pointer() ) , RvalueRef ::bind ( __tmp_63.as_pointer() ) , RvalueRef ::bind ( __tmp_64.as_pointer() ) , )
        })
    };
    {
        temporary!(__tmp_65: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_65 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"hello")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::push_front_33 ( LvalueRef::bind(s .as_pointer() ) , RvalueRef ::bind ( __tmp_65.as_pointer() ) , )
        })
    };
    object!(t, std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_9(RvalueRef::bind(s .as_pointer() )));
    ({ show_28(LvalueRef::bind(t.as_pointer())) });
    {
        match ({
            let mut __tmp_67 = {
                ({
                    std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::empty ( LvalueRef::bind(s .as_pointer() ) , )
                })
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_67)));
            libcc2rs::cout()
        },)
        {
            (__tmp_66,) => {
                __tmp_66.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&(*(( { std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::front_30 ( LvalueRef::bind(t .as_pointer() ) , ) } ) ).as_pointer().upgrade().deref()) ))));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    assign!(s = t);
    assign!(t = RvalueRef(s));
    ({
        swap_25(
            LvalueRef::bind(s.as_pointer()),
            LvalueRef::bind(t.as_pointer()),
        )
    });
    ({ show_28(LvalueRef::bind(s.as_pointer())) });
    {
        {
            let mut __tmp_68 = {
                (({
                    distance_30(
                        ({
                            std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_22 ( LvalueRef::bind(s .as_pointer() ) , )
                        }),
                        ({
                            std_forward_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_25 ( LvalueRef::bind(s .as_pointer() ) , )
                        }),
                    )
                }) as i64)
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_68)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    {
        object!(d, std_forward_list_D__std_allocator_D__::constructor_1());
        {
            temporary!(__tmp_69: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_69 = Rc::new(RefCell::new(1)));
                std_forward_list_D__std_allocator_D__::emplace_front_34_int(
                    LvalueRef::bind(d.as_pointer()),
                    RvalueRef::bind(__tmp_69.as_pointer()),
                )
            })
        };
        {
            temporary!(__tmp_70: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_70 = Rc::new(RefCell::new(2)));
                std_forward_list_D__std_allocator_D__::emplace_front_34_int(
                    LvalueRef::bind(d.as_pointer()),
                    RvalueRef::bind(__tmp_70.as_pointer()),
                )
            })
        };
        ({ std_forward_list_D__std_allocator_D__::pop_front(LvalueRef::bind(d.as_pointer())) });
        {
            temporary!(__tmp_71: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_72: Value<std___cpp2rust_forward_iterator_D__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_71 = Rc::new(RefCell::new(3)));
                std_forward_list_D__std_allocator_D__::emplace_after_36_int(
                    LvalueRef::bind(d.as_pointer()),
                    {
                        let __v: Value<std___cpp2rust_forward_iterator_D__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_forward_iterator_D__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_72 = Rc::new(RefCell::new(
                                    ({
                                        std_forward_list_D__std_allocator_D__::begin_22(
                                            LvalueRef::bind(d.as_pointer()),
                                        )
                                    })
                                ))
                            )),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    RvalueRef::bind(__tmp_71.as_pointer()),
                )
            })
        };
    }
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
    };
    0
}
pub fn advance_by_31(
    it: LvalueRef<std___cpp2rust_forward_iterator_int__false_>,
    mut n: i64,
    _a2: InputIteratorTag,
) {
    let it = it.as_pointer();
    let _a2: Value<InputIteratorTag> = Rc::new(RefCell::new(_a2));
    'loop_: while (n > 0_i64) {
        'for_body: {
            std___cpp2rust_forward_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                (it).clone(),
            ));
        }
        n.prefix_dec();
    }
}
pub fn advance_32(it: LvalueRef<std___cpp2rust_forward_iterator_int__false_>, mut n: i64) {
    let it = it.as_pointer();
    ({ advance_by_31(LvalueRef::bind((it).clone()), n, InputIteratorTag) });
}
pub fn distance_between_33(
    first : std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_,
    last : std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_,
    _a2: InputIteratorTag,
) -> isize {
    let first : Value<std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ >  = Rc::new(RefCell::new(first)) ;
    let last : Value<std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ >  = Rc::new(RefCell::new(last)) ;
    let _a2: Value<InputIteratorTag> = Rc::new(RefCell::new(_a2));
    let mut n: isize = 0_isize;
    'loop_: while !({
        operator_eq_21(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    }) {
        'for_body: {
            n.prefix_inc();
        }
        std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_inc_6 ( LvalueRef::bind(first .as_pointer() ) , ) ;
    }
    return n;
}
pub fn distance_30(
    mut first : std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_,
    mut last : std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_,
) -> isize {
    return ({ distance_between_33(first, last, InputIteratorTag) });
}
pub fn next_29(
    it: std___cpp2rust_forward_iterator_int__false_,
    mut n: isize,
) -> std___cpp2rust_forward_iterator_int__false_ {
    let it: Value<std___cpp2rust_forward_iterator_int__false_> = Rc::new(RefCell::new(it));
    ({ advance_32(LvalueRef::bind(it.as_pointer()), (n as i64)) });
    return (*it.borrow()).clone();
}
impl Swappable for std___cpp2rust_forward_iterator_int__false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_forward_iterator_int__false_ {
    type IndirectionResult = LvalueRef<i32>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_forward_iterator_int__false_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_forward_iterator_int__false_ {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Swappable for std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { type IndirectionResult = LvalueRef<Vec<i8> >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<Vec<i8> > { let a = a.const_cast(); LvalueRef ::bind ( (( { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (( { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write ( ( { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) } ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_forward_iterator_int__false_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_forward_iterator_int__false_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_forward_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl CopyAssignable for std_forward_list_D__std_allocator_D__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_forward_list_D__std_allocator_D__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_forward_list_D__std_allocator_D__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_forward_list_D__std_allocator_D__::move_assign is never defined")
    }
}
impl CopyAssignable for std_forward_list_int__std_allocator_int__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_forward_list_int__std_allocator_int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_forward_list_int__std_allocator_int__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_forward_list_int__std_allocator_int__::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {}
