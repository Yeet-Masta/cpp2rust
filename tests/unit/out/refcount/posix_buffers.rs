extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(56)]
pub struct msghdr {
    #[offset(0)]
    #[byte_size(8)]
    pub msg_name: AnyPtr,
    #[offset(8)]
    pub msg_namelen: libc::socklen_t,
    #[offset(16)]
    #[byte_size(8)]
    pub msg_iov: Ptr<libcc2rs::Iovec>,
    #[offset(24)]
    pub msg_iovlen: usize,
    #[offset(32)]
    #[byte_size(8)]
    pub msg_control: AnyPtr,
    #[offset(40)]
    pub msg_controllen: usize,
    #[offset(48)]
    pub msg_flags: i32,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct cmsghdr {
    #[offset(0)]
    pub cmsg_len: usize,
    #[offset(8)]
    pub cmsg_level: i32,
    #[offset(12)]
    pub cmsg_type: i32,
    #[offset(16)]
    #[byte_size(0)]
    #[array_len(0)]
    pub __cmsg_data: Box<[u8]>,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(64)]
pub struct mmsghdr {
    #[offset(0)]
    #[byte_size(56)]
    pub msg_hdr: msghdr,
    #[offset(56)]
    pub msg_len: u32,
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
#[derive(VaArg, FnPtrArg, Trivial, Record, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_0 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_0 {
    pub fn ru_maxrss(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
    pub fn __ru_maxrss_word(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
}
#[derive(VaArg, FnPtrArg, Trivial, Record, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_1 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_1 {
    pub fn ru_ixrss(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
    pub fn __ru_ixrss_word(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
}
#[derive(VaArg, FnPtrArg, Trivial, Record, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_2 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_2 {
    pub fn ru_idrss(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
    pub fn __ru_idrss_word(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
}
#[derive(VaArg, FnPtrArg, Trivial, Record, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_3 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_3 {
    pub fn ru_isrss(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
    pub fn __ru_isrss_word(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
}
#[derive(VaArg, FnPtrArg, Trivial, Record, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_4 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_4 {
    pub fn ru_minflt(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
    pub fn __ru_minflt_word(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
}
#[derive(VaArg, FnPtrArg, Trivial, Record, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_5 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_5 {
    pub fn ru_majflt(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
    pub fn __ru_majflt_word(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
}
#[derive(VaArg, FnPtrArg, Trivial, Record, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_6 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_6 {
    pub fn ru_nswap(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
    pub fn __ru_nswap_word(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
}
#[derive(VaArg, FnPtrArg, Trivial, Record, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_7 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_7 {
    pub fn ru_inblock(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
    pub fn __ru_inblock_word(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
}
#[derive(VaArg, FnPtrArg, Trivial, Record, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_8 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_8 {
    pub fn ru_oublock(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
    pub fn __ru_oublock_word(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
}
#[derive(VaArg, FnPtrArg, Trivial, Record, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_9 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_9 {
    pub fn ru_msgsnd(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
    pub fn __ru_msgsnd_word(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
}
#[derive(VaArg, FnPtrArg, Trivial, Record, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_10 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_10 {
    pub fn ru_msgrcv(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
    pub fn __ru_msgrcv_word(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
}
#[derive(VaArg, FnPtrArg, Trivial, Record, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_11 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_11 {
    pub fn ru_nsignals(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
    pub fn __ru_nsignals_word(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
}
#[derive(VaArg, FnPtrArg, Trivial, Record, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_12 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_12 {
    pub fn ru_nvcsw(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
    pub fn __ru_nvcsw_word(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
}
#[derive(VaArg, FnPtrArg, Trivial, Record, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_13 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_13 {
    pub fn ru_nivcsw(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
    pub fn __ru_nivcsw_word(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(144)]
pub struct rusage {
    #[offset(0)]
    #[byte_size(16)]
    pub ru_utime: libcc2rs::Timeval,
    #[offset(16)]
    #[byte_size(16)]
    pub ru_stime: libcc2rs::Timeval,
    #[offset(32)]
    #[byte_size(8)]
    pub anon_0: anon_0,
    #[offset(40)]
    #[byte_size(8)]
    pub anon_1: anon_1,
    #[offset(48)]
    #[byte_size(8)]
    pub anon_2: anon_2,
    #[offset(56)]
    #[byte_size(8)]
    pub anon_3: anon_3,
    #[offset(64)]
    #[byte_size(8)]
    pub anon_4: anon_4,
    #[offset(72)]
    #[byte_size(8)]
    pub anon_5: anon_5,
    #[offset(80)]
    #[byte_size(8)]
    pub anon_6: anon_6,
    #[offset(88)]
    #[byte_size(8)]
    pub anon_7: anon_7,
    #[offset(96)]
    #[byte_size(8)]
    pub anon_8: anon_8,
    #[offset(104)]
    #[byte_size(8)]
    pub anon_9: anon_9,
    #[offset(112)]
    #[byte_size(8)]
    pub anon_10: anon_10,
    #[offset(120)]
    #[byte_size(8)]
    pub anon_11: anon_11,
    #[offset(128)]
    #[byte_size(8)]
    pub anon_12: anon_12,
    #[offset(136)]
    #[byte_size(8)]
    pub anon_13: anon_13,
}
libcc2rs::shared_static!(
    pub static files_14: Value<i32> = Rc::new(RefCell::new(0_i32));
);
libcc2rs::shared_static!(
    pub static directories_15: Value<i32> = Rc::new(RefCell::new(0_i32));
);
libcc2rs::shared_static!(
    pub static deepest_16: Value<i32> = Rc::new(RefCell::new(0_i32));
);
libcc2rs::shared_static!(
    pub static sizes_17: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn visit_18(
    mut path: Ptr<i8>,
    mut st: Ptr<libcc2rs::Stat>,
    mut kind: i32,
    mut at: Ptr<Ftw>,
) -> i32 {
    if (kind == (0_i32)) {
        (*files_14.with(Value::clone).borrow_mut()).postfix_inc();
        sizes_17.with(|rc| {
            *rc.borrow_mut() += ({ (st.with(|__s| __s.st_size) as i32) } * {
                (if (((elem!(path, at.with(|__s| __s.base)).read()) as i32) == ('a' as i32)) {
                    1
                } else {
                    100
                })
            })
        });
    } else {
        (*directories_15.with(Value::clone).borrow_mut()).postfix_inc();
    }
    if ({ at.with(|__s| __s.level) } > { deepest_16.with(|rc| *rc.borrow()) }) {
        deepest_16.with(|rc| *rc.borrow_mut() = at.with(|__s| __s.level));
    }
    return 0;
}
pub fn count_files_19(mut path: Ptr<i8>, mut st: Ptr<libcc2rs::Stat>, mut kind: i32) -> i32 {
    return if ((kind == (0_i32))
        && ((*(*files_14.with(Value::clone).borrow_mut()).prefix_inc()) == 2))
    {
        7
    } else {
        0
    };
}
pub fn write_file_20(mut path: Ptr<i8>, mut text: Ptr<i8>) {
    let mut f: Ptr<CFile> = match CFile::open(
        &(path).to_c_u8_bytes(),
        &(Ptr::<i8>::from_string_literal(b"w")).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    match (text).with_c_bytes(|__bytes| (f).write_stream(__bytes) == __bytes.len()) {
        true => 0,
        false => -1,
    };
    libcc2rs::c_fclose(((f).clone()));
}
pub fn numbers_21() {
    let seed: Value<Box<[u16]>> = Rc::new(RefCell::new(Box::<[_]>::from([1_u16, 2_u16, 3_u16])));
    let mut a: f64 = ({ erand48_foreign(seed.decay()) });
    let mut b: i64 = ({ nrand48_foreign(seed.decay()) });
    let mut c: i64 = ({ jrand48_foreign(seed.decay()) });
    printf!(
        b"%.6f %ld %ld %d\n",
        a,
        b,
        c,
        ((*seed.borrow())[(0) as usize] as i32)
    );
    let params: Value<Box<[u16]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        1_u16, 2_u16, 3_u16, 4_u16, 5_u16, 6_u16, 7_u16,
    ])));
    ({ lcong48_foreign(params.decay()) });
    printf!(b"%ld\n", libcc2rs::c_lrand48());
    let s: Value<f64> = Rc::new(RefCell::new(0_f64));
    let k: Value<f64> = Rc::new(RefCell::new(0_f64));
    ({ sincos_foreign(0.5_f64, (s.as_pointer()), (k.as_pointer())) });
    let sign: Value<i32> = Rc::new(RefCell::new(0_i32));
    let mut g: f64 = ({ lgamma_r_foreign(-0.5_f64, (sign.as_pointer())) });
    printf!(
        b"%.6f %.6f %.6f %d %d\n",
        (*s.borrow()),
        (*k.borrow()),
        g,
        (*sign.borrow()),
        ({ finite_foreign(1_f64,) })
    );
    let load: Value<Box<[f64]>> =
        Rc::new(RefCell::new((0..3).map(|_| 0_f64).collect::<Box<[f64]>>()));
    printf!(b"%d\n", ({ getloadavg_foreign(load.decay(), 3,) }));
    printf!(b"%s\n", ({ l64a_foreign(123456_i64,) }));
}
pub fn strings_22() {
    let text: Value<Box<[i8]>> = Rc::new(RefCell::new(i8::array_from_literal(b"swap-them-all!\0")));
    let out: Value<Box<[i8]>> = Rc::new(RefCell::new(Box::<[_]>::from([0_i8; 16])));
    ({ swab_foreign((text.decay()).to_any(), (out.decay()).to_any(), 14_isize) });
    printf!(b"%s\n", out.decay());
    printf!(
        b"%s %s\n",
        ({ index_foreign(text.decay(), ('-' as i32),) }),
        ({ rindex_foreign(text.decay(), ('-' as i32),) })
    );
    ({ index_foreign(text.decay(), ('-' as i32)) }).write((('+' as i32) as i8));
    printf!(
        b"%s %d\n",
        text.decay(),
        ((({ index_foreign(text.decay(), ('?' as i32),) }).is_null()) as i32)
    );
    let mut cd: AnyPtr = libcc2rs::c_iconv_open(
        (Ptr::<i8>::from_string_literal(b"UTF-16LE")),
        (Ptr::<i8>::from_string_literal(b"UTF-8")),
    );
    let in_: Value<Box<[i8]>> = Rc::new(RefCell::new(i8::array_from_literal(b"h\xc3\xa9!\0")));
    let wide: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..16).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let from: Value<Ptr<i8>> = Rc::new(RefCell::new(in_.decay()));
    let to: Value<Ptr<i8>> = Rc::new(RefCell::new(wide.decay()));
    let left: Value<usize> = Rc::new(RefCell::new((in_.decay()).to_c_string_iterator().count()));
    let room: Value<usize> = Rc::new(RefCell::new(::std::mem::size_of::<[i8; 16]>()));
    let mut n: usize = libcc2rs::c_iconv(
        ((cd).clone()),
        (from.as_pointer()),
        (left.as_pointer()),
        (to.as_pointer()),
        (room.as_pointer()),
    );
    printf!(
        b"%zu %zu %zu %d %d\n",
        n,
        (*left.borrow()),
        (*room.borrow()),
        ((((*from.borrow()).clone() - in_.decay()) as i64) as i32),
        ((((*to.borrow()).clone() - wide.decay()) as i64) as i32)
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i < 6) {
            'for_body: {
                printf!(b"%02x ", (((*wide.borrow())[(i) as usize] as i32) & 255));
            }
            i.prefix_inc();
        }
    }
    printf!(b"%d\n", libcc2rs::c_iconv_close(((cd).clone())));
    printf!(
        b"%d\n",
        ((libcc2rs::c_iconv_open(
            (Ptr::<i8>::from_string_literal(b"no-such-set")),
            (Ptr::<i8>::from_string_literal(b"UTF-8"))
        ) == <AnyPtr>::from_int((-1_i32) as usize)) as i32)
    );
}
pub fn network_23() {
    let a: Value<libcc2rs::InAddr> = Rc::new(RefCell::new(Default::default()));
    printf!(
        b"%d ",
        ({
            inet_aton_foreign(
                Ptr::<i8>::from_string_literal(b"10.1.2.3"),
                (a.as_pointer()),
            )
        })
    );
    printf!(
        b"%s\n",
        ({
            Ptr::<i8>::alloc_c_str(
                std::net::Ipv4Addr::from(u32::from_be((*a.borrow()).s_addr))
                    .to_string()
                    .as_bytes(),
            )
        })
    );
    let name: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..16).map(|_| 0_i8).collect::<Box<[i8]>>()));
    printf!(
        b"%s %s\n",
        ({ if_indextoname_foreign(1_u32, name.decay(),) }),
        name.decay()
    );
    printf!(b"%s\n", ({ gai_strerror_foreign(-2_i32,) }));
    let sa: Value<libcc2rs::SockaddrIn> = Rc::new(RefCell::new(Default::default()));
    {
        let mut __tmp_0 = { (sa.as_pointer()).to_any() };
        (__tmp_0).memset((0) as u8, (16usize));
        ((__tmp_0).clone())
    };
    (*sa.borrow_mut()).sin_family = 2_u16;
    (*sa.borrow_mut()).sin_port = ((u16::to_be((8080_u16))) as ::libc::in_port_t);
    (*sa.borrow_mut()).sin_addr = (*a.borrow()).clone();
    let host: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..64).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let service: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..16).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let mut e: i32 = ({
        getnameinfo_foreign(
            (sa.as_pointer()).reinterpret_cast::<libcc2rs::Sockaddr>(),
            (16usize as libc::socklen_t),
            host.decay(),
            (::std::mem::size_of::<[i8; 64]>() as libc::socklen_t),
            service.decay(),
            (::std::mem::size_of::<[i8; 16]>() as libc::socklen_t),
            (1 | 2),
        )
    });
    printf!(b"%d %s %s\n", e, host.decay(), service.decay());
    let mut h: Ptr<Hostent> =
        libcc2rs::c_gethostbyname((Ptr::<i8>::from_string_literal(b"127.0.0.1")));
    printf!(
        b"%s %d %d\n",
        h.with(|__s| __s.h_name.clone()),
        h.with(|__s| __s.h_length),
        (((elem!(h.with(|__s| __s.h_addr_list.clone()), 1).read()).is_null()) as i32)
    );
    {
        let mut __tmp_1 = { (a.as_pointer()).to_any() };
        (__tmp_1).memcpy(
            &((elem!(h.with(|__s| __s.h_addr_list.clone()), 0).read()).to_any()),
            (h.with(|__s| __s.h_length) as usize),
        );
        ((__tmp_1).clone())
    };
    printf!(
        b"%s\n",
        ({
            Ptr::<i8>::alloc_c_str(
                std::net::Ipv4Addr::from(u32::from_be((*a.borrow()).s_addr))
                    .to_string()
                    .as_bytes(),
            )
        })
    );
}
pub fn files_and_ids_24() {
    let dir: Value<Box<[i8]>> = Rc::new(RefCell::new(i8::array_from_literal(b"/tmp/gn1-XXXXXX\0")));
    libcc2rs::c_mkdtemp((dir.decay()));
    let path: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..64).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let other: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..64).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let link: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..64).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let buf: Value<Box<[i8]>> = Rc::new(RefCell::new((0..64).map(|_| 0_i8).collect::<Box<[i8]>>()));
    {
        let mut __tmp_2 = { path.decay() };
        let __b = (Ptr::<i8>::from_string_literal(b"%s/a")).with_c_bytes(|__fmt| {
            libcc2rs::format_c(__fmt, &Box::<[VaArg]>::from([(dir.decay()).into()]))
        });
        if (::std::mem::size_of::<[i8; 64]>()) > 0 {
            let __n = ::std::cmp::min(__b.len(), (::std::mem::size_of::<[i8; 64]>()) - 1);
            (__tmp_2).write_c_bytes(&__b[..__n]);
            elem!((__tmp_2), __n).write(0);
        }
        __b.len() as i32
    };
    ({
        write_file_20(
            path.decay(),
            Ptr::<i8>::from_string_literal(b"hello, world"),
        )
    });
    {
        let mut __tmp_3 = { other.decay() };
        let __b = (Ptr::<i8>::from_string_literal(b"%s/d")).with_c_bytes(|__fmt| {
            libcc2rs::format_c(__fmt, &Box::<[VaArg]>::from([(dir.decay()).into()]))
        });
        if (::std::mem::size_of::<[i8; 64]>()) > 0 {
            let __n = ::std::cmp::min(__b.len(), (::std::mem::size_of::<[i8; 64]>()) - 1);
            (__tmp_3).write_c_bytes(&__b[..__n]);
            elem!((__tmp_3), __n).write(0);
        }
        __b.len() as i32
    };
    match (other.decay()).with_c_bytes(|__path| {
        nix::unistd::mkdir(__path, nix::sys::stat::Mode::from_bits_truncate((448_u32)))
    }) {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    };
    {
        let mut __tmp_4 = { other.decay() };
        let __b = (Ptr::<i8>::from_string_literal(b"%s/d/b")).with_c_bytes(|__fmt| {
            libcc2rs::format_c(__fmt, &Box::<[VaArg]>::from([(dir.decay()).into()]))
        });
        if (::std::mem::size_of::<[i8; 64]>()) > 0 {
            let __n = ::std::cmp::min(__b.len(), (::std::mem::size_of::<[i8; 64]>()) - 1);
            (__tmp_4).write_c_bytes(&__b[..__n]);
            elem!((__tmp_4), __n).write(0);
        }
        __b.len() as i32
    };
    ({ write_file_20(other.decay(), Ptr::<i8>::from_string_literal(b"bb")) });
    libcc2rs::c_nftw(
        (dir.decay()),
        (FnPtr::<fn(Ptr<i8>, Ptr<libcc2rs::Stat>, i32, Ptr<Ftw>) -> i32>::new(visit_18)),
        (8),
        (1_i32),
    );
    printf!(
        b"%d %d %d %d\n",
        files_14.with(|rc| *rc.borrow()),
        directories_15.with(|rc| *rc.borrow()),
        deepest_16.with(|rc| *rc.borrow()),
        sizes_17.with(|rc| *rc.borrow())
    );
    files_14.with(|rc| *rc.borrow_mut() = 0);
    printf!(
        b"%d\n",
        libcc2rs::c_ftw(
            (dir.decay()),
            (FnPtr::<fn(Ptr<i8>, Ptr<libcc2rs::Stat>, i32) -> i32>::new(count_files_19)),
            (8)
        )
    );
    let mut from: i32 = libcc2rs::c_openat(
        ::libc::AT_FDCWD,
        (path.decay()),
        (::libc::O_RDONLY),
        &Box::<[VaArg]>::from([]),
    );
    let mut to: i32 = libcc2rs::c_openat(
        ::libc::AT_FDCWD,
        (other.decay()),
        (::libc::O_RDWR | ::libc::O_TRUNC),
        &Box::<[VaArg]>::from([]),
    );
    let at: Value<::libc::off_t> = Rc::new(RefCell::new((7 as ::libc::off_t)));
    printf!(
        b"%zd %d\n",
        ({ sendfile_foreign(to, from, (at.as_pointer()), 100_usize,) }),
        ((*at.borrow()) as i32)
    );
    let in_: Value<i64> = Rc::new(RefCell::new(0_i64));
    printf!(
        b"%zd %d\n",
        ({
            copy_file_range_foreign(
                from,
                (in_.as_pointer()),
                to,
                Ptr::<i64>::null(),
                5_usize,
                0_u32,
            )
        }),
        ((*in_.borrow()) as i32)
    );
    printf!(
        b"%.*s\n",
        ((libcc2rs::c_pread(
            (to),
            ((buf.decay()).to_any()),
            (::std::mem::size_of::<[i8; 64]>()),
            (0 as ::libc::off_t)
        )) as i32),
        buf.decay()
    );
    FdRegistry::close((from));
    FdRegistry::close((to));
    {
        let mut __tmp_5 = { link.decay() };
        let __b = (Ptr::<i8>::from_string_literal(b"%s/l")).with_c_bytes(|__fmt| {
            libcc2rs::format_c(__fmt, &Box::<[VaArg]>::from([(dir.decay()).into()]))
        });
        if (::std::mem::size_of::<[i8; 64]>()) > 0 {
            let __n = ::std::cmp::min(__b.len(), (::std::mem::size_of::<[i8; 64]>()) - 1);
            (__tmp_5).write_c_bytes(&__b[..__n]);
            elem!((__tmp_5), __n).write(0);
        }
        __b.len() as i32
    };
    libcc2rs::c_symlink((Ptr::<i8>::from_string_literal(b"target")), (link.decay()));
    let mut n: isize = ({
        readlinkat_foreign(
            -100_i32,
            link.decay(),
            buf.decay(),
            ::std::mem::size_of::<[i8; 64]>(),
        )
    });
    printf!(b"%.*s\n", (n as i32), buf.decay());
    let mut f: Ptr<CFile> = match CFile::open(
        &(path.decay()).to_c_u8_bytes(),
        &(Ptr::<i8>::from_string_literal(b"r+")).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    libcc2rs::c_use_file(((f).clone()));
    let mut c: i32 = (f).getc();
    libcc2rs::c_fputc(('!' as i32), (libcc2rs::c_stdout()));
    libcc2rs::c_fputc((c), libcc2rs::c_stdout());
    libcc2rs::c_use_file(((f).clone()));
    let mut m: usize = libcc2rs::c_fread(
        ((buf.decay()).to_any()),
        (1_usize),
        (4_usize),
        ((f).clone()),
    );
    printf!(b" %zu %.4s\n", m, buf.decay());
    libcc2rs::c_fclose(((f).clone()));
    f = match CFile::open(
        &(path.decay()).to_c_u8_bytes(),
        &(Ptr::<i8>::from_string_literal(b"w+")).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    libcc2rs::c_use_file(((f).clone()));
    libcc2rs::c_putw((123456789), ((f).clone()));
    (f).with_mut(|__f| __f.rewind());
    printf!(b"%d\n", libcc2rs::c_getw(((f).clone())));
    libcc2rs::c_fclose(((f).clone()));
    match (path.decay()).with_c_bytes(|__path| nix::unistd::unlink(__path)) {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    };
    match (other.decay()).with_c_bytes(|__path| nix::unistd::unlink(__path)) {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    };
    match (link.decay()).with_c_bytes(|__path| nix::unistd::unlink(__path)) {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    };
    {
        let mut __tmp_6 = { other.decay() };
        let __b = (Ptr::<i8>::from_string_literal(b"%s/d")).with_c_bytes(|__fmt| {
            libcc2rs::format_c(__fmt, &Box::<[VaArg]>::from([(dir.decay()).into()]))
        });
        if (::std::mem::size_of::<[i8; 64]>()) > 0 {
            let __n = ::std::cmp::min(__b.len(), (::std::mem::size_of::<[i8; 64]>()) - 1);
            (__tmp_6).write_c_bytes(&__b[..__n]);
            elem!((__tmp_6), __n).write(0);
        }
        __b.len() as i32
    };
    match (other.decay()).with_c_os_str(|__path| ::std::fs::remove_dir(__path)) {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e.raw_os_error().unwrap_or(::libc::EIO));
            -1
        }
    };
    printf!(
        b"%d\n",
        match (dir.decay()).with_c_os_str(|__path| ::std::fs::remove_dir(__path)) {
            Ok(()) => 0,
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e.raw_os_error().unwrap_or(::libc::EIO));
                -1
            }
        }
    );
    let r: Value<::libc::uid_t> = Rc::new(RefCell::new(0 as ::libc::uid_t));
    let e: Value<::libc::uid_t> = Rc::new(RefCell::new(0 as ::libc::uid_t));
    let s: Value<::libc::uid_t> = Rc::new(RefCell::new(0 as ::libc::uid_t));
    printf!(
        b"%d %d\n",
        ({ getresuid_foreign((r.as_pointer()), (e.as_pointer()), (s.as_pointer()),) }),
        ((((*r.borrow()) == nix::unistd::getuid().as_raw())
            && ((*e.borrow()) == nix::unistd::geteuid().as_raw())) as i32)
    );
    let pw: Value<libcc2rs::Passwd> = Rc::new(RefCell::new(Default::default()));
    let found: Value<Ptr<libcc2rs::Passwd>> =
        Rc::new(RefCell::new(Ptr::<libcc2rs::Passwd>::null()));
    let big: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..1024).map(|_| 0_i8).collect::<Box<[i8]>>()));
    printf!(
        b"%d %s %d\n",
        libcc2rs::c_getpwnam_r(
            (Ptr::<i8>::from_string_literal(b"root")),
            (pw.as_pointer()),
            (big.decay()),
            (::std::mem::size_of::<[i8; 1024]>()),
            (found.as_pointer())
        ),
        (*found.borrow()).with(|__s| __s.pw_name.clone()),
        ({ (*pw.borrow()).pw_uid } as i32)
    );
    printf!(
        b"%d %d\n",
        libcc2rs::c_getpwnam_r(
            (Ptr::<i8>::from_string_literal(b"root")),
            (pw.as_pointer()),
            (big.decay()),
            (3_usize),
            (found.as_pointer())
        ),
        (((*found.borrow()).is_null()) as i32)
    );
    let gr: Value<Group> = Rc::new(RefCell::new(<Group>::zero_init()));
    let g: Value<Ptr<Group>> = Rc::new(RefCell::new(Ptr::<Group>::null()));
    printf!(
        b"%d %s %d\n",
        libcc2rs::c_getgrgid_r(
            (0_u32),
            (gr.as_pointer()),
            (big.decay()),
            (::std::mem::size_of::<[i8; 1024]>()),
            (g.as_pointer())
        ),
        (*g.borrow()).with(|__s| __s.gr_name.clone()),
        ((!(({ (*gr.borrow()).gr_mem.clone() }).is_null())) as i32)
    );
    let mut users: i32 = 0;
    ({ setpwent_foreign() });
    'loop_: while !(libcc2rs::c_getpwent()).is_null() {
        users.postfix_inc();
    }
    ({ endpwent_foreign() });
    printf!(b"%d\n", ((users > 0) as i32));
}
pub fn processes_25() {
    let mut child: i32 = libcc2rs::c_fork();
    if (child == 0) {
        libcc2rs::cpp2rust_quick_exit((3));
    }
    let status: Value<i32> = Rc::new(RefCell::new(0_i32));
    let use_: Value<rusage> = <Value<rusage>>::default();
    printf!(
        b"%d ",
        ((({ wait4_foreign(child, (status.as_pointer()), 0, (use_.as_pointer()),) }) == child)
            as i32)
    );
    printf!(
        b"%d %d\n",
        (((*status.borrow()) & 65280) >> 8),
        (((anon_0::ru_maxrss(field_ptr!(use_.as_pointer(), anon_0)).read()) > 0_i64) as i32)
    );
    let t: Value<::libc::time_t> = Rc::new(RefCell::new((86400 as ::libc::time_t)));
    let text: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..32).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let tm: Value<libcc2rs::Tm> = Rc::new(RefCell::new(Default::default()));
    printf!(
        b"%s",
        libcc2rs::c_time_text(
            libcc2rs::c_asctime(
                ({
                    let mut __tmp_7 = { (tm.as_pointer()) };
                    match jiff::Timestamp::from_second((t.as_pointer()).read()) {
                        Ok(__ts) => {
                            let __dt = __ts.to_zoned(jiff::tz::TimeZone::UTC);
                            (__tmp_7).with_mut(|__tm| *__tm = Tm::from_zoned(&__dt));
                            ((__tmp_7).clone())
                        }
                        Err(_) => {
                            libcc2rs::cpp2rust_errno().write(::libc::EOVERFLOW);
                            Ptr::null()
                        }
                    }
                })
            ),
            (text.decay())
        )
    );
    libcc2rs::c_setenv(
        (Ptr::<i8>::from_string_literal(b"TZ")),
        (Ptr::<i8>::from_string_literal(b"UTC")),
        (1),
    );
    ({ tzset_foreign() });
    printf!(
        b"%s",
        libcc2rs::c_time_text(libcc2rs::c_ctime((t.as_pointer())), (text.decay()))
    );
    libcc2rs::c_pthread_setname_np(
        (libcc2rs::thread_id()),
        (Ptr::<i8>::from_string_literal(b"worker")),
    );
    let name: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..16).map(|_| 0_i8).collect::<Box<[i8]>>()));
    printf!(
        b"%d %s\n",
        libcc2rs::c_pthread_getname_np(
            (libcc2rs::thread_id()),
            (name.decay()),
            (::std::mem::size_of::<[i8; 16]>())
        ),
        name.decay()
    );
    let tio: Value<libcc2rs::Termios> = Rc::new(RefCell::new(Default::default()));
    {
        let mut __tmp_8 = { (tio.as_pointer()).to_any() };
        (__tmp_8).memset((255) as u8, (60usize));
        ((__tmp_8).clone())
    };
    ({ cfmakeraw_foreign((tio.as_pointer())) });
    ({ cfsetispeed_foreign((tio.as_pointer()), 13_u32) });
    printf!(
        b"%d %d\n",
        ((({ (*tio.borrow()).c_lflag } & 8_u32) != 0_u32) as i32),
        ((({ cfgetispeed_foreign((tio.as_pointer()),) }) == 13_u32) as i32)
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ numbers_21() });
    ({ strings_22() });
    ({ network_23() });
    ({ files_and_ids_24() });
    ({ processes_25() });
    return 0;
}
libcc2rs::foreign_struct!(cmsghdr);
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
libcc2rs::foreign_struct!(rusage);
libcc2rs::foreign_struct!(anon_0);
libcc2rs::foreign_struct!(anon_1);
libcc2rs::foreign_struct!(anon_2);
libcc2rs::foreign_struct!(anon_3);
libcc2rs::foreign_struct!(anon_4);
libcc2rs::foreign_struct!(anon_5);
libcc2rs::foreign_struct!(anon_6);
libcc2rs::foreign_struct!(anon_7);
libcc2rs::foreign_struct!(anon_8);
libcc2rs::foreign_struct!(anon_9);
libcc2rs::foreign_struct!(anon_10);
libcc2rs::foreign_struct!(anon_11);
libcc2rs::foreign_struct!(anon_12);
libcc2rs::foreign_struct!(anon_13);
::libcc2rs::foreign_function!(erand48_foreign = erand48(a0: Ptr< u16 > , ) -> f64 );
::libcc2rs::foreign_function!(nrand48_foreign = nrand48(a0: Ptr< u16 > , ) -> i64 );
::libcc2rs::foreign_function!(jrand48_foreign = jrand48(a0: Ptr< u16 > , ) -> i64 );
::libcc2rs::foreign_function!(lcong48_foreign = lcong48(a0: Ptr< u16 > , ) -> ());
::libcc2rs::foreign_function!(sincos_foreign = sincos(a0: f64 , a1: Ptr< f64 > , a2: Ptr< f64 > , ) -> ());
::libcc2rs::foreign_function!(lgamma_r_foreign = lgamma_r(a0: f64 , a1: Ptr< i32 > , ) -> f64 );
::libcc2rs::foreign_function!(finite_foreign = finite(a0: f64 , ) -> i32 );
::libcc2rs::foreign_function!(getloadavg_foreign = getloadavg(a0: Ptr< f64 > , a1: i32 , ) -> i32 );
::libcc2rs::foreign_function!(l64a_foreign = l64a(a0: i64 , ) -> Ptr< i8 > );
::libcc2rs::foreign_function!(swab_foreign = swab(a0: AnyPtr , a1: AnyPtr , a2: isize , ) -> ());
::libcc2rs::foreign_function!(index_foreign = index(a0: Ptr< i8 > , a1: i32 , ) -> Ptr< i8 > );
::libcc2rs::foreign_function!(rindex_foreign = rindex(a0: Ptr< i8 > , a1: i32 , ) -> Ptr< i8 > );
::libcc2rs::foreign_function!(inet_aton_foreign = inet_aton(a0: Ptr< i8 > [libcc2rs::ForeignExtent::String], a1: Ptr< libcc2rs::InAddr > , ) -> i32 );
::libcc2rs::foreign_function!(if_indextoname_foreign = if_indextoname(a0: u32 , a1: Ptr< i8 > , ) -> Ptr< i8 > );
::libcc2rs::foreign_function!(gai_strerror_foreign = gai_strerror(a0: i32 , ) -> Ptr< i8 > );
::libcc2rs::foreign_function!(getnameinfo_foreign = getnameinfo(a0: Ptr< libcc2rs::Sockaddr > , a1: libc::socklen_t , a2: Ptr< i8 > , a3: libc::socklen_t , a4: Ptr< i8 > , a5: libc::socklen_t , a6: i32 , ) -> i32 );
::libcc2rs::foreign_function!(sendfile_foreign = sendfile(a0: i32 , a1: i32 , a2: Ptr< ::libc::off_t > , a3: usize , ) -> isize );
::libcc2rs::foreign_function!(copy_file_range_foreign = copy_file_range(a0: i32 , a1: Ptr< i64 > , a2: i32 , a3: Ptr< i64 > , a4: usize , a5: u32 , ) -> isize );
::libcc2rs::foreign_function!(readlinkat_foreign = readlinkat(a0: i32 , a1: Ptr< i8 > [libcc2rs::ForeignExtent::String], a2: Ptr< i8 > , a3: usize , ) -> isize );
::libcc2rs::foreign_function!(getresuid_foreign = getresuid(a0: Ptr< ::libc::uid_t > , a1: Ptr< ::libc::uid_t > , a2: Ptr< ::libc::uid_t > , ) -> i32 );
::libcc2rs::foreign_function!(setpwent_foreign = setpwent() -> ());
::libcc2rs::foreign_function!(endpwent_foreign = endpwent() -> ());
::libcc2rs::foreign_function!(wait4_foreign = wait4(a0: i32 , a1: Ptr< i32 > , a2: i32 , a3: Ptr< rusage > , ) -> i32 );
::libcc2rs::foreign_function!(tzset_foreign = tzset() -> ());
::libcc2rs::foreign_function!(cfmakeraw_foreign = cfmakeraw(a0: Ptr< libcc2rs::Termios > , ) -> ());
::libcc2rs::foreign_function!(cfsetispeed_foreign = cfsetispeed(a0: Ptr< libcc2rs::Termios > , a1: u32 , ) -> i32 );
::libcc2rs::foreign_function!(cfgetispeed_foreign = cfgetispeed(a0: Ptr< libcc2rs::Termios > , ) -> u32 );
pub fn __cpp2rust_init_globals() {
    let _ = files_14.with(|_| ());
    let _ = directories_15.with(|_| ());
    let _ = deepest_16.with(|_| ());
    let _ = sizes_17.with(|_| ());
}
