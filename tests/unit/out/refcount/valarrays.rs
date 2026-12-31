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
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_valarray_bool_ {
    #[offset(0)]
    size_: usize,
    #[offset(8)]
    #[byte_size(8)]
    data_: Ptr<bool>,
}
impl std_valarray_bool_ {
    pub fn constructor_2(this: Ptr<Self>, mut size: usize) {
        field!(this, size_).write(size);
        field!(this, data_).write(Ptr::alloc_array(
            (0..size).map(|_| false).collect::<Box<[bool]>>(),
        ));
    }
    pub fn constructor_6(this: Ptr<Self>, other: RvalueRef<std_valarray_bool_>) {
        let other = other.as_pointer();
        field!(this, size_).write(other.with(|__s| __s.size_));
        field!(this, data_).write(other.with(|__s| __s.data_.clone()));
        field!(other, size_).write(0_usize);
        field!(other, data_).write(Ptr::<bool>::null());
    }
    pub fn operator_index_21(this: LvalueRef<Self>, mut i: usize) -> LvalueRef<bool> {
        let this = this.as_pointer();
        return LvalueRef::bind(this.with(|__s| __s.data_.clone()).offset((i) as isize));
    }
    pub fn operator_index_22(this: LvalueRef<Const<Self>>, mut i: usize) -> LvalueRef<Const<bool>> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.data_.clone()).offset((i) as isize));
    }
    pub fn operator_not(this: LvalueRef<Const<Self>>, __return: Ptr<std_valarray_bool_>) {
        let this = this.const_cast();
        object!(
            result,
            std_valarray_bool_::constructor_2(this.with(|__s| __s.size_))
        );
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < this.with(|__s| __s.size_)) {
                'for_body: {
                    ({
                        std_valarray_bool_::operator_index_21(
                            LvalueRef::bind(result.as_pointer()),
                            i,
                        )
                    })
                    .as_pointer()
                    .write(!(elem!(this.with(|__s| __s.data_.clone()), i).read()));
                }
                i.prefix_inc();
            }
        }
        std_valarray_bool_::constructor_6(__return.clone(), RvalueRef::bind(result.as_pointer()));
        return;
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return this.with(|__s| __s.size_);
    }
    pub fn min(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (({
            min_element_0(
                this.with(|__s| __s.data_.clone()),
                this.with(|__s| __s.data_.clone())
                    .offset((this.with(|__s| __s.size_)) as isize),
            )
        })
        .read());
    }
    pub fn max(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        {
            temporary!(__tmp_0: Value<Ptr< bool > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_1: Value<Ptr< bool > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            return ({
                let __v: Value<Ptr<bool>> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                {
                    let __it = (temporary!(
                        __tmp_0 = Rc::new(RefCell::new(this.with(|__s| __s.data_.clone())))
                    ))
                    .bind_parameter_object();
                    let __last = (temporary!(
                        __tmp_1 = Rc::new(RefCell::new(
                            this.with(|__s| __s.data_.clone())
                                .offset((this.with(|__s| __s.size_)) as isize)
                        ))
                    ))
                    .bind_parameter_object();
                    object!(__best, Ptr<bool>, |__this| Constructor::construct(
                        __this,
                        (__it.as_pointer().bind_lvalue_const(),)
                    ));
                    if NotEqualComparable::is_not_equal(
                        __it.as_pointer().bind_lvalue_const(),
                        __last.as_pointer().bind_lvalue_const(),
                    ) {
                        PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                        while NotEqualComparable::is_not_equal(
                            __it.as_pointer().bind_lvalue_const(),
                            __last.as_pointer().bind_lvalue_const(),
                        ) {
                            if LessThanComparable::is_less(
                                Indirection::indirection(__best.as_pointer().bind_lvalue_const()),
                                Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                            ) {
                                CopyAssignable::copy_assign(
                                    __best.as_pointer().bind_lvalue(),
                                    __it.as_pointer().bind_lvalue_const(),
                                );
                            }
                            PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                        }
                    }
                    Constructor::construct(
                        (__v.as_pointer()),
                        (__best.as_pointer().bind_rvalue(),),
                    );
                };
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
            .read());
        };
    }
    pub fn cpp2rust_data_66(this: LvalueRef<Const<Self>>) -> Ptr<bool> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.clone());
    }
}
impl Destructible for std_valarray_bool_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        this.with(|__s| __s.data_.clone()).delete();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_valarray_unsigned_long_ {
    #[offset(0)]
    size_: usize,
    #[offset(8)]
    #[byte_size(8)]
    data_: Ptr<u64>,
}
impl std_valarray_unsigned_long_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_5(this: Ptr<Self>, other: LvalueRef<Const<std_valarray_unsigned_long_>>) {
        let other = other.const_cast();
        field!(this, size_).write(other.with(|__s| __s.size_));
        field!(this, data_).write(Ptr::<u64>::null());
        if (this.with(|__s| __s.size_) != 0_usize) {
            field!(this, data_).write(Ptr::alloc_array(
                (0..this.with(|__s| __s.size_))
                    .map(|_| 0_u64)
                    .collect::<Box<[u64]>>(),
            ));
            {
                let mut i: usize = 0_usize;
                'loop_: while (i < this.with(|__s| __s.size_)) {
                    'for_body: {
                        elem!(this.with(|__s| __s.data_.clone()), i)
                            .write((elem!(other.with(|__s| __s.data_.clone()), i).read()));
                    }
                    i.prefix_inc();
                }
            }
        }
    }
    pub fn constructor_6(this: Ptr<Self>, other: RvalueRef<std_valarray_unsigned_long_>) {
        let other = other.as_pointer();
        field!(this, size_).write(other.with(|__s| __s.size_));
        field!(this, data_).write(other.with(|__s| __s.data_.clone()));
        field!(other, size_).write(0_usize);
        field!(other, data_).write(Ptr::<u64>::null());
    }
    pub fn constructor_7(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<u64>>) {
        let values = values.as_pointer();
        field!(this, size_).write((*values.upgrade().deref()).size());
        field!(this, data_).write(Ptr::alloc_array(
            (0..(*values.upgrade().deref()).size())
                .map(|_| 0_u64)
                .collect::<Box<[u64]>>(),
        ));
        let mut i: usize = 0_usize;
        {
            let __begin0: Value<Ptr<u64>> =
                Rc::new(RefCell::new(({ (*values.upgrade().deref()).begin() })));
            let __end0: Value<Ptr<u64>> =
                Rc::new(RefCell::new(({ (*values.upgrade().deref()).end() })));
            'loop_: for _ in Iterator::new(
                (__begin0.as_pointer()).bind_lvalue(),
                (__end0.as_pointer()).bind_lvalue_const(),
            ) {
                let value: Ptr<u64> = (*__begin0.borrow()).clone();
                elem!(this.with(|__s| __s.data_.clone()), i.postfix_inc()).write((value.read()));
            }
        }
    }
    pub fn operator_index_22(this: LvalueRef<Const<Self>>, mut i: usize) -> LvalueRef<Const<u64>> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.data_.clone()).offset((i) as isize));
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return this.with(|__s| __s.size_);
    }
    fn reallocate(this: LvalueRef<Self>, mut size: usize) {
        let this = this.as_pointer();
        if (this.with(|__s| __s.size_) != size) {
            this.with(|__s| __s.data_.clone()).delete();
            field!(this, data_).write(Ptr::<u64>::null());
            field!(this, size_).write(size);
            field!(this, data_).write(Ptr::alloc_array(
                (0..size).map(|_| 0_u64).collect::<Box<[u64]>>(),
            ));
        }
    }
}
impl Destructible for std_valarray_unsigned_long_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        this.with(|__s| __s.data_.clone()).delete();
    }
}
impl CopyAssignable for std_valarray_unsigned_long_ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_valarray_unsigned_long_>>,
    ) -> LvalueRef<std_valarray_unsigned_long_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        if (this != (other)) {
            ({
                std_valarray_unsigned_long_::reallocate(
                    LvalueRef::bind(this.clone()),
                    other.with(|__s| __s.size_),
                )
            });
            {
                let mut i: usize = 0_usize;
                'loop_: while (i < this.with(|__s| __s.size_)) {
                    'for_body: {
                        elem!(this.with(|__s| __s.data_.clone()), i)
                            .write((elem!(other.with(|__s| __s.data_.clone()), i).read()));
                    }
                    i.prefix_inc();
                }
            }
        }
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_valarray_unsigned_long_ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_valarray_unsigned_long_>,
    ) -> LvalueRef<std_valarray_unsigned_long_> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if (this != (other)) {
            this.with(|__s| __s.data_.clone()).delete();
            field!(this, size_).write(other.with(|__s| __s.size_));
            field!(this, data_).write(other.with(|__s| __s.data_.clone()));
            field!(other, size_).write(0_usize);
            field!(other, data_).write(Ptr::<u64>::null());
        }
        return LvalueRef::bind((this).clone());
    }
}
impl Default for std_valarray_unsigned_long_ {
    fn default() -> Self {
        {
            std_valarray_unsigned_long_ {
                size_: 0_usize,
                data_: Ptr::<u64>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_valarray_double_ {
    #[offset(0)]
    size_: usize,
    #[offset(8)]
    #[byte_size(8)]
    data_: Ptr<f64>,
}
impl std_valarray_double_ {
    pub fn constructor_2(this: Ptr<Self>, mut size: usize) {
        field!(this, size_).write(size);
        field!(this, data_).write(Ptr::alloc_array(
            (0..size).map(|_| 0_f64).collect::<Box<[f64]>>(),
        ));
    }
    pub fn constructor_5(this: Ptr<Self>, other: LvalueRef<Const<std_valarray_double_>>) {
        let other = other.const_cast();
        field!(this, size_).write(other.with(|__s| __s.size_));
        field!(this, data_).write(Ptr::<f64>::null());
        if (this.with(|__s| __s.size_) != 0_usize) {
            field!(this, data_).write(Ptr::alloc_array(
                (0..this.with(|__s| __s.size_))
                    .map(|_| 0_f64)
                    .collect::<Box<[f64]>>(),
            ));
            {
                let mut i: usize = 0_usize;
                'loop_: while (i < this.with(|__s| __s.size_)) {
                    'for_body: {
                        elem!(this.with(|__s| __s.data_.clone()), i)
                            .write((elem!(other.with(|__s| __s.data_.clone()), i).read()));
                    }
                    i.prefix_inc();
                }
            }
        }
    }
    pub fn constructor_6(this: Ptr<Self>, other: RvalueRef<std_valarray_double_>) {
        let other = other.as_pointer();
        field!(this, size_).write(other.with(|__s| __s.size_));
        field!(this, data_).write(other.with(|__s| __s.data_.clone()));
        field!(other, size_).write(0_usize);
        field!(other, data_).write(Ptr::<f64>::null());
    }
    pub fn constructor_7(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<f64>>) {
        let values = values.as_pointer();
        field!(this, size_).write((*values.upgrade().deref()).size());
        field!(this, data_).write(Ptr::alloc_array(
            (0..(*values.upgrade().deref()).size())
                .map(|_| 0_f64)
                .collect::<Box<[f64]>>(),
        ));
        let mut i: usize = 0_usize;
        {
            let __begin0: Value<Ptr<f64>> =
                Rc::new(RefCell::new(({ (*values.upgrade().deref()).begin() })));
            let __end0: Value<Ptr<f64>> =
                Rc::new(RefCell::new(({ (*values.upgrade().deref()).end() })));
            'loop_: for _ in Iterator::new(
                (__begin0.as_pointer()).bind_lvalue(),
                (__end0.as_pointer()).bind_lvalue_const(),
            ) {
                let value: Ptr<f64> = (*__begin0.borrow()).clone();
                elem!(this.with(|__s| __s.data_.clone()), i.postfix_inc()).write((value.read()));
            }
        }
    }
    pub fn constructor_8(this: Ptr<Self>, selection: LvalueRef<Const<std_slice_array_double_>>) {
        let selection = selection.const_cast();
        field!(this, size_).write(0_usize);
        field!(this, data_).write(Ptr::<f64>::null());
        ({
            std_valarray_double_::select_68_class_std_slice_array_double_(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((selection).clone()),
            )
        });
    }
    pub fn operator_index_21(this: LvalueRef<Self>, mut i: usize) -> LvalueRef<f64> {
        let this = this.as_pointer();
        return LvalueRef::bind(this.with(|__s| __s.data_.clone()).offset((i) as isize));
    }
    pub fn operator_index_22(this: LvalueRef<Const<Self>>, mut i: usize) -> LvalueRef<Const<f64>> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.data_.clone()).offset((i) as isize));
    }
    pub fn operator_index_23(this: LvalueRef<Self>, indices: std_slice) -> std_slice_array_double_ {
        let this = this.as_pointer();
        let indices: Value<std_slice> = Rc::new(RefCell::new(indices));
        return {
            let __v: Value<std_slice_array_double_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_slice_array_double_::constructor_1(
                __v.as_pointer(),
                this.with(|__s| __s.data_.clone()),
                LvalueRef::bind(indices.as_pointer()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn operator_index_24(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<std_valarray_double_>,
        indices: std_slice,
    ) {
        let this = this.const_cast();
        let indices: Value<std_slice> = Rc::new(RefCell::new(indices));
        {
            temporary!(__tmp_2: Value<std_slice_array_double_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_valarray_double_::constructor_8(
                __return.clone(),
                LvalueRef::bind(temporary!(
                    __tmp_2,
                    std_slice_array_double_::constructor_1(
                        __tmp_2.as_pointer(),
                        this.with(|__s| __s.data_.clone()),
                        LvalueRef::bind(indices.as_pointer())
                    )
                )),
            )
        };
        return;
    }
    pub fn operator_div_assign_37(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<f64>>,
    ) -> LvalueRef<std_valarray_double_> {
        let this = this.as_pointer();
        let value = value.const_cast();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < this.with(|__s| __s.size_)) {
                'for_body: {
                    {
                        let __rhs = (value.read());
                        elem!(this.with(|__s| __s.data_.clone()), i)
                            .with_mut(|__v| *__v = *__v / __rhs)
                    };
                }
                i.prefix_inc();
            }
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_valarray_double_>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        swap(
            ((field_ptr!(this, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
            ((field_ptr!(other, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
        );
        swap(
            (field_ptr!(this, data_)).bind_lvalue(),
            (field_ptr!(other, data_)).bind_lvalue(),
        );
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return this.with(|__s| __s.size_);
    }
    pub fn sum(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.const_cast();
        let mut result: f64 = (elem!(this.with(|__s| __s.data_.clone()), 0).read());
        {
            let mut i: usize = 1_usize;
            'loop_: while (i < this.with(|__s| __s.size_)) {
                'for_body: {
                    result += (elem!(this.with(|__s| __s.data_.clone()), i).read());
                }
                i.prefix_inc();
            }
        }
        return result;
    }
    pub fn apply_62(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<std_valarray_double_>,
        mut f: FnPtr<fn(f64) -> f64>,
    ) {
        let this = this.const_cast();
        object!(
            result,
            std_valarray_double_::constructor_2(this.with(|__s| __s.size_))
        );
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < this.with(|__s| __s.size_)) {
                'for_body: {
                    let __rhs = ({ f.call((elem!(this.with(|__s| __s.data_.clone()), i).read())) });
                    elem!({ (*result.borrow()).data_.clone() }, i).write(__rhs);
                }
                i.prefix_inc();
            }
        }
        std_valarray_double_::constructor_6(__return.clone(), RvalueRef::bind(result.as_pointer()));
        return;
    }
    pub fn resize(this: LvalueRef<Self>, mut size: usize, mut value: f64) {
        let this = this.as_pointer();
        this.with(|__s| __s.data_.clone()).delete();
        field!(this, data_).write(Ptr::<f64>::null());
        field!(this, size_).write(size);
        field!(this, data_).write(Ptr::alloc_array(
            (0..size).map(|_| 0_f64).collect::<Box<[f64]>>(),
        ));
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < size) {
                'for_body: {
                    elem!(this.with(|__s| __s.data_.clone()), i).write(value);
                }
                i.prefix_inc();
            }
        }
    }
    pub fn cpp2rust_data_65(this: LvalueRef<Self>) -> Ptr<f64> {
        let this = this.as_pointer();
        return this.with(|__s| __s.data_.clone());
    }
    pub fn cpp2rust_data_66(this: LvalueRef<Const<Self>>) -> Ptr<f64> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.clone());
    }
    fn reallocate(this: LvalueRef<Self>, mut size: usize) {
        let this = this.as_pointer();
        if (this.with(|__s| __s.size_) != size) {
            this.with(|__s| __s.data_.clone()).delete();
            field!(this, data_).write(Ptr::<f64>::null());
            field!(this, size_).write(size);
            field!(this, data_).write(Ptr::alloc_array(
                (0..size).map(|_| 0_f64).collect::<Box<[f64]>>(),
            ));
        }
    }
    fn select_68_class_std_slice_array_double_(
        this: LvalueRef<Self>,
        selection: LvalueRef<Const<std_slice_array_double_>>,
    ) {
        let this = this.as_pointer();
        let selection = selection.const_cast();
        let __rhs = ({
            std_cpp2rust_selection_double__std_slice_::cpp2rust_size(LvalueRef::bind(field_ptr!(
                selection, __base
            )))
        });
        field!(this, size_).write(__rhs);
        field!(this, data_).write(Ptr::alloc_array(
            (0..this.with(|__s| __s.size_))
                .map(|_| 0_f64)
                .collect::<Box<[f64]>>(),
        ));
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < this.with(|__s| __s.size_)) {
                'for_body: {
                    let __rhs = (({
                        std_cpp2rust_selection_double__std_slice_::cpp2rust_at(
                            LvalueRef::bind(field_ptr!(selection, __base)),
                            i,
                        )
                    })
                    .as_pointer()
                    .read());
                    elem!(this.with(|__s| __s.data_.clone()), i).write(__rhs);
                }
                i.prefix_inc();
            }
        }
    }
}
impl Destructible for std_valarray_double_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        this.with(|__s| __s.data_.clone()).delete();
    }
}
impl CopyAssignable for std_valarray_double_ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_valarray_double_>>,
    ) -> LvalueRef<std_valarray_double_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        if (this != (other)) {
            ({
                std_valarray_double_::reallocate(
                    LvalueRef::bind(this.clone()),
                    other.with(|__s| __s.size_),
                )
            });
            {
                let mut i: usize = 0_usize;
                'loop_: while (i < this.with(|__s| __s.size_)) {
                    'for_body: {
                        elem!(this.with(|__s| __s.data_.clone()), i)
                            .write((elem!(other.with(|__s| __s.data_.clone()), i).read()));
                    }
                    i.prefix_inc();
                }
            }
        }
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_valarray_double_ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_valarray_double_>,
    ) -> LvalueRef<std_valarray_double_> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if (this != (other)) {
            this.with(|__s| __s.data_.clone()).delete();
            field!(this, size_).write(other.with(|__s| __s.size_));
            field!(this, data_).write(other.with(|__s| __s.data_.clone()));
            field!(other, size_).write(0_usize);
            field!(other, data_).write(Ptr::<f64>::null());
        }
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_valarray_int_ {
    #[offset(0)]
    size_: usize,
    #[offset(8)]
    #[byte_size(8)]
    data_: Ptr<i32>,
}
impl std_valarray_int_ {
    pub fn constructor_2(this: Ptr<Self>, mut size: usize) {
        field!(this, size_).write(size);
        field!(this, data_).write(Ptr::alloc_array(
            (0..size).map(|_| 0_i32).collect::<Box<[i32]>>(),
        ));
    }
    pub fn constructor_4(this: Ptr<Self>, mut values: Ptr<i32>, mut size: usize) {
        field!(this, size_).write(size);
        field!(this, data_).write(Ptr::alloc_array(
            (0..size).map(|_| 0_i32).collect::<Box<[i32]>>(),
        ));
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < size) {
                'for_body: {
                    elem!(this.with(|__s| __s.data_.clone()), i).write((elem!(values, i).read()));
                }
                i.prefix_inc();
            }
        }
    }
    pub fn constructor_5(this: Ptr<Self>, other: LvalueRef<Const<std_valarray_int_>>) {
        let other = other.const_cast();
        field!(this, size_).write(other.with(|__s| __s.size_));
        field!(this, data_).write(Ptr::<i32>::null());
        if (this.with(|__s| __s.size_) != 0_usize) {
            field!(this, data_).write(Ptr::alloc_array(
                (0..this.with(|__s| __s.size_))
                    .map(|_| 0_i32)
                    .collect::<Box<[i32]>>(),
            ));
            {
                let mut i: usize = 0_usize;
                'loop_: while (i < this.with(|__s| __s.size_)) {
                    'for_body: {
                        elem!(this.with(|__s| __s.data_.clone()), i)
                            .write((elem!(other.with(|__s| __s.data_.clone()), i).read()));
                    }
                    i.prefix_inc();
                }
            }
        }
    }
    pub fn constructor_6(this: Ptr<Self>, other: RvalueRef<std_valarray_int_>) {
        let other = other.as_pointer();
        field!(this, size_).write(other.with(|__s| __s.size_));
        field!(this, data_).write(other.with(|__s| __s.data_.clone()));
        field!(other, size_).write(0_usize);
        field!(other, data_).write(Ptr::<i32>::null());
    }
    pub fn constructor_7(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<i32>>) {
        let values = values.as_pointer();
        field!(this, size_).write((*values.upgrade().deref()).size());
        field!(this, data_).write(Ptr::alloc_array(
            (0..(*values.upgrade().deref()).size())
                .map(|_| 0_i32)
                .collect::<Box<[i32]>>(),
        ));
        let mut i: usize = 0_usize;
        {
            let __begin0: Value<Ptr<i32>> =
                Rc::new(RefCell::new(({ (*values.upgrade().deref()).begin() })));
            let __end0: Value<Ptr<i32>> =
                Rc::new(RefCell::new(({ (*values.upgrade().deref()).end() })));
            'loop_: for _ in Iterator::new(
                (__begin0.as_pointer()).bind_lvalue(),
                (__end0.as_pointer()).bind_lvalue_const(),
            ) {
                let value: Ptr<i32> = (*__begin0.borrow()).clone();
                elem!(this.with(|__s| __s.data_.clone()), i.postfix_inc()).write((value.read()));
            }
        }
    }
    pub fn constructor_9(this: Ptr<Self>, selection: LvalueRef<Const<std_gslice_array_int_>>) {
        let selection = selection.const_cast();
        field!(this, size_).write(0_usize);
        field!(this, data_).write(Ptr::<i32>::null());
        ({
            std_valarray_int_::select_68_class_std_gslice_array_int_(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((selection).clone()),
            )
        });
    }
    pub fn constructor_11(this: Ptr<Self>, selection: LvalueRef<Const<std_indirect_array_int_>>) {
        let selection = selection.const_cast();
        field!(this, size_).write(0_usize);
        field!(this, data_).write(Ptr::<i32>::null());
        ({
            std_valarray_int_::select_68_class_std_indirect_array_int_(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((selection).clone()),
            )
        });
    }
    pub fn operator_index_21(this: LvalueRef<Self>, mut i: usize) -> LvalueRef<i32> {
        let this = this.as_pointer();
        return LvalueRef::bind(this.with(|__s| __s.data_.clone()).offset((i) as isize));
    }
    pub fn operator_index_22(this: LvalueRef<Const<Self>>, mut i: usize) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.data_.clone()).offset((i) as isize));
    }
    pub fn operator_index_25(
        this: LvalueRef<Self>,
        __return: Ptr<std_gslice_array_int_>,
        indices: LvalueRef<Const<std_gslice>>,
    ) {
        let this = this.as_pointer();
        let indices = indices.const_cast();
        {
            temporary!(__tmp_3: Value<std_cpp2rust_indices > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_gslice_array_int_::constructor_1(
                __return.clone(),
                this.with(|__s| __s.data_.clone()),
                LvalueRef::bind(temporary!(
                    __tmp_3,
                    ({
                        std_valarray_int_::get_indices_69(
                            __tmp_3.as_pointer(),
                            LvalueRef::bind((indices).clone()),
                        )
                    })
                )),
            )
        };
        return;
    }
    pub fn operator_index_27(
        this: LvalueRef<Self>,
        __return: Ptr<std_mask_array_int_>,
        mask: LvalueRef<Const<std_valarray_bool_>>,
    ) {
        let this = this.as_pointer();
        let mask = mask.const_cast();
        {
            temporary!(__tmp_4: Value<std_cpp2rust_indices > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_mask_array_int_::constructor_1(
                __return.clone(),
                this.with(|__s| __s.data_.clone()),
                LvalueRef::bind(temporary!(
                    __tmp_4,
                    ({
                        std_valarray_int_::get_indices_70(
                            __tmp_4.as_pointer(),
                            LvalueRef::bind((mask).clone()),
                        )
                    })
                )),
            )
        };
        return;
    }
    pub fn operator_index_29(
        this: LvalueRef<Self>,
        __return: Ptr<std_indirect_array_int_>,
        indices: LvalueRef<Const<std_valarray_unsigned_long_>>,
    ) {
        let this = this.as_pointer();
        let indices = indices.const_cast();
        {
            temporary!(__tmp_5: Value<std_cpp2rust_indices > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_indirect_array_int_::constructor_1(
                __return.clone(),
                this.with(|__s| __s.data_.clone()),
                LvalueRef::bind(temporary!(
                    __tmp_5,
                    ({
                        std_valarray_int_::get_indices_71(
                            __tmp_5.as_pointer(),
                            LvalueRef::bind((indices).clone()),
                        )
                    })
                )),
            )
        };
        return;
    }
    pub fn operator_index_30(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<std_valarray_int_>,
        indices: LvalueRef<Const<std_valarray_unsigned_long_>>,
    ) {
        let this = this.const_cast();
        let indices = indices.const_cast();
        {
            temporary!(__tmp_7: Value<std_cpp2rust_indices > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_6: Value<std_indirect_array_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_valarray_int_::constructor_11(
                __return.clone(),
                LvalueRef::bind(temporary!(
                    __tmp_6,
                    std_indirect_array_int_::constructor_1(
                        __tmp_6.as_pointer(),
                        this.with(|__s| __s.data_.clone()),
                        LvalueRef::bind(temporary!(
                            __tmp_7,
                            ({
                                std_valarray_int_::get_indices_71(
                                    __tmp_7.as_pointer(),
                                    LvalueRef::bind((indices).clone()),
                                )
                            })
                        ))
                    )
                )),
            )
        };
        return;
    }
    pub fn operator_neg(this: LvalueRef<Const<Self>>, __return: Ptr<std_valarray_int_>) {
        let this = this.const_cast();
        object!(
            result,
            std_valarray_int_::constructor_2(this.with(|__s| __s.size_))
        );
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < this.with(|__s| __s.size_)) {
                'for_body: {
                    elem!({ (*result.borrow()).data_.clone() }, i)
                        .write(-(elem!(this.with(|__s| __s.data_.clone()), i).read()));
                }
                i.prefix_inc();
            }
        }
        std_valarray_int_::constructor_6(__return.clone(), RvalueRef::bind(result.as_pointer()));
        return;
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return this.with(|__s| __s.size_);
    }
    pub fn sum(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        let mut result: i32 = (elem!(this.with(|__s| __s.data_.clone()), 0).read());
        {
            let mut i: usize = 1_usize;
            'loop_: while (i < this.with(|__s| __s.size_)) {
                'for_body: {
                    result += (elem!(this.with(|__s| __s.data_.clone()), i).read());
                }
                i.prefix_inc();
            }
        }
        return result;
    }
    pub fn min(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return (({
            min_element_1(
                this.with(|__s| __s.data_.clone()),
                this.with(|__s| __s.data_.clone())
                    .offset((this.with(|__s| __s.size_)) as isize),
            )
        })
        .read());
    }
    pub fn max(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        {
            temporary!(__tmp_8: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_9: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            return ({
                let __v: Value<Ptr<i32>> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                {
                    let __it = (temporary!(
                        __tmp_8 = Rc::new(RefCell::new(this.with(|__s| __s.data_.clone())))
                    ))
                    .bind_parameter_object();
                    let __last = (temporary!(
                        __tmp_9 = Rc::new(RefCell::new(
                            this.with(|__s| __s.data_.clone())
                                .offset((this.with(|__s| __s.size_)) as isize)
                        ))
                    ))
                    .bind_parameter_object();
                    object!(__best, Ptr<i32>, |__this| Constructor::construct(
                        __this,
                        (__it.as_pointer().bind_lvalue_const(),)
                    ));
                    if NotEqualComparable::is_not_equal(
                        __it.as_pointer().bind_lvalue_const(),
                        __last.as_pointer().bind_lvalue_const(),
                    ) {
                        PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                        while NotEqualComparable::is_not_equal(
                            __it.as_pointer().bind_lvalue_const(),
                            __last.as_pointer().bind_lvalue_const(),
                        ) {
                            if LessThanComparable::is_less(
                                Indirection::indirection(__best.as_pointer().bind_lvalue_const()),
                                Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                            ) {
                                CopyAssignable::copy_assign(
                                    __best.as_pointer().bind_lvalue(),
                                    __it.as_pointer().bind_lvalue_const(),
                                );
                            }
                            PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                        }
                    }
                    Constructor::construct(
                        (__v.as_pointer()),
                        (__best.as_pointer().bind_rvalue(),),
                    );
                };
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
            .read());
        };
    }
    pub fn shift(this: LvalueRef<Const<Self>>, __return: Ptr<std_valarray_int_>, mut n: i32) {
        let this = this.const_cast();
        object!(
            result,
            std_valarray_int_::constructor_2(this.with(|__s| __s.size_))
        );
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < this.with(|__s| __s.size_)) {
                'for_body: {
                    let mut from: usize = (i).wrapping_add(((n as isize) as usize));
                    if (from < this.with(|__s| __s.size_)) {
                        elem!({ (*result.borrow()).data_.clone() }, i)
                            .write((elem!(this.with(|__s| __s.data_.clone()), from).read()));
                    }
                }
                i.prefix_inc();
            }
        }
        std_valarray_int_::constructor_6(__return.clone(), RvalueRef::bind(result.as_pointer()));
        return;
    }
    pub fn cshift(this: LvalueRef<Const<Self>>, __return: Ptr<std_valarray_int_>, mut n: i32) {
        let this = this.const_cast();
        object!(
            result,
            std_valarray_int_::constructor_2(this.with(|__s| __s.size_))
        );
        if (this.with(|__s| __s.size_) == 0_usize) {
            std_valarray_int_::constructor_6(
                __return.clone(),
                RvalueRef::bind(result.as_pointer()),
            );
            return;
        }
        let mut size: isize = (this.with(|__s| __s.size_) as isize);
        let mut first: isize = ((n as isize) % size);
        if (first < 0_isize) {
            first += size;
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < this.with(|__s| __s.size_)) {
                'for_body: {
                    elem!({ (*result.borrow()).data_.clone() }, i).write(
                        (elem!(
                            this.with(|__s| __s.data_.clone()),
                            ((i).wrapping_add((first as usize)))
                                .wrapping_rem(this.with(|__s| __s.size_))
                        )
                        .read()),
                    );
                }
                i.prefix_inc();
            }
        }
        std_valarray_int_::constructor_6(__return.clone(), RvalueRef::bind(result.as_pointer()));
        return;
    }
    pub fn cpp2rust_data_66(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.clone());
    }
    fn get_indices_69(__return: Ptr<std_cpp2rust_indices>, indices: LvalueRef<Const<std_gslice>>) {
        let indices = indices.const_cast();
        ({
            std_gslice::cpp2rust_get_indices(LvalueRef::bind((indices).clone()), __return.clone())
        });
        return;
    }
    fn get_indices_70(
        __return: Ptr<std_cpp2rust_indices>,
        mask: LvalueRef<Const<std_valarray_bool_>>,
    ) {
        let mask = mask.const_cast();
        let mut size: usize = 0_usize;
        {
            let mut i: usize = 0_usize;
            'loop_: while ({ i } < {
                ({ std_valarray_bool_::size(LvalueRef::bind((mask).clone())) })
            }) {
                'for_body: {
                    size = {
                        (size).wrapping_add(
                            ((({
                                std_valarray_bool_::operator_index_22(
                                    LvalueRef::bind((mask).clone()),
                                    i,
                                )
                            })
                            .const_cast()
                            .read()) as usize),
                        )
                    };
                }
                i.prefix_inc();
            }
        }
        object!(result, std_cpp2rust_indices::constructor_1(size));
        let mut selected: usize = 0_usize;
        {
            let mut i: usize = 0_usize;
            'loop_: while ({ i } < {
                ({ std_valarray_bool_::size(LvalueRef::bind((mask).clone())) })
            }) {
                'for_body: {
                    if (({
                        std_valarray_bool_::operator_index_22(LvalueRef::bind((mask).clone()), i)
                    })
                    .const_cast()
                    .read())
                    {
                        ({
                            std_cpp2rust_indices::set(
                                LvalueRef::bind(result.as_pointer()),
                                selected.postfix_inc(),
                                i,
                            )
                        });
                    }
                }
                i.prefix_inc();
            }
        }
        std_cpp2rust_indices::constructor_2(__return.clone(), LvalueRef::bind(result.as_pointer()));
        return;
    }
    fn get_indices_71(
        __return: Ptr<std_cpp2rust_indices>,
        indices: LvalueRef<Const<std_valarray_unsigned_long_>>,
    ) {
        let indices = indices.const_cast();
        object!(
            result,
            std_cpp2rust_indices::constructor_1(
                ({ std_valarray_unsigned_long_::size(LvalueRef::bind((indices).clone()),) })
            )
        );
        {
            let mut i: usize = 0_usize;
            'loop_: while ({ i } < {
                ({ std_valarray_unsigned_long_::size(LvalueRef::bind((indices).clone())) })
            }) {
                'for_body: {
                    ({
                        std_cpp2rust_indices::set(
                            LvalueRef::bind(result.as_pointer()),
                            i,
                            ((({
                                std_valarray_unsigned_long_::operator_index_22(
                                    LvalueRef::bind((indices).clone()),
                                    i,
                                )
                            })
                            .const_cast()
                            .read()) as usize),
                        )
                    });
                }
                i.prefix_inc();
            }
        }
        std_cpp2rust_indices::constructor_2(__return.clone(), LvalueRef::bind(result.as_pointer()));
        return;
    }
    fn select_68_class_std_indirect_array_int_(
        this: LvalueRef<Self>,
        selection: LvalueRef<Const<std_indirect_array_int_>>,
    ) {
        let this = this.as_pointer();
        let selection = selection.const_cast();
        let __rhs = ({
            std_cpp2rust_selection_int__std_cpp2rust_indices_::cpp2rust_size(LvalueRef::bind(
                field_ptr!(selection, __base),
            ))
        });
        field!(this, size_).write(__rhs);
        field!(this, data_).write(Ptr::alloc_array(
            (0..this.with(|__s| __s.size_))
                .map(|_| 0_i32)
                .collect::<Box<[i32]>>(),
        ));
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < this.with(|__s| __s.size_)) {
                'for_body: {
                    let __rhs = (({
                        std_cpp2rust_selection_int__std_cpp2rust_indices_::cpp2rust_at(
                            LvalueRef::bind(field_ptr!(selection, __base)),
                            i,
                        )
                    })
                    .as_pointer()
                    .read());
                    elem!(this.with(|__s| __s.data_.clone()), i).write(__rhs);
                }
                i.prefix_inc();
            }
        }
    }
    fn select_68_class_std_gslice_array_int_(
        this: LvalueRef<Self>,
        selection: LvalueRef<Const<std_gslice_array_int_>>,
    ) {
        let this = this.as_pointer();
        let selection = selection.const_cast();
        let __rhs = ({
            std_cpp2rust_selection_int__std_cpp2rust_indices_::cpp2rust_size(LvalueRef::bind(
                field_ptr!(selection, __base),
            ))
        });
        field!(this, size_).write(__rhs);
        field!(this, data_).write(Ptr::alloc_array(
            (0..this.with(|__s| __s.size_))
                .map(|_| 0_i32)
                .collect::<Box<[i32]>>(),
        ));
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < this.with(|__s| __s.size_)) {
                'for_body: {
                    let __rhs = (({
                        std_cpp2rust_selection_int__std_cpp2rust_indices_::cpp2rust_at(
                            LvalueRef::bind(field_ptr!(selection, __base)),
                            i,
                        )
                    })
                    .as_pointer()
                    .read());
                    elem!(this.with(|__s| __s.data_.clone()), i).write(__rhs);
                }
                i.prefix_inc();
            }
        }
    }
}
impl Destructible for std_valarray_int_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        this.with(|__s| __s.data_.clone()).delete();
    }
}
pub fn begin_2(x: LvalueRef<std_valarray_double_>) -> Ptr<f64> {
    let x = x.as_pointer();
    return ({ std_valarray_double_::cpp2rust_data_65(LvalueRef::bind((x).clone())) });
}
pub fn begin_3(x: LvalueRef<Const<std_valarray_double_>>) -> Ptr<f64> {
    let x = x.const_cast();
    return ({ std_valarray_double_::cpp2rust_data_66(LvalueRef::bind((x).clone())) });
}
pub fn begin_4(x: LvalueRef<Const<std_valarray_int_>>) -> Ptr<i32> {
    let x = x.const_cast();
    return ({ std_valarray_int_::cpp2rust_data_66(LvalueRef::bind((x).clone())) });
}
pub fn begin_5(x: LvalueRef<Const<std_valarray_bool_>>) -> Ptr<bool> {
    let x = x.const_cast();
    return ({ std_valarray_bool_::cpp2rust_data_66(LvalueRef::bind((x).clone())) });
}
pub fn end_6(x: LvalueRef<std_valarray_double_>) -> Ptr<f64> {
    let x = x.as_pointer();
    return ({ std_valarray_double_::cpp2rust_data_65(LvalueRef::bind((x).clone())) })
        .offset(({ std_valarray_double_::size(LvalueRef::bind((x).clone())) }) as isize);
}
pub fn end_7(x: LvalueRef<Const<std_valarray_double_>>) -> Ptr<f64> {
    let x = x.const_cast();
    return ({ std_valarray_double_::cpp2rust_data_66(LvalueRef::bind((x).clone())) })
        .offset(({ std_valarray_double_::size(LvalueRef::bind((x).clone())) }) as isize);
}
pub fn end_8(x: LvalueRef<Const<std_valarray_int_>>) -> Ptr<i32> {
    let x = x.const_cast();
    return ({ std_valarray_int_::cpp2rust_data_66(LvalueRef::bind((x).clone())) })
        .offset(({ std_valarray_int_::size(LvalueRef::bind((x).clone())) }) as isize);
}
pub fn end_9(x: LvalueRef<Const<std_valarray_bool_>>) -> Ptr<bool> {
    let x = x.const_cast();
    return ({ std_valarray_bool_::cpp2rust_data_66(LvalueRef::bind((x).clone())) })
        .offset(({ std_valarray_bool_::size(LvalueRef::bind((x).clone())) }) as isize);
}
pub fn operator_eq_10(a: LvalueRef<Const<std_slice>>, b: LvalueRef<Const<std_slice>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.start_) } == { b.with(|__s| __s.start_) })
        && ({ a.with(|__s| __s.size_) } == { b.with(|__s| __s.size_) })
        && ({ a.with(|__s| __s.stride_) } == { b.with(|__s| __s.stride_) });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_slice {
    #[offset(0)]
    start_: usize,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    stride_: usize,
}
impl std_slice {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut start: usize, mut size: usize, mut stride: usize) {
        field!(this, start_).write(start);
        field!(this, size_).write(size);
        field!(this, stride_).write(stride);
    }
    pub fn start(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return this.with(|__s| __s.start_);
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return this.with(|__s| __s.size_);
    }
    pub fn stride(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return this.with(|__s| __s.stride_);
    }
    pub fn cpp2rust_index(this: LvalueRef<Const<Self>>, mut i: usize) -> usize {
        let this = this.const_cast();
        return (this.with(|__s| __s.start_))
            .wrapping_add((i).wrapping_mul(this.with(|__s| __s.stride_)));
    }
}
impl Default for std_slice {
    fn default() -> Self {
        {
            std_slice {
                start_: 0_usize,
                size_: 0_usize,
                stride_: 0_usize,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_cpp2rust_indices {
    #[offset(0)]
    size_: usize,
    #[offset(8)]
    #[byte_size(8)]
    indices_: Ptr<usize>,
}
impl std_cpp2rust_indices {
    pub fn constructor_1(this: Ptr<Self>, mut size: usize) {
        field!(this, size_).write(size);
        field!(this, indices_).write(Ptr::alloc_array(
            (0..size).map(|_| 0_usize).collect::<Box<[usize]>>(),
        ));
    }
    pub fn constructor_2(this: Ptr<Self>, other: LvalueRef<Const<std_cpp2rust_indices>>) {
        let other = other.const_cast();
        field!(this, size_).write(other.with(|__s| __s.size_));
        field!(this, indices_).write(Ptr::alloc_array(
            (0..other.with(|__s| __s.size_))
                .map(|_| 0_usize)
                .collect::<Box<[usize]>>(),
        ));
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < this.with(|__s| __s.size_)) {
                'for_body: {
                    elem!(this.with(|__s| __s.indices_.clone()), i)
                        .write((elem!(other.with(|__s| __s.indices_.clone()), i).read()));
                }
                i.prefix_inc();
            }
        }
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return this.with(|__s| __s.size_);
    }
    pub fn cpp2rust_index(this: LvalueRef<Const<Self>>, mut i: usize) -> usize {
        let this = this.const_cast();
        return (elem!(this.with(|__s| __s.indices_.clone()), i).read());
    }
    pub fn set(this: LvalueRef<Self>, mut i: usize, mut index: usize) {
        let this = this.as_pointer();
        elem!(this.with(|__s| __s.indices_.clone()), i).write(index);
    }
}
impl Destructible for std_cpp2rust_indices {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        this.with(|__s| __s.indices_.clone()).delete();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct std_cpp2rust_selection_bool__std_slice_ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<bool>,
    #[offset(8)]
    #[byte_size(24)]
    indices_: std_slice,
}
impl std_cpp2rust_selection_bool__std_slice_ {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(24)]
pub struct std_cpp2rust_selection_bool__std_cpp2rust_indices_ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<bool>,
    #[offset(8)]
    #[byte_size(16)]
    indices_: std_cpp2rust_indices,
}
impl std_cpp2rust_selection_bool__std_cpp2rust_indices_ {
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_cpp2rust_selection_bool__std_cpp2rust_indices_>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, data_).write(_a0.with(|__s| __s.data_.clone()));
        std_cpp2rust_indices::constructor_2(
            field_ptr!(this, indices_),
            LvalueRef::bind(field_ptr!(_a0, indices_)),
        );
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std_cpp2rust_selection_bool__std_cpp2rust_indices_>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, data_).write({ (*_a0.upgrade().deref()).data_.clone() });
        std_cpp2rust_indices::constructor_2(
            field_ptr!(this, indices_),
            LvalueRef::bind(field_ptr!(_a0, indices_)),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct std_cpp2rust_selection_unsigned_long__std_slice_ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<u64>,
    #[offset(8)]
    #[byte_size(24)]
    indices_: std_slice,
}
impl std_cpp2rust_selection_unsigned_long__std_slice_ {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(24)]
pub struct std_cpp2rust_selection_unsigned_long__std_cpp2rust_indices_ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<u64>,
    #[offset(8)]
    #[byte_size(16)]
    indices_: std_cpp2rust_indices,
}
impl std_cpp2rust_selection_unsigned_long__std_cpp2rust_indices_ {
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_cpp2rust_selection_unsigned_long__std_cpp2rust_indices_>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, data_).write(_a0.with(|__s| __s.data_.clone()));
        std_cpp2rust_indices::constructor_2(
            field_ptr!(this, indices_),
            LvalueRef::bind(field_ptr!(_a0, indices_)),
        );
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std_cpp2rust_selection_unsigned_long__std_cpp2rust_indices_>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, data_).write({ (*_a0.upgrade().deref()).data_.clone() });
        std_cpp2rust_indices::constructor_2(
            field_ptr!(this, indices_),
            LvalueRef::bind(field_ptr!(_a0, indices_)),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct std_cpp2rust_selection_double__std_slice_ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<f64>,
    #[offset(8)]
    #[byte_size(24)]
    indices_: std_slice,
}
impl std_cpp2rust_selection_double__std_slice_ {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut data: Ptr<f64>,
        indices: LvalueRef<Const<std_slice>>,
    ) {
        let indices = indices.const_cast();
        field!(this, data_).write((data).clone());
        field!(this, indices_).write(indices.read());
    }
    pub fn cpp2rust_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return ({ std_slice::size(LvalueRef::bind(field_ptr!(this, indices_))) });
    }
    pub fn cpp2rust_at(this: LvalueRef<Const<Self>>, mut i: usize) -> LvalueRef<f64> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.data_.clone()).offset(
            ({ std_slice::cpp2rust_index(LvalueRef::bind(field_ptr!(this, indices_)), i) })
                as isize,
        ));
    }
    pub fn operator_mul_assign(
        this: LvalueRef<Const<Self>>,
        values: LvalueRef<Const<std_valarray_double_>>,
    ) {
        let this = this.const_cast();
        let values = values.const_cast();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < ({ std_slice::size(LvalueRef::bind(field_ptr!(this, indices_))) })) {
                'for_body: {
                    let __rhs = (({
                        std_valarray_double_::operator_index_22(
                            LvalueRef::bind((values).clone()),
                            i,
                        )
                    })
                    .const_cast()
                    .read());
                    {
                        ({
                            std_cpp2rust_selection_double__std_slice_::cpp2rust_at(
                                LvalueRef::bind(this.clone()),
                                i,
                            )
                        })
                        .as_pointer()
                        .with_mut(|__v| *__v = *__v * __rhs)
                    };
                }
                i.prefix_inc();
            }
        }
    }
    fn assign_14(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_cpp2rust_selection_double__std_slice_>>,
    ) {
        let this = this.const_cast();
        let other = other.const_cast();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < ({ std_slice::size(LvalueRef::bind(field_ptr!(this, indices_))) })) {
                'for_body: {
                    let __rhs = (({
                        std_cpp2rust_selection_double__std_slice_::cpp2rust_at(
                            LvalueRef::bind((other).clone()),
                            i,
                        )
                    })
                    .as_pointer()
                    .read());
                    ({
                        std_cpp2rust_selection_double__std_slice_::cpp2rust_at(
                            LvalueRef::bind(this.clone()),
                            i,
                        )
                    })
                    .as_pointer()
                    .write(__rhs);
                }
                i.prefix_inc();
            }
        }
    }
    fn fill(this: LvalueRef<Const<Self>>, value: LvalueRef<Const<f64>>) {
        let this = this.const_cast();
        let value = value.const_cast();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < ({ std_slice::size(LvalueRef::bind(field_ptr!(this, indices_))) })) {
                'for_body: {
                    ({
                        std_cpp2rust_selection_double__std_slice_::cpp2rust_at(
                            LvalueRef::bind(this.clone()),
                            i,
                        )
                    })
                    .as_pointer()
                    .write((value.read()));
                }
                i.prefix_inc();
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(24)]
pub struct std_cpp2rust_selection_double__std_cpp2rust_indices_ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<f64>,
    #[offset(8)]
    #[byte_size(16)]
    indices_: std_cpp2rust_indices,
}
impl std_cpp2rust_selection_double__std_cpp2rust_indices_ {
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_cpp2rust_selection_double__std_cpp2rust_indices_>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, data_).write(_a0.with(|__s| __s.data_.clone()));
        std_cpp2rust_indices::constructor_2(
            field_ptr!(this, indices_),
            LvalueRef::bind(field_ptr!(_a0, indices_)),
        );
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std_cpp2rust_selection_double__std_cpp2rust_indices_>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, data_).write({ (*_a0.upgrade().deref()).data_.clone() });
        std_cpp2rust_indices::constructor_2(
            field_ptr!(this, indices_),
            LvalueRef::bind(field_ptr!(_a0, indices_)),
        );
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(24)]
pub struct std_cpp2rust_selection_int__std_cpp2rust_indices_ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i32>,
    #[offset(8)]
    #[byte_size(16)]
    indices_: std_cpp2rust_indices,
}
impl std_cpp2rust_selection_int__std_cpp2rust_indices_ {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut data: Ptr<i32>,
        indices: LvalueRef<Const<std_cpp2rust_indices>>,
    ) {
        let indices = indices.const_cast();
        field!(this, data_).write((data).clone());
        std_cpp2rust_indices::constructor_2(
            field_ptr!(this, indices_),
            LvalueRef::bind((indices).clone()),
        );
    }
    pub fn cpp2rust_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return ({ std_cpp2rust_indices::size(LvalueRef::bind(field_ptr!(this, indices_))) });
    }
    pub fn cpp2rust_at(this: LvalueRef<Const<Self>>, mut i: usize) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.data_.clone()).offset(
            ({
                std_cpp2rust_indices::cpp2rust_index(LvalueRef::bind(field_ptr!(this, indices_)), i)
            }) as isize,
        ));
    }
    pub fn operator_add_assign(
        this: LvalueRef<Const<Self>>,
        values: LvalueRef<Const<std_valarray_int_>>,
    ) {
        let this = this.const_cast();
        let values = values.const_cast();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i
                < ({ std_cpp2rust_indices::size(LvalueRef::bind(field_ptr!(this, indices_))) }))
            {
                'for_body: {
                    let __rhs = (({
                        std_valarray_int_::operator_index_22(LvalueRef::bind((values).clone()), i)
                    })
                    .const_cast()
                    .read());
                    {
                        ({
                            std_cpp2rust_selection_int__std_cpp2rust_indices_::cpp2rust_at(
                                LvalueRef::bind(this.clone()),
                                i,
                            )
                        })
                        .as_pointer()
                        .with_mut(|__v| *__v = *__v + __rhs)
                    };
                }
                i.prefix_inc();
            }
        }
    }
    fn fill(this: LvalueRef<Const<Self>>, value: LvalueRef<Const<i32>>) {
        let this = this.const_cast();
        let value = value.const_cast();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i
                < ({ std_cpp2rust_indices::size(LvalueRef::bind(field_ptr!(this, indices_))) }))
            {
                'for_body: {
                    ({
                        std_cpp2rust_selection_int__std_cpp2rust_indices_::cpp2rust_at(
                            LvalueRef::bind(this.clone()),
                            i,
                        )
                    })
                    .as_pointer()
                    .write((value.read()));
                }
                i.prefix_inc();
            }
        }
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_cpp2rust_selection_int__std_cpp2rust_indices_>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, data_).write(_a0.with(|__s| __s.data_.clone()));
        std_cpp2rust_indices::constructor_2(
            field_ptr!(this, indices_),
            LvalueRef::bind(field_ptr!(_a0, indices_)),
        );
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std_cpp2rust_selection_int__std_cpp2rust_indices_>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, data_).write({ (*_a0.upgrade().deref()).data_.clone() });
        std_cpp2rust_indices::constructor_2(
            field_ptr!(this, indices_),
            LvalueRef::bind(field_ptr!(_a0, indices_)),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct std_cpp2rust_selection_int__std_slice_ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i32>,
    #[offset(8)]
    #[byte_size(24)]
    indices_: std_slice,
}
impl std_cpp2rust_selection_int__std_slice_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(32)]
pub struct std_slice_array_bool_ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std_cpp2rust_selection_bool__std_slice_,
}
impl Upcast<std_cpp2rust_selection_bool__std_slice_> for std_slice_array_bool_ {
    fn upcast(__p: Ptr<std_slice_array_bool_>) -> Ptr<std_cpp2rust_selection_bool__std_slice_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_slice_array_bool_> for std_cpp2rust_selection_bool__std_slice_ {
    fn downcast(__p: Ptr<std_cpp2rust_selection_bool__std_slice_>) -> Ptr<std_slice_array_bool_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_slice_array_bool_>(offset_of_field!(
                std_slice_array_bool_,
                __base
            ))
        })
    }
}
impl std_slice_array_bool_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(32)]
pub struct std_slice_array_unsigned_long_ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std_cpp2rust_selection_unsigned_long__std_slice_,
}
impl Upcast<std_cpp2rust_selection_unsigned_long__std_slice_> for std_slice_array_unsigned_long_ {
    fn upcast(
        __p: Ptr<std_slice_array_unsigned_long_>,
    ) -> Ptr<std_cpp2rust_selection_unsigned_long__std_slice_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_slice_array_unsigned_long_> for std_cpp2rust_selection_unsigned_long__std_slice_ {
    fn downcast(
        __p: Ptr<std_cpp2rust_selection_unsigned_long__std_slice_>,
    ) -> Ptr<std_slice_array_unsigned_long_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_slice_array_unsigned_long_>(offset_of_field!(
                std_slice_array_unsigned_long_,
                __base
            ))
        })
    }
}
impl std_slice_array_unsigned_long_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(32)]
pub struct std_slice_array_double_ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std_cpp2rust_selection_double__std_slice_,
}
impl Upcast<std_cpp2rust_selection_double__std_slice_> for std_slice_array_double_ {
    fn upcast(__p: Ptr<std_slice_array_double_>) -> Ptr<std_cpp2rust_selection_double__std_slice_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_slice_array_double_> for std_cpp2rust_selection_double__std_slice_ {
    fn downcast(
        __p: Ptr<std_cpp2rust_selection_double__std_slice_>,
    ) -> Ptr<std_slice_array_double_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_slice_array_double_>(offset_of_field!(
                std_slice_array_double_,
                __base
            ))
        })
    }
}
impl std_slice_array_double_ {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut data: Ptr<f64>,
        indices: LvalueRef<Const<std_slice>>,
    ) {
        let indices = indices.const_cast();
        std_cpp2rust_selection_double__std_slice_::constructor_1(
            field_ptr!(this, __base),
            (data).clone(),
            LvalueRef::bind((indices).clone()),
        );
    }
    pub fn operator_assign_4(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_slice_array_double_>>,
    ) -> LvalueRef<std_slice_array_double_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        ({
            std_cpp2rust_selection_double__std_slice_::assign_14(
                LvalueRef::bind(field_ptr!(this, __base)),
                LvalueRef::bind(field_ptr!(other, __base)),
            )
        });
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_assign_6(this: LvalueRef<Const<Self>>, value: LvalueRef<Const<f64>>) {
        let this = this.const_cast();
        let value = value.const_cast();
        ({
            std_cpp2rust_selection_double__std_slice_::fill(
                LvalueRef::bind(field_ptr!(this, __base)),
                LvalueRef::bind((value).clone()),
            )
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(32)]
pub struct std_slice_array_int_ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std_cpp2rust_selection_int__std_slice_,
}
impl Upcast<std_cpp2rust_selection_int__std_slice_> for std_slice_array_int_ {
    fn upcast(__p: Ptr<std_slice_array_int_>) -> Ptr<std_cpp2rust_selection_int__std_slice_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_slice_array_int_> for std_cpp2rust_selection_int__std_slice_ {
    fn downcast(__p: Ptr<std_cpp2rust_selection_int__std_slice_>) -> Ptr<std_slice_array_int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_slice_array_int_>(offset_of_field!(std_slice_array_int_, __base))
        })
    }
}
impl std_slice_array_int_ {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(24)]
pub struct std_gslice_array_bool_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std_cpp2rust_selection_bool__std_cpp2rust_indices_,
}
impl Upcast<std_cpp2rust_selection_bool__std_cpp2rust_indices_> for std_gslice_array_bool_ {
    fn upcast(
        __p: Ptr<std_gslice_array_bool_>,
    ) -> Ptr<std_cpp2rust_selection_bool__std_cpp2rust_indices_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_gslice_array_bool_> for std_cpp2rust_selection_bool__std_cpp2rust_indices_ {
    fn downcast(
        __p: Ptr<std_cpp2rust_selection_bool__std_cpp2rust_indices_>,
    ) -> Ptr<std_gslice_array_bool_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_gslice_array_bool_>(offset_of_field!(
                std_gslice_array_bool_,
                __base
            ))
        })
    }
}
impl std_gslice_array_bool_ {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_gslice_array_bool_>>) {
        let _a0 = _a0.const_cast();
        std_cpp2rust_selection_bool__std_cpp2rust_indices_::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(24)]
pub struct std_gslice_array_unsigned_long_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std_cpp2rust_selection_unsigned_long__std_cpp2rust_indices_,
}
impl Upcast<std_cpp2rust_selection_unsigned_long__std_cpp2rust_indices_>
    for std_gslice_array_unsigned_long_
{
    fn upcast(
        __p: Ptr<std_gslice_array_unsigned_long_>,
    ) -> Ptr<std_cpp2rust_selection_unsigned_long__std_cpp2rust_indices_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_gslice_array_unsigned_long_>
    for std_cpp2rust_selection_unsigned_long__std_cpp2rust_indices_
{
    fn downcast(
        __p: Ptr<std_cpp2rust_selection_unsigned_long__std_cpp2rust_indices_>,
    ) -> Ptr<std_gslice_array_unsigned_long_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_gslice_array_unsigned_long_>(offset_of_field!(
                std_gslice_array_unsigned_long_,
                __base
            ))
        })
    }
}
impl std_gslice_array_unsigned_long_ {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_gslice_array_unsigned_long_>>) {
        let _a0 = _a0.const_cast();
        std_cpp2rust_selection_unsigned_long__std_cpp2rust_indices_::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(24)]
pub struct std_gslice_array_double_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std_cpp2rust_selection_double__std_cpp2rust_indices_,
}
impl Upcast<std_cpp2rust_selection_double__std_cpp2rust_indices_> for std_gslice_array_double_ {
    fn upcast(
        __p: Ptr<std_gslice_array_double_>,
    ) -> Ptr<std_cpp2rust_selection_double__std_cpp2rust_indices_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_gslice_array_double_> for std_cpp2rust_selection_double__std_cpp2rust_indices_ {
    fn downcast(
        __p: Ptr<std_cpp2rust_selection_double__std_cpp2rust_indices_>,
    ) -> Ptr<std_gslice_array_double_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_gslice_array_double_>(offset_of_field!(
                std_gslice_array_double_,
                __base
            ))
        })
    }
}
impl std_gslice_array_double_ {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_gslice_array_double_>>) {
        let _a0 = _a0.const_cast();
        std_cpp2rust_selection_double__std_cpp2rust_indices_::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(24)]
pub struct std_gslice_array_int_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std_cpp2rust_selection_int__std_cpp2rust_indices_,
}
impl Upcast<std_cpp2rust_selection_int__std_cpp2rust_indices_> for std_gslice_array_int_ {
    fn upcast(
        __p: Ptr<std_gslice_array_int_>,
    ) -> Ptr<std_cpp2rust_selection_int__std_cpp2rust_indices_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_gslice_array_int_> for std_cpp2rust_selection_int__std_cpp2rust_indices_ {
    fn downcast(
        __p: Ptr<std_cpp2rust_selection_int__std_cpp2rust_indices_>,
    ) -> Ptr<std_gslice_array_int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_gslice_array_int_>(offset_of_field!(
                std_gslice_array_int_,
                __base
            ))
        })
    }
}
impl std_gslice_array_int_ {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut data: Ptr<i32>,
        indices: LvalueRef<Const<std_cpp2rust_indices>>,
    ) {
        let indices = indices.const_cast();
        std_cpp2rust_selection_int__std_cpp2rust_indices_::constructor_1(
            field_ptr!(this, __base),
            (data).clone(),
            LvalueRef::bind((indices).clone()),
        );
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_gslice_array_int_>>) {
        let _a0 = _a0.const_cast();
        std_cpp2rust_selection_int__std_cpp2rust_indices_::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
    }
    pub fn operator_assign_6(this: LvalueRef<Const<Self>>, value: LvalueRef<Const<i32>>) {
        let this = this.const_cast();
        let value = value.const_cast();
        ({
            std_cpp2rust_selection_int__std_cpp2rust_indices_::fill(
                LvalueRef::bind(field_ptr!(this, __base)),
                LvalueRef::bind((value).clone()),
            )
        });
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(24)]
pub struct std_mask_array_bool_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std_cpp2rust_selection_bool__std_cpp2rust_indices_,
}
impl Upcast<std_cpp2rust_selection_bool__std_cpp2rust_indices_> for std_mask_array_bool_ {
    fn upcast(
        __p: Ptr<std_mask_array_bool_>,
    ) -> Ptr<std_cpp2rust_selection_bool__std_cpp2rust_indices_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_mask_array_bool_> for std_cpp2rust_selection_bool__std_cpp2rust_indices_ {
    fn downcast(
        __p: Ptr<std_cpp2rust_selection_bool__std_cpp2rust_indices_>,
    ) -> Ptr<std_mask_array_bool_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_mask_array_bool_>(offset_of_field!(std_mask_array_bool_, __base))
        })
    }
}
impl std_mask_array_bool_ {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_mask_array_bool_>>) {
        let _a0 = _a0.const_cast();
        std_cpp2rust_selection_bool__std_cpp2rust_indices_::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(24)]
pub struct std_mask_array_unsigned_long_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std_cpp2rust_selection_unsigned_long__std_cpp2rust_indices_,
}
impl Upcast<std_cpp2rust_selection_unsigned_long__std_cpp2rust_indices_>
    for std_mask_array_unsigned_long_
{
    fn upcast(
        __p: Ptr<std_mask_array_unsigned_long_>,
    ) -> Ptr<std_cpp2rust_selection_unsigned_long__std_cpp2rust_indices_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_mask_array_unsigned_long_>
    for std_cpp2rust_selection_unsigned_long__std_cpp2rust_indices_
{
    fn downcast(
        __p: Ptr<std_cpp2rust_selection_unsigned_long__std_cpp2rust_indices_>,
    ) -> Ptr<std_mask_array_unsigned_long_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_mask_array_unsigned_long_>(offset_of_field!(
                std_mask_array_unsigned_long_,
                __base
            ))
        })
    }
}
impl std_mask_array_unsigned_long_ {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_mask_array_unsigned_long_>>) {
        let _a0 = _a0.const_cast();
        std_cpp2rust_selection_unsigned_long__std_cpp2rust_indices_::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(24)]
pub struct std_mask_array_double_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std_cpp2rust_selection_double__std_cpp2rust_indices_,
}
impl Upcast<std_cpp2rust_selection_double__std_cpp2rust_indices_> for std_mask_array_double_ {
    fn upcast(
        __p: Ptr<std_mask_array_double_>,
    ) -> Ptr<std_cpp2rust_selection_double__std_cpp2rust_indices_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_mask_array_double_> for std_cpp2rust_selection_double__std_cpp2rust_indices_ {
    fn downcast(
        __p: Ptr<std_cpp2rust_selection_double__std_cpp2rust_indices_>,
    ) -> Ptr<std_mask_array_double_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_mask_array_double_>(offset_of_field!(
                std_mask_array_double_,
                __base
            ))
        })
    }
}
impl std_mask_array_double_ {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_mask_array_double_>>) {
        let _a0 = _a0.const_cast();
        std_cpp2rust_selection_double__std_cpp2rust_indices_::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(24)]
pub struct std_mask_array_int_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std_cpp2rust_selection_int__std_cpp2rust_indices_,
}
impl Upcast<std_cpp2rust_selection_int__std_cpp2rust_indices_> for std_mask_array_int_ {
    fn upcast(
        __p: Ptr<std_mask_array_int_>,
    ) -> Ptr<std_cpp2rust_selection_int__std_cpp2rust_indices_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_mask_array_int_> for std_cpp2rust_selection_int__std_cpp2rust_indices_ {
    fn downcast(
        __p: Ptr<std_cpp2rust_selection_int__std_cpp2rust_indices_>,
    ) -> Ptr<std_mask_array_int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_mask_array_int_>(offset_of_field!(std_mask_array_int_, __base))
        })
    }
}
impl std_mask_array_int_ {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut data: Ptr<i32>,
        indices: LvalueRef<Const<std_cpp2rust_indices>>,
    ) {
        let indices = indices.const_cast();
        std_cpp2rust_selection_int__std_cpp2rust_indices_::constructor_1(
            field_ptr!(this, __base),
            (data).clone(),
            LvalueRef::bind((indices).clone()),
        );
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_mask_array_int_>>) {
        let _a0 = _a0.const_cast();
        std_cpp2rust_selection_int__std_cpp2rust_indices_::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
    }
    pub fn operator_assign_6(this: LvalueRef<Const<Self>>, value: LvalueRef<Const<i32>>) {
        let this = this.const_cast();
        let value = value.const_cast();
        ({
            std_cpp2rust_selection_int__std_cpp2rust_indices_::fill(
                LvalueRef::bind(field_ptr!(this, __base)),
                LvalueRef::bind((value).clone()),
            )
        });
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(24)]
pub struct std_indirect_array_bool_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std_cpp2rust_selection_bool__std_cpp2rust_indices_,
}
impl Upcast<std_cpp2rust_selection_bool__std_cpp2rust_indices_> for std_indirect_array_bool_ {
    fn upcast(
        __p: Ptr<std_indirect_array_bool_>,
    ) -> Ptr<std_cpp2rust_selection_bool__std_cpp2rust_indices_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_indirect_array_bool_> for std_cpp2rust_selection_bool__std_cpp2rust_indices_ {
    fn downcast(
        __p: Ptr<std_cpp2rust_selection_bool__std_cpp2rust_indices_>,
    ) -> Ptr<std_indirect_array_bool_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_indirect_array_bool_>(offset_of_field!(
                std_indirect_array_bool_,
                __base
            ))
        })
    }
}
impl std_indirect_array_bool_ {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_indirect_array_bool_>>) {
        let _a0 = _a0.const_cast();
        std_cpp2rust_selection_bool__std_cpp2rust_indices_::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(24)]
pub struct std_indirect_array_unsigned_long_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std_cpp2rust_selection_unsigned_long__std_cpp2rust_indices_,
}
impl Upcast<std_cpp2rust_selection_unsigned_long__std_cpp2rust_indices_>
    for std_indirect_array_unsigned_long_
{
    fn upcast(
        __p: Ptr<std_indirect_array_unsigned_long_>,
    ) -> Ptr<std_cpp2rust_selection_unsigned_long__std_cpp2rust_indices_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_indirect_array_unsigned_long_>
    for std_cpp2rust_selection_unsigned_long__std_cpp2rust_indices_
{
    fn downcast(
        __p: Ptr<std_cpp2rust_selection_unsigned_long__std_cpp2rust_indices_>,
    ) -> Ptr<std_indirect_array_unsigned_long_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_indirect_array_unsigned_long_>(offset_of_field!(
                std_indirect_array_unsigned_long_,
                __base
            ))
        })
    }
}
impl std_indirect_array_unsigned_long_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_indirect_array_unsigned_long_>>,
    ) {
        let _a0 = _a0.const_cast();
        std_cpp2rust_selection_unsigned_long__std_cpp2rust_indices_::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(24)]
pub struct std_indirect_array_double_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std_cpp2rust_selection_double__std_cpp2rust_indices_,
}
impl Upcast<std_cpp2rust_selection_double__std_cpp2rust_indices_> for std_indirect_array_double_ {
    fn upcast(
        __p: Ptr<std_indirect_array_double_>,
    ) -> Ptr<std_cpp2rust_selection_double__std_cpp2rust_indices_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_indirect_array_double_> for std_cpp2rust_selection_double__std_cpp2rust_indices_ {
    fn downcast(
        __p: Ptr<std_cpp2rust_selection_double__std_cpp2rust_indices_>,
    ) -> Ptr<std_indirect_array_double_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_indirect_array_double_>(offset_of_field!(
                std_indirect_array_double_,
                __base
            ))
        })
    }
}
impl std_indirect_array_double_ {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_indirect_array_double_>>) {
        let _a0 = _a0.const_cast();
        std_cpp2rust_selection_double__std_cpp2rust_indices_::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(24)]
pub struct std_indirect_array_int_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std_cpp2rust_selection_int__std_cpp2rust_indices_,
}
impl Upcast<std_cpp2rust_selection_int__std_cpp2rust_indices_> for std_indirect_array_int_ {
    fn upcast(
        __p: Ptr<std_indirect_array_int_>,
    ) -> Ptr<std_cpp2rust_selection_int__std_cpp2rust_indices_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_indirect_array_int_> for std_cpp2rust_selection_int__std_cpp2rust_indices_ {
    fn downcast(
        __p: Ptr<std_cpp2rust_selection_int__std_cpp2rust_indices_>,
    ) -> Ptr<std_indirect_array_int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_indirect_array_int_>(offset_of_field!(
                std_indirect_array_int_,
                __base
            ))
        })
    }
}
impl std_indirect_array_int_ {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut data: Ptr<i32>,
        indices: LvalueRef<Const<std_cpp2rust_indices>>,
    ) {
        let indices = indices.const_cast();
        std_cpp2rust_selection_int__std_cpp2rust_indices_::constructor_1(
            field_ptr!(this, __base),
            (data).clone(),
            LvalueRef::bind((indices).clone()),
        );
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_indirect_array_int_>>) {
        let _a0 = _a0.const_cast();
        std_cpp2rust_selection_int__std_cpp2rust_indices_::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_gslice {
    #[offset(0)]
    start_: usize,
    #[offset(8)]
    #[byte_size(16)]
    sizes_: std_valarray_unsigned_long_,
    #[offset(24)]
    #[byte_size(16)]
    strides_: std_valarray_unsigned_long_,
}
impl std_gslice {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        mut start: usize,
        sizes: LvalueRef<Const<std_valarray_unsigned_long_>>,
        strides: LvalueRef<Const<std_valarray_unsigned_long_>>,
    ) {
        let sizes = sizes.const_cast();
        let strides = strides.const_cast();
        field!(this, start_).write(start);
        std_valarray_unsigned_long_::constructor_5(
            field_ptr!(this, sizes_),
            LvalueRef::bind((sizes).clone()),
        );
        std_valarray_unsigned_long_::constructor_5(
            field_ptr!(this, strides_),
            LvalueRef::bind((strides).clone()),
        );
    }
    pub fn start(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return this.with(|__s| __s.start_);
    }
    pub fn size(this: LvalueRef<Const<Self>>, __return: Ptr<std_valarray_unsigned_long_>) {
        let this = this.const_cast();
        std_valarray_unsigned_long_::constructor_5(
            __return.clone(),
            LvalueRef::bind(field_ptr!(this, sizes_)),
        );
        return;
    }
    pub fn stride(this: LvalueRef<Const<Self>>, __return: Ptr<std_valarray_unsigned_long_>) {
        let this = this.const_cast();
        std_valarray_unsigned_long_::constructor_5(
            __return.clone(),
            LvalueRef::bind(field_ptr!(this, strides_)),
        );
        return;
    }
    pub fn cpp2rust_get_indices(this: LvalueRef<Const<Self>>, __return: Ptr<std_cpp2rust_indices>) {
        let this = this.const_cast();
        let mut size: usize =
            (if (({ std_valarray_unsigned_long_::size(LvalueRef::bind(field_ptr!(this, sizes_))) })
                == 0_usize)
            {
                0
            } else {
                1
            } as usize);
        {
            let mut i: usize = 0_usize;
            'loop_: while (i
                < ({
                    std_valarray_unsigned_long_::size(LvalueRef::bind(field_ptr!(this, sizes_)))
                }))
            {
                'for_body: {
                    size = {
                        ((size as u64).wrapping_mul(
                            (({
                                std_valarray_unsigned_long_::operator_index_22(
                                    LvalueRef::bind(field_ptr!(this, sizes_)),
                                    i,
                                )
                            })
                            .const_cast()
                            .read()),
                        )) as usize
                    };
                }
                i.prefix_inc();
            }
        }
        object!(result, std_cpp2rust_indices::constructor_1(size));
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < size) {
                'for_body: {
                    let mut index: usize = this.with(|__s| __s.start_);
                    let mut rest: usize = i;
                    {
                        let mut j: usize = ({
                            std_valarray_unsigned_long_::size(LvalueRef::bind(field_ptr!(
                                this, sizes_
                            )))
                        });
                        'loop_: while (j > 0_usize) {
                            'for_body: {
                                index = {
                                    ((index as u64).wrapping_add(
                                        ((rest as u64).wrapping_rem(
                                            (({
                                                std_valarray_unsigned_long_::operator_index_22(
                                                    LvalueRef::bind(field_ptr!(this, sizes_)),
                                                    (j).wrapping_sub(1_usize),
                                                )
                                            })
                                            .const_cast()
                                            .read()),
                                        ))
                                        .wrapping_mul(
                                            (({
                                                std_valarray_unsigned_long_::operator_index_22(
                                                    LvalueRef::bind(field_ptr!(this, strides_)),
                                                    (j).wrapping_sub(1_usize),
                                                )
                                            })
                                            .const_cast()
                                            .read()),
                                        ),
                                    )) as usize
                                };
                                rest = {
                                    ((rest as u64).wrapping_div(
                                        (({
                                            std_valarray_unsigned_long_::operator_index_22(
                                                LvalueRef::bind(field_ptr!(this, sizes_)),
                                                (j).wrapping_sub(1_usize),
                                            )
                                        })
                                        .const_cast()
                                        .read()),
                                    )) as usize
                                };
                            }
                            j.prefix_dec();
                        }
                    }
                    ({ std_cpp2rust_indices::set(LvalueRef::bind(result.as_pointer()), i, index) });
                }
                i.prefix_inc();
            }
        }
        std_cpp2rust_indices::constructor_2(__return.clone(), LvalueRef::bind(result.as_pointer()));
        return;
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_gslice>>) {
        let _a0 = _a0.const_cast();
        field!(this, start_).write(_a0.with(|__s| __s.start_));
        std_valarray_unsigned_long_::constructor_5(
            field_ptr!(this, sizes_),
            LvalueRef::bind(field_ptr!(_a0, sizes_)),
        );
        std_valarray_unsigned_long_::constructor_5(
            field_ptr!(this, strides_),
            LvalueRef::bind(field_ptr!(_a0, strides_)),
        );
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_gslice>) {
        let _a0 = _a0.as_pointer();
        field!(this, start_).write({ (*_a0.upgrade().deref()).start_ });
        std_valarray_unsigned_long_::constructor_6(
            field_ptr!(this, sizes_),
            RvalueRef::bind(field_ptr!(_a0, sizes_)),
        );
        std_valarray_unsigned_long_::constructor_6(
            field_ptr!(this, strides_),
            RvalueRef::bind(field_ptr!(_a0, strides_)),
        );
    }
}
impl Default for std_gslice {
    fn default() -> Self {
        {
            std_gslice {
                start_: 0_usize,
                sizes_: <std_valarray_unsigned_long_>::default(),
                strides_: <std_valarray_unsigned_long_>::default(),
            }
        }
    }
}
pub fn operator_mul_11(
    __return: Ptr<std_valarray_double_>,
    a: LvalueRef<Const<std_valarray_double_>>,
    b: LvalueRef<Const<std_valarray_double_>>,
) {
    let a = a.const_cast();
    let b = b.const_cast();
    object!(
        result,
        std_valarray_double_::constructor_2(
            ({ std_valarray_double_::size(LvalueRef::bind((a).clone()),) })
        )
    );
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < { ({ std_valarray_double_::size(LvalueRef::bind((a).clone())) }) }) {
            'for_body: {
                let __rhs = ({
                    (({ std_valarray_double_::operator_index_22(LvalueRef::bind((a).clone()), i) })
                        .const_cast()
                        .read())
                } * {
                    (({ std_valarray_double_::operator_index_22(LvalueRef::bind((b).clone()), i) })
                        .const_cast()
                        .read())
                });
                ({
                    std_valarray_double_::operator_index_21(LvalueRef::bind(result.as_pointer()), i)
                })
                .as_pointer()
                .write(__rhs);
            }
            i.prefix_inc();
        }
    }
    std_valarray_double_::constructor_6(__return.clone(), RvalueRef::bind(result.as_pointer()));
    return;
}
pub fn operator_rem_12(
    __return: Ptr<std_valarray_int_>,
    a: LvalueRef<Const<std_valarray_int_>>,
    b: LvalueRef<Const<i32>>,
) {
    let a = a.const_cast();
    let b = b.const_cast();
    object!(
        result,
        std_valarray_int_::constructor_2(
            ({ std_valarray_int_::size(LvalueRef::bind((a).clone()),) })
        )
    );
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < { ({ std_valarray_int_::size(LvalueRef::bind((a).clone())) }) }) {
            'for_body: {
                let __rhs = ({
                    (({ std_valarray_int_::operator_index_22(LvalueRef::bind((a).clone()), i) })
                        .const_cast()
                        .read())
                } % { (b.read()) });
                ({ std_valarray_int_::operator_index_21(LvalueRef::bind(result.as_pointer()), i) })
                    .as_pointer()
                    .write(__rhs);
            }
            i.prefix_inc();
        }
    }
    std_valarray_int_::constructor_6(__return.clone(), RvalueRef::bind(result.as_pointer()));
    return;
}
pub fn operator_add_13(
    __return: Ptr<std_valarray_double_>,
    a: LvalueRef<Const<std_valarray_double_>>,
    b: LvalueRef<Const<std_valarray_double_>>,
) {
    let a = a.const_cast();
    let b = b.const_cast();
    object!(
        result,
        std_valarray_double_::constructor_2(
            ({ std_valarray_double_::size(LvalueRef::bind((a).clone()),) })
        )
    );
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < { ({ std_valarray_double_::size(LvalueRef::bind((a).clone())) }) }) {
            'for_body: {
                let __rhs = ({
                    (({ std_valarray_double_::operator_index_22(LvalueRef::bind((a).clone()), i) })
                        .const_cast()
                        .read())
                } + {
                    (({ std_valarray_double_::operator_index_22(LvalueRef::bind((b).clone()), i) })
                        .const_cast()
                        .read())
                });
                ({
                    std_valarray_double_::operator_index_21(LvalueRef::bind(result.as_pointer()), i)
                })
                .as_pointer()
                .write(__rhs);
            }
            i.prefix_inc();
        }
    }
    std_valarray_double_::constructor_6(__return.clone(), RvalueRef::bind(result.as_pointer()));
    return;
}
pub fn operator_add_14(
    __return: Ptr<std_valarray_int_>,
    a: LvalueRef<Const<std_valarray_int_>>,
    b: LvalueRef<Const<i32>>,
) {
    let a = a.const_cast();
    let b = b.const_cast();
    object!(
        result,
        std_valarray_int_::constructor_2(
            ({ std_valarray_int_::size(LvalueRef::bind((a).clone()),) })
        )
    );
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < { ({ std_valarray_int_::size(LvalueRef::bind((a).clone())) }) }) {
            'for_body: {
                let __rhs = ({
                    (({ std_valarray_int_::operator_index_22(LvalueRef::bind((a).clone()), i) })
                        .const_cast()
                        .read())
                } + { (b.read()) });
                ({ std_valarray_int_::operator_index_21(LvalueRef::bind(result.as_pointer()), i) })
                    .as_pointer()
                    .write(__rhs);
            }
            i.prefix_inc();
        }
    }
    std_valarray_int_::constructor_6(__return.clone(), RvalueRef::bind(result.as_pointer()));
    return;
}
pub fn operator_sub_15(
    __return: Ptr<std_valarray_int_>,
    a: LvalueRef<Const<std_valarray_int_>>,
    b: LvalueRef<Const<std_valarray_int_>>,
) {
    let a = a.const_cast();
    let b = b.const_cast();
    object!(
        result,
        std_valarray_int_::constructor_2(
            ({ std_valarray_int_::size(LvalueRef::bind((a).clone()),) })
        )
    );
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < { ({ std_valarray_int_::size(LvalueRef::bind((a).clone())) }) }) {
            'for_body: {
                let __rhs = ({
                    (({ std_valarray_int_::operator_index_22(LvalueRef::bind((a).clone()), i) })
                        .const_cast()
                        .read())
                } - {
                    (({ std_valarray_int_::operator_index_22(LvalueRef::bind((b).clone()), i) })
                        .const_cast()
                        .read())
                });
                ({ std_valarray_int_::operator_index_21(LvalueRef::bind(result.as_pointer()), i) })
                    .as_pointer()
                    .write(__rhs);
            }
            i.prefix_inc();
        }
    }
    std_valarray_int_::constructor_6(__return.clone(), RvalueRef::bind(result.as_pointer()));
    return;
}
pub fn operator_sub_16(
    __return: Ptr<std_valarray_double_>,
    a: LvalueRef<Const<f64>>,
    b: LvalueRef<Const<std_valarray_double_>>,
) {
    let a = a.const_cast();
    let b = b.const_cast();
    object!(
        result,
        std_valarray_double_::constructor_2(
            ({ std_valarray_double_::size(LvalueRef::bind((b).clone()),) })
        )
    );
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < { ({ std_valarray_double_::size(LvalueRef::bind((b).clone())) }) }) {
            'for_body: {
                let __rhs = ({ (a.read()) } - {
                    (({ std_valarray_double_::operator_index_22(LvalueRef::bind((b).clone()), i) })
                        .const_cast()
                        .read())
                });
                ({
                    std_valarray_double_::operator_index_21(LvalueRef::bind(result.as_pointer()), i)
                })
                .as_pointer()
                .write(__rhs);
            }
            i.prefix_inc();
        }
    }
    std_valarray_double_::constructor_6(__return.clone(), RvalueRef::bind(result.as_pointer()));
    return;
}
pub fn operator_shl_17(
    __return: Ptr<std_valarray_int_>,
    a: LvalueRef<Const<std_valarray_int_>>,
    b: LvalueRef<Const<i32>>,
) {
    let a = a.const_cast();
    let b = b.const_cast();
    object!(
        result,
        std_valarray_int_::constructor_2(
            ({ std_valarray_int_::size(LvalueRef::bind((a).clone()),) })
        )
    );
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < { ({ std_valarray_int_::size(LvalueRef::bind((a).clone())) }) }) {
            'for_body: {
                let __rhs = ({
                    (({ std_valarray_int_::operator_index_22(LvalueRef::bind((a).clone()), i) })
                        .const_cast()
                        .read())
                } << { (b.read()) });
                ({ std_valarray_int_::operator_index_21(LvalueRef::bind(result.as_pointer()), i) })
                    .as_pointer()
                    .write(__rhs);
            }
            i.prefix_inc();
        }
    }
    std_valarray_int_::constructor_6(__return.clone(), RvalueRef::bind(result.as_pointer()));
    return;
}
pub fn operator_eq_18(
    __return: Ptr<std_valarray_bool_>,
    a: LvalueRef<Const<std_valarray_int_>>,
    b: LvalueRef<Const<std_valarray_int_>>,
) {
    let a = a.const_cast();
    let b = b.const_cast();
    object!(
        result,
        std_valarray_bool_::constructor_2(
            ({ std_valarray_int_::size(LvalueRef::bind((a).clone()),) })
        )
    );
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < { ({ std_valarray_int_::size(LvalueRef::bind((a).clone())) }) }) {
            'for_body: {
                let __rhs = ({
                    (({ std_valarray_int_::operator_index_22(LvalueRef::bind((a).clone()), i) })
                        .const_cast()
                        .read())
                } == {
                    (({ std_valarray_int_::operator_index_22(LvalueRef::bind((b).clone()), i) })
                        .const_cast()
                        .read())
                });
                ({
                    std_valarray_bool_::operator_index_21(LvalueRef::bind(result.as_pointer()), i)
                })
                .as_pointer()
                .write(__rhs);
            }
            i.prefix_inc();
        }
    }
    std_valarray_bool_::constructor_6(__return.clone(), RvalueRef::bind(result.as_pointer()));
    return;
}
pub fn operator_eq_19(
    __return: Ptr<std_valarray_bool_>,
    a: LvalueRef<Const<std_valarray_double_>>,
    b: LvalueRef<Const<std_valarray_double_>>,
) {
    let a = a.const_cast();
    let b = b.const_cast();
    object!(
        result,
        std_valarray_bool_::constructor_2(
            ({ std_valarray_double_::size(LvalueRef::bind((a).clone()),) })
        )
    );
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < { ({ std_valarray_double_::size(LvalueRef::bind((a).clone())) }) }) {
            'for_body: {
                let __rhs = ({
                    (({ std_valarray_double_::operator_index_22(LvalueRef::bind((a).clone()), i) })
                        .const_cast()
                        .read())
                } == {
                    (({ std_valarray_double_::operator_index_22(LvalueRef::bind((b).clone()), i) })
                        .const_cast()
                        .read())
                });
                ({
                    std_valarray_bool_::operator_index_21(LvalueRef::bind(result.as_pointer()), i)
                })
                .as_pointer()
                .write(__rhs);
            }
            i.prefix_inc();
        }
    }
    std_valarray_bool_::constructor_6(__return.clone(), RvalueRef::bind(result.as_pointer()));
    return;
}
pub fn operator_ne_20(
    __return: Ptr<std_valarray_bool_>,
    a: LvalueRef<Const<std_valarray_double_>>,
    b: LvalueRef<Const<std_valarray_double_>>,
) {
    let a = a.const_cast();
    let b = b.const_cast();
    object!(
        result,
        std_valarray_bool_::constructor_2(
            ({ std_valarray_double_::size(LvalueRef::bind((a).clone()),) })
        )
    );
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < { ({ std_valarray_double_::size(LvalueRef::bind((a).clone())) }) }) {
            'for_body: {
                let __rhs = ({
                    (({ std_valarray_double_::operator_index_22(LvalueRef::bind((a).clone()), i) })
                        .const_cast()
                        .read())
                } != {
                    (({ std_valarray_double_::operator_index_22(LvalueRef::bind((b).clone()), i) })
                        .const_cast()
                        .read())
                });
                ({
                    std_valarray_bool_::operator_index_21(LvalueRef::bind(result.as_pointer()), i)
                })
                .as_pointer()
                .write(__rhs);
            }
            i.prefix_inc();
        }
    }
    std_valarray_bool_::constructor_6(__return.clone(), RvalueRef::bind(result.as_pointer()));
    return;
}
pub fn operator_gt_21(
    __return: Ptr<std_valarray_bool_>,
    a: LvalueRef<Const<std_valarray_int_>>,
    b: LvalueRef<Const<i32>>,
) {
    let a = a.const_cast();
    let b = b.const_cast();
    object!(
        result,
        std_valarray_bool_::constructor_2(
            ({ std_valarray_int_::size(LvalueRef::bind((a).clone()),) })
        )
    );
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < { ({ std_valarray_int_::size(LvalueRef::bind((a).clone())) }) }) {
            'for_body: {
                let __rhs = ({
                    (({ std_valarray_int_::operator_index_22(LvalueRef::bind((a).clone()), i) })
                        .const_cast()
                        .read())
                } > { (b.read()) });
                ({
                    std_valarray_bool_::operator_index_21(LvalueRef::bind(result.as_pointer()), i)
                })
                .as_pointer()
                .write(__rhs);
            }
            i.prefix_inc();
        }
    }
    std_valarray_bool_::constructor_6(__return.clone(), RvalueRef::bind(result.as_pointer()));
    return;
}
pub fn abs_22(__return: Ptr<std_valarray_double_>, x: LvalueRef<Const<std_valarray_double_>>) {
    let x = x.const_cast();
    object!(
        result,
        std_valarray_double_::constructor_2(
            ({ std_valarray_double_::size(LvalueRef::bind((x).clone()),) })
        )
    );
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < { ({ std_valarray_double_::size(LvalueRef::bind((x).clone())) }) }) {
            'for_body: {
                let __rhs = (({
                    std_valarray_double_::operator_index_22(LvalueRef::bind((x).clone()), i)
                })
                .const_cast()
                .read())
                .abs();
                ({
                    std_valarray_double_::operator_index_21(LvalueRef::bind(result.as_pointer()), i)
                })
                .as_pointer()
                .write(__rhs);
            }
            i.prefix_inc();
        }
    }
    std_valarray_double_::constructor_6(__return.clone(), RvalueRef::bind(result.as_pointer()));
    return;
}
pub fn sqrt_23(__return: Ptr<std_valarray_double_>, x: LvalueRef<Const<std_valarray_double_>>) {
    let x = x.const_cast();
    object!(
        result,
        std_valarray_double_::constructor_2(
            ({ std_valarray_double_::size(LvalueRef::bind((x).clone()),) })
        )
    );
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < { ({ std_valarray_double_::size(LvalueRef::bind((x).clone())) }) }) {
            'for_body: {
                let __rhs = (({
                    std_valarray_double_::operator_index_22(LvalueRef::bind((x).clone()), i)
                })
                .const_cast()
                .read())
                .sqrt();
                ({
                    std_valarray_double_::operator_index_21(LvalueRef::bind(result.as_pointer()), i)
                })
                .as_pointer()
                .write(__rhs);
            }
            i.prefix_inc();
        }
    }
    std_valarray_double_::constructor_6(__return.clone(), RvalueRef::bind(result.as_pointer()));
    return;
}
pub fn pow_24(
    __return: Ptr<std_valarray_double_>,
    a: LvalueRef<Const<std_valarray_double_>>,
    b: LvalueRef<Const<f64>>,
) {
    let a = a.const_cast();
    let b = b.const_cast();
    object!(
        result,
        std_valarray_double_::constructor_2(
            ({ std_valarray_double_::size(LvalueRef::bind((a).clone()),) })
        )
    );
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < { ({ std_valarray_double_::size(LvalueRef::bind((a).clone())) }) }) {
            'for_body: {
                let __rhs = (({
                    std_valarray_double_::operator_index_22(LvalueRef::bind((a).clone()), i)
                })
                .const_cast()
                .read())
                .powf((b.read()));
                ({
                    std_valarray_double_::operator_index_21(LvalueRef::bind(result.as_pointer()), i)
                })
                .as_pointer()
                .write(__rhs);
            }
            i.prefix_inc();
        }
    }
    std_valarray_double_::constructor_6(__return.clone(), RvalueRef::bind(result.as_pointer()));
    return;
}
pub fn swap_25(a: LvalueRef<std_valarray_double_>, b: LvalueRef<std_valarray_double_>) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    ({ std_valarray_double_::swap(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
}
pub fn show_26(mut n: Ptr<i8>, v: LvalueRef<Const<std_valarray_double_>>) {
    let v = v.const_cast();
    {
        let __bytes = (n).to_c_u8_bytes();
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
    };
    {
        let __begin0: Value<Ptr<f64>> =
            Rc::new(RefCell::new(({ begin_3(LvalueRef::bind((v).clone())) })));
        let __end0: Value<Ptr<f64>> =
            Rc::new(RefCell::new(({ end_7(LvalueRef::bind((v).clone())) })));
        'loop_: for _ in Iterator::new(
            (__begin0.as_pointer()).bind_lvalue(),
            (__end0.as_pointer()).bind_lvalue_const(),
        ) {
            let mut x: f64 = ((*__begin0.borrow()).read());
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((x)));
                }
            };
        }
    }
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
    };
}
pub fn show_27(mut n: Ptr<i8>, v: LvalueRef<Const<std_valarray_int_>>) {
    let v = v.const_cast();
    {
        let __bytes = (n).to_c_u8_bytes();
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
    };
    {
        let __begin0: Value<Ptr<i32>> =
            Rc::new(RefCell::new(({ begin_4(LvalueRef::bind((v).clone())) })));
        let __end0: Value<Ptr<i32>> =
            Rc::new(RefCell::new(({ end_8(LvalueRef::bind((v).clone())) })));
        'loop_: for _ in Iterator::new(
            (__begin0.as_pointer()).bind_lvalue(),
            (__end0.as_pointer()).bind_lvalue_const(),
        ) {
            let mut x: i32 = ((*__begin0.borrow()).read());
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((x)));
                }
            };
        }
    }
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
    };
}
pub fn show_28(mut n: Ptr<i8>, v: LvalueRef<Const<std_valarray_bool_>>) {
    let v = v.const_cast();
    {
        let __bytes = (n).to_c_u8_bytes();
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
    };
    {
        let __begin0: Value<Ptr<bool>> =
            Rc::new(RefCell::new(({ begin_5(LvalueRef::bind((v).clone())) })));
        let __end0: Value<Ptr<bool>> =
            Rc::new(RefCell::new(({ end_9(LvalueRef::bind((v).clone())) })));
        'loop_: for _ in Iterator::new(
            (__begin0.as_pointer()).bind_lvalue(),
            (__end0.as_pointer()).bind_lvalue_const(),
        ) {
            let mut x: bool = ((*__begin0.borrow()).read());
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((x)));
                }
            };
        }
    }
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
    };
}
pub fn cube_29(mut x: f64) -> f64 {
    return ((x * x) * x);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct Matrix {
    #[offset(0)]
    r_: usize,
    #[offset(8)]
    c_: usize,
    #[offset(16)]
    #[byte_size(16)]
    d_: std_valarray_double_,
}
impl Matrix {
    pub fn constructor_1(this: Ptr<Self>, mut r: usize, mut c: usize) {
        field!(this, r_).write(r);
        field!(this, c_).write(c);
        std_valarray_double_::constructor_2(field_ptr!(this, d_), (r).wrapping_mul(c));
        ({
            iota_30(
                ({ begin_2(LvalueRef::bind(field_ptr!(this, d_))) }),
                ({ end_6(LvalueRef::bind(field_ptr!(this, d_))) }),
                1_f64,
            )
        });
    }
    pub fn row(this: LvalueRef<Self>, mut i: usize) -> std_slice_array_double_ {
        let this = this.as_pointer();
        return ({
            std_valarray_double_::operator_index_23(LvalueRef::bind(field_ptr!(this, d_)), {
                let __v: Value<std_slice> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_slice::constructor_2(
                    __v.as_pointer(),
                    (i).wrapping_mul(this.with(|__s| __s.c_)),
                    this.with(|__s| __s.c_),
                    1_usize,
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            })
        });
    }
    pub fn column(this: LvalueRef<Const<Self>>, __return: Ptr<std_valarray_double_>, mut i: usize) {
        let this = this.const_cast();
        std_valarray_double_::operator_index_24(
            LvalueRef::bind(field_ptr!(this, d_)),
            __return.clone(),
            {
                let __v: Value<std_slice> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_slice::constructor_2(
                    __v.as_pointer(),
                    i,
                    this.with(|__s| __s.r_),
                    this.with(|__s| __s.c_),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
        );
        return;
    }
    pub fn times(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<std_valarray_double_>,
        v: LvalueRef<Const<std_valarray_double_>>,
    ) {
        let this = this.const_cast();
        let v = v.const_cast();
        object!(
            out,
            std_valarray_double_::constructor_2(this.with(|__s| __s.r_))
        );
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < this.with(|__s| __s.r_)) {
                'for_body: {
                    {
                        temporary!(__tmp_11: Value<std_valarray_double_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_10: Value<std_valarray_double_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        let __rhs = ({
                            std_valarray_double_::sum(LvalueRef::bind(temporary!(
                                __tmp_10,
                                ({
                                    temporary!(
                                        __tmp_11,
                                        std_valarray_double_::operator_index_24(
                                            LvalueRef::bind(field_ptr!(this, d_)),
                                            __tmp_11.as_pointer(),
                                            {
                                                let __v: Value<std_slice> = Rc::new(RefCell::new(
                                                    ZeroInitialization::zero_init(),
                                                ));
                                                std_slice::constructor_2(
                                                    __v.as_pointer(),
                                                    (i).wrapping_mul(this.with(|__s| __s.c_)),
                                                    this.with(|__s| __s.c_),
                                                    1_usize,
                                                );
                                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                            },
                                        )
                                    );
                                    operator_mul_11(
                                        __tmp_10.as_pointer(),
                                        LvalueRef::bind(__tmp_11.as_pointer()),
                                        LvalueRef::bind((v).clone()),
                                    )
                                })
                            )))
                        });
                        ({
                            std_valarray_double_::operator_index_21(
                                LvalueRef::bind(out.as_pointer()),
                                i,
                            )
                        })
                        .as_pointer()
                        .write(__rhs)
                    };
                }
                i.prefix_inc();
            }
        }
        std_valarray_double_::constructor_6(__return.clone(), RvalueRef::bind(out.as_pointer()));
        return;
    }
    pub fn data(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_valarray_double_>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, d_));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<Matrix>>) {
        let _a0 = _a0.const_cast();
        field!(this, r_).write(_a0.with(|__s| __s.r_));
        field!(this, c_).write(_a0.with(|__s| __s.c_));
        std_valarray_double_::constructor_5(
            field_ptr!(this, d_),
            LvalueRef::bind(field_ptr!(_a0, d_)),
        );
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<Matrix>) {
        let _a0 = _a0.as_pointer();
        field!(this, r_).write({ (*_a0.upgrade().deref()).r_ });
        field!(this, c_).write({ (*_a0.upgrade().deref()).c_ });
        std_valarray_double_::constructor_6(
            field_ptr!(this, d_),
            RvalueRef::bind(field_ptr!(_a0, d_)),
        );
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(m, Matrix::constructor_1(3_usize, 4_usize));
    {
        temporary!(__tmp_12: Value<std_valarray_double_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_12,
                ({
                    Matrix::column(
                        LvalueRef::bind(m.as_pointer()),
                        __tmp_12.as_pointer(),
                        2_usize,
                    )
                })
            );
            show_26(
                Ptr::<i8>::from_string_literal(b"col"),
                LvalueRef::bind(__tmp_12.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_13: Value<std_slice_array_double_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_14: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_14 = Rc::new(RefCell::new(0.5_f64)));
            std_slice_array_double_::operator_assign_6(
                LvalueRef::bind(temporary!(
                    __tmp_13 = Rc::new(RefCell::new(
                        ({ Matrix::row(LvalueRef::bind(m.as_pointer()), 1_usize,) })
                    ))
                )),
                LvalueRef::bind(__tmp_14.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_16: Value<std_slice_array_double_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_19: Value<Box<[ f64 ]> > = Rc::new(RefCell::new((0..4).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_18: Value<CxxInitializerList<f64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_17: Value<std_valarray_double_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_17,
                std_valarray_double_::constructor_7(
                    __tmp_17.as_pointer(),
                    ParameterObject::bind(temporary!(
                        __tmp_18 = Rc::new(RefCell::new(CxxInitializerList::new(
                            (temporary!(
                                __tmp_19 = Rc::new(RefCell::new(Box::<[_]>::from([
                                    1_f64, 2_f64, 3_f64, 4_f64,
                                ])))
                            )
                            .decay()),
                            4
                        )))
                    ))
                )
            );
            std_cpp2rust_selection_double__std_slice_::operator_mul_assign(
                LvalueRef::bind(
                    (match temporary!(
                        __tmp_16 = Rc::new(RefCell::new(
                            ({ Matrix::row(LvalueRef::bind(m.as_pointer()), 2_usize,) })
                        ))
                    ) {
                        __tmp_15 => field_ptr!(__tmp_15, __base),
                    }),
                ),
                LvalueRef::bind(__tmp_17.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_20: Value<std_slice_array_double_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_21: Value<std_slice_array_double_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_21 = Rc::new(RefCell::new(
                    ({ Matrix::row(LvalueRef::bind(m.as_pointer()), 2_usize,) })
                ))
            );
            std_slice_array_double_::operator_assign_4(
                LvalueRef::bind(temporary!(
                    __tmp_20 = Rc::new(RefCell::new(
                        ({ Matrix::row(LvalueRef::bind(m.as_pointer()), 0_usize,) })
                    ))
                )),
                LvalueRef::bind(__tmp_21.as_pointer()),
            )
        })
    };
    ({
        show_26(
            Ptr::<i8>::from_string_literal(b"m"),
            LvalueRef::bind(({ Matrix::data(LvalueRef::bind(m.as_pointer())) }).const_cast()),
        )
    });
    {
        temporary!(__tmp_25: Value<Box<[ f64 ]> > = Rc::new(RefCell::new((0..4).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_24: Value<CxxInitializerList<f64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_23: Value<std_valarray_double_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_22: Value<std_valarray_double_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_22,
                ({
                    temporary!(
                        __tmp_23,
                        std_valarray_double_::constructor_7(
                            __tmp_23.as_pointer(),
                            ParameterObject::bind(temporary!(
                                __tmp_24 = Rc::new(RefCell::new(CxxInitializerList::new(
                                    (temporary!(
                                        __tmp_25 = Rc::new(RefCell::new(Box::<[_]>::from([
                                            1_f64, 0_f64, 0_f64, 1_f64,
                                        ])))
                                    )
                                    .decay()),
                                    4
                                )))
                            ))
                        )
                    );
                    Matrix::times(
                        LvalueRef::bind(m.as_pointer()),
                        __tmp_22.as_pointer(),
                        LvalueRef::bind(__tmp_23.as_pointer()),
                    )
                })
            );
            show_26(
                Ptr::<i8>::from_string_literal(b"mv"),
                LvalueRef::bind(__tmp_22.as_pointer()),
            )
        })
    };
    object!(v, (std_valarray_int_), |v| {
        temporary!(__tmp_27: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..6).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_26: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_valarray_int_::constructor_7(
            v.clone(),
            ParameterObject::bind(temporary!(
                __tmp_26 = Rc::new(RefCell::new(CxxInitializerList::new(
                    (temporary!(
                        __tmp_27 = Rc::new(RefCell::new(Box::<[_]>::from([5, 3, 8, 1, 9, 2,])))
                    )
                    .decay()),
                    6
                )))
            )),
        )
    });
    {
        temporary!(__tmp_28: Value<std_valarray_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_28,
                ({
                    std_valarray_int_::shift(
                        LvalueRef::bind(v.as_pointer()),
                        __tmp_28.as_pointer(),
                        2,
                    )
                })
            );
            show_27(
                Ptr::<i8>::from_string_literal(b"shift"),
                LvalueRef::bind(__tmp_28.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_29: Value<std_valarray_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_29,
                ({
                    std_valarray_int_::shift(
                        LvalueRef::bind(v.as_pointer()),
                        __tmp_29.as_pointer(),
                        -2_i32,
                    )
                })
            );
            show_27(
                Ptr::<i8>::from_string_literal(b"shift"),
                LvalueRef::bind(__tmp_29.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_30: Value<std_valarray_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_30,
                ({
                    std_valarray_int_::cshift(
                        LvalueRef::bind(v.as_pointer()),
                        __tmp_30.as_pointer(),
                        -1_i32,
                    )
                })
            );
            show_27(
                Ptr::<i8>::from_string_literal(b"cshift"),
                LvalueRef::bind(__tmp_30.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_31: Value<std_valarray_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_31,
                ({
                    std_valarray_int_::cshift(
                        LvalueRef::bind(v.as_pointer()),
                        __tmp_31.as_pointer(),
                        8,
                    )
                })
            );
            show_27(
                Ptr::<i8>::from_string_literal(b"cshift"),
                LvalueRef::bind(__tmp_31.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_34: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_33: Value<std_valarray_bool_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_32: Value<std_mask_array_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_35: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_35 = Rc::new(RefCell::new(-1_i32)));
            std_mask_array_int_::operator_assign_6(
                LvalueRef::bind(temporary!(
                    __tmp_32,
                    ({
                        temporary!(
                            __tmp_33,
                            ({
                                temporary!(__tmp_34 = Rc::new(RefCell::new(4)));
                                operator_gt_21(
                                    __tmp_33.as_pointer(),
                                    LvalueRef::bind(v.as_pointer()),
                                    LvalueRef::bind(__tmp_34.as_pointer()),
                                )
                            })
                        );
                        std_valarray_int_::operator_index_27(
                            LvalueRef::bind(v.as_pointer()),
                            __tmp_32.as_pointer(),
                            LvalueRef::bind(__tmp_33.as_pointer()),
                        )
                    })
                )),
                LvalueRef::bind(__tmp_35.as_pointer()),
            )
        })
    };
    ({
        show_27(
            Ptr::<i8>::from_string_literal(b"mask"),
            LvalueRef::bind(v.as_pointer()),
        )
    });
    object!(idx, (std_valarray_unsigned_long_), |idx| {
        temporary!(__tmp_37: Value<Box<[ u64 ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_36: Value<CxxInitializerList<u64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_valarray_unsigned_long_::constructor_7(
            idx.clone(),
            ParameterObject::bind(temporary!(
                __tmp_36 = Rc::new(RefCell::new(CxxInitializerList::new(
                    (temporary!(
                        __tmp_37 = Rc::new(RefCell::new(Box::<[_]>::from([0_u64, 3_u64, 5_u64,])))
                    )
                    .decay()),
                    3
                )))
            )),
        )
    });
    {
        temporary!(__tmp_39: Value<std_indirect_array_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_42: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_41: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_40: Value<std_valarray_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_40,
                std_valarray_int_::constructor_7(
                    __tmp_40.as_pointer(),
                    ParameterObject::bind(temporary!(
                        __tmp_41 = Rc::new(RefCell::new(CxxInitializerList::new(
                            (temporary!(
                                __tmp_42 = Rc::new(RefCell::new(Box::<[_]>::from([10, 20, 30,])))
                            )
                            .decay()),
                            3
                        )))
                    ))
                )
            );
            std_cpp2rust_selection_int__std_cpp2rust_indices_::operator_add_assign(
                LvalueRef::bind(
                    (match temporary!(
                        __tmp_39,
                        std_valarray_int_::operator_index_29(
                            LvalueRef::bind(v.as_pointer()),
                            __tmp_39.as_pointer(),
                            LvalueRef::bind(idx.as_pointer()),
                        )
                    ) {
                        __tmp_38 => field_ptr!(__tmp_38, __base),
                    }),
                ),
                LvalueRef::bind(__tmp_40.as_pointer()),
            )
        })
    };
    ({
        show_27(
            Ptr::<i8>::from_string_literal(b"ind"),
            LvalueRef::bind(v.as_pointer()),
        )
    });
    object!(
        c,
        std_valarray_int_::constructor_5(LvalueRef::bind(v.as_pointer()))
    );
    {
        temporary!(__tmp_43: Value<std_valarray_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_43,
                std_valarray_int_::operator_index_30(
                    LvalueRef::bind(c.as_pointer()),
                    __tmp_43.as_pointer(),
                    LvalueRef::bind(idx.as_pointer()),
                )
            );
            show_27(
                Ptr::<i8>::from_string_literal(b"cind"),
                LvalueRef::bind(__tmp_43.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_48: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_47: Value<std_valarray_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_49: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_46: Value<std_valarray_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_50: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_45: Value<std_valarray_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_44: Value<std_valarray_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_44,
                ({
                    temporary!(
                        __tmp_45,
                        ({
                            temporary!(
                                __tmp_46,
                                ({
                                    temporary!(
                                        __tmp_47,
                                        ({
                                            temporary!(__tmp_48 = Rc::new(RefCell::new(1)));
                                            operator_shl_17(
                                                __tmp_47.as_pointer(),
                                                LvalueRef::bind(c.as_pointer()),
                                                LvalueRef::bind(__tmp_48.as_pointer()),
                                            )
                                        })
                                    );
                                    temporary!(__tmp_49 = Rc::new(RefCell::new(7)));
                                    operator_rem_12(
                                        __tmp_46.as_pointer(),
                                        LvalueRef::bind(__tmp_47.as_pointer()),
                                        LvalueRef::bind(__tmp_49.as_pointer()),
                                    )
                                })
                            );
                            temporary!(__tmp_50 = Rc::new(RefCell::new(3)));
                            operator_add_14(
                                __tmp_45.as_pointer(),
                                LvalueRef::bind(__tmp_46.as_pointer()),
                                LvalueRef::bind(__tmp_50.as_pointer()),
                            )
                        })
                    );
                    operator_sub_15(
                        __tmp_44.as_pointer(),
                        LvalueRef::bind(__tmp_45.as_pointer()),
                        LvalueRef::bind(c.as_pointer()),
                    )
                })
            );
            show_27(
                Ptr::<i8>::from_string_literal(b"ops"),
                LvalueRef::bind(__tmp_44.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_51: Value<std_valarray_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_51,
                std_valarray_int_::operator_neg(
                    LvalueRef::bind(c.as_pointer()),
                    __tmp_51.as_pointer(),
                )
            );
            show_27(
                Ptr::<i8>::from_string_literal(b"neg"),
                LvalueRef::bind(__tmp_51.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_53: Value<std_valarray_bool_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_52: Value<std_valarray_bool_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_52,
                std_valarray_bool_::operator_not(
                    LvalueRef::bind(temporary!(
                        __tmp_53,
                        operator_eq_18(
                            __tmp_53.as_pointer(),
                            LvalueRef::bind(c.as_pointer()),
                            LvalueRef::bind(v.as_pointer()),
                        )
                    )),
                    __tmp_52.as_pointer(),
                )
            );
            show_28(
                Ptr::<i8>::from_string_literal(b"not"),
                LvalueRef::bind(__tmp_52.as_pointer()),
            )
        })
    };
    let raw_: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..24).map(|_| 0_i32).collect::<Box<[i32]>>()));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 24) {
            'for_body: {
                (*raw_.borrow_mut())[(i) as usize] = i;
            }
            i.prefix_inc();
        }
    }
    object!(g, std_valarray_int_::constructor_4(raw_.decay(), 24_usize));
    object!(gs, (std_gslice), |gs| {
        temporary!(__tmp_56: Value<Box<[ u64 ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_55: Value<CxxInitializerList<u64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_54: Value<std_valarray_unsigned_long_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_59: Value<Box<[ u64 ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_58: Value<CxxInitializerList<u64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_57: Value<std_valarray_unsigned_long_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_gslice::constructor_2(
            gs.clone(),
            3_usize,
            LvalueRef::bind(temporary!(
                __tmp_54,
                std_valarray_unsigned_long_::constructor_7(
                    __tmp_54.as_pointer(),
                    ParameterObject::bind(temporary!(
                        __tmp_55 = Rc::new(RefCell::new(CxxInitializerList::new(
                            (temporary!(
                                __tmp_56 = Rc::new(RefCell::new(Box::<[_]>::from([2_u64, 3_u64,])))
                            )
                            .decay()),
                            2
                        )))
                    ))
                )
            )),
            LvalueRef::bind(temporary!(
                __tmp_57,
                std_valarray_unsigned_long_::constructor_7(
                    __tmp_57.as_pointer(),
                    ParameterObject::bind(temporary!(
                        __tmp_58 = Rc::new(RefCell::new(CxxInitializerList::new(
                            (temporary!(
                                __tmp_59 =
                                    Rc::new(RefCell::new(Box::<[_]>::from([12_u64, 4_u64,])))
                            )
                            .decay()),
                            2
                        )))
                    ))
                )
            )),
        )
    });
    {
        temporary!(__tmp_61: Value<std_gslice_array_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_60: Value<std_valarray_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_60,
                std_valarray_int_::constructor_9(
                    __tmp_60.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_61,
                        std_valarray_int_::operator_index_25(
                            LvalueRef::bind(g.as_pointer()),
                            __tmp_61.as_pointer(),
                            LvalueRef::bind(gs.as_pointer()),
                        )
                    ))
                )
            );
            show_27(
                Ptr::<i8>::from_string_literal(b"gslice"),
                LvalueRef::bind(__tmp_60.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_62: Value<std_gslice_array_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_63: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_63 = Rc::new(RefCell::new(0)));
            std_gslice_array_int_::operator_assign_6(
                LvalueRef::bind(temporary!(
                    __tmp_62,
                    std_valarray_int_::operator_index_25(
                        LvalueRef::bind(g.as_pointer()),
                        __tmp_62.as_pointer(),
                        LvalueRef::bind(gs.as_pointer()),
                    )
                )),
                LvalueRef::bind(__tmp_63.as_pointer()),
            )
        })
    };
    {
        match (
            {
                match (
                    {
                        {
                            let mut __tmp_66 =
                                { ({ std_valarray_int_::sum(LvalueRef::bind(g.as_pointer())) }) };
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_66)));
                        };
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                            libcc2rs::cout()
                        }
                    },
                    { ({ std_valarray_int_::min(LvalueRef::bind(g.as_pointer())) }) },
                ) {
                    (__tmp_65, mut __tmp_67) => {
                        __tmp_65.with_mut(|__v: &mut Stream| __v.put((__tmp_67)));
                    }
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                    libcc2rs::cout()
                }
            },
            { ({ std_valarray_int_::max(LvalueRef::bind(g.as_pointer())) }) },
        ) {
            (__tmp_64, mut __tmp_68) => {
                __tmp_64.with_mut(|__v: &mut Stream| __v.put((__tmp_68)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    object!(x, (std_valarray_double_), |x| {
        temporary!(__tmp_70: Value<Box<[ f64 ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_69: Value<CxxInitializerList<f64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_valarray_double_::constructor_7(
            x.clone(),
            ParameterObject::bind(temporary!(
                __tmp_69 = Rc::new(RefCell::new(CxxInitializerList::new(
                    (temporary!(
                        __tmp_70 =
                            Rc::new(RefCell::new(Box::<[_]>::from([0.25_f64, 1_f64, 4_f64,])))
                    )
                    .decay()),
                    3
                )))
            )),
        )
    });
    {
        temporary!(__tmp_73: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_72: Value<std_valarray_double_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_74: Value<std_valarray_double_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_71: Value<std_valarray_double_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_71,
                ({
                    temporary!(
                        __tmp_72,
                        ({
                            temporary!(__tmp_73 = Rc::new(RefCell::new(2_f64)));
                            pow_24(
                                __tmp_72.as_pointer(),
                                LvalueRef::bind(x.as_pointer()),
                                LvalueRef::bind(__tmp_73.as_pointer()),
                            )
                        })
                    );
                    temporary!(
                        __tmp_74,
                        ({ sqrt_23(__tmp_74.as_pointer(), LvalueRef::bind(x.as_pointer()),) })
                    );
                    operator_add_13(
                        __tmp_71.as_pointer(),
                        LvalueRef::bind(__tmp_72.as_pointer()),
                        LvalueRef::bind(__tmp_74.as_pointer()),
                    )
                })
            );
            show_26(
                Ptr::<i8>::from_string_literal(b"f"),
                LvalueRef::bind(__tmp_71.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_75: Value<std_valarray_double_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_75,
                ({
                    std_valarray_double_::apply_62(
                        LvalueRef::bind(x.as_pointer()),
                        __tmp_75.as_pointer(),
                        FnPtr::<fn(f64) -> f64>::new(cube_29),
                    )
                })
            );
            show_26(
                Ptr::<i8>::from_string_literal(b"cube"),
                LvalueRef::bind(__tmp_75.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_78: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_77: Value<std_valarray_double_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_76: Value<std_valarray_double_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_76,
                ({
                    temporary!(
                        __tmp_77,
                        ({
                            temporary!(__tmp_78 = Rc::new(RefCell::new(1_f64)));
                            operator_sub_16(
                                __tmp_77.as_pointer(),
                                LvalueRef::bind(__tmp_78.as_pointer()),
                                LvalueRef::bind(x.as_pointer()),
                            )
                        })
                    );
                    abs_22(
                        __tmp_76.as_pointer(),
                        LvalueRef::bind(__tmp_77.as_pointer()),
                    )
                })
            );
            show_26(
                Ptr::<i8>::from_string_literal(b"abs"),
                LvalueRef::bind(__tmp_76.as_pointer()),
            )
        })
    };
    ({ std_valarray_double_::resize(LvalueRef::bind(x.as_pointer()), 2_usize, 7_f64) });
    ({
        show_26(
            Ptr::<i8>::from_string_literal(b"resize"),
            LvalueRef::bind(x.as_pointer()),
        )
    });
    object!(
        y,
        std_valarray_double_::constructor_6(RvalueRef::bind(x.as_pointer()))
    );
    {
        match (
            {
                let mut __tmp_80 =
                    { (({ std_valarray_double_::size(LvalueRef::bind(x.as_pointer())) }) as u64) };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_80)));
                libcc2rs::cout()
            },
            { (({ std_valarray_double_::size(LvalueRef::bind(y.as_pointer())) }) as u64) },
        ) {
            (__tmp_79, mut __tmp_81) => {
                __tmp_79.with_mut(|__v: &mut Stream| __v.put((__tmp_81)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    ({
        swap_25(
            LvalueRef::bind(x.as_pointer()),
            LvalueRef::bind(y.as_pointer()),
        )
    });
    {
        match (
            {
                let mut __tmp_83 =
                    { (({ std_valarray_double_::size(LvalueRef::bind(x.as_pointer())) }) as u64) };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_83)));
                libcc2rs::cout()
            },
            { (({ std_valarray_double_::size(LvalueRef::bind(y.as_pointer())) }) as u64) },
        ) {
            (__tmp_82, mut __tmp_84) => {
                __tmp_82.with_mut(|__v: &mut Stream| __v.put((__tmp_84)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    assign!(y = x);
    {
        temporary!(__tmp_85: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_85 = Rc::new(RefCell::new(2_f64)));
            std_valarray_double_::operator_div_assign_37(
                LvalueRef::bind(y.as_pointer()),
                LvalueRef::bind(__tmp_85.as_pointer()),
            )
        })
    };
    ({
        show_26(
            Ptr::<i8>::from_string_literal(b"y"),
            LvalueRef::bind(y.as_pointer()),
        )
    });
    {
        temporary!(__tmp_88: Value<std_valarray_bool_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_90: Value<std_valarray_bool_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                {
                    let mut __tmp_87 = {
                        ({
                            std_valarray_bool_::max(LvalueRef::bind(temporary!(
                                __tmp_88,
                                operator_eq_19(
                                    __tmp_88.as_pointer(),
                                    LvalueRef::bind(x.as_pointer()),
                                    LvalueRef::bind(y.as_pointer()),
                                )
                            )))
                        })
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_87)));
                    libcc2rs::cout()
                },
                {
                    ({
                        std_valarray_bool_::min(LvalueRef::bind(temporary!(
                            __tmp_90,
                            operator_ne_20(
                                __tmp_90.as_pointer(),
                                LvalueRef::bind(x.as_pointer()),
                                LvalueRef::bind(y.as_pointer()),
                            )
                        )))
                    })
                },
            ) {
                (__tmp_86, mut __tmp_89) => {
                    __tmp_86.with_mut(|__v: &mut Stream| __v.put((__tmp_89)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    0
}
pub fn min_element_0(mut first: Ptr<bool>, mut last: Ptr<bool>) -> Ptr<bool> {
    if ({ (first).clone() } == { (last).clone() }) {
        return last;
    }
    let mut result: Ptr<bool> = (first).clone();
    first.prefix_inc();
    'loop_: while ({ (first).clone() } != { (last).clone() }) {
        'for_body: {
            if ({ ((first.read()) as i32) } < { ((result.read()) as i32) }) {
                result = (first).clone();
            }
        }
        first.prefix_inc();
    }
    return result;
}
pub fn min_element_1(mut first: Ptr<i32>, mut last: Ptr<i32>) -> Ptr<i32> {
    if ({ (first).clone() } == { (last).clone() }) {
        return last;
    }
    let mut result: Ptr<i32> = (first).clone();
    first.prefix_inc();
    'loop_: while ({ (first).clone() } != { (last).clone() }) {
        'for_body: {
            if ({ (first.read()) } < { (result.read()) }) {
                result = (first).clone();
            }
        }
        first.prefix_inc();
    }
    return result;
}
pub fn iota_30(mut first: Ptr<f64>, mut last: Ptr<f64>, mut value: f64) {
    'loop_: while ({ (first).clone() } != { (last).clone() }) {
        'for_body: {
            first.write(value);
            value.prefix_inc();
        }
        first.prefix_inc();
    }
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl CopyAssignable for std_valarray_bool_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_valarray_bool_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_valarray_bool_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_valarray_bool_::move_assign is never defined")
    }
}
impl CopyAssignable for std_valarray_int_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_valarray_int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_valarray_int_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_valarray_int_::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {}
