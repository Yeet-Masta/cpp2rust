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

fn next_group() -> Option<nix::unistd::Group> {
    crate::with_foreign_errno(|| unsafe {
        let group = libc::getgrent();
        (!group.is_null()).then(|| nix::unistd::Group::from(&*group))
    })
}

pub fn c_getgrent() -> Ptr<Group> {
    c_getgr(Ok(next_group()))
}

fn group_of_line(fields: &[&str]) -> Option<nix::unistd::Group> {
    let [name, passwd, gid, members] = fields else {
        return None;
    };
    Some(nix::unistd::Group {
        name: name.to_string(),
        passwd: std::ffi::CString::new(*passwd).ok()?,
        gid: gid.parse::<u32>().ok()?.into(),
        mem: members
            .split(',')
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .map(str::to_owned)
            .collect(),
    })
}

pub fn c_fgetgrent(stream: Ptr<crate::CFile>) -> Ptr<Group> {
    c_getgr(Ok(crate::next_entry(&stream, group_of_line)))
}

// These return ENOENT at the end.
pub fn c_fgetgrent_r(
    stream: Ptr<crate::CFile>,
    to: Ptr<Group>,
    buffer: Ptr<i8>,
    size: usize,
    result: Ptr<Ptr<Group>>,
) -> i32 {
    let group = crate::next_entry(&stream, group_of_line);
    let at_end = group.is_none();
    let error = getgr_r(Ok(group), to, buffer, size, result);
    if at_end { libc::ENOENT } else { error }
}

pub fn c_getgrent_r(to: Ptr<Group>, buffer: Ptr<i8>, size: usize, result: Ptr<Ptr<Group>>) -> i32 {
    let group = next_group();
    let at_end = group.is_none();
    let error = getgr_r(Ok(group), to, buffer, size, result);
    if at_end { libc::ENOENT } else { error }
}

pub fn c_putgrent(group: Ptr<Group>, stream: Ptr<crate::CFile>) -> i32 {
    let group = group.read();
    let text = |string: &Ptr<i8>| match string.is_null() {
        true => Vec::new(),
        false => string.to_c_u8_bytes(),
    };
    let (name, passwd) = (text(&group.gr_name), text(&group.gr_passwd));
    let mut members = Vec::new();
    let mut next = group.gr_mem.clone();
    while !next.is_null() && !next.read().is_null() {
        members.push(next.read().to_c_u8_bytes());
        next = next.offset(1);
    }
    let is_invalid = |field: &Vec<u8>, others: &[u8]| {
        field
            .iter()
            .any(|c| matches!(c, b':' | b'\n') || others.contains(c))
    };
    if group.gr_name.is_null()
        || is_invalid(&name, b"")
        || is_invalid(&passwd, b"")
        || members.iter().any(|member| is_invalid(member, b","))
    {
        cpp2rust_errno().write(libc::EINVAL);
        return -1;
    }
    let id = if matches!(name.first(), Some(b'+' | b'-')) {
        String::new()
    } else {
        group.gr_gid.to_string()
    };
    let mut line = [&name[..], &passwd, id.as_bytes(), &members.join(&b',')].join(&b':');
    line.push(b'\n');
    if stream.write_stream(&line) == line.len() {
        0
    } else {
        -1
    }
}
