use std::net::TcpListener;
use std::sync::Mutex;

// The live socket excludes other bind(2) callers during preparation; this gate
// excludes this binary's other fixture allocations and probes during close-to-ready handoff.
// Never reuse candidates: an earlier fixture may still probe after releasing its listener.
pub(super) static ALLOCATION: Mutex<u32> = Mutex::new(1024);

pub(super) fn automatic_port_range() -> std::io::Result<(u16, u16)> {
    #[cfg(target_os = "linux")]
    {
        parse_port_range(&std::fs::read_to_string(
            "/proc/sys/net/ipv4/ip_local_port_range",
        )?)
    }
    #[cfg(target_os = "macos")]
    {
        let read = |name: &std::ffi::CStr| -> std::io::Result<u16> {
            let mut value: libc::c_int = 0;
            let mut size = size_of_val(&value);
            if unsafe {
                libc::sysctlbyname(
                    name.as_ptr(),
                    (&mut value as *mut libc::c_int).cast(),
                    &mut size,
                    std::ptr::null_mut(),
                    0,
                )
            } < 0
            {
                return Err(std::io::Error::last_os_error());
            }
            if size != size_of_val(&value) {
                return Err(std::io::Error::other(
                    "invalid automatic port range sysctl size",
                ));
            }
            u16::try_from(value).map_err(std::io::Error::other)
        };
        let bounds = [
            read(c"net.inet.ip.portrange.first")?,
            read(c"net.inet.ip.portrange.last")?,
            read(c"net.inet.ip.portrange.hifirst")?,
            read(c"net.inet.ip.portrange.hilast")?,
        ];
        Ok((*bounds.iter().min().unwrap(), *bounds.iter().max().unwrap()))
    }
}

fn parse_port_range(input: &str) -> std::io::Result<(u16, u16)> {
    let fields: Vec<_> = input.split_whitespace().collect();
    if fields.len() == 2
        && let (Ok(first), Ok(last)) = (fields[0].parse::<u16>(), fields[1].parse::<u16>())
        && first <= last
    {
        return Ok((first, last));
    }
    Err(std::io::Error::other("invalid automatic port range"))
}

pub(super) fn reserve_endpoint(
    next: &mut u32,
    automatic: (u16, u16),
) -> std::io::Result<TcpListener> {
    // bind(0) and outgoing connect share the automatic range, outside our userspace gate.
    // https://docs.kernel.org/networking/ip-sysctl.html#ip-variables
    while *next <= u32::from(u16::MAX) {
        let port = *next as u16;
        *next += 1;
        if (automatic.0..=automatic.1).contains(&port) {
            continue;
        }
        match TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, port)) {
            Ok(listener) => return Ok(listener),
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::AddrInUse | std::io::ErrorKind::PermissionDenied
                ) => {}
            Err(error) => return Err(error),
        }
    }
    Err(std::io::Error::new(
        std::io::ErrorKind::AddrNotAvailable,
        format!(
            "no unused bindable test port outside automatic range {}..={} (candidate space exhausted)",
            automatic.0, automatic.1
        ),
    ))
}

pub(super) fn reserve() -> (std::sync::MutexGuard<'static, u32>, TcpListener) {
    let mut allocation = ALLOCATION.lock().unwrap_or_else(|error| error.into_inner());
    let automatic = automatic_port_range().expect("cannot observe the OS automatic port range");
    let listener = reserve_endpoint(&mut allocation, automatic).unwrap();
    (allocation, listener)
}

#[test]
fn automatic_port_range_requires_two_ordered_native_port_bounds() {
    assert_eq!(parse_port_range("32768\t60999\n").unwrap(), (32768, 60999));
    assert_eq!(parse_port_range("0 65535").unwrap(), (0, 65535));
    for input in [
        "",
        "32768",
        "32768 60999 65535",
        "-1 65535",
        "0 65536",
        "60999 32768",
        "first last",
    ] {
        assert!(parse_port_range(input).is_err(), "{input:?}");
    }
}
