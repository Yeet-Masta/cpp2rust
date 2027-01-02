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
pub struct std_in_place_t {}
thread_local!(
    pub static in_place_index_0: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__Size {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__Empty {}
thread_local!(
    pub static begin_1: Value<std_ranges___access__Begin> =
        Rc::new(RefCell::new(<std_ranges___access__Begin>::default()));
);
thread_local!(
    pub static end_2: Value<std_ranges___access__End> =
        Rc::new(RefCell::new(<std_ranges___access__End>::default()));
);
thread_local!(
    pub static size_3: Value<std_ranges___access__Size> =
        Rc::new(RefCell::new(<std_ranges___access__Size>::default()));
);
thread_local!(
    pub static empty_4: Value<std_ranges___access__Empty> =
        Rc::new(RefCell::new(<std_ranges___access__Empty>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_single_view_S__ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___advance_fn {}
thread_local!(
    pub static advance_5: Value<std_ranges___advance_fn> =
        Rc::new(RefCell::new(<std_ranges___advance_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___prev_fn {}
thread_local!(
    pub static prev_6: Value<std_ranges___prev_fn> =
        Rc::new(RefCell::new(<std_ranges___prev_fn>::default()));
);
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(4)]
pub struct std_ranges___detail___box_S_ {
    #[offset(0)]
    #[byte_size(4)]
    _M_value: S,
}
impl std_ranges___detail___box_S_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, t_: LvalueRef<Const<S>>) {
        let t_ = t_.const_cast();
        S::constructor_2(field_ptr!(this, _M_value), LvalueRef::bind((t_).clone()));
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: LvalueRef<Const<std_ranges___detail___box_S_>>) {
        let _a0 = _a0.const_cast();
        S::constructor_2(
            field_ptr!(this, _M_value),
            LvalueRef::bind(field_ptr!(_a0, _M_value)),
        );
    }
    pub fn constructor_6(this: Ptr<Self>, _a0: RvalueRef<std_ranges___detail___box_S_>) {
        let _a0 = _a0.as_pointer();
        S::constructor_2(
            field_ptr!(this, _M_value),
            LvalueRef::bind(field_ptr!(_a0, _M_value)),
        );
    }
    pub fn operator_arrow_16(this: LvalueRef<Self>) -> Ptr<S> {
        let this = this.as_pointer();
        return field_ptr!(this, _M_value);
    }
}
impl Default for std_ranges___detail___box_S_ {
    fn default() -> Self {
        {
            std_ranges___detail___box_S_ {
                _M_value: <S>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(4)]
pub struct std_ranges_single_view_S_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_view_interface_std_ranges_single_view_S__,
    #[offset(0)]
    #[byte_size(4)]
    _M_value: std_ranges___detail___box_S_,
}
impl std_ranges_single_view_S_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, t_: LvalueRef<Const<S>>) {
        let t_ = t_.const_cast();
        field!(this, __base)
            .write(<std_ranges_view_interface_std_ranges_single_view_S__>::default());
        std_ranges___detail___box_S_::constructor_2(
            field_ptr!(this, _M_value),
            LvalueRef::bind((t_).clone()),
        );
    }
    pub fn begin_5(this: LvalueRef<Self>) -> Ptr<S> {
        let this = this.as_pointer();
        return { std_ranges_single_view_S_::data_10(LvalueRef::bind(this.clone())) };
    }
    pub fn data_10(this: LvalueRef<Self>) -> Ptr<S> {
        let this = this.as_pointer();
        return {
            std_ranges___detail___box_S_::operator_arrow_16(LvalueRef::bind(field_ptr!(
                this, _M_value
            )))
        };
    }
    pub fn constructor_6(this: Ptr<Self>, _a0: LvalueRef<Const<std_ranges_single_view_S_>>) {
        let _a0 = _a0.const_cast();
        field!(this, __base).write(field!(_a0, __base).read());
        std_ranges___detail___box_S_::constructor_5(
            field_ptr!(this, _M_value),
            LvalueRef::bind(field_ptr!(_a0, _M_value)),
        );
    }
    pub fn constructor_7(this: Ptr<Self>, _a0: RvalueRef<std_ranges_single_view_S_>) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base });
        std_ranges___detail___box_S_::constructor_6(
            field_ptr!(this, _M_value),
            RvalueRef::bind(field_ptr!(_a0, _M_value)),
        );
    }
}
impl Default for std_ranges_single_view_S_ {
    fn default() -> Self {
        {
            std_ranges_single_view_S_ {
                __base: <std_ranges_view_interface_std_ranges_single_view_S__>::default(),
                _M_value: <std_ranges___detail___box_S_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views__Single {}
impl std_ranges_views__Single {
    pub fn operator_call_1_struct_S_ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<std_ranges_single_view_S_>,
        e_: LvalueRef<S>,
    ) {
        let this = this.const_cast();
        let e_ = e_.as_pointer();
        std_ranges_single_view_S_::constructor_2(__return.clone(), LvalueRef::bind((e_).clone()));
        return;
    }
}
thread_local!(
    pub static single_7: Value<std_ranges_views__Single> =
        Rc::new(RefCell::new(<std_ranges_views__Single>::default()));
);
thread_local!(
    pub static elements_8: Value<std_ranges_views__Elements_0_> =
        Rc::new(RefCell::new(<std_ranges_views__Elements_0_>::default()));
);
thread_local!(
    pub static elements_9: Value<std_ranges_views__Elements_1_> =
        Rc::new(RefCell::new(<std_ranges_views__Elements_1_>::default()));
);
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    pub n: i32,
}
impl S {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<S>>) {
        let o = o.const_cast();
        field!(this, n).write(field!(o, n).read() + 1);
    }
}
impl Default for S {
    fn default() -> Self {
        { S { n: 4 } }
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(4)]
pub struct Box_S_ {
    #[offset(0)]
    #[byte_size(4)]
    pub value: S,
}
impl Box_S_ {
    pub fn constructor_1(this: Ptr<Self>, v: LvalueRef<Const<S>>) {
        let v = v.const_cast();
        S::constructor_2(field_ptr!(this, value), LvalueRef::bind((v).clone()));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Box_S_>>) {
        let _a0 = _a0.const_cast();
        S::constructor_2(
            field_ptr!(this, value),
            LvalueRef::bind(field_ptr!(_a0, value)),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Box_S_>) {
        let _a0 = _a0.as_pointer();
        S::constructor_2(
            field_ptr!(this, value),
            LvalueRef::bind(field_ptr!(_a0, value)),
        );
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct Holder_S_ {
    #[offset(0)]
    #[byte_size(4)]
    pub box_: Box_S_,
    #[offset(4)]
    pub k: i32,
}
impl Holder_S_ {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Holder_S_>>) {
        let _a0 = _a0.const_cast();
        Box_S_::constructor_2(
            field_ptr!(this, box_),
            LvalueRef::bind(field_ptr!(_a0, box_)),
        );
        field!(this, k).write(field!(_a0, k).read());
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Holder_S_>) {
        let _a0 = _a0.as_pointer();
        Box_S_::constructor_3(
            field_ptr!(this, box_),
            RvalueRef::bind(field_ptr!(_a0, box_)),
        );
        field!(this, k).write({ (*_a0.upgrade().deref()).k });
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, Holder_S_, |a| {
        temporary!(__tmp_0: Value<S > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            Box_S_::constructor_1(
                field_ptr!(a.clone(), box_),
                LvalueRef::bind(temporary!(__tmp_0 = Rc::new(RefCell::new(<S>::default())))),
            );
            (field_ptr!(a.clone(), k)).write(0);
        }
    });
    object!(b, Holder_S_, |b| {
        temporary!(__tmp_1: Value<S > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            Box_S_::constructor_1(
                field_ptr!(b.clone(), box_),
                LvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(<S>::default())))),
            );
            (field_ptr!(b.clone(), k)).write(5);
        }
    });
    (*b.borrow_mut()).box_.value.n = 9;
    assign!(a = b);
    printf!(b"%d %d\n", { (*a.borrow()).box_.value.n }, {
        (*a.borrow()).k
    });
    let obj: Value<S> = Rc::new(RefCell::new(<S>::default()));
    object!(x, std_ranges_single_view_S_, |x| {
        std_ranges_views__Single::operator_call_1_struct_S_ref(
            LvalueRef::bind(single_7.with(|v| v.as_pointer())),
            x.clone(),
            LvalueRef::bind(obj.as_pointer()),
        )
    });
    object!(
        y,
        std_ranges_single_view_S_::constructor_6(LvalueRef::bind(x.as_pointer()))
    );
    assign!(y = x);
    printf!(
        b"%d\n",
        ({ std_ranges_single_view_S_::begin_5(LvalueRef::bind(y.as_pointer()),) })
            .with(|__s| (__s).n)
    );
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
pub struct std_in_place_index_t_0_;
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
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_0.with(|_| ());
    let _ = begin_1.with(|_| ());
    let _ = end_2.with(|_| ());
    let _ = size_3.with(|_| ());
    let _ = empty_4.with(|_| ());
    let _ = advance_5.with(|_| ());
    let _ = prev_6.with(|_| ());
    let _ = single_7.with(|_| ());
    let _ = elements_8.with(|_| ());
    let _ = elements_9.with(|_| ());
}
