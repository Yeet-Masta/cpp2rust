extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub type Color = i32;
pub const Color_red: Color = 0;
pub const Color_green: Color = 5;
pub type Plain = u8;
pub const Plain_a: Plain = 1;
pub const Plain_b: Plain = 200;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Base {
    #[offset(0)]
    pub base: i32,
}
impl Base {
    pub fn get(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, base).read();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct Inner {
    #[offset(0)]
    pub d: f64,
    #[offset(8)]
    pub f: f32,
    #[offset(12)]
    pub c: i8,
    #[offset(13)]
    pub ok: bool,
}
thread_local!(
    pub static global_value_0: Value<i32> = Rc::new(RefCell::new(11));
);
thread_local!(
    pub static numbers_1: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([4, 5, 6])));
);
pub fn twice_2(mut x: i32) -> i32 {
    return 2 * x;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Holder {
    #[offset(0)]
    pub member: i32,
}
impl Holder {
    pub fn method(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, member).read();
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Holder {
    fn default() -> Self {
        { Holder { member: 21 } }
    }
}
thread_local!(
    pub static holder_3: Value<Holder> = Rc::new(RefCell::new(<Holder>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(136)]
pub struct All {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: Base,
    #[offset(8)]
    #[byte_size(32)]
    #[array_len(2)]
    pub inner: Box<[Inner]>,
    #[offset(40)]
    #[byte_size(4)]
    pub color: Color,
    #[offset(44)]
    pub plain: Plain,
    #[offset(48)]
    #[byte_size(8)]
    pub pointer: Ptr<i32>,
    #[offset(56)]
    #[byte_size(8)]
    pub element: Ptr<i32>,
    #[offset(64)]
    #[byte_size(8)]
    pub field: Ptr<i32>,
    #[offset(72)]
    #[byte_size(8)]
    pub ref_: Ptr<i32>,
    #[offset(80)]
    #[byte_size(8)]
    pub function: FnPtr<fn(i32) -> i32>,
    #[offset(88)]
    #[byte_size(8)]
    pub data: DataMemberPointer,
    #[offset(96)]
    #[byte_size(16)]
    pub method: MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<Holder>>) -> i32>>,
    #[offset(112)]
    #[byte_size(8)]
    pub null: AnyPtr,
    #[offset(120)]
    pub big: i64,
    #[offset(128)]
    #[byte_size(4)]
    #[array_len(4)]
    pub bytes: Box<[u8]>,
}
impl All {
    pub fn constructor_1(this: Ptr<Self>, mut n: i32) {
        field!(this, __base).write(Base { base: n });
        field!(this, inner).write(Box::<[_]>::from([
            Inner {
                d: ((n as f64) * 0.5_f64),
                f: 1.5_f32,
                c: ('x' as i8),
                ok: true,
            },
            <Inner>::default(),
        ]));
        field!(this, color).write(Color_green);
        field!(this, plain).write(Plain_b);
        field!(this, pointer).write(global_value_0.with(|v| v.as_pointer()));
        field!(this, element).write(numbers_1.with(|v| v.decay()).offset(1));
        field!(this, field).write(field_ptr!(holder_3.with(|v| v.as_pointer()), member));
        field!(this, ref_).write(numbers_1.with(|v| v.decay()).offset(2));
        field!(this, function).write(FnPtr::<fn(i32) -> i32>::new(twice_2));
        field!(this, data).write(DataMemberPointer::from_offset(
            offset_of_field!(Holder, member) as isize,
        ));
        field!(this, method).write(MemberFunctionPointer::new(FnPtr::<
            fn(LvalueRef<Const<Holder>>) -> i32,
        >::new(Holder::method)));
        field!(this, null).write(AnyPtr::default());
        field!(this, big).write(-5000000000_i64);
        field!(this, bytes).write(Box::<[_]>::from([1_u8, 2_u8, 0_u8, 0_u8]));
    }
}
pub fn show_4() {
    printf!(
        b"%d %d %.2f %.2f %c %d %.1f\n",
        {
            Base::get(LvalueRef::bind(field_ptr!(
                __template_object0_5.with(|v| v.as_pointer()),
                __base
            )))
        },
        { { (*__template_object0_5.with(Value::clone).borrow()).__base }.base },
        field!(
            array_elem!(__template_object0_5.with(|v| v.as_pointer()), inner, 0),
            d
        )
        .read(),
        field!(
            array_elem!(__template_object0_5.with(|v| v.as_pointer()), inner, 0),
            f
        )
        .read() as f64,
        field!(
            array_elem!(__template_object0_5.with(|v| v.as_pointer()), inner, 0),
            c
        )
        .read() as i32,
        field!(
            array_elem!(__template_object0_5.with(|v| v.as_pointer()), inner, 0),
            ok
        )
        .read() as i32,
        field!(
            array_elem!(__template_object0_5.with(|v| v.as_pointer()), inner, 1),
            d
        )
        .read()
    );
    printf!(
        b"%d %d %d %d %d %d %d %d %d %d %lld %d %d\n",
        ({ (*__template_object0_5.with(Value::clone).borrow()).color } == Color_green) as i32,
        { (*__template_object0_5.with(Value::clone).borrow()).plain } as i32,
        {
            (*__template_object0_5.with(Value::clone).borrow())
                .pointer
                .clone()
        }
        .read(),
        {
            (*__template_object0_5.with(Value::clone).borrow())
                .element
                .clone()
        }
        .read(),
        {
            (*__template_object0_5.with(Value::clone).borrow())
                .field
                .clone()
        }
        .read(),
        {
            (*__template_object0_5.with(Value::clone).borrow())
                .ref_
                .clone()
        }
        .read(),
        {
            {
                (*__template_object0_5.with(Value::clone).borrow())
                    .function
                    .clone()
            }
            .call(4)
        },
        (holder_3.with(|v| v.as_pointer()))
            .member::<i32>({ (*__template_object0_5.with(Value::clone).borrow()).data })
            .read(),
        {
            ({ ((*__template_object0_5.with(Value::clone).borrow()).method).clone() })
                .call(LvalueRef::bind(holder_3.with(|v| v.as_pointer())))
        },
        (({
            (*__template_object0_5.with(Value::clone).borrow())
                .null
                .clone()
        })
        .is_null()) as i32,
        { (*__template_object0_5.with(Value::clone).borrow()).big },
        (array_elem!(__template_object0_5.with(|v| v.as_pointer()), bytes, 1).read()) as i32,
        (array_elem!(__template_object0_5.with(|v| v.as_pointer()), bytes, 3).read()) as i32
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, TriviallyCopyable, Record, Clone, ZeroInitialization)]
#[byte_size(4)]
pub struct Either {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
}
impl Either {
    pub fn i(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn f(this: Ptr<Self>) -> Ptr<f32> {
        this.reinterpret_cast()
    }
}
impl Default for Either {
    fn default() -> Self {
        <Either as ZeroInitialization>::zero_init()
    }
}
impl Either {
    pub fn construct_1(this: Ptr<Self>, mut i: i32) {
        this.write({
            let __u: Value<Either> =
                Rc::new(RefCell::new(<Either as ZeroInitialization>::zero_init()));
            Either::i(__u.as_pointer()).write(i);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
    }
    pub fn construct_2(this: Ptr<Self>, mut f: f32) {
        this.write({
            let __u: Value<Either> =
                Rc::new(RefCell::new(<Either as ZeroInitialization>::zero_init()));
            Either::f(__u.as_pointer()).write(f);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
    }
}
pub fn either_6(mut is_float: bool) -> f32 {
    return if is_float {
        Either::f(__template_object1_7.with(|v| v.as_pointer())).read()
    } else {
        (Either::i(__template_object1_7.with(|v| v.as_pointer())).read()) as f32
    };
}
pub fn either_8(mut is_float: bool) -> f32 {
    return if is_float {
        Either::f(__template_object2_9.with(|v| v.as_pointer())).read()
    } else {
        (Either::i(__template_object2_9.with(|v| v.as_pointer())).read()) as f32
    };
}
pub fn sum_10() -> i32 {
    let mut s: i32 = 0;
    {
        let __begin1: Value<Ptr<i32>> = Rc::new(RefCell::new({
            array_begin_11(LvalueRef::bind(
                __template_object3_12.with(|v| v.as_pointer()),
            ))
        }));
        let __end1: Value<Ptr<i32>> = Rc::new(RefCell::new({
            array_end_13(LvalueRef::bind(
                __template_object3_12.with(|v| v.as_pointer()),
            ))
        }));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut x: i32 = (*__begin1.borrow()).read();
            s += x;
        }
    }
    return s;
}
pub fn pair_14(__return: Ptr<Vec<i8>>) {
    __return.write({
        let mut __s = i32::format_into(
            {
                *(*__template_object4_15.with(Value::clone).borrow())
                    .0
                    .borrow()
            },
            &mut std::fmt::NumBuffer::new(),
        )
        .bytes()
        .map(|__b| __b as i8)
        .chain([0])
        .collect::<Vec<_>>();
        __s.append_chars(&[{
            *(*__template_object4_15.with(Value::clone).borrow())
                .1
                .borrow()
        }]);
        __s
    });
    return;
}
thread_local!(
    pub static value_16: Value<Base> =
        Rc::new(RefCell::new(__template_object5_17.with(|rc| *rc.borrow())));
);
thread_local!(
    pub static object_18: Ptr<Base> = __template_object5_17.with(|v| v.as_pointer());
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Value_Base_9__ {}
thread_local!(
    pub static value_19: Value<Base> =
        Rc::new(RefCell::new(__template_object6_20.with(|rc| *rc.borrow())));
);
thread_local!(
    pub static object_21: Ptr<Base> = __template_object6_20.with(|v| v.as_pointer());
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Value_Base_8__ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Empty {}
pub fn empty_22() -> i32 {
    let mut copy: Empty = __template_object7_23.with(|rc| *rc.borrow());
    return 1usize as i32;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(6)]
pub struct Name_6_ {
    #[offset(0)]
    #[byte_size(6)]
    #[array_len(6)]
    pub text: Box<[i8]>,
}
impl Name_6_ {
    pub fn constructor_1(this: Ptr<Self>, s: Ptr<i8>) {
        field!(this, text).write((0..6).map(|_| 0_i8).collect::<Box<[i8]>>());
        {
            let mut i: usize = 0_usize;
            'loop_: while i < (6_u64 as usize) {
                'for_body: {
                    array_elem!(this, text, i).write(elem!(s, i).read());
                }
                i.prefix_inc();
            }
        }
    }
    pub fn operator_eq(this: LvalueRef<Const<Self>>, _a0: LvalueRef<Const<Name_6_>>) -> bool {
        let this = this.const_cast();
        let _a0 = _a0.const_cast();
        {
            let mut i0: usize = 0_usize;
            'loop_: while i0 != 6_usize {
                'for_body: {
                    if !({ (array_elem!(this, text, i0).read()) as i32 } == {
                        (array_elem!(_a0, text, i0).read()) as i32
                    }) {
                        return false;
                    }
                }
                i0.prefix_inc();
            }
        }
        return true;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Field_Name_6___width____int_ {
    #[offset(0)]
    pub value: i32,
}
impl Field_Name_6___width____int_ {
    pub fn get_1_targ(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        {
            {
                return field_ptr!(this, value);
            }
        }
        return Ptr::<i32>::null();
    }
    pub fn get_1_targ_2(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        {
            {}
        }
        return Ptr::<i32>::null();
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        show_4()
    };
    printf!(
        b"%.1f %.1f\n",
        ({ either_6(false,) }) as f64,
        ({ either_8(true,) }) as f64
    );
    {
        temporary!(__tmp_0: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %s\n",
            { sum_10() },
            temporary!(__tmp_0, { pair_14(__tmp_0.as_pointer(),) }).decay()
        )
    };
    printf!(b"%d %d\n", { value_16.with(|rc| *rc.borrow()).base }, {
        Base::get(LvalueRef::bind((object_18.with(Ptr::clone)).clone()))
    });
    printf!(
        b"%d\n",
        ((object_18.with(Ptr::clone)) == (object_18.with(Ptr::clone))) as i32
    );
    printf!(
        b"%d\n",
        ({ (object_18.with(Ptr::clone)).clone() } == { (object_21.with(Ptr::clone)).clone() })
            as i32
    );
    printf!(b"%d\n", { empty_22() });
    let width: Value<Field_Name_6___width____int_> =
        Rc::new(RefCell::new(Field_Name_6___width____int_ { value: 640 }));
    printf!(
        b"%d %d\n",
        ({ Field_Name_6___width____int_::get_1_targ(LvalueRef::bind(width.as_pointer()),) }).read(),
        (({ Field_Name_6___width____int_::get_1_targ_2(LvalueRef::bind(width.as_pointer()),) })
            .is_null()) as i32
    );
    0
}
pub fn array_begin_11(self_: LvalueRef<Const<Box<[i32]>>>) -> Ptr<i32> {
    let self_ = self_.const_cast();
    return self_.decay();
}
pub fn array_end_13(self_: LvalueRef<Const<Box<[i32]>>>) -> Ptr<i32> {
    let self_ = self_.const_cast();
    return (self_.decay()).offset((3_u64) as isize);
}
thread_local!(
    pub static __template_object0_5: Value<All> = Rc::new(RefCell::new(All {
        __base: Base { base: 3 },
        inner: Box::<[_]>::from([
            Inner {
                d: 1.5_f64,
                f: 1.5_f32,
                c: (120 as i8),
                ok: true,
            },
            Inner {
                d: 0_f64,
                f: 0_f32,
                c: (0 as i8),
                ok: false,
            },
        ]),
        color: ((5) as Color),
        plain: ((200) as Plain),
        pointer: (global_value_0.with(|v| v.as_pointer())),
        element: (numbers_1.with(|v| v.decay()).offset(1_i64)),
        field: (field_ptr!(holder_3.with(|v| v.as_pointer()), member)),
        ref_: numbers_1.with(|v| v.decay()).offset(2_i64),
        function: (FnPtr::<fn(i32) -> i32>::new(twice_2)),
        data: DataMemberPointer::from_offset(offset_of_field!(Holder, member) as isize),
        method: MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<Const<Holder>>) -> i32>::new(
            Holder::method,
        )),
        null: AnyPtr::default(),
        big: -5000000000_i64,
        bytes: Box::<[_]>::from([1 as u8, 2 as u8, 0 as u8, 0 as u8]),
    }));
);
thread_local!(
    pub static __template_object1_7: Value<Either> = Rc::new(RefCell::new({
        let __u: Value<Either> = Rc::new(RefCell::new(<Either as ZeroInitialization>::zero_init()));
        Either::i(__u.as_pointer()).write(4);
        Rc::try_unwrap(__u).ok().unwrap().into_inner()
    }));
);
thread_local!(
    pub static __template_object2_9: Value<Either> = Rc::new(RefCell::new({
        let __u: Value<Either> = Rc::new(RefCell::new(<Either as ZeroInitialization>::zero_init()));
        Either::f(__u.as_pointer()).write(2.5_f32);
        Rc::try_unwrap(__u).ok().unwrap().into_inner()
    }));
);
thread_local!(
    pub static __template_object3_12: Value<Box<[i32]>> =
        Rc::new(RefCell::new(Box::<[i32]>::from([1, 2, 3])));
);
thread_local!(
    pub static __template_object4_15: Value<(Value<i32>, Value<i8>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(7)),
        Rc::new(RefCell::new(122 as i8)),
    )));
);
thread_local!(
    pub static __template_object5_17: Value<Base> = Rc::new(RefCell::new(Base { base: 9 }));
);
thread_local!(
    pub static __template_object6_20: Value<Base> = Rc::new(RefCell::new(Base { base: 8 }));
);
thread_local!(
    pub static __template_object7_23: Value<Empty> = Rc::new(RefCell::new(<Empty>::default()));
);
thread_local!(
    pub static __template_object8_24: Value<Name_6_> = Rc::new(RefCell::new(Name_6_ {
        text: Box::<[_]>::from([
            119 as i8, 105 as i8, 100 as i8, 116 as i8, 104 as i8, 0 as i8,
        ]),
    }));
);
thread_local!(
    pub static __template_object9_25: Value<Name_6_> = Rc::new(RefCell::new(Name_6_ {
        text: Box::<[_]>::from([
            100 as i8, 101 as i8, 112 as i8, 116 as i8, 104 as i8, 0 as i8,
        ]),
    }));
);
pub fn __cpp2rust_init_globals() {
    let _ = global_value_0.with(|_| ());
    let _ = numbers_1.with(|_| ());
    let _ = holder_3.with(|_| ());
    let _ = value_16.with(|_| ());
    let _ = object_18.with(|_| ());
    let _ = value_19.with(|_| ());
    let _ = object_21.with(|_| ());
    let _ = __template_object0_5.with(|_| ());
    let _ = __template_object1_7.with(|_| ());
    let _ = __template_object2_9.with(|_| ());
    let _ = __template_object3_12.with(|_| ());
    let _ = __template_object4_15.with(|_| ());
    let _ = __template_object5_17.with(|_| ());
    let _ = __template_object6_20.with(|_| ());
    let _ = __template_object7_23.with(|_| ());
    let _ = __template_object8_24.with(|_| ());
    let _ = __template_object9_25.with(|_| ());
}
