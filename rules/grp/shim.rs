// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::cpp2rust_errno;
use crate::{
    ByteRepr, CopyConstructible, DefaultConstructible, MoveConstructible, Ptr, Record, Swappable,
    TriviallyCopyable, TriviallyDefaultConstructible, ZeroInitialization,
};
use std::mem::{offset_of, size_of};

#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    DefaultConstructible,
    TriviallyDefaultConstructible,
    CopyConstructible,
    MoveConstructible,
    Swappable,
    TriviallyCopyable,
)]
#[byte_size(size_of::<::libc::group>())]
pub struct Group {
    #[offset(offset_of!(::libc::group, gr_name))]
    pub gr_name: Ptr<i8>,
    #[offset(offset_of!(::libc::group, gr_passwd))]
    pub gr_passwd: Ptr<i8>,
    #[offset(offset_of!(::libc::group, gr_gid))]
    pub gr_gid: u32,
    #[offset(offset_of!(::libc::group, gr_mem))]
    pub gr_mem: Ptr<Ptr<i8>>,
}

impl ByteRepr for ::libc::group {}

crate::constructor::impl_trivial_copy_move!(::libc::group,);

crate::constructor::impl_default_by_zeroed!(::libc::group,);

pub fn c_getgr(group: nix::Result<Option<nix::unistd::Group>>) -> Ptr<Group> {
    match group {
        Ok(Some(group)) => {
            let members = group
                .mem
                .iter()
                .map(|name| Ptr::alloc_c_str(name.as_bytes()));
            Ptr::alloc(Group {
                gr_name: Ptr::alloc_c_str(group.name.as_bytes()),
                gr_passwd: Ptr::alloc_c_str(group.passwd.as_bytes()),
                gr_gid: group.gid.as_raw(),
                gr_mem: Ptr::alloc_array(members.chain([Ptr::null()]).collect()),
            })
        }
        Ok(None) => Ptr::null(),
        Err(error) => {
            cpp2rust_errno().write(error as i32);
            Ptr::null()
        }
    }
}

pub fn c_getgrgid(gid: u32) -> Ptr<Group> {
    c_getgr(nix::unistd::Group::from_gid(gid.into()))
}

pub fn c_getgrnam(name: Ptr<i8>) -> Ptr<Group> {
    let name = String::from_utf8_lossy(&name.to_c_u8_bytes()).into_owned();
    c_getgr(nix::unistd::Group::from_name(&name))
}

fn getgr_r(
    group: nix::Result<Option<nix::unistd::Group>>,
    to: Ptr<Group>,
    buffer: Ptr<i8>,
    size: usize,
    result: Ptr<Ptr<Group>>,
) -> i32 {
    result.write(Ptr::null());
    let group = match group {
        Ok(Some(group)) => group,
        Ok(None) => return 0,
        Err(error) => return error as i32,
    };
    // The array of the members is at the start of the buffer.
    let array: Ptr<Ptr<i8>> = buffer.reinterpret_cast();
    let count = group.mem.len();
    let size_of_array = (count + 1) * size_of::<*const u8>();
    let mut strings = vec![group.name.as_bytes(), group.passwd.as_bytes()];
    strings.extend(group.mem.iter().map(|name| name.as_bytes()));
    let strings = size
        .checked_sub(size_of_array)
        .and_then(|size| crate::strings_in_buffer(&strings, &buffer.offset(size_of_array), size));
    let Some(strings) = strings else {
        return libc::ERANGE;
    };
    for (i, member) in strings[2..].iter().enumerate() {
        array.offset(i).write(member.clone());
    }
    array.offset(count).write(Ptr::null());
    to.write(Group {
        gr_name: strings[0].clone(),
        gr_passwd: strings[1].clone(),
        gr_gid: group.gid.as_raw(),
        gr_mem: array,
    });
    result.write(to);
    0
}

pub fn c_getgrgid_r(
    gid: u32,
    group: Ptr<Group>,
    buffer: Ptr<i8>,
    size: usize,
    result: Ptr<Ptr<Group>>,
) -> i32 {
    let found = nix::unistd::Group::from_gid(gid.into());
    getgr_r(found, group, buffer, size, result)
}

pub fn c_getgrnam_r(
    name: Ptr<i8>,
    group: Ptr<Group>,
    buffer: Ptr<i8>,
    size: usize,
    result: Ptr<Ptr<Group>>,
) -> i32 {
    let name = String::from_utf8_lossy(&name.to_c_u8_bytes()).into_owned();
    let found = nix::unistd::Group::from_name(&name);
    getgr_r(found, group, buffer, size, result)
}

pub fn c_getgrent() -> Ptr<Group> {
    let group = crate::with_foreign_errno(|| unsafe {
        let group = libc::getgrent();
        (!group.is_null()).then(|| nix::unistd::Group::from(&*group))
    });
    c_getgr(Ok(group))
}
