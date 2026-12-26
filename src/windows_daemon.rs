//! Windows-specific support for detaching into a background process.
//!
//! Unlike unix systems, Windows has no `fork`/`setsid` style daemonization.
//! Instead, the daemon re-spawns itself as a detached process and exits.
//!
//! The child process is created with `CreateProcessW` directly instead of
//! `std::process::Command`, because the standard library always passes
//! `bInheritHandles = TRUE`. On Windows this inherits *every* inheritable
//! handle of the parent process - including the pipes of a shell that
//! launched spotifyd, which would then block forever waiting for the pipe
//! to close. Since the daemon child needs no handles at all, inheritance
//! is disabled completely.

use std::ffi::OsStr;
use std::io;
use std::os::windows::ffi::OsStrExt;

use windows_sys::Win32::Foundation::CloseHandle;
use windows_sys::Win32::System::Threading::{
    CREATE_UNICODE_ENVIRONMENT, CreateProcessW, DETACHED_PROCESS, PROCESS_INFORMATION, STARTUPINFOW,
};

const BACKSLASH: u16 = b'\\' as u16;
const QUOTE: u16 = b'"' as u16;
const SPACE: u16 = b' ' as u16;
const TAB: u16 = b'\t' as u16;

fn wide_null(s: &OsStr) -> Vec<u16> {
    s.encode_wide().chain(std::iter::once(0)).collect()
}

/// Appends an argument to a command line, quoting it according to the rules
/// used by the MSVC runtime and `CommandLineToArgvW`.
fn append_quoted(arg: &OsStr, cmdline: &mut Vec<u16>) {
    let wide: Vec<u16> = arg.encode_wide().collect();
    if !wide.is_empty() && !wide.iter().any(|&c| c == SPACE || c == TAB || c == QUOTE) {
        cmdline.extend_from_slice(&wide);
        return;
    }

    cmdline.push(QUOTE);
    let mut backslashes = 0usize;
    for &c in &wide {
        match c {
            BACKSLASH => backslashes += 1,
            QUOTE => {
                // A quote is escaped as `\"`, and the backslashes preceding
                // it have to be doubled so they are not interpreted as
                // escaping the quote themselves.
                cmdline.extend(std::iter::repeat_n(BACKSLASH, backslashes * 2 + 1));
                cmdline.push(QUOTE);
                backslashes = 0;
            }
            _ => {
                cmdline.extend(std::iter::repeat_n(BACKSLASH, backslashes));
                cmdline.push(c);
                backslashes = 0;
            }
        }
    }
    // Trailing backslashes sit in front of the closing quote and are doubled.
    cmdline.extend(std::iter::repeat_n(BACKSLASH, backslashes * 2));
    cmdline.push(QUOTE);
}

/// Re-spawns the current executable as a detached background process,
/// adding the `--no-daemon` and `--daemon-child` flags. The caller is
/// expected to exit afterwards.
pub(crate) fn spawn_detached() -> io::Result<()> {
    let exe = std::env::current_exe()?;

    let mut cmdline: Vec<u16> = Vec::new();
    append_quoted(exe.as_os_str(), &mut cmdline);

    let mut has_no_daemon = false;
    let extra_args: &[&str] = &["--no-daemon", "--daemon-child"];
    for arg in std::env::args_os().skip(1) {
        if arg == OsStr::new("--no-daemon") {
            has_no_daemon = true;
        }
        cmdline.push(SPACE);
        append_quoted(&arg, &mut cmdline);
    }
    for extra in extra_args {
        if *extra == "--no-daemon" && has_no_daemon {
            continue;
        }
        cmdline.push(SPACE);
        append_quoted(OsStr::new(extra), &mut cmdline);
    }

    let exe_wide = wide_null(exe.as_os_str());
    // The command line buffer has to be mutable, null-terminated and must
    // outlive the `CreateProcessW` call.
    cmdline.push(0);

    let mut si: STARTUPINFOW = unsafe { std::mem::zeroed() };
    si.cb = std::mem::size_of::<STARTUPINFOW>() as u32;
    let mut pi: PROCESS_INFORMATION = unsafe { std::mem::zeroed() };

    // SAFETY: all pointers reference valid buffers that outlive the call.
    // `bInheritHandles` is FALSE on purpose: the detached child must not
    // inherit any of the parent's handles (see module documentation).
    let result = unsafe {
        CreateProcessW(
            exe_wide.as_ptr(),
            cmdline.as_mut_ptr(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            0,
            DETACHED_PROCESS | CREATE_UNICODE_ENVIRONMENT,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &raw const si,
            &raw mut pi,
        )
    };
    if result == 0 {
        return Err(io::Error::last_os_error());
    }

    // SAFETY: both handles were returned by `CreateProcessW` and are closed
    // exactly once; the child keeps running independently.
    unsafe {
        CloseHandle(pi.hThread);
        CloseHandle(pi.hProcess);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quoted(arg: &str) -> String {
        let mut cmdline = Vec::new();
        append_quoted(OsStr::new(arg), &mut cmdline);
        String::from_utf16(&cmdline).unwrap()
    }

    #[test]
    fn test_quoting() {
        assert_eq!(quoted("simple"), "simple");
        assert_eq!(quoted(""), "\"\"");
        assert_eq!(quoted("with space"), "\"with space\"");
        assert_eq!(quoted("with\ttab"), "\"with\ttab\"");
        assert_eq!(quoted(r#"say "hi""#), r#""say \"hi\"""#);
        // A trailing backslash is only special in front of the closing
        // quote, so arguments that need no quoting are passed through.
        assert_eq!(quoted(r#"C:\path\"#), r#"C:\path\"#);
        assert_eq!(quoted(r#"C:\my path\"#), r#""C:\my path\\""#);
        assert_eq!(quoted(r#"a\\b"#), r#"a\\b"#);
    }
}
