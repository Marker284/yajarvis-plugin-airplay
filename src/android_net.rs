//! getifaddrs/freeifaddrs РґР»СЏ Android 6 (API 23): РІ bionic РѕРЅРё РїРѕСЏРІРёР»РёСЃСЊ С‚РѕР»СЊРєРѕ РІ API 24.
//! РќСѓР¶РЅС‹ mdns-sd (С‡РµСЂРµР· if-addrs), С‡С‚РѕР±С‹ РЅР°Р№С‚Рё IPv4-Р°РґСЂРµСЃР° РёРЅС‚РµСЂС„РµР№СЃРѕРІ РґР»СЏ AirPlay.
#![cfg(target_os = "android")]

use libc::{c_char, c_int, c_ulong};
use std::{
    ffi::{CStr, CString},
    mem, ptr,
};

unsafe fn query(fd: c_int, name: &str, request: c_ulong) -> Option<libc::ifreq> {
    let mut req: libc::ifreq = unsafe { mem::zeroed() };
    for (i, b) in name.as_bytes().iter().take(libc::IFNAMSIZ - 1).enumerate() {
        req.ifr_name[i] = *b as c_char;
    }
    let ok = unsafe { libc::ioctl(fd, request as _, &mut req) } == 0;
    ok.then_some(req)
}

unsafe fn copy_addr(from: &libc::sockaddr, family: libc::sa_family_t) -> libc::sockaddr_in {
    let mut to: libc::sockaddr_in = unsafe { mem::zeroed() };
    to.sin_family = family;
    unsafe {
        ptr::copy_nonoverlapping(from as *const _ as *const u8, &mut to as *mut _ as *mut u8, mem::size_of::<libc::sockaddr_in>());
    }
    to
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn getifaddrs(ifap: *mut *mut libc::ifaddrs) -> c_int {
    if ifap.is_null() {
        return -1;
    }
    unsafe { *ifap = ptr::null_mut() };
    let fd = unsafe { libc::socket(libc::AF_INET, libc::SOCK_DGRAM | libc::SOCK_CLOEXEC, 0) };
    if fd < 0 {
        return -1;
    }

    let mut cap = 8usize;
    let mut buf: Vec<libc::ifreq> = Vec::new();
    let used = loop {
        buf.clear();
        buf.resize_with(cap, || unsafe { mem::zeroed() });
        let mut conf: libc::ifconf = unsafe { mem::zeroed() };
        conf.ifc_len = (buf.len() * mem::size_of::<libc::ifreq>()) as c_int;
        conf.ifc_ifcu.ifcu_buf = buf.as_mut_ptr() as *mut c_char;
        if unsafe { libc::ioctl(fd, libc::SIOCGIFCONF as _, &mut conf) } < 0 {
            unsafe { libc::close(fd) };
            return -1;
        }
        let used = conf.ifc_len as usize;
        if used + mem::size_of::<libc::ifreq>() <= buf.len() * mem::size_of::<libc::ifreq>() {
            break used;
        }
        cap *= 2;
        if cap > 4096 {
            unsafe { libc::close(fd) };
            return -1;
        }
    };

    let mut head: *mut libc::ifaddrs = ptr::null_mut();
    let mut tail: *mut libc::ifaddrs = ptr::null_mut();
    let n = used / mem::size_of::<libc::ifreq>();
    for entry in &buf[..n] {
        let name = unsafe { CStr::from_ptr(entry.ifr_name.as_ptr()) }.to_string_lossy().into_owned();
        let addr = unsafe { copy_addr(&entry.ifr_ifru.ifru_addr, libc::AF_INET as libc::sa_family_t) };
        if addr.sin_family as c_int != libc::AF_INET {
            continue;
        }
        let Some(flags_req) = (unsafe { query(fd, &name, libc::SIOCGIFFLAGS as c_ulong) }) else { continue };
        let flags = unsafe { flags_req.ifr_ifru.ifru_flags } as u32;
        let mut netmask: libc::sockaddr_in = unsafe { mem::zeroed() };
        netmask.sin_family = libc::AF_INET as libc::sa_family_t;
        if let Some(mask_req) = unsafe { query(fd, &name, libc::SIOCGIFNETMASK as c_ulong) } {
            netmask = unsafe { copy_addr(&mask_req.ifr_ifru.ifru_netmask, libc::AF_INET as libc::sa_family_t) };
        }
        let broadcast = if flags & libc::IFF_BROADCAST as u32 != 0 {
            unsafe { query(fd, &name, libc::SIOCGIFBRDADDR as c_ulong) }
                .map(|req| unsafe { copy_addr(&req.ifr_ifru.ifru_broadaddr, libc::AF_INET as libc::sa_family_t) })
        } else {
            None
        };
        let Ok(cname) = CString::new(name) else { continue };
        let node = Box::into_raw(Box::new(libc::ifaddrs {
            ifa_next: ptr::null_mut(),
            ifa_name: cname.into_raw(),
            ifa_flags: flags,
            ifa_addr: Box::into_raw(Box::new(addr)) as *mut libc::sockaddr,
            ifa_netmask: Box::into_raw(Box::new(netmask)) as *mut libc::sockaddr,
            ifa_ifu: broadcast.map_or(ptr::null_mut(), |b| Box::into_raw(Box::new(b)) as *mut libc::sockaddr),
            ifa_data: ptr::null_mut(),
        }));
        if head.is_null() {
            head = node;
        } else {
            unsafe { (*tail).ifa_next = node };
        }
        tail = node;
    }
    unsafe { libc::close(fd) };
    unsafe { *ifap = head };
    0
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn freeifaddrs(mut ifa: *mut libc::ifaddrs) {
    while !ifa.is_null() {
        let next = unsafe { (*ifa).ifa_next };
        unsafe {
            if !(*ifa).ifa_name.is_null() {
                drop(CString::from_raw((*ifa).ifa_name));
            }
            if !(*ifa).ifa_addr.is_null() {
                drop(Box::from_raw((*ifa).ifa_addr as *mut libc::sockaddr_in));
            }
            if !(*ifa).ifa_netmask.is_null() {
                drop(Box::from_raw((*ifa).ifa_netmask as *mut libc::sockaddr_in));
            }
            if !(*ifa).ifa_ifu.is_null() {
                drop(Box::from_raw((*ifa).ifa_ifu as *mut libc::sockaddr_in));
            }
            drop(Box::from_raw(ifa));
        }
        ifa = next;
    }
}
