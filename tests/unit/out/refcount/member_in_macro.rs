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
thread_local!(
    pub static disable_sized_range_1: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, Memberwise, CopyAssignable,
)]
#[memberwise(move_assign)]
#[byte_size(8)]
pub struct Q {
    #[offset(0)]
    #[byte_size(8)]
    pub p: (Value<i32>, Value<i32>),
}
impl Q {
    pub fn f(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return *((*this.upgrade().deref()).p).0.borrow();
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, p).write((Rc::new(RefCell::new(7)), Rc::new(RefCell::new(8))));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct N_Bz_int_ {
    #[offset(0)]
    #[byte_size(24)]
    pub v: CxxVector<i32>,
}
impl N_Bz_int_ {
    pub fn low(this: LvalueRef<Const<Self>>, k: LvalueRef<Const<i32>>) -> usize {
        let this = this.const_cast();
        let k = k.const_cast();
        return if (k.read()) > 5 { 1 } else { 2 } as usize;
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<N_Bz_int_>) {
        let _a0 = _a0.as_pointer();
        CxxVector::construct(field_ptr!(this, v), ((field_ptr!(_a0, v)).bind_rvalue(),));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        CxxVector::construct(
            field_ptr!(this, v),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])))).decay(),
                3,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct N_Mz_int_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: N_Bz_int_,
}
impl N_Mz_int_ {
    pub fn operator_index(this: LvalueRef<Self>, k: LvalueRef<Const<i32>>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        let k = k.const_cast();
        return LvalueRef::bind({
            temporary!(__tmp_1: Value<(Value<u64>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let mut __tmp_0 = {
                    (*(*temporary!(__tmp_1, {
                        N_Mz_int_::tr_3_const_int_ref(
                            LvalueRef::bind(this.clone()),
                            __tmp_1.as_pointer(),
                            LvalueRef::bind((k).clone()),
                        )
                    })
                    .upgrade()
                    .deref())
                    .0
                    .borrow()) as usize
                };
                { ((*this.upgrade().deref()).__base.v).element(__tmp_0) }
            }
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        N_Bz_int_::constructor_1(field_ptr!(this, __base));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<N_Mz_int_>) {
        let _a0 = _a0.as_pointer();
        N_Bz_int_::constructor_3(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
    }
    fn tr_3_const_int_ref(
        this: LvalueRef<Self>,
        __return: Ptr<(Value<u64>, Value<bool>)>,
        k: LvalueRef<Const<i32>>,
    ) {
        let this = this.as_pointer();
        let k = k.const_cast();
        let mut position: usize = {
            N_Bz_int_::low(
                LvalueRef::bind(field_ptr!(this, __base)),
                LvalueRef::bind((k).clone()),
            )
        };
        if position < 2_usize {
            __return.write((
                Rc::new(RefCell::new(position as u64)),
                Rc::new(RefCell::new(false)),
            ));
            return;
        }
        __return.write((
            Rc::new(RefCell::new(position as u64)),
            Rc::new(RefCell::new(true)),
        ));
        return;
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(m, N_Mz_int_::constructor_1());
    object!(q, Q::constructor_1());
    {
        {
            let mut __tmp_2 = { { Q::f(LvalueRef::bind(q.as_pointer())) } };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_2));
        };
        {
            let mut __tmp_3 = { *((*q.borrow()).p).0.borrow() };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_3));
        }
    };
    {
        temporary!(__tmp_6: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_8: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                {
                    let mut __tmp_5 = {
                        ({
                            temporary!(__tmp_6 = Rc::new(RefCell::new(3)));
                            N_Mz_int_::operator_index(
                                LvalueRef::bind(m.as_pointer()),
                                LvalueRef::bind(__tmp_6.as_pointer()),
                            )
                        })
                        .as_pointer()
                        .read()
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_5));
                    libcc2rs::cout()
                },
                {
                    ({
                        temporary!(__tmp_8 = Rc::new(RefCell::new(9)));
                        N_Mz_int_::operator_index(
                            LvalueRef::bind(m.as_pointer()),
                            LvalueRef::bind(__tmp_8.as_pointer()),
                        )
                    })
                    .as_pointer()
                    .read()
                },
            ) {
                (__tmp_4, mut __tmp_7) => {
                    __tmp_4.with_mut(|__v: &mut Stream| __v.put(__tmp_7));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    0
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
pub struct std_in_place_index_t_0_;
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_0.with(|_| ());
    let _ = disable_sized_range_1.with(|_| ());
}
