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
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_const_char_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<i8>,
}
impl std_reverse_iterator_const_char_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_char_ptr_ {
    type DifferenceType = isize;
    type ValueType = i8;
    type Pointer = Ptr<i8>;
    type Reference = LvalueRef<Const<i8>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_string_view_char__std_char_traits_char__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i8>,
    #[offset(8)]
    size_: usize,
}
impl std_basic_string_view_char__std_char_traits_char__ {
    pub fn constructor_3(this: Ptr<Self>, mut chars: Ptr<i8>, mut n: usize) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write(n);
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn data(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(6)]
pub struct Fixed_6_ {
    #[offset(0)]
    #[byte_size(6)]
    #[array_len(6)]
    pub text: Box<[i8]>,
}
impl Fixed_6_ {
    pub fn constructor_1(this: Ptr<Self>, s: Ptr<i8>) {
        field!(this, text).write(Box::<[_]>::from([0_i8; 6]));
        {
            copy_n_1((s).clone(), 6_u64, array_field_ptr!(this, text))
        };
    }
    pub fn view(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        return {
            let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_basic_string_view_char__std_char_traits_char__::constructor_3(
                __v.as_pointer(),
                array_field_ptr!(this, text),
                (6_u64 as u64).wrapping_sub(1_u64) as usize,
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(3)]
pub struct Fixed_3_ {
    #[offset(0)]
    #[byte_size(3)]
    #[array_len(3)]
    pub text: Box<[i8]>,
}
impl Fixed_3_ {
    pub fn constructor_1(this: Ptr<Self>, s: Ptr<i8>) {
        field!(this, text).write(Box::<[_]>::from([0_i8; 3]));
        {
            copy_n_1((s).clone(), 3_u64, array_field_ptr!(this, text))
        };
    }
    pub fn view(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        return {
            let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_basic_string_view_char__std_char_traits_char__::constructor_3(
                __v.as_pointer(),
                array_field_ptr!(this, text),
                (3_u64 as u64).wrapping_sub(1_u64) as usize,
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Fixed_8_ {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    pub text: Box<[i8]>,
}
impl Fixed_8_ {
    pub fn constructor_1(this: Ptr<Self>, s: Ptr<i8>) {
        field!(this, text).write(Box::<[_]>::from([0_i8; 8]));
        {
            copy_n_1((s).clone(), 8_u64, array_field_ptr!(this, text))
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Tag_Fixed_6___hello___ {}
impl Tag_Fixed_6___hello___ {
    pub fn print() {
        {
            temporary!(__tmp_0: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            printf!(
                b"%s %zu\n",
                array_field_ptr!(__template_object0_2.with(|v| v.as_pointer()), text),
                {
                    std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                        temporary!(
                            __tmp_0 = Rc::new(RefCell::new({
                                Fixed_6_::view(LvalueRef::bind(
                                    __template_object0_2.with(|v| v.as_pointer()),
                                ))
                            }))
                        ),
                    ))
                }
            )
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Tag_Fixed_3___hi___ {}
impl Tag_Fixed_3___hi___ {
    pub fn print() {
        {
            temporary!(__tmp_1: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            printf!(
                b"%s %zu\n",
                array_field_ptr!(__template_object1_3.with(|v| v.as_pointer()), text),
                {
                    std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                        temporary!(
                            __tmp_1 = Rc::new(RefCell::new({
                                Fixed_3_::view(LvalueRef::bind(
                                    __template_object1_3.with(|v| v.as_pointer()),
                                ))
                            }))
                        ),
                    ))
                }
            )
        };
    }
}
pub fn operator_eq_4(_a0: LvalueRef<Const<Point>>, _a1: LvalueRef<Const<Point>>) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return ({ field!(_a0, x).read() } == { field!(_a1, x).read() })
        && ({ field!(_a0, y).read() } == { field!(_a1, y).read() });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Point {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
impl Point {
    pub fn sum(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, x).read() + field!(this, y).read();
    }
}
pub fn total_5(p: LvalueRef<Const<Point>>) -> i32 {
    let p = p.const_cast();
    return { field!(p, x).read() } * { field!(p, y).read() };
}
pub fn use_6() -> i32 {
    let mut copy: Point = __template_object2_7.with(|rc| *rc.borrow());
    copy.x += 1;
    let mut address: Ptr<Point> = __template_object2_7.with(|v| v.as_pointer());
    return {
        (copy.x
            + ({
                Point::sum(LvalueRef::bind(
                    __template_object2_7.with(|v| v.as_pointer()),
                ))
            }))
            + ({
                total_5(LvalueRef::bind(
                    __template_object2_7.with(|v| v.as_pointer()),
                ))
            })
    } + { ({ address } == { __template_object2_7.with(|v| v.as_pointer()) }) as i32 };
}
pub fn use_8() -> i32 {
    let mut copy: Point = __template_object3_9.with(|rc| *rc.borrow());
    copy.x += 1;
    let mut address: Ptr<Point> = __template_object3_9.with(|v| v.as_pointer());
    return {
        (copy.x
            + ({
                Point::sum(LvalueRef::bind(
                    __template_object3_9.with(|v| v.as_pointer()),
                ))
            }))
            + ({
                total_5(LvalueRef::bind(
                    __template_object3_9.with(|v| v.as_pointer()),
                ))
            })
    } + { ({ address } == { __template_object3_9.with(|v| v.as_pointer()) }) as i32 };
}
pub fn operator_literal__f_10() -> Fixed_8_ {
    return (*__template_object4_11.with(Value::clone).borrow()).clone();
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        Tag_Fixed_6___hello___::print()
    };
    {
        Tag_Fixed_3___hi___::print()
    };
    printf!(b"%d %d\n", { use_6() }, { use_8() });
    let f: Value<Fixed_8_> = Rc::new(RefCell::new({ operator_literal__f_10() }));
    printf!(b"%s\n", array_field_ptr!(f.as_pointer(), text));
    0
}
thread_local!(
    pub static value_12: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct cpp2rust_library_is_streambuf_iterator_const_char_ptr_ {}
pub fn copy_n_1(mut first: Ptr<i8>, mut n: u64, mut out: Ptr<i8>) -> Ptr<i8> {
    let mut count: i64 = n as i64;
    if count <= 0_i64 {
        return out;
    }
    'loop_: while true {
        out.write(first.read());
        out.prefix_inc();
        if (*count.prefix_dec()) == 0_i64 {
            {}
            return out;
        }
        first.prefix_inc();
    }
    panic!("ub: non-void function does not return a value")
}
thread_local!(
    pub static __template_object0_2: Value<Fixed_6_> = Rc::new(RefCell::new(Fixed_6_ {
        text: Box::<[_]>::from([
            104 as i8, 101 as i8, 108 as i8, 108 as i8, 111 as i8, 0 as i8,
        ]),
    }));
);
thread_local!(
    pub static __template_object1_3: Value<Fixed_3_> = Rc::new(RefCell::new(Fixed_3_ {
        text: Box::<[_]>::from([104 as i8, 105 as i8, 0 as i8]),
    }));
);
thread_local!(
    pub static __template_object2_7: Value<Point> = Rc::new(RefCell::new(Point { x: 1, y: 2 }));
);
thread_local!(
    pub static __template_object3_9: Value<Point> = Rc::new(RefCell::new(Point { x: 3, y: 4 }));
);
thread_local!(
    pub static __template_object4_11: Value<Fixed_8_> = Rc::new(RefCell::new(Fixed_8_ {
        text: Box::<[_]>::from([
            108 as i8, 105 as i8, 116 as i8, 101 as i8, 114 as i8, 97 as i8, 108 as i8, 0 as i8,
        ]),
    }));
);
pub fn __cpp2rust_init_globals() {
    let _ = value_12.with(|_| ());
    let _ = __template_object0_2.with(|_| ());
    let _ = __template_object1_3.with(|_| ());
    let _ = __template_object2_7.with(|_| ());
    let _ = __template_object3_9.with(|_| ());
    let _ = __template_object4_11.with(|_| ());
}
