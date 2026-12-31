extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct __mbstate_t_struct {
    #[offset(0)]
    pub __count: i32,
    #[offset(4)]
    pub __value: u32,
}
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
pub fn mbrtowc_0(
    mut to: Ptr<i32>,
    mut from: Ptr<i8>,
    mut size: usize,
    mut ps: Ptr<__mbstate_t_struct>,
) -> usize {
    if ((ps).is_null()) {
        ps = (internal_1.with(|v| v.as_pointer()));
    }
    if ((from).is_null()) {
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
                    if (!((to).is_null())) {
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
libcc2rs::shared_static!(
    static internal_1: Value<__mbstate_t_struct> = <Value<__mbstate_t_struct>>::default();
);
pub fn wcrtomb_2(mut to: Ptr<i8>, mut c: i32, mut ps: Ptr<__mbstate_t_struct>) -> usize {
    if (!((ps).is_null())) {
        field!(ps, __count).write(0);
        field!(ps, __value).write(0_u32);
    }
    if ((to).is_null()) {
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
pub fn mbsnrtowcs_3(
    mut to: Ptr<i32>,
    mut from: Ptr<Ptr<i8>>,
    mut bytes: usize,
    mut size: usize,
    mut ps: Ptr<__mbstate_t_struct>,
) -> usize {
    if ((ps).is_null()) {
        ps = (internal_4.with(|v| v.as_pointer()));
    }
    let state: Value<__mbstate_t_struct> = Rc::new(RefCell::new((*ps.upgrade().deref())));
    let mut next: Ptr<i8> = (from.read());
    let mut count: usize = 0_usize;
    'loop_: while (((to).is_null()) || (count < size)) {
        let c: Value<i32> = Rc::new(RefCell::new(0));
        let mut length: usize = ({
            mbrtowc_0(
                (c.as_pointer()),
                (next).clone(),
                bytes,
                (state.as_pointer()),
            )
        });
        if (length == (-1_i32 as usize)) {
            if (!((to).is_null())) {
                from.write((next).clone());
            }
            return (-1_i32 as usize);
        }
        if (length == (-2_i32 as usize)) {
            next += bytes;
            break;
        }
        if (!((to).is_null())) {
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
    if (!((to).is_null())) {
        from.write((next).clone());
        ps.write({ (*state.borrow()) });
    }
    return count;
}
libcc2rs::shared_static!(
    static internal_4: Value<__mbstate_t_struct> = <Value<__mbstate_t_struct>>::default();
);
pub fn mbsrtowcs_5(
    mut to: Ptr<i32>,
    mut from: Ptr<Ptr<i8>>,
    mut size: usize,
    mut ps: Ptr<__mbstate_t_struct>,
) -> usize {
    return ({
        mbsnrtowcs_3(
            to,
            (from).clone(),
            ((from.read()).to_c_string_iterator().count()).wrapping_add(1_usize),
            size,
            if ((ps).is_null()) {
                (internal_6.with(|v| v.as_pointer()))
            } else {
                (ps).clone()
            },
        )
    });
}
libcc2rs::shared_static!(
    static internal_6: Value<__mbstate_t_struct> = <Value<__mbstate_t_struct>>::default();
);
pub fn wcsnrtombs_7(
    mut to: Ptr<i8>,
    mut from: Ptr<Ptr<i32>>,
    mut characters: usize,
    mut size: usize,
    mut ps: Ptr<__mbstate_t_struct>,
) -> usize {
    let mut next: Ptr<i32> = (from.read());
    let mut count: usize = 0_usize;
    'loop_: while (characters > 0_usize) {
        let bytes: Value<Box<[i8]>> =
            Rc::new(RefCell::new((0..8).map(|_| 0_i8).collect::<Box<[i8]>>()));
        let mut length: usize = ({ wcrtomb_2(bytes.decay(), (next.read()), (ps).clone()) });
        if (length == (-1_i32 as usize)) {
            if (!((to).is_null())) {
                from.write((next).clone());
            }
            return (-1_i32 as usize);
        }
        if (!((to).is_null())) {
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
    if (!((to).is_null())) {
        from.write((next).clone());
    }
    return count;
}
pub fn wcsrtombs_8(
    mut to: Ptr<i8>,
    mut from: Ptr<Ptr<i32>>,
    mut size: usize,
    mut ps: Ptr<__mbstate_t_struct>,
) -> usize {
    return ({ wcsnrtombs_7(to, from, (-1_i32 as usize), size, ps) });
}
pub fn wcscoll_9(mut a: Ptr<i32>, mut b: Ptr<i32>) -> i32 {
    return libcc2rs::c_wcscmp(((a).clone()), ((b).clone()));
}
pub fn wcsxfrm_10(mut to: Ptr<i32>, mut from: Ptr<i32>, mut size: usize) -> usize {
    let mut length: usize = libcc2rs::wide(&(from)).len();
    if (length < size) {
        libcc2rs::c_wcscpy(((to).clone()), ((from).clone()));
    }
    return length;
}
pub fn getwc_11(mut file: Ptr<CFile>) -> u32 {
    return libcc2rs::c_fgetwc(((file).clone()));
}
pub fn fgetws_12(mut to: Ptr<i32>, mut size: i32, mut file: Ptr<CFile>) -> Ptr<i32> {
    let mut count: i32 = 0;
    'loop_: while (count < (size - 1)) {
        let mut c: u32 = libcc2rs::c_fgetwc(((file).clone()));
        if (c == (4294967295_u32)) {
            if ((count == 0) || ((file).with(|__f| __f.err) as i32 != 0)) {
                return Ptr::<i32>::null();
            }
            break;
        }
        elem!(to, count).write((c as i32));
        count.prefix_inc();
        if (c == ((10 as i32) as u32)) {
            break;
        }
    }
    if (size <= 0) {
        return Ptr::<i32>::null();
    }
    elem!(to, count).write((0 as i32));
    return to;
}
pub fn __cpp2rust_narrow_13(mut from: Ptr<i32>) -> Ptr<i8> {
    let next: Value<Ptr<i32>> = Rc::new(RefCell::new((from).clone()));
    let state: Value<__mbstate_t_struct> = Rc::new(RefCell::new(__mbstate_t_struct {
        __count: 0,
        __value: 0_u32,
    }));
    let mut size: usize = ({
        wcsrtombs_8(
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
        wcsrtombs_8(
            (to).clone(),
            (next.as_pointer()),
            (size).wrapping_add(1_usize),
            (state.as_pointer()),
        )
    });
    return to;
}
pub fn vswprintf_14(
    mut to: Ptr<i32>,
    mut size: usize,
    mut format: Ptr<i32>,
    args: Ptr<VaArg>,
) -> i32 {
    let args: Value<Ptr<VaArg>> = Rc::new(RefCell::new(args));
    let mut narrow: Ptr<i8> = ({ __cpp2rust_narrow_13((format).clone()) });
    if ((narrow).is_null()) {
        return -1_i32;
    }
    let copy: Value<Ptr<VaArg>> = Rc::new(RefCell::new(Ptr::<VaArg>::default()));
    (*copy.borrow_mut()) = (*args.borrow_mut()).clone();
    let mut length: i32 = libcc2rs::c_vsnprintf(
        (Ptr::<i8>::null()),
        (0_usize),
        ((narrow).clone()),
        ({ (*copy.borrow()).clone() }),
    );
    let mut count: i32 = -1_i32;
    if (length >= 0) {
        let mut bytes: Ptr<i8> =
            libcc2rs::c_malloc(((length as usize).wrapping_add(1_usize))).reinterpret_cast::<i8>();
        libcc2rs::c_vsnprintf(
            ((bytes).clone()),
            ((length as usize).wrapping_add(1_usize)),
            ((narrow).clone()),
            ({ (*args.borrow()).clone() }),
        );
        let next: Value<Ptr<i8>> = Rc::new(RefCell::new((bytes).clone()));
        let state: Value<__mbstate_t_struct> = Rc::new(RefCell::new(__mbstate_t_struct {
            __count: 0,
            __value: 0_u32,
        }));
        count = (({
            mbsrtowcs_5(
                (to).clone(),
                (next.as_pointer()),
                size,
                (state.as_pointer()),
            )
        }) as i32);
        if (!((*next.borrow()).is_null())) {
            if (size > 0_usize) {
                elem!(to, (size).wrapping_sub(1_usize)).write((0 as i32));
            }
            count = -1_i32;
        }
        libcc2rs::c_free(((bytes).to_any()));
    }
    libcc2rs::c_free(((narrow).to_any()));
    return count;
}
pub fn vfwscanf_15(mut file: Ptr<CFile>, mut format: Ptr<i32>, args: Ptr<VaArg>) -> i32 {
    let args: Value<Ptr<VaArg>> = Rc::new(RefCell::new(args));
    let mut narrow: Ptr<i8> = ({ __cpp2rust_narrow_13((format).clone()) });
    let mut count: i32 = if ((narrow).is_null()) {
        -1_i32
    } else {
        libcc2rs::c_vfscanf(
            ((file).clone()),
            ((narrow).clone()),
            ({ (*args.borrow()).clone() }),
        )
    };
    libcc2rs::c_free(((narrow).to_any()));
    return count;
}
pub fn fwscanf_16(mut file: Ptr<CFile>, format: Ptr<i32>, __args: Box<[VaArg]>) -> i32 {
    let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args.into()));
    let format: Value<Ptr<i32>> = Rc::new(RefCell::new(format));
    let args: Value<Ptr<VaArg>> = Rc::new(RefCell::new(Ptr::<VaArg>::default()));
    (*args.borrow_mut()) = __args.decay();
    let mut count: i32 = ({
        vfwscanf_15((file).clone(), { (*format.borrow()).clone() }, {
            (*args.borrow()).clone()
        })
    });
    return count;
}
pub fn wcpcpy_17(mut to: Ptr<i32>, mut from: Ptr<i32>) -> Ptr<i32> {
    return libcc2rs::c_wcscpy(((to).clone()), ((from).clone()))
        .offset((libcc2rs::wide(&(from)).len()) as isize);
}
pub fn wcwidth_18(mut c: i32) -> i32 {
    return libcc2rs::c_api::wcwidth((c));
}
pub fn wcswidth_19(mut string: Ptr<i32>, mut size: usize) -> i32 {
    let mut width: i32 = 0;
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i < size) && ((elem!(string, i).read()) != (0 as i32))) {
            'for_body: {
                let mut columns: i32 = ({ wcwidth_18((elem!(string, i).read())) });
                if (columns < 0) {
                    return -1_i32;
                }
                width += columns;
            }
            i.prefix_inc();
        }
    }
    return width;
}
pub fn print_20(mut to: Ptr<i32>, mut size: usize, format: Ptr<i32>, __args: Box<[VaArg]>) -> i32 {
    let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args.into()));
    let format: Value<Ptr<i32>> = Rc::new(RefCell::new(format));
    let args: Value<Ptr<VaArg>> = Rc::new(RefCell::new(Ptr::<VaArg>::default()));
    (*args.borrow_mut()) = __args.decay();
    let mut count: i32 = ({
        vswprintf_14((to).clone(), size, { (*format.borrow()).clone() }, {
            (*args.borrow()).clone()
        })
    });
    return count;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    libcc2rs::c_setlocale((6), (Ptr::<i8>::from_string_literal(b"C.UTF-8")));
    let mut file: Ptr<CFile> = libcc2rs::c_tmpfile();
    libcc2rs::c_fputws(
        (Ptr::<i32>::from_string_literal(&[
            102 as i32,
            105 as i32,
            114 as i32,
            115 as i32,
            116 as i32,
            32 as i32,
            233 as i32,
            8364 as i32,
            10 as i32,
            0 as i32,
        ])),
        ((file).clone()),
    );
    libcc2rs::c_fwprintf(
        ((file).clone()),
        (Ptr::<i32>::from_string_literal(&[
            37 as i32, 100 as i32, 32 as i32, 37 as i32, 108 as i32, 115 as i32, 10 as i32,
            0 as i32,
        ])),
        &Box::<[VaArg]>::from([
            (42).into(),
            (Ptr::<i32>::from_string_literal(&[
                119 as i32, 239 as i32, 100 as i32, 101 as i32, 0 as i32,
            ]))
            .into(),
        ]),
    );
    (file).with_mut(|__f| __f.rewind());
    let mut c: u32 = libcc2rs::c_fgetwc(((file).clone()));
    printf!(b"%d ", (c as i32));
    libcc2rs::c_ungetwc((c), ((file).clone()));
    let line: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..32).map(|_| 0_i32).collect::<Box<[i32]>>()));
    printf!(
        b"%d ",
        (({ ({ fgetws_12(line.decay(), 32, (file).clone(),) }) } == { line.decay() }) as i32)
    );
    printf!(
        b"%zu %x %x\n",
        libcc2rs::wide(&(line.decay())).len(),
        ((*line.borrow())[(6) as usize] as u32),
        ((*line.borrow())[(7) as usize] as u32)
    );
    let number: Value<i32> = Rc::new(RefCell::new(0));
    let word: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..16).map(|_| 0_i32).collect::<Box<[i32]>>()));
    printf!(
        b"%d ",
        ({
            fwscanf_16(
                (file).clone(),
                Ptr::<i32>::from_string_literal(&[
                    37 as i32, 100 as i32, 32 as i32, 37 as i32, 108 as i32, 115 as i32, 0 as i32,
                ]),
                Box::new([(number.as_pointer()).into(), (word.decay()).into()]),
            )
        })
    );
    printf!(b"%d %ls\n", (*number.borrow()), word.decay());
    printf!(
        b"%d %d\n",
        ((({ getwc_11((file).clone(),) }) == ((10 as i32) as u32)) as i32),
        ((({ getwc_11((file).clone(),) }) == (4294967295_u32)) as i32)
    );
    libcc2rs::c_fclose(((file).clone()));
    let text: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..16).map(|_| 0_i32).collect::<Box<[i32]>>()));
    printf!(
        b"%d ",
        ({
            print_20(
                text.decay(),
                16_usize,
                Ptr::<i32>::from_string_literal(&[
                    37 as i32, 108 as i32, 115 as i32, 45 as i32, 37 as i32, 48 as i32, 53 as i32,
                    100 as i32, 0 as i32,
                ]),
                Box::new([
                    (Ptr::<i32>::from_string_literal(&[8364 as i32, 0 as i32])).into(),
                    (7).into(),
                ]),
            )
        })
    );
    printf!(
        b"%ls %d\n",
        text.decay(),
        ({
            print_20(
                text.decay(),
                4_usize,
                Ptr::<i32>::from_string_literal(&[37 as i32, 100 as i32, 0 as i32]),
                Box::new([(123456).into()]),
            )
        })
    );
    let from: Value<Ptr<i32>> = Rc::new(RefCell::new(Ptr::<i32>::from_string_literal(&[
        97 as i32,
        8364 as i32,
        98 as i32,
        0 as i32,
    ])));
    let bytes: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..4).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let state: Value<__mbstate_t_struct> = <Value<__mbstate_t_struct>>::default();
    {
        let mut __tmp_1 = { (state.as_pointer()).to_any() };
        (__tmp_1).memset((0) as u8, (8usize));
        ((__tmp_1).clone())
    };
    let mut length: usize = ({
        wcsnrtombs_7(
            bytes.decay(),
            (from.as_pointer()),
            3_usize,
            4_usize,
            (state.as_pointer()),
        )
    });
    printf!(b"%zu %d\n", length, (((*from.borrow()).read()) as i32));
    printf!(
        b"%d %d\n",
        ((({
            wcscoll_9(
                Ptr::<i32>::from_string_literal(&[97 as i32, 0 as i32]),
                Ptr::<i32>::from_string_literal(&[98 as i32, 0 as i32]),
            )
        }) < 0) as i32),
        ({
            wcswidth_19(
                Ptr::<i32>::from_string_literal(&[97 as i32, 19968 as i32, 0 as i32]),
                2_usize,
            )
        })
    );
    let copy: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..8).map(|_| 0_i32).collect::<Box<[i32]>>()));
    printf!(
        b"%td %zu\n",
        (({
            wcpcpy_17(
                copy.decay(),
                Ptr::<i32>::from_string_literal(&[97 as i32, 98 as i32, 99 as i32, 0 as i32]),
            )
        }) - copy.decay()) as i64,
        ({
            wcsxfrm_10(
                copy.decay(),
                Ptr::<i32>::from_string_literal(&[120 as i32, 121 as i32, 122 as i32, 0 as i32]),
                8_usize,
            )
        })
    );
    return 0;
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
