#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type Color = i32;
pub const Color_red: Color = 0;
pub const Color_green: Color = 5;
pub type Plain = u8;
pub const Plain_a: Plain = 1;
pub const Plain_b: Plain = 200;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Base {
    pub base: i32,
}
impl Base {
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const Base;
        return (*this).base;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Inner {
    pub d: f64,
    pub f: f32,
    pub c: libc::c_char,
    pub ok: bool,
}
pub static mut global_value_0: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 11 });
pub static mut numbers_1: std::cell::LazyCell<[i32; 3]> =
    std::cell::LazyCell::new(|| unsafe { [4, 5, 6] });
pub unsafe fn twice_2(mut x: i32) -> i32 {
    return (2) * (x);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Holder {
    pub member: i32,
}
impl Holder {
    pub unsafe fn method(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const Holder;
        return (*this).member;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Holder {
    fn default() -> Self {
        unsafe { Holder { member: 21 } }
    }
}
pub static mut holder_3: std::cell::LazyCell<Holder> =
    std::cell::LazyCell::new(|| unsafe { <Holder>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct All {
    pub __base: Base,
    pub inner: [Inner; 2],
    pub color: Color,
    pub plain: Plain,
    pub pointer: *const i32,
    pub element: *const i32,
    pub field: *mut i32,
    pub ref_: *const i32,
    pub function: Option<unsafe fn(i32) -> i32>,
    pub data: DataMemberPointer,
    pub method: MemberFunctionPointer<Option<unsafe fn(LvalueRef<Const<Holder>>) -> i32>>,
    pub null: *const ::libc::c_void,
    pub big: i64,
    pub bytes: [u8; 4],
}
impl All {
    pub unsafe fn constructor_1(this: *mut Self, mut n: i32) {
        (&raw mut (*this).__base).write(Base { base: n });
        (&raw mut (*this).inner).write([
            Inner {
                d: ((n as f64) * (0.5_f64)),
                f: 1.5_f32,
                c: ('x' as libc::c_char),
                ok: true,
            },
            <Inner>::default(),
        ]);
        (&raw mut (*this).color).write(Color_green);
        (&raw mut (*this).plain).write(Plain_b);
        (&raw mut (*this).pointer).write(
            (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut global_value_0)) as *mut i32)
                .cast_const(),
        );
        (&raw mut (*this).element).write(
            &(*std::cell::LazyCell::force_mut(&mut *&raw mut numbers_1))[(1) as usize]
                as *const i32,
        );
        (&raw mut (*this).field).write(
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut holder_3)).member as *mut i32,
        );
        (&raw mut (*this).ref_)
            .write(&(*std::cell::LazyCell::force_mut(&mut *&raw mut numbers_1))[(2) as usize]);
        (&raw mut (*this).function).write(Some(twice_2 as unsafe fn(i32) -> i32));
        (&raw mut (*this).data).write(DataMemberPointer::from_offset(::std::mem::offset_of!(
            Holder, member
        ) as isize));
        (&raw mut (*this).method).write(MemberFunctionPointer::new(Some(
            Holder::method as unsafe fn(LvalueRef<Const<Holder>>) -> i32,
        )));
        (&raw mut (*this).null).write(std::ptr::null());
        (&raw mut (*this).big).write(-5000000000_i64);
        (&raw mut (*this).bytes).write([1_u8, 2_u8, 0_u8, 0_u8]);
    }
}
pub unsafe fn show_4() {
    libc::printf(
        c"%d %d %.2f %.2f %c %d %.1f\n".as_ptr() as *const libc::c_char,
        Base::get(LvalueRef::bind(
            &raw const (*&mut **std::cell::LazyCell::force_mut(
                &mut *&raw mut __template_object0_5,
            ))
                .__base,
        )),
        (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut __template_object0_5))
            .__base
            .base,
        (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut __template_object0_5)).inner
            [(0) as usize]
            .d,
        (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut __template_object0_5)).inner
            [(0) as usize]
            .f as f64,
        (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut __template_object0_5)).inner
            [(0) as usize]
            .c as i32,
        (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut __template_object0_5)).inner
            [(0) as usize]
            .ok as i32,
        (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut __template_object0_5)).inner
            [(1) as usize]
            .d,
    );
    libc::printf(
        c"%d %d %d %d %d %d %d %d %d %d %lld %d %d\n".as_ptr() as *const libc::c_char,
        (((*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut __template_object0_5)).color)
            == (Color_green)) as i32,
        (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut __template_object0_5)).plain as i32,
        *(*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut __template_object0_5)).pointer,
        *(*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut __template_object0_5)).element,
        *(*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut __template_object0_5)).field,
        *(*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut __template_object0_5)).ref_,
        ((*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut __template_object0_5)).function)
            .unwrap()(4),
        *(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut holder_3)) as *mut Holder)
            .wrapping_byte_offset(
                ((*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut __template_object0_5))
                    .data)
                    .offset(),
            )
            .cast::<i32>(),
        (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut __template_object0_5))
            .method
            .call(LvalueRef::bind(
                &(*std::cell::LazyCell::force_mut(&mut *&raw mut holder_3)),
            )),
        (((*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut __template_object0_5)).null)
            .is_null()) as i32,
        (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut __template_object0_5)).big,
        (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut __template_object0_5)).bytes
            [(1) as usize] as i32,
        (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut __template_object0_5)).bytes
            [(3) as usize] as i32,
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub union Either {
    pub i: i32,
    pub f: f32,
}
impl Default for Either {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
impl Either {
    pub unsafe fn construct_1(this: *mut Self, mut i: i32) {
        this.write(Either { i: i });
    }
    pub unsafe fn construct_2(this: *mut Self, mut f: f32) {
        this.write(Either { f: f });
    }
}
pub unsafe fn either_6(mut is_float: bool) -> f32 {
    return if is_float {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut __template_object1_7)).f
    } else {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut __template_object1_7)).i as f32
    };
}
pub unsafe fn either_8(mut is_float: bool) -> f32 {
    return if is_float {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut __template_object2_9)).f
    } else {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut __template_object2_9)).i as f32
    };
}
pub unsafe fn sum_10() -> i32 {
    let mut s: i32 = 0;
    {
        let mut __begin1: *const i32 = array_begin_11(LvalueRef::bind(
            &(*std::cell::LazyCell::force_mut(&mut *&raw mut __template_object3_12)),
        ));
        let mut __end1: *const i32 = array_end_13(LvalueRef::bind(
            &(*std::cell::LazyCell::force_mut(&mut *&raw mut __template_object3_12)),
        ));
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut x: i32 = *__begin1;
            s += x;
        }
    }
    return s;
}
pub unsafe fn pair_14(__return: *mut Vec<libc::c_char>) {
    __return.write({
        let mut __s = i32::format_into(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut __template_object4_15)).0,
            &mut std::fmt::NumBuffer::new(),
        )
        .bytes()
        .map(|__b| __b as libc::c_char)
        .chain([0])
        .collect::<Vec<_>>();
        __s.append_chars(&[(*std::cell::LazyCell::force_mut(
            &mut *&raw mut __template_object4_15,
        ))
        .1]);
        __s
    });
    return;
}
pub static mut value_16: std::cell::LazyCell<Base> = std::cell::LazyCell::new(|| unsafe {
    *std::cell::LazyCell::force_mut(&mut *&raw mut __template_object5_17)
});
pub static mut object_18: std::cell::LazyCell<*const Base> = std::cell::LazyCell::new(|| unsafe {
    &(*std::cell::LazyCell::force_mut(&mut *&raw mut __template_object5_17))
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Value_Base_9__ {
    __empty: EmptyObject,
}
pub static mut value_19: std::cell::LazyCell<Base> = std::cell::LazyCell::new(|| unsafe {
    *std::cell::LazyCell::force_mut(&mut *&raw mut __template_object6_20)
});
pub static mut object_21: std::cell::LazyCell<*const Base> = std::cell::LazyCell::new(|| unsafe {
    &(*std::cell::LazyCell::force_mut(&mut *&raw mut __template_object6_20))
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Value_Base_8__ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Empty {
    __empty: EmptyObject,
}
pub unsafe fn empty_22() -> i32 {
    let mut copy: Empty = *std::cell::LazyCell::force_mut(&mut *&raw mut __template_object7_23);
    return ::std::mem::size_of::<Empty>() as i32;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Name_6_ {
    pub text: [libc::c_char; 6],
}
impl Name_6_ {
    pub unsafe fn constructor_1(this: *mut Self, s: *const [libc::c_char; 6]) {
        (&raw mut (*this).text).write([0 as libc::c_char; 6]);
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (6_u64 as usize) {
                'for_body: {
                    (*this).text[i] = (*s)[i];
                }
                i.prefix_inc();
            }
        }
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<Name_6_>>,
    ) -> bool {
        let this = this.as_ptr() as *const Name_6_;
        let _a0 = _a0.as_ptr() as *const Name_6_;
        {
            let mut i0: usize = 0_usize;
            'loop_: while (i0) != (6_usize) {
                'for_body: {
                    if !(((*this).text[i0] as i32) == ((*_a0).text[i0] as i32)) {
                        return false;
                    }
                }
                i0.prefix_inc();
            }
        }
        return true;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Field_Name_6___width____int_ {
    pub value: i32,
}
impl Field_Name_6___width____int_ {
    pub unsafe fn get_1_targ(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = this.as_ptr() as *const Field_Name_6___width____int_;
        {
            {
                return &(*this).value as *const i32;
            }
        }
        return std::ptr::null();
    }
    pub unsafe fn get_1_targ_2(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = this.as_ptr() as *const Field_Name_6___width____int_;
        {
            {}
        }
        return std::ptr::null();
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    show_4();
    libc::printf(
        c"%.1f %.1f\n".as_ptr() as *const libc::c_char,
        either_6(false) as f64,
        either_8(true) as f64,
    );
    {
        temporary!(__tmp_0: Vec<libc::c_char> = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %s\n".as_ptr() as *const libc::c_char,
            sum_10(),
            (*temporary!(__tmp_0, pair_14(&raw mut __tmp_0,))).as_ptr(),
        )
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (*std::cell::LazyCell::force_mut(&mut *&raw mut value_16)).base,
        Base::get(LvalueRef::bind(
            &raw const (*(*std::cell::LazyCell::force_mut(&mut *&raw mut object_18))),
        )),
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut object_18))
            == (*std::cell::LazyCell::force_mut(&mut *&raw mut object_18))) as i32,
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut object_18))
            == (*std::cell::LazyCell::force_mut(&mut *&raw mut object_21))) as i32,
    );
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, empty_22());
    let mut width: Field_Name_6___width____int_ = Field_Name_6___width____int_ { value: 640 };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        *Field_Name_6___width____int_::get_1_targ(LvalueRef::bind(&raw const width)),
        ((Field_Name_6___width____int_::get_1_targ_2(LvalueRef::bind(&raw const width))).is_null())
            as i32,
    );
    0
}
pub unsafe fn array_begin_11(self_: LvalueRef<Const<[i32; 3]>>) -> *const i32 {
    let self_ = self_.as_ptr() as *const [i32; 3];
    return (*self_).as_ptr();
}
pub unsafe fn array_end_13(self_: LvalueRef<Const<[i32; 3]>>) -> *const i32 {
    let self_ = self_.as_ptr() as *const [i32; 3];
    return (*self_).as_ptr().offset((3_u64) as isize);
}
pub static mut __template_object0_5: std::cell::LazyCell<Box<All>> =
    std::cell::LazyCell::new(|| unsafe {
        Box::new(All {
            __base: Base { base: 3 },
            inner: [
                Inner {
                    d: 1.5_f64,
                    f: 1.5_f32,
                    c: (120 as libc::c_char),
                    ok: true,
                },
                Inner {
                    d: 0_f64,
                    f: 0_f32,
                    c: (0 as libc::c_char),
                    ok: false,
                },
            ],
            color: ((5) as Color),
            plain: ((200) as Plain),
            pointer: (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut global_value_0))
                as *const i32),
            element: (&(*std::cell::LazyCell::force_mut(&mut *&raw mut numbers_1))[(1_i64) as usize]
                as *const i32),
            field: (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut holder_3)).member
                as *mut i32),
            ref_: &(*std::cell::LazyCell::force_mut(&mut *&raw mut numbers_1))[(2_i64) as usize],
            function: (Some(twice_2 as unsafe fn(i32) -> i32)),
            data: DataMemberPointer::from_offset(::std::mem::offset_of!(Holder, member) as isize),
            method: MemberFunctionPointer::new(Some(
                Holder::method as unsafe fn(LvalueRef<Const<Holder>>) -> i32,
            )),
            null: std::ptr::null(),
            big: -5000000000_i64,
            bytes: [1 as u8, 2 as u8, 0 as u8, 0 as u8],
        })
    });
pub static mut __template_object1_7: std::cell::LazyCell<Either> =
    std::cell::LazyCell::new(|| unsafe { Either { i: 4 } });
pub static mut __template_object2_9: std::cell::LazyCell<Either> =
    std::cell::LazyCell::new(|| unsafe { Either { f: 2.5_f32 } });
pub static mut __template_object3_12: std::cell::LazyCell<[i32; 3]> =
    std::cell::LazyCell::new(|| unsafe { [1, 2, 3] });
pub static mut __template_object4_15: std::cell::LazyCell<(i32, libc::c_char)> =
    std::cell::LazyCell::new(|| unsafe { (7, 122 as libc::c_char) });
pub static mut __template_object5_17: std::cell::LazyCell<Base> =
    std::cell::LazyCell::new(|| unsafe { Base { base: 9 } });
pub static mut __template_object6_20: std::cell::LazyCell<Base> =
    std::cell::LazyCell::new(|| unsafe { Base { base: 8 } });
pub static mut __template_object7_23: std::cell::LazyCell<Empty> =
    std::cell::LazyCell::new(|| unsafe { <Empty>::default() });
pub static mut __template_object8_24: std::cell::LazyCell<Name_6_> =
    std::cell::LazyCell::new(|| unsafe {
        Name_6_ {
            text: [
                119 as libc::c_char,
                105 as libc::c_char,
                100 as libc::c_char,
                116 as libc::c_char,
                104 as libc::c_char,
                0 as libc::c_char,
            ],
        }
    });
pub static mut __template_object9_25: std::cell::LazyCell<Name_6_> =
    std::cell::LazyCell::new(|| unsafe {
        Name_6_ {
            text: [
                100 as libc::c_char,
                101 as libc::c_char,
                112 as libc::c_char,
                116 as libc::c_char,
                104 as libc::c_char,
                0 as libc::c_char,
            ],
        }
    });
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const global_value_0);
    std::cell::LazyCell::force(&*&raw const numbers_1);
    std::cell::LazyCell::force(&*&raw const holder_3);
    std::cell::LazyCell::force(&*&raw const value_16);
    std::cell::LazyCell::force(&*&raw const object_18);
    std::cell::LazyCell::force(&*&raw const value_19);
    std::cell::LazyCell::force(&*&raw const object_21);
    std::cell::LazyCell::force(&*&raw const __template_object0_5);
    std::cell::LazyCell::force(&*&raw const __template_object1_7);
    std::cell::LazyCell::force(&*&raw const __template_object2_9);
    std::cell::LazyCell::force(&*&raw const __template_object3_12);
    std::cell::LazyCell::force(&*&raw const __template_object4_15);
    std::cell::LazyCell::force(&*&raw const __template_object5_17);
    std::cell::LazyCell::force(&*&raw const __template_object6_20);
    std::cell::LazyCell::force(&*&raw const __template_object7_23);
    std::cell::LazyCell::force(&*&raw const __template_object8_24);
    std::cell::LazyCell::force(&*&raw const __template_object9_25);
}
