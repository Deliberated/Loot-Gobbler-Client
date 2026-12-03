//! Which game client talks to a game server: the program owning the connection (Windows: the TCP table with each
//! connection's process). The launcher installs the live game and the testing game in folders of their own
//! (`RealmOfTheMadGod\Production`, `RealmOfTheMadGod\Testing`), so the program's path tells them apart.

use lg_app::environment::Env;

/// The game client connected to `server` on the game's port: the live game's or the testing game's (None: not
/// found, or another program).
#[cfg(windows)]
pub fn of(server: [u8; 4]) -> Option<Env> {
    let path = owner_path(server)?;
    env_of_path(&path)
}

#[cfg(not(windows))]
pub fn of(_server: [u8; 4]) -> Option<Env> {
    None
}

/// The game a client's program path is (used on Windows only, where the connection's program is known; tested
/// everywhere).
#[cfg_attr(not(windows), allow(dead_code))]
pub fn env_of_path(path: &str) -> Option<Env> {
    let p = path.to_lowercase().replace('/', "\\");
    if p.contains("\\testing\\") {
        Some(Env::Testing)
    } else if p.contains("\\production\\") {
        Some(Env::Production)
    } else {
        None
    }
}

#[cfg(windows)]
fn owner_path(server: [u8; 4]) -> Option<String> {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::NetworkManagement::IpHelper::{GetExtendedTcpTable, MIB_TCPROW_OWNER_PID, TCP_TABLE_OWNER_PID_ALL};
    use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW};
    const AF_INET: u32 = 2;
    let mut size: u32 = 0;
    // SAFETY: asking for the size only (no buffer)
    unsafe { GetExtendedTcpTable(std::ptr::null_mut(), &mut size, 0, AF_INET, TCP_TABLE_OWNER_PID_ALL, 0) };
    let mut tries = 0;
    let buf = loop {
        // u32s: the table's alignment
        let mut buf = vec![0u32; (size as usize).div_ceil(4) + 64];
        let mut len = (buf.len() * 4) as u32;
        // SAFETY: a buffer of `len` bytes
        let r = unsafe { GetExtendedTcpTable(buf.as_mut_ptr().cast(), &mut len, 0, AF_INET, TCP_TABLE_OWNER_PID_ALL, 0) };
        if r == 0 {
            break buf;
        }
        tries += 1;
        if tries > 3 {
            return None;
        }
        size = len;
    };
    let count = buf[0] as usize;
    let rows = (buf.len() - 1) * 4 / std::mem::size_of::<MIB_TCPROW_OWNER_PID>();
    // SAFETY: MIB_TCPTABLE_OWNER_PID: the count, then the rows (all u32s)
    let table = unsafe { std::slice::from_raw_parts(buf.as_ptr().add(1).cast::<MIB_TCPROW_OWNER_PID>(), count.min(rows)) };
    let pid = table
        .iter()
        .find(|r| r.dwRemoteAddr.to_ne_bytes() == server && u16::from_be((r.dwRemotePort & 0xFFFF) as u16) == 2050)?
        .dwOwningPid;
    // SAFETY: a handle opened for querying, closed after
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return None;
        }
        let mut name = vec![0u16; 1024];
        let mut len = name.len() as u32;
        let ok = QueryFullProcessImageNameW(h, 0, name.as_mut_ptr(), &mut len);
        CloseHandle(h);
        (ok != 0).then(|| String::from_utf16_lossy(&name[..len as usize]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths() {
        let at = |p: &str| env_of_path(p);
        assert_eq!(at(r"C:\Users\x\AppData\Local\RealmOfTheMadGod\Testing\RotMG Exalt.exe"), Some(Env::Testing));
        assert_eq!(at(r"C:\Users\x\AppData\Local\RealmOfTheMadGod\Production\RotMG Exalt.exe"), Some(Env::Production));
        assert_eq!(at(r"C:\Games\Other.exe"), None);
    }
}
