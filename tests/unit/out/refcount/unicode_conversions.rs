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
#[byte_size(8)]
pub struct __mbstate_t {
    #[offset(0)]
    pub __count: i32,
    #[offset(4)]
    pub __value: u32,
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
pub fn mbsinit_0(mut ps: Ptr<__mbstate_t>) -> i32 {
    return ((((ps).is_null()) || (ps.with(|__s| __s.__count) == 0)) as i32);
}
pub fn mbrtowc_1(
    mut to: Ptr<i32>,
    mut from: Ptr<i8>,
    mut size: usize,
    mut ps: Ptr<__mbstate_t>,
) -> usize {
    let _ = internal_2.with(|_| ());
    if (ps).is_null() {
        ps = (internal_2.with(|v| v.as_pointer()));
    }
    if (from).is_null() {
        to = Ptr::<i32>::null();
        from = Ptr::<i8>::from_string_literal(b"");
        size = 1_usize;
    }
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < size) {
            'for_body: {
                {
                    let __rhs = ({ (((elem!(from, i).read()) as u8) as u32) } << {
                        (8 * ps.with(|__s| __s.__count))
                    });
                    field!(ps, __value).with_mut(|__v| *__v = *__v | __rhs)
                };
                field!(ps, __count).with_mut(|__v| {
                    __v.prefix_inc();
                });
                let mut c: i32 = libcc2rs::c_decode_character(
                    (ps.with(|__s| __s.__value)),
                    (ps.with(|__s| __s.__count)),
                );
                if (c != -2_i32) {
                    field!(ps, __count).write(0);
                    field!(ps, __value).write(0_u32);
                    if (c == -1_i32) {
                        return (-1_i32 as usize);
                    }
                    if !((to).is_null()) {
                        to.write(c);
                    }
                    return if (c == 0) {
                        0_usize
                    } else {
                        (i).wrapping_add(1_usize)
                    };
                }
            }
            i.prefix_inc();
        }
    }
    return (-2_i32 as usize);
}
pub fn wcrtomb_3(mut to: Ptr<i8>, mut c: i32, mut ps: Ptr<__mbstate_t>) -> usize {
    if !((ps).is_null()) {
        field!(ps, __count).write(0);
        field!(ps, __value).write(0_u32);
    }
    if (to).is_null() {
        return 1_usize;
    }
    let mut bytes: i64 = libcc2rs::c_encode_character((c));
    if (bytes < 0_i64) {
        return (-1_i32 as usize);
    }
    let mut count: usize = ((bytes >> 32) as usize);
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < count) {
            'for_body: {
                elem!(to, i).write((((bytes >> ((8_usize).wrapping_mul(i))) & 255_i64) as i8));
            }
            i.prefix_inc();
        }
    }
    return count;
}
pub fn mbsnrtowcs_4(
    mut to: Ptr<i32>,
    mut from: Ptr<Ptr<i8>>,
    mut bytes: usize,
    mut size: usize,
    mut ps: Ptr<__mbstate_t>,
) -> usize {
    let _ = internal_5.with(|_| ());
    if (ps).is_null() {
        ps = (internal_5.with(|v| v.as_pointer()));
    }
    let state: Value<__mbstate_t> = Rc::new(RefCell::new((*ps.upgrade().deref())));
    let mut next: Ptr<i8> = (from.read());
    let mut count: usize = 0_usize;
    'loop_: while ((to).is_null()) || (count < size) {
        let c: Value<i32> = Rc::new(RefCell::new(0_i32));
        let mut length: usize = ({
            mbrtowc_1(
                (c.as_pointer()),
                (next).clone(),
                bytes,
                (state.as_pointer()),
            )
        });
        if (length == (-1_i32 as usize)) {
            if !((to).is_null()) {
                from.write((next).clone());
            }
            return (-1_i32 as usize);
        }
        if (length == (-2_i32 as usize)) {
            next += bytes;
            break;
        }
        if !((to).is_null()) {
            elem!(to, count).write({ (*c.borrow()) });
        }
        if (length == 0_usize) {
            next = Ptr::<i8>::null();
            break;
        }
        next += length;
        bytes = { (bytes).wrapping_sub(length) };
        count.prefix_inc();
    }
    if !((to).is_null()) {
        from.write((next).clone());
        ps.write({ (*state.borrow()) });
    }
    return count;
}
pub fn mbsrtowcs_6(
    mut to: Ptr<i32>,
    mut from: Ptr<Ptr<i8>>,
    mut size: usize,
    mut ps: Ptr<__mbstate_t>,
) -> usize {
    let _ = internal_7.with(|_| ());
    return ({
        mbsnrtowcs_4(
            to,
            (from).clone(),
            ((from.read()).to_c_string_iterator().count()).wrapping_add(1_usize),
            size,
            if (ps).is_null() {
                (internal_7.with(|v| v.as_pointer()))
            } else {
                (ps).clone()
            },
        )
    });
}
pub fn wcsnrtombs_8(
    mut to: Ptr<i8>,
    mut from: Ptr<Ptr<i32>>,
    mut characters: usize,
    mut size: usize,
    mut ps: Ptr<__mbstate_t>,
) -> usize {
    let mut next: Ptr<i32> = (from.read());
    let mut count: usize = 0_usize;
    'loop_: while (characters > 0_usize) {
        let bytes: Value<Box<[i8]>> =
            Rc::new(RefCell::new((0..8).map(|_| 0_i8).collect::<Box<[i8]>>()));
        let mut length: usize = ({ wcrtomb_3(bytes.decay(), (next.read()), (ps).clone()) });
        if (length == (-1_i32 as usize)) {
            if !((to).is_null()) {
                from.write((next).clone());
            }
            return (-1_i32 as usize);
        }
        if !((to).is_null()) {
            if ((count).wrapping_add(length) > size) {
                break;
            }
            {
                let mut __tmp_0 = { (to.offset((count) as isize)).to_any() };
                (__tmp_0).memcpy(&((bytes.decay()).to_any()), (length));
                ((__tmp_0).clone())
            };
        }
        if ((next.read()) == (0 as i32)) {
            next = Ptr::<i32>::null();
            break;
        }
        count = { (count).wrapping_add(length) };
        next.prefix_inc();
        characters.prefix_dec();
    }
    if !((to).is_null()) {
        from.write((next).clone());
    }
    return count;
}
pub fn wcsrtombs_9(
    mut to: Ptr<i8>,
    mut from: Ptr<Ptr<i32>>,
    mut size: usize,
    mut ps: Ptr<__mbstate_t>,
) -> usize {
    return ({ wcsnrtombs_8(to, from, (-1_i32 as usize), size, ps) });
}
pub fn wcstok_10(
    mut string: Ptr<i32>,
    mut delimiters: Ptr<i32>,
    mut next: Ptr<Ptr<i32>>,
) -> Ptr<i32> {
    if (string).is_null() {
        string = (next.read());
    }
    if (string).is_null() {
        return Ptr::<i32>::null();
    }
    string += libcc2rs::c_wcsspn(((string).clone()), ((delimiters).clone()));
    if ((string.read()) == (0 as i32)) {
        next.write(Ptr::<i32>::null());
        return Ptr::<i32>::null();
    }
    let mut end: Ptr<i32> =
        string.offset((libcc2rs::c_wcscspn(((string).clone()), ((delimiters).clone()))) as isize);
    if ((end.read()) == (0 as i32)) {
        next.write(Ptr::<i32>::null());
    } else {
        end.write((0 as i32));
        next.write(end.offset((1) as isize));
    }
    return string;
}
pub fn wcstold_11(mut string: Ptr<i32>, mut end: Ptr<Ptr<i32>>) -> f64 {
    return libcc2rs::c_wcstod(((string).clone()), ((end).clone()));
}
pub fn __cpp2rust_narrow_12(mut from: Ptr<i32>) -> Ptr<i8> {
    let next: Value<Ptr<i32>> = Rc::new(RefCell::new((from).clone()));
    let state: Value<__mbstate_t> = Rc::new(RefCell::new(__mbstate_t {
        __count: 0,
        __value: 0_u32,
    }));
    let mut size: usize = ({
        wcsrtombs_9(
            Ptr::<i8>::null(),
            (next.as_pointer()),
            0_usize,
            (state.as_pointer()),
        )
    });
    if (size == (-1_i32 as usize)) {
        return Ptr::<i8>::null();
    }
    let mut to: Ptr<i8> =
        libcc2rs::c_malloc(((size).wrapping_add(1_usize))).reinterpret_cast::<i8>();
    (*next.borrow_mut()) = (from).clone();
    ({
        wcsrtombs_9(
            (to).clone(),
            (next.as_pointer()),
            (size).wrapping_add(1_usize),
            (state.as_pointer()),
        )
    });
    return to;
}
pub fn wcsftime_13(
    mut to: Ptr<i32>,
    mut size: usize,
    mut format: Ptr<i32>,
    mut time: Ptr<libcc2rs::Tm>,
) -> usize {
    let mut narrow: Ptr<i8> = ({ __cpp2rust_narrow_12((format).clone()) });
    if (narrow).is_null() {
        return 0_usize;
    }
    let mut bytes: Ptr<i8> =
        libcc2rs::c_malloc((((size).wrapping_mul(4_usize)).wrapping_add(1_usize)))
            .reinterpret_cast::<i8>();
    let mut length: usize = 0_usize;
    if ({
        let mut __tmp_1 = { ((size).wrapping_mul(4_usize)).wrapping_add(1_usize) };
        let mut __tmp_2 = { (narrow).clone() };
        let __dt = (time).with(|__tm| __tm.to_civil());
        let __text = match __dt {
            Ok(__d) => (__tmp_2).with_c_bytes(|__fmt| {
                __fmt
                    .utf8_chunks()
                    .map(|__c| {
                        jiff::fmt::strtime::format(__c.valid(), __d)
                            .map(|__s| [__s.as_bytes(), __c.invalid()].concat())
                    })
                    .collect::<Result<Vec<_>, _>>()
                    .map_or(Vec::new(), |__v| __v.concat())
            }),
            Err(_) => Vec::new(),
        };
        if __text.is_empty() || __text.len() + 1 > (__tmp_1) {
            0
        } else {
            (bytes).write_c_bytes(&__text);
            elem!((bytes), __text.len()).write(0);
            __text.len()
        }
    } != 0_usize)
    {
        let next: Value<Ptr<i8>> = Rc::new(RefCell::new((bytes).clone()));
        let state: Value<__mbstate_t> = Rc::new(RefCell::new(__mbstate_t {
            __count: 0,
            __value: 0_u32,
        }));
        length = ({
            mbsrtowcs_6(
                (to).clone(),
                (next.as_pointer()),
                size,
                (state.as_pointer()),
            )
        });
        if !((*next.borrow()).is_null()) {
            length = 0_usize;
        }
    }
    libcc2rs::c_free(((bytes).to_any()));
    libcc2rs::c_free(((narrow).to_any()));
    return length;
}
pub fn vswscanf_14(mut string: Ptr<i32>, mut format: Ptr<i32>, args: Ptr<VaArg>) -> i32 {
    let args: Value<Ptr<VaArg>> = Rc::new(RefCell::new(args));
    let mut bytes: Ptr<i8> = ({ __cpp2rust_narrow_12((string).clone()) });
    let mut narrow: Ptr<i8> = ({ __cpp2rust_narrow_12((format).clone()) });
    let mut count: i32 = if ((bytes).is_null()) || ((narrow).is_null()) {
        -1_i32
    } else {
        libcc2rs::c_vsscanf(
            ((bytes).clone()),
            ((narrow).clone()),
            ({ (*args.borrow()).clone() }),
        )
    };
    libcc2rs::c_free(((bytes).to_any()));
    libcc2rs::c_free(((narrow).to_any()));
    return count;
}
pub fn swscanf_15(mut string: Ptr<i32>, format: Ptr<i32>, __args: Box<[VaArg]>) -> i32 {
    let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args.into()));
    let format: Value<Ptr<i32>> = Rc::new(RefCell::new(format));
    let args: Value<Ptr<VaArg>> = Rc::new(RefCell::new(Ptr::<VaArg>::default()));
    (*args.borrow_mut()) = __args.decay();
    let mut count: i32 = ({
        vswscanf_14((string).clone(), { (*format.borrow()).clone() }, {
            (*args.borrow()).clone()
        })
    });
    return count;
}
pub fn wcsnlen_16(mut string: Ptr<i32>, mut size: usize) -> usize {
    let mut length: usize = 0_usize;
    'loop_: while (length < size) && ((elem!(string, length).read()) != (0 as i32)) {
        length.prefix_inc();
    }
    return length;
}
pub fn wcsncasecmp_17(mut a: Ptr<i32>, mut b: Ptr<i32>, mut size: usize) -> i32 {
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < size) {
            'for_body: {
                let mut x: i32 =
                    ((libcc2rs::ctype::towlower(((elem!(a, i).read()) as u32))) as i32);
                let mut y: i32 =
                    ((libcc2rs::ctype::towlower(((elem!(b, i).read()) as u32))) as i32);
                if (x != y) {
                    return if (x < y) { -1_i32 } else { 1 };
                }
                if (x == 0) {
                    break 'loop_;
                }
            }
            i.prefix_inc();
        }
    }
    return 0;
}
pub fn wcscasecmp_18(mut a: Ptr<i32>, mut b: Ptr<i32>) -> i32 {
    return ({ wcsncasecmp_17(a, b, (-1_i32 as usize)) });
}
pub fn wcsncat_19(mut to: Ptr<i32>, mut from: Ptr<i32>, mut size: usize) -> Ptr<i32> {
    let mut end: Ptr<i32> = to.offset((libcc2rs::wide(&(to)).len()) as isize);
    'loop_: while (size > 0_usize) && ((from.read()) != (0 as i32)) {
        end.write((from.read()));
        end.prefix_inc();
        from.prefix_inc();
        size.prefix_dec();
    }
    end.write((0 as i32));
    return to;
}
pub fn wcwidth_20(mut c: i32) -> i32 {
    return libcc2rs::c_api::wcwidth((c));
}
libcc2rs::shared_static!(
    static internal_2: Value<__mbstate_t> = Rc::new(RefCell::new(<__mbstate_t>::default()));
);
libcc2rs::shared_static!(
    static internal_5: Value<__mbstate_t> = Rc::new(RefCell::new(<__mbstate_t>::default()));
);
libcc2rs::shared_static!(
    static internal_7: Value<__mbstate_t> = Rc::new(RefCell::new(<__mbstate_t>::default()));
);
pub fn mbrtoc32_21(
    mut to: Ptr<u32>,
    mut from: Ptr<i8>,
    mut size: usize,
    mut ps: Ptr<__mbstate_t>,
) -> usize {
    let _ = internal_22.with(|_| ());
    let c: Value<i32> = Rc::new(RefCell::new(0_i32));
    let mut length: usize = ({
        mbrtowc_1(
            (c.as_pointer()),
            (from).clone(),
            size,
            if (ps).is_null() {
                (internal_22.with(|v| v.as_pointer()))
            } else {
                (ps).clone()
            },
        )
    });
    if (!((to).is_null())) && (!((from).is_null())) && (length <= size) {
        to.write({ ((*c.borrow()) as u32) });
    }
    return length;
}
pub fn c32rtomb_23(mut to: Ptr<i8>, mut c: u32, mut ps: Ptr<__mbstate_t>) -> usize {
    return ({ wcrtomb_3(to, (c as i32), ps) });
}
pub fn mbrtoc16_24(
    mut to: Ptr<u16>,
    mut from: Ptr<i8>,
    mut size: usize,
    mut ps: Ptr<__mbstate_t>,
) -> usize {
    let _ = internal_25.with(|_| ());
    if (ps).is_null() {
        ps = (internal_25.with(|v| v.as_pointer()));
    }
    if (from).is_null() {
        to = Ptr::<u16>::null();
        from = Ptr::<i8>::from_string_literal(b"");
        size = 1_usize;
    }
    if (ps.with(|__s| __s.__count) < 0) {
        if !((to).is_null()) {
            to.write((ps.with(|__s| __s.__value) as u16));
        }
        field!(ps, __count).write(0);
        field!(ps, __value).write(0_u32);
        return (-3_i32 as usize);
    }
    let c: Value<i32> = Rc::new(RefCell::new(0_i32));
    let mut length: usize = ({ mbrtowc_1((c.as_pointer()), (from).clone(), size, (ps).clone()) });
    if (length > size) {
        return length;
    }
    let mut unit: u32 = ((*c.borrow()) as u32);
    if (unit > 65535_u32) {
        field!(ps, __count).write(-1_i32);
        field!(ps, __value).write((56320_u32).wrapping_add((unit & 1023_u32)));
        unit = (55232_u32).wrapping_add((unit >> 10));
    }
    if !((to).is_null()) {
        to.write((unit as u16));
    }
    return length;
}
pub fn c16rtomb_26(mut to: Ptr<i8>, mut c: u16, mut ps: Ptr<__mbstate_t>) -> usize {
    let _ = internal_27.with(|_| ());
    if (ps).is_null() {
        ps = (internal_27.with(|v| v.as_pointer()));
    }
    if (to).is_null() {
        field!(ps, __count).write(0);
        field!(ps, __value).write(0_u32);
        return 1_usize;
    }
    let mut unit: u32 = (c as u32);
    if (ps.with(|__s| __s.__count) != 0) {
        if (unit < 56320_u32) || (unit > 57343_u32) {
            return ({ wcrtomb_3(to, 55296_i32, Ptr::<__mbstate_t>::null()) });
        }
        unit = ((65536_u32)
            .wrapping_add((((ps.with(|__s| __s.__value)).wrapping_sub(55296_u32)) << 10)))
        .wrapping_add(((unit).wrapping_sub(56320_u32)));
    } else if (unit >= 55296_u32) && (unit <= 56319_u32) {
        field!(ps, __count).write(1);
        field!(ps, __value).write(unit);
        return 0_usize;
    }
    return ({ wcrtomb_3(to, (unit as i32), ps) });
}
pub fn mbrtoc8_28(
    mut to: Ptr<u8>,
    mut from: Ptr<i8>,
    mut size: usize,
    mut ps: Ptr<__mbstate_t>,
) -> usize {
    let _ = internal_29.with(|_| ());
    if (ps).is_null() {
        ps = (internal_29.with(|v| v.as_pointer()));
    }
    if (from).is_null() {
        to = Ptr::<u8>::null();
        from = Ptr::<i8>::from_string_literal(b"");
        size = 1_usize;
    }
    if (ps.with(|__s| __s.__count) < 0) {
        if !((to).is_null()) {
            to.write(((ps.with(|__s| __s.__value) & 255_u32) as u8));
        }
        {
            field!(ps, __value).with_mut(|__v| *__v = *__v >> 8)
        };
        field!(ps, __count).with_mut(|__v| {
            __v.prefix_inc();
        });
        return (-3_i32 as usize);
    }
    let c: Value<i32> = Rc::new(RefCell::new(0_i32));
    let mut length: usize = ({ mbrtowc_1((c.as_pointer()), (from).clone(), size, (ps).clone()) });
    if (length > size) {
        return length;
    }
    let mut unit: u32 = ((*c.borrow()) as u32);
    if (unit >= 128_u32) {
        let mut more: i32 = if (unit < 2048_u32) {
            1
        } else {
            if (unit < 65536_u32) { 2 } else { 3 }
        };
        let mut rest: u32 = 0_u32;
        {
            let mut i: i32 = 0;
            'loop_: while (i < more) {
                'for_body: {
                    rest = (((rest << 8) | 128_u32) | (unit & 63_u32));
                    unit >>= 6;
                }
                i.prefix_inc();
            }
        }
        field!(ps, __count).write(-more);
        field!(ps, __value).write(rest);
        unit |= (if (more == 1) {
            192
        } else {
            if (more == 2) { 224 } else { 240 }
        } as u32);
    }
    if !((to).is_null()) {
        to.write((unit as u8));
    }
    return length;
}
pub fn c8rtomb_30(mut to: Ptr<i8>, mut c: u8, mut ps: Ptr<__mbstate_t>) -> usize {
    let _ = internal_31.with(|_| ());
    if (ps).is_null() {
        ps = (internal_31.with(|v| v.as_pointer()));
    }
    if (to).is_null() {
        field!(ps, __count).write(0);
        field!(ps, __value).write(0_u32);
        return 1_usize;
    }
    let mut unit: u32 = (c as u32);
    let mut missing: i32 = ps.with(|__s| __s.__count);
    if (missing > 0) {
        let mut value: u32 = ({ (ps.with(|__s| __s.__value) << 6) } | { (unit & 63_u32) });
        if ((unit & 192_u32) != 128_u32)
            || ((missing == 2)
                && (ps.with(|__s| __s.__value) < 16_u32)
                && ((value < 32_u32) || ((value >> 5) == 27_u32)))
            || ((missing == 3) && ((value < 16_u32) || (value > 271_u32)))
        {
            return ({ wcrtomb_3(to, 55296_i32, Ptr::<__mbstate_t>::null()) });
        }
        field!(ps, __value).write(value);
        field!(ps, __count).write((missing - 1));
        if (missing > 1) {
            return 0_usize;
        }
        return ({ wcrtomb_3(to, (value as i32), ps) });
    }
    if (unit < 128_u32) {
        return ({ wcrtomb_3(to, (unit as i32), ps) });
    }
    if (unit < 194_u32) || (unit > 244_u32) {
        return ({ wcrtomb_3(to, 55296_i32, Ptr::<__mbstate_t>::null()) });
    }
    field!(ps, __count).write(if (unit < 224_u32) {
        1
    } else {
        if (unit < 240_u32) { 2 } else { 3 }
    });
    field!(ps, __value).write(({ unit } & { (63_u32 >> ps.with(|__s| __s.__count)) }));
    return 0_usize;
}
libcc2rs::shared_static!(
    static internal_22: Value<__mbstate_t> = Rc::new(RefCell::new(<__mbstate_t>::default()));
);
libcc2rs::shared_static!(
    static internal_25: Value<__mbstate_t> = Rc::new(RefCell::new(<__mbstate_t>::default()));
);
libcc2rs::shared_static!(
    static internal_27: Value<__mbstate_t> = Rc::new(RefCell::new(<__mbstate_t>::default()));
);
libcc2rs::shared_static!(
    static internal_29: Value<__mbstate_t> = Rc::new(RefCell::new(<__mbstate_t>::default()));
);
libcc2rs::shared_static!(
    static internal_31: Value<__mbstate_t> = Rc::new(RefCell::new(<__mbstate_t>::default()));
);
pub fn show_32(mut what: Ptr<i8>, mut n: usize, mut v: u32) {
    printf!(b"%s %ld %x\n", (what).clone(), (n as i64), v);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    printf!(
        b"%d\n",
        ((!((libcc2rs::c_setlocale((6), (Ptr::<i8>::from_string_literal(b"C.UTF-8")))).is_null()))
            as i32)
    );
    let mut s: Ptr<i8> = Ptr::<i8>::from_string_literal(b"a\xc3\xa9\xe2\x82\xac\xf0\x9f\x98\x80");
    let mut left: usize = ((s).to_c_string_iterator().count()).wrapping_add(1_usize);
    let st: Value<__mbstate_t> = Rc::new(RefCell::new(<__mbstate_t>::default()));
    let mut p: Ptr<i8> = (s).clone();
    'loop_: while true {
        let c: Value<u32> = Rc::new(RefCell::new(0_u32));
        let mut n: usize =
            ({ mbrtoc32_21((c.as_pointer()), (p).clone(), left, (st.as_pointer())) });
        ({ show_32(Ptr::<i8>::from_string_literal(b"c32"), n, { (*c.borrow()) }) });
        if (n == 0_usize) {
            break;
        }
        p += n;
        left = { (left).wrapping_sub(n) };
    }
    p = (s).clone();
    left = ((s).to_c_string_iterator().count()).wrapping_add(1_usize);
    'loop_: while true {
        let c: Value<u16> = Rc::new(RefCell::new(0_u16));
        let mut n: usize =
            ({ mbrtoc16_24((c.as_pointer()), (p).clone(), left, (st.as_pointer())) });
        ({
            show_32(Ptr::<i8>::from_string_literal(b"c16"), n, {
                ((*c.borrow()) as u32)
            })
        });
        if (n == 0_usize) {
            break;
        }
        if (n != (-3_i32 as usize)) {
            p += n;
            left = { (left).wrapping_sub(n) };
        }
    }
    p = (s).clone();
    left = ((s).to_c_string_iterator().count()).wrapping_add(1_usize);
    'loop_: while true {
        let c: Value<u8> = Rc::new(RefCell::new(0_u8));
        let mut n: usize = ({ mbrtoc8_28((c.as_pointer()), (p).clone(), left, (st.as_pointer())) });
        ({
            show_32(Ptr::<i8>::from_string_literal(b"c8"), n, {
                ((*c.borrow()) as u32)
            })
        });
        if (n == 0_usize) {
            break;
        }
        if (n != (-3_i32 as usize)) {
            p += n;
            left = { (left).wrapping_sub(n) };
        }
    }
    let out: Value<Box<[i8]>> = Rc::new(RefCell::new(Box::<[_]>::from([0_i8; 8])));
    let mut n: usize = ({ c32rtomb_23(out.decay(), (8364 as u32), (st.as_pointer())) });
    printf!(
        b"%zu %02x%02x%02x\n",
        n,
        (((*out.borrow())[(0) as usize] as u8) as i32),
        (((*out.borrow())[(1) as usize] as u8) as i32),
        (((*out.borrow())[(2) as usize] as u8) as i32)
    );
    n = ({ c16rtomb_26(out.decay(), 55357_u16, (st.as_pointer())) });
    let mut n2: usize = ({ c16rtomb_26(out.decay(), 56832_u16, (st.as_pointer())) });
    printf!(
        b"%zu %zu %02x%02x\n",
        n,
        n2,
        (((*out.borrow())[(0) as usize] as u8) as i32),
        (((*out.borrow())[(3) as usize] as u8) as i32)
    );
    {
        let __begin1: Value<Ptr<u8>> = Rc::new(RefCell::new(Ptr::<u8>::from_string_literal(&[
            226 as u8, 130 as u8, 172 as u8, 240 as u8, 159 as u8, 152 as u8, 128 as u8, 122 as u8,
            0 as u8,
        ])));
        let __end1: Value<Ptr<u8>> = Rc::new(RefCell::new(
            Ptr::<u8>::from_string_literal(&[
                226 as u8, 130 as u8, 172 as u8, 240 as u8, 159 as u8, 152 as u8, 128 as u8,
                122 as u8, 0 as u8,
            ])
            .offset((9_i64) as isize),
        ));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut c: u8 = ((*__begin1.borrow()).read());
            n = ({ c8rtomb_30(out.decay(), c, (st.as_pointer())) });
            printf!(b"%zu ", n);
        }
    }
    printf!(b"\n");
    let w: Value<i32> = Rc::new(RefCell::new(0_i32));
    n = ({
        mbrtowc_1(
            (w.as_pointer()),
            Ptr::<i8>::from_string_literal(b"\xe2\x82"),
            2_usize,
            (st.as_pointer()),
        )
    });
    ({
        show_32(
            Ptr::<i8>::from_string_literal(b"part"),
            n,
            (({ mbsinit_0((st.as_pointer())) }) as u32),
        )
    });
    n = ({
        mbrtowc_1(
            (w.as_pointer()),
            Ptr::<i8>::from_string_literal(b"\xac"),
            1_usize,
            (st.as_pointer()),
        )
    });
    ({
        show_32(Ptr::<i8>::from_string_literal(b"rest"), n, {
            ((*w.borrow()) as u32)
        })
    });
    n = ({
        mbrtowc_1(
            (w.as_pointer()),
            Ptr::<i8>::from_string_literal(b"\xff"),
            1_usize,
            (st.as_pointer()),
        )
    });
    ({ show_32(Ptr::<i8>::from_string_literal(b"bad"), n, 0_u32) });
    {
        let mut __tmp_3 = { (st.as_pointer()).to_any() };
        (__tmp_3).memset((0) as u8, (8usize));
        ((__tmp_3).clone())
    };
    let ws: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..16).map(|_| 0_i32).collect::<Box<[i32]>>()));
    let from: Value<Ptr<i8>> = Rc::new(RefCell::new((s).clone()));
    n = ({ mbsrtowcs_6(ws.decay(), (from.as_pointer()), 16_usize, (st.as_pointer())) });
    printf!(
        b"%zu %d %ls\n",
        n,
        (((*from.borrow()).is_null()) as i32),
        ws.decay()
    );
    let wf: Value<Ptr<i32>> = Rc::new(RefCell::new(ws.decay()));
    let back: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..32).map(|_| 0_i8).collect::<Box<[i8]>>()));
    n = ({ wcsrtombs_9(back.decay(), (wf.as_pointer()), 32_usize, (st.as_pointer())) });
    printf!(b"%zu %d %d\n", n, (((*wf.borrow()).is_null()) as i32), {
        let mut __it1 = (back.decay()).to_c_string_iterator();
        let mut __it2 = (s).to_c_string_iterator();
        loop {
            let __c1 = __it1.next();
            let __c2 = __it2.next();
            if __c1 != __c2 {
                break (__c1.unwrap_or(0) as u8 as i32) - (__c2.unwrap_or(0) as u8 as i32);
            }
            if __c1.is_none() {
                break 0;
            }
        }
    });
    let text: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::from([
        111 as i32, 110 as i32, 101 as i32, 44 as i32, 32 as i32, 116 as i32, 119 as i32,
        111 as i32, 44 as i32, 44 as i32, 116 as i32, 104 as i32, 114 as i32, 101 as i32,
        101 as i32, 0 as i32,
    ])));
    let save: Value<Ptr<i32>> = Rc::new(RefCell::new(Ptr::<i32>::null()));
    {
        let mut t: Ptr<i32> = ({
            wcstok_10(
                text.decay(),
                Ptr::<i32>::from_string_literal(&[44 as i32, 32 as i32, 0 as i32]),
                (save.as_pointer()),
            )
        });
        'loop_: while !(t).is_null() {
            'for_body: {
                printf!(b"[%ls]", (t).clone());
            }
            t = ({
                wcstok_10(
                    Ptr::<i32>::null(),
                    Ptr::<i32>::from_string_literal(&[44 as i32, 32 as i32, 0 as i32]),
                    (save.as_pointer()),
                )
            });
        }
    }
    printf!(b"\n");
    let a: Value<i32> = Rc::new(RefCell::new(0));
    let f: Value<f32> = Rc::new(RefCell::new(0_f32));
    let word: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..16).map(|_| 0_i32).collect::<Box<[i32]>>()));
    printf!(
        b"%d",
        ({
            swscanf_15(
                Ptr::<i32>::from_string_literal(&[
                    49 as i32, 50 as i32, 32 as i32, 51 as i32, 46 as i32, 53 as i32, 32 as i32,
                    119 as i32, 111 as i32, 114 as i32, 100 as i32, 0 as i32,
                ]),
                Ptr::<i32>::from_string_literal(&[
                    37 as i32, 100 as i32, 32 as i32, 37 as i32, 102 as i32, 32 as i32, 37 as i32,
                    108 as i32, 115 as i32, 0 as i32,
                ]),
                Box::new([
                    (a.as_pointer()).into(),
                    (f.as_pointer()).into(),
                    (word.decay()).into(),
                ]),
            )
        })
    );
    printf!(
        b" %d %.1f %ls\n",
        (*a.borrow()),
        ((*f.borrow()) as f64),
        word.decay()
    );
    let tm: Value<libcc2rs::Tm> = Rc::new(RefCell::new(Default::default()));
    (*tm.borrow_mut()).tm_year = 120;
    (*tm.borrow_mut()).tm_mon = 1;
    (*tm.borrow_mut()).tm_mday = 3;
    let date: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..32).map(|_| 0_i32).collect::<Box<[i32]>>()));
    n = ({
        wcsftime_13(
            date.decay(),
            32_usize,
            Ptr::<i32>::from_string_literal(&[
                37 as i32, 89 as i32, 45 as i32, 37 as i32, 109 as i32, 45 as i32, 37 as i32,
                100 as i32, 0 as i32,
            ]),
            (tm.as_pointer()),
        )
    });
    printf!(b"%zu %ls\n", n, date.decay());
    printf!(
        b"%d %zu %d\n",
        ({
            wcscasecmp_18(
                Ptr::<i32>::from_string_literal(&[
                    72 as i32, 101 as i32, 76 as i32, 76 as i32, 111 as i32, 0 as i32,
                ]),
                Ptr::<i32>::from_string_literal(&[
                    104 as i32, 69 as i32, 108 as i32, 108 as i32, 79 as i32, 0 as i32,
                ]),
            )
        }),
        ({
            wcsnlen_16(
                Ptr::<i32>::from_string_literal(&[
                    97 as i32, 98 as i32, 99 as i32, 100 as i32, 101 as i32, 102 as i32, 0 as i32,
                ]),
                3_usize,
            )
        }),
        ({ wcwidth_20((19968 as i32),) })
    );
    let cat: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::from([
        97 as i32, 98 as i32, 0 as i32, 0 as i32, 0 as i32, 0 as i32, 0 as i32, 0 as i32, 0 as i32,
        0 as i32, 0 as i32, 0 as i32, 0 as i32, 0 as i32, 0 as i32, 0 as i32,
    ])));
    ({
        wcsncat_19(
            cat.decay(),
            Ptr::<i32>::from_string_literal(&[
                99 as i32, 100 as i32, 101 as i32, 102 as i32, 0 as i32,
            ]),
            2_usize,
        )
    });
    printf!(
        b"%ls %.2Lf\n",
        cat.decay(),
        ({
            wcstold_11(
                Ptr::<i32>::from_string_literal(&[
                    50 as i32, 46 as i32, 50 as i32, 53 as i32, 120 as i32, 0 as i32,
                ]),
                Ptr::<Ptr<i32>>::null(),
            )
        })
    );
    0
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
