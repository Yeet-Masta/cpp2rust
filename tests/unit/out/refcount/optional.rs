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
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_nullopt_t {}
impl std_nullopt_t {
    pub fn constructor_1(this: Ptr<Self>, mut _a0: i32) {}
}
libcc2rs::shared_static!(
    pub static nullopt_0: Value<std_nullopt_t> = Rc::new(RefCell::new({
        let __v: Value<std_nullopt_t> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_nullopt_t::constructor_1(__v.as_pointer(), 0);
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
impl std_optional_int_ {
    pub fn constructor_6_1(this: Ptr<Self>, value: RvalueRef<i32>) {
        let value = value.as_pointer();
        field!(this, value_).write(Ptr::alloc((value.read())));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_optional_int_ {
    #[offset(0)]
    #[byte_size(8)]
    value_: Ptr<i32>,
}
impl std_optional_int_ {
    pub fn constructor_2(this: Ptr<Self>, mut _a0: std_nullopt_t) {
        field!(this, value_).write(Ptr::<i32>::null());
    }
    pub fn constructor_4(this: Ptr<Self>, other: LvalueRef<Const<std_optional_int_>>) {
        let other = other.const_cast();
        field!(this, value_).write(Ptr::<i32>::null());
        if !((other.with(|__s| __s.value_.clone())).is_null()) {
            field!(this, value_).write(Ptr::alloc((other.with(|__s| __s.value_.clone()).read())));
        }
    }
    pub fn constructor_5(this: Ptr<Self>, other: RvalueRef<std_optional_int_>) {
        let other = other.as_pointer();
        field!(this, value_).write(Ptr::<i32>::null());
        if !((other.with(|__s| __s.value_.clone())).is_null()) {
            field!(this, value_).write(Ptr::alloc((other.with(|__s| __s.value_.clone()).read())));
        }
    }
    pub fn operator_assign_12(
        this: LvalueRef<Self>,
        mut _a0: std_nullopt_t,
    ) -> LvalueRef<std_optional_int_> {
        let this = this.as_pointer();
        ({ std_optional_int_::reset(LvalueRef::bind(this.clone())) });
        return LvalueRef::bind((this).clone());
    }
    pub fn reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        this.with(|__s| __s.value_.clone()).delete();
        field!(this, value_).write(Ptr::<i32>::null());
    }
    pub fn operator_deref_25(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.value_.clone()));
    }
    pub fn operator_deref_26(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        return LvalueRef::bind(this.with(|__s| __s.value_.clone()));
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((this.with(|__s| __s.value_.clone())).is_null());
    }
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((this.with(|__s| __s.value_.clone())).is_null());
    }
    pub fn value_or_35_int(this: LvalueRef<Const<Self>>, other: RvalueRef<i32>) -> i32 {
        let this = this.const_cast();
        let other = other.as_pointer();
        if !((this.with(|__s| __s.value_.clone())).is_null()) {
            return (this.with(|__s| __s.value_.clone()).read());
        }
        return ((other.read()) as i32);
    }
}
impl Destructible for std_optional_int_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        this.with(|__s| __s.value_.clone()).delete();
    }
}
impl std_optional_std_basic_string_char__ {
    pub fn constructor_6_1(this: Ptr<Self>, value: Ptr<i8>) {
        field!(this, value_).write(Ptr::alloc({
            let mut __bytes = (value).to_c_bytes();
            __bytes.push(0);
            __bytes
        }));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_optional_std_basic_string_char__ {
    #[offset(0)]
    #[byte_size(8)]
    value_: Ptr<Vec<i8>>,
}
impl std_optional_std_basic_string_char__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn operator_arrow_24(this: LvalueRef<Self>) -> Ptr<Vec<i8>> {
        let this = this.as_pointer();
        return this.with(|__s| __s.value_.clone());
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((this.with(|__s| __s.value_.clone())).is_null());
    }
    pub fn value_or_36_const_char__ref_arr5arr(
        this: RvalueRef<Self>,
        __return: Ptr<Vec<i8>>,
        other: Ptr<i8>,
    ) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.value_.clone())).is_null()) {
            __return.write(
                this.with(|__s| __s.value_.clone())
                    .with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
            );
            return;
        }
        __return.write({
            let mut __bytes = (other).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        return;
    }
}
impl Destructible for std_optional_std_basic_string_char__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = this.with(|__s| __s.value_.clone());
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
impl Default for std_optional_std_basic_string_char__ {
    fn default() -> Self {
        {
            std_optional_std_basic_string_char__ {
                value_: Ptr::<Vec<i8>>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_optional_T_ {
    #[offset(0)]
    #[byte_size(8)]
    value_: Ptr<T>,
}
impl std_optional_T_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_4(this: Ptr<Self>, other: LvalueRef<Const<std_optional_T_>>) {
        let other = other.const_cast();
        field!(this, value_).write(Ptr::<T>::null());
        if !((other.with(|__s| __s.value_.clone())).is_null()) {
            let __rhs = {
                let __p = Ptr::alloc(<T as ZeroInitialization>::zero_init());
                T::constructor_2(
                    __p.clone(),
                    LvalueRef::bind(other.with(|__s| __s.value_.clone())),
                );
                __p
            };
            field!(this, value_).write(__rhs);
        }
    }
    pub fn reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = this.with(|__s| __s.value_.clone());
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
        field!(this, value_).write(Ptr::<T>::null());
    }
    pub fn operator_arrow_24(this: LvalueRef<Self>) -> Ptr<T> {
        let this = this.as_pointer();
        return this.with(|__s| __s.value_.clone());
    }
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((this.with(|__s| __s.value_.clone())).is_null());
    }
    pub fn value_32(this: LvalueRef<Self>) -> LvalueRef<T> {
        let this = this.as_pointer();
        ({ std_optional_T_::check(LvalueRef::bind(this.clone())) });
        return LvalueRef::bind(this.with(|__s| __s.value_.clone()));
    }
    fn check(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        if (this.with(|__s| __s.value_.clone())).is_null() {
            std::process::abort();
        }
    }
    pub fn operator_assign_16_struct_T_0(
        this: LvalueRef<Self>,
        value: RvalueRef<T>,
    ) -> LvalueRef<std_optional_T_> {
        let this = this.as_pointer();
        let value = value.as_pointer();
        if !((this.with(|__s| __s.value_.clone())).is_null()) {
            assign!(*this.with(|__s| __s.value_.clone()) = value);
        } else {
            let __rhs = {
                let __p = Ptr::alloc(<T as ZeroInitialization>::zero_init());
                T::constructor_3(__p.clone(), RvalueRef::bind((value).clone()));
                __p
            };
            field!(this, value_).write(__rhs);
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn emplace_19_int(this: LvalueRef<Self>, args: RvalueRef<i32>) -> LvalueRef<T> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        ({ std_optional_T_::reset(LvalueRef::bind(this.clone())) });
        let __rhs = {
            let __p = Ptr::alloc(<T as ZeroInitialization>::zero_init());
            T::constructor_1(__p.clone(), (args.read()));
            __p
        };
        field!(this, value_).write(__rhs);
        return LvalueRef::bind(this.with(|__s| __s.value_.clone()));
    }
}
impl Destructible for std_optional_T_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = this.with(|__s| __s.value_.clone());
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
impl Default for std_optional_T_ {
    fn default() -> Self {
        {
            std_optional_T_ {
                value_: Ptr::<T>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_cpp2rust_optional_unusable {}
impl std_cpp2rust_optional_unusable {}
impl std_optional_int_ {}
impl std_optional_std_basic_string_char__ {}
pub fn operator_eq_1(
    a: LvalueRef<Const<std_optional_int_>>,
    b: LvalueRef<Const<std_optional_int_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ (({ std_optional_int_::has_value(LvalueRef::bind((a).clone())) }) as i32) } == {
        (({ std_optional_int_::has_value(LvalueRef::bind((b).clone())) }) as i32)
    }) && ((!({ std_optional_int_::has_value(LvalueRef::bind((a).clone())) }))
        || ({
            (({ std_optional_int_::operator_deref_25(LvalueRef::bind((a).clone())) })
                .const_cast()
                .read())
        } == {
            (({ std_optional_int_::operator_deref_25(LvalueRef::bind((b).clone())) })
                .const_cast()
                .read())
        }));
}
pub fn operator_eq_2(a: LvalueRef<Const<std_optional_int_>>, mut _a1: std_nullopt_t) -> bool {
    let a = a.const_cast();
    return !({ std_optional_int_::has_value(LvalueRef::bind((a).clone())) });
}
pub fn operator_eq_3(a: LvalueRef<Const<std_optional_int_>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ std_optional_int_::has_value(LvalueRef::bind((a).clone())) })
        && ({
            (({ std_optional_int_::operator_deref_25(LvalueRef::bind((a).clone())) })
                .const_cast()
                .read())
        } == { (b.read()) });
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
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, MoveAssignable)]
#[byte_size(4)]
pub struct T {
    #[offset(0)]
    pub v: i32,
}
impl T {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
        printf!(b"c%d ", v);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<T>>) {
        let o = o.const_cast();
        field!(this, v).write(o.with(|__s| __s.v));
        printf!(b"cc%d ", this.with(|__s| __s.v));
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<T>) {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(o, v).write(0);
        printf!(b"m%d ", this.with(|__s| __s.v));
    }
}
impl CopyAssignable for T {
    fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<T>>) -> LvalueRef<T> {
        let this = this.as_pointer();
        let o = o.const_cast();
        field!(this, v).write(o.with(|__s| __s.v));
        printf!(b"a%d ", this.with(|__s| __s.v));
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible for T {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        printf!(b"d%d ", this.with(|__s| __s.v));
    }
}
pub fn f_4(__return: Ptr<std_optional_int_>, mut x: i32) {
    if (x > 0) {
        {
            temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_optional_int_::constructor_6_1(
                __return.clone(),
                RvalueRef::bind(temporary!(__tmp_0 = Rc::new(RefCell::new((x * 2))))),
            )
        };
        return;
    }
    std_optional_int_::constructor_2(__return.clone(), nullopt_0.with(|rc| *rc.borrow()));
    return;
}
pub fn g_5(__return: Ptr<std_optional_std_basic_string_char__>, mut b: bool) {
    if !(b) {
        __return.write(<std_optional_std_basic_string_char__>::default());
        return;
    }
    std_optional_std_basic_string_char__::constructor_6_1(
        __return.clone(),
        Ptr::<i8>::from_string_literal(b"hello"),
    );
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, (std_optional_int_), |a| ({ f_4(a.clone(), 3,) }));
    object!(b, (std_optional_int_), |b| ({ f_4(b.clone(), -1_i32,) }));
    {
        temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d %d\n",
            (({ std_optional_int_::has_value(LvalueRef::bind(a.as_pointer()),) }) as i32),
            (({ std_optional_int_::operator_deref_26(LvalueRef::bind(a.as_pointer()),) })
                .as_pointer()
                .read()),
            ({
                temporary!(__tmp_1 = Rc::new(RefCell::new(-7_i32)));
                std_optional_int_::value_or_35_int(
                    LvalueRef::bind(b.as_pointer()),
                    RvalueRef::bind(__tmp_1.as_pointer()),
                )
            })
        )
    };
    {
        object!(s, (std_optional_std_basic_string_char__), |s| ({
            g_5(s.clone(), true)
        }));
        if ({ std_optional_std_basic_string_char__::to_bool(LvalueRef::bind(s.as_pointer())) }) {
            printf!(
                b"%s %zu\n",
                (({
                    std_optional_std_basic_string_char__::operator_arrow_24(LvalueRef::bind(
                        s.as_pointer(),
                    ))
                })
                .decay()),
                ((*({
                    std_optional_std_basic_string_char__::operator_arrow_24(LvalueRef::bind(
                        s.as_pointer(),
                    ))
                })
                .upgrade()
                .deref())
                .len()
                    - 1)
            );
        }
    }
    {
        temporary!(__tmp_3: Value<std_optional_std_basic_string_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%s\n",
            (temporary!(
                __tmp_2,
                ({
                    std_optional_std_basic_string_char__::value_or_36_const_char__ref_arr5arr(
                        RvalueRef::bind(temporary!(
                            __tmp_3,
                            ({ g_5(__tmp_3.as_pointer(), false,) })
                        )),
                        __tmp_2.as_pointer(),
                        Ptr::<i8>::from_string_literal(b"none"),
                    )
                })
            )
            .decay())
        )
    };
    {
        let o: Value<std_optional_T_> = Rc::new(RefCell::new(<std_optional_T_>::default()));
        let _dtor_o = DestroyGuard::new(&o);
        {
            temporary!(__tmp_4: Value<T > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_4, T::constructor_1(__tmp_4.as_pointer(), 4));
                std_optional_T_::operator_assign_16_struct_T_0(
                    LvalueRef::bind(o.as_pointer()),
                    RvalueRef::bind(__tmp_4.as_pointer()),
                )
            })
        };
        object!(
            p,
            std_optional_T_::constructor_4(LvalueRef::bind(o.as_pointer()))
        );
        ({ std_optional_T_::reset(LvalueRef::bind(o.as_pointer())) });
        field!(
            ({ std_optional_T_::operator_arrow_24(LvalueRef::bind(p.as_pointer()),) }),
            v
        )
        .write(9);
        printf!(
            b"%d %d\n",
            (({ std_optional_T_::has_value(LvalueRef::bind(o.as_pointer()),) }) as i32),
            ({ std_optional_T_::value_32(LvalueRef::bind(p.as_pointer()),) })
                .as_pointer()
                .with(|__s| __s.v)
        );
        {
            temporary!(__tmp_5: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_5 = Rc::new(RefCell::new(7)));
                std_optional_T_::emplace_19_int(
                    LvalueRef::bind(o.as_pointer()),
                    RvalueRef::bind(__tmp_5.as_pointer()),
                )
            })
        };
    }
    printf!(b"\n");
    object!(mut v, (CxxVector<std_optional_int_>), |v| {
        temporary!(__tmp_7: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_8: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_6: Value<Box<[ std_optional_int_ ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        CxxVector::construct(
            (v),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (temporary!(__tmp_6, {
                    std_optional_int_::constructor_6_1(
                        __tmp_6.as_pointer().decay().offset(0),
                        RvalueRef::bind(temporary!(__tmp_7 = Rc::new(RefCell::new(1)))),
                    );
                    std_optional_int_::constructor_2(
                        __tmp_6.as_pointer().decay().offset(1),
                        nullopt_0.with(|rc| *rc.borrow()),
                    );
                    std_optional_int_::constructor_6_1(
                        __tmp_6.as_pointer().decay().offset(2),
                        RvalueRef::bind(temporary!(__tmp_8 = Rc::new(RefCell::new(3)))),
                    );
                })
                .decay()),
                3,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    let mut n: i32 = 0;
    {
        let __begin1: Value<RandomAccessIterator<std_optional_int_>> =
            Rc::new(RefCell::new((v).begin()));
        let __end1: Value<RandomAccessIterator<std_optional_int_>> =
            Rc::new(RefCell::new((v).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let x: Ptr<std_optional_int_> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            if ({ std_optional_int_::to_bool(LvalueRef::bind((x).clone())) }) {
                n += (({ std_optional_int_::operator_deref_26(LvalueRef::bind((x).clone())) })
                    .as_pointer()
                    .read());
            }
        }
    }
    {
        temporary!(__tmp_9: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d %d\n",
            n,
            (({
                temporary!(__tmp_9 = Rc::new(RefCell::new(6)));
                operator_eq_3(
                    LvalueRef::bind(a.as_pointer()),
                    LvalueRef::bind(__tmp_9.as_pointer()),
                )
            }) as i32),
            (({
                operator_eq_2(
                    LvalueRef::bind(b.as_pointer()),
                    nullopt_0.with(|rc| *rc.borrow()),
                )
            }) as i32)
        )
    };
    std_optional_int_::operator_assign_12(
        LvalueRef::bind(a.as_pointer()),
        nullopt_0.with(|rc| *rc.borrow()),
    );
    printf!(
        b"%d\n",
        (({
            operator_eq_1(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(b.as_pointer()),
            )
        }) as i32)
    );
    return 0;
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_optional_int_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        std_optional_int_::constructor_4(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_optional_int_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_optional_int_::constructor_5(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl CopyAssignable for std_optional_T_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_optional_T_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_optional_T_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_optional_T_::move_assign is never defined")
    }
}
impl CopyAssignable for std_optional_int_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_optional_int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_optional_int_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_optional_int_::move_assign is never defined")
    }
}
impl CopyAssignable for std_optional_std_basic_string_char__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_optional_std_basic_string_char__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_optional_std_basic_string_char__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_optional_std_basic_string_char__::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = nullopt_0.with(|_| ());
}
