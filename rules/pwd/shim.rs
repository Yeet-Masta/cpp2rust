// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{ByteRepr, Ptr, Record, TriviallyCopyable, ZeroInitialization};
use crate::{
    CopyConstructible, DefaultConstructible, MoveConstructible, Swappable,
    TriviallyDefaultConstructible,
};
use std::ffi::CString;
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
#[byte_size(size_of::<::libc::passwd>())]
pub struct Passwd {
    #[offset(offset_of!(::libc::passwd, pw_name))]
    pub pw_name: Ptr<i8>,
    #[offset(offset_of!(::libc::passwd, pw_passwd))]
    pub pw_passwd: Ptr<i8>,
    #[offset(offset_of!(::libc::passwd, pw_uid))]
    pub pw_uid: u32,
    #[offset(offset_of!(::libc::passwd, pw_gid))]
    pub pw_gid: u32,
    #[offset(offset_of!(::libc::passwd, pw_gecos))]
    pub pw_gecos: Ptr<i8>,
    #[offset(offset_of!(::libc::passwd, pw_dir))]
    pub pw_dir: Ptr<i8>,
    #[offset(offset_of!(::libc::passwd, pw_shell))]
    pub pw_shell: Ptr<i8>,
}

impl Passwd {
    pub fn from_user(u: &nix::unistd::User) -> Self {
        let mk = |s: &[u8]| -> Ptr<i8> { Ptr::alloc_c_str(s) };
        Self {
            pw_name: mk(u.name.as_bytes()),
            pw_passwd: mk(u.passwd.as_bytes()),
            pw_uid: u.uid.as_raw(),
            pw_gid: u.gid.as_raw(),
            pw_gecos: mk(u.gecos.as_bytes()),
            pw_dir: mk(u.dir.as_os_str().as_encoded_bytes()),
            pw_shell: mk(u.shell.as_os_str().as_encoded_bytes()),
        }
    }
}

impl ByteRepr for ::libc::passwd {}

crate::constructor::impl_trivial_copy_move!(::libc::passwd,);

crate::constructor::impl_default_by_zeroed!(::libc::passwd,);

pub fn c_getpwnam(name: Ptr<i8>) -> Ptr<Passwd> {
    let name = String::from_utf8_lossy(&name.to_c_u8_bytes()).into_owned();
    match nix::unistd::User::from_name(&name) {
        Ok(user) => user.map_or(Ptr::null(), |user| Ptr::alloc(Passwd::from_user(&user))),
        Err(error) => {
            crate::cpp2rust_errno().write(error as i32);
            Ptr::null()
        }
    }
}

/// The strings of a user or of a group in the buffer that the program gives, or
/// nothing if it is too small.
pub fn strings_in_buffer(strings: &[&[u8]], buffer: &Ptr<i8>, size: usize) -> Option<Vec<Ptr<i8>>> {
    if strings.iter().map(|string| string.len() + 1).sum::<usize>() > size {
        return None;
    }
    let mut start = buffer.clone();
    let mut result = Vec::new();
    for string in strings {
        start.write_c_bytes(&[string, &b"\0"[..]].concat());
        result.push(start.clone());
        start = start.offset(string.len() + 1);
    }
    Some(result)
}

fn getpw_r(
    user: nix::Result<Option<nix::unistd::User>>,
    passwd: Ptr<Passwd>,
    buffer: Ptr<i8>,
    size: usize,
    result: Ptr<Ptr<Passwd>>,
) -> i32 {
    result.write(Ptr::null());
    let user = match user {
        Ok(Some(user)) => user,
        Ok(None) => return 0,
        Err(error) => return error as i32,
    };
    let strings = [
        user.name.as_bytes(),
        user.passwd.as_bytes(),
        user.gecos.as_bytes(),
        user.dir.as_os_str().as_encoded_bytes(),
        user.shell.as_os_str().as_encoded_bytes(),
    ];
    let Some(strings) = strings_in_buffer(&strings, &buffer, size) else {
        return libc::ERANGE;
    };
    passwd.write(Passwd {
        pw_name: strings[0].clone(),
        pw_passwd: strings[1].clone(),
        pw_uid: user.uid.as_raw(),
        pw_gid: user.gid.as_raw(),
        pw_gecos: strings[2].clone(),
        pw_dir: strings[3].clone(),
        pw_shell: strings[4].clone(),
    });
    result.write(passwd);
    0
}

pub fn c_getpwuid_r(
    uid: u32,
    passwd: Ptr<Passwd>,
    buffer: Ptr<i8>,
    size: usize,
    result: Ptr<Ptr<Passwd>>,
) -> i32 {
    let user = nix::unistd::User::from_uid(uid.into());
    getpw_r(user, passwd, buffer, size, result)
}

pub fn c_getpwnam_r(
    name: Ptr<i8>,
    passwd: Ptr<Passwd>,
    buffer: Ptr<i8>,
    size: usize,
    result: Ptr<Ptr<Passwd>>,
) -> i32 {
    let name = String::from_utf8_lossy(&name.to_c_u8_bytes()).into_owned();
    let user = nix::unistd::User::from_name(&name);
    getpw_r(user, passwd, buffer, size, result)
}

fn next_user() -> Option<nix::unistd::User> {
    crate::with_foreign_errno(|| unsafe {
        let user = libc::getpwent();
        (!user.is_null()).then(|| nix::unistd::User::from(&*user))
    })
}

/// The fields of the next line of a file like /etc/passwd that `parse` takes.
pub fn next_entry<T>(
    stream: &Ptr<crate::CFile>,
    parse: impl Fn(&[&str]) -> Option<T>,
) -> Option<T> {
    loop {
        let mut line = Vec::new();
        while let Ok(c) = u8::try_from(stream.getc()) {
            line.push(c);
            if c == b'\n' {
                break;
            }
        }
        if line.is_empty() {
            return None;
        }
        let line = String::from_utf8_lossy(&line);
        let line = line.trim_start().trim_end_matches('\n');
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let fields: Vec<&str> = line.split(':').collect();
        if let Some(entry) = parse(&fields) {
            return Some(entry);
        }
    }
}

fn user_of_line(fields: &[&str]) -> Option<nix::unistd::User> {
    let [name, passwd, uid, gid, gecos, dir, shell] = fields else {
        return None;
    };
    Some(nix::unistd::User {
        name: name.to_string(),
        passwd: CString::new(*passwd).ok()?,
        uid: uid.parse::<u32>().ok()?.into(),
        gid: gid.parse::<u32>().ok()?.into(),
        gecos: CString::new(*gecos).ok()?,
        dir: dir.into(),
        shell: shell.into(),
    })
}

pub fn c_fgetpwent(stream: Ptr<crate::CFile>) -> Ptr<Passwd> {
    next_entry(&stream, user_of_line)
        .map_or(Ptr::null(), |user| Ptr::alloc(Passwd::from_user(&user)))
}

// These return ENOENT at the end.
pub fn c_fgetpwent_r(
    stream: Ptr<crate::CFile>,
    passwd: Ptr<Passwd>,
    buffer: Ptr<i8>,
    size: usize,
    result: Ptr<Ptr<Passwd>>,
) -> i32 {
    let user = next_entry(&stream, user_of_line);
    let at_end = user.is_none();
    let error = getpw_r(Ok(user), passwd, buffer, size, result);
    if at_end { libc::ENOENT } else { error }
}

pub fn c_getpwent_r(
    passwd: Ptr<Passwd>,
    buffer: Ptr<i8>,
    size: usize,
    result: Ptr<Ptr<Passwd>>,
) -> i32 {
    let user = next_user();
    let at_end = user.is_none();
    let error = getpw_r(Ok(user), passwd, buffer, size, result);
    if at_end { libc::ENOENT } else { error }
}

pub fn c_getpwent() -> Ptr<Passwd> {
    let user = next_user();
    user.map_or(Ptr::null(), |user| Ptr::alloc(Passwd::from_user(&user)))
}

pub fn c_putpwent(passwd: Ptr<Passwd>, stream: Ptr<crate::CFile>) -> i32 {
    let invalid = || {
        crate::cpp2rust_errno().write(libc::EINVAL);
        -1
    };
    if passwd.is_null() || stream.is_null() {
        return invalid();
    }
    let passwd = passwd.read();
    // A field can't have the characters that separate them.
    let text = |string: &Ptr<i8>| match string.is_null() {
        true => Vec::new(),
        false => string.to_c_u8_bytes(),
    };
    let is_invalid = |field: &[u8]| field.iter().any(|c| matches!(c, b':' | b'\n'));
    let name = text(&passwd.pw_name);
    if passwd.pw_name.is_null() || matches!(name.first(), Some(b'-')) && name.len() == 1 {
        return invalid();
    }
    let [password, dir, shell] = [&passwd.pw_passwd, &passwd.pw_dir, &passwd.pw_shell].map(text);
    if [&name, &password, &dir, &shell]
        .into_iter()
        .any(|field| is_invalid(field))
    {
        return invalid();
    }
    let mut gecos = text(&passwd.pw_gecos);
    for c in &mut gecos {
        if matches!(c, b':' | b'\n') {
            *c = b' ';
        }
    }
    let ids = if matches!(name.first(), Some(b'+' | b'-')) {
        ":".to_owned()
    } else {
        format!("{}:{}", passwd.pw_uid, passwd.pw_gid)
    };
    let mut line = [&name[..], &password, ids.as_bytes(), &gecos, &dir, &shell].join(&b':');
    line.push(b'\n');
    if stream.write_stream(&line) == line.len() {
        0
    } else {
        -1
    }
}
