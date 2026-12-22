use std::ffi::{c_int, c_uint, c_void};

pub const PTP_IP: c_int = 1 << 0;
pub const PTP_IP_USB: c_int = 1 << 1;
pub const PTP_USB: c_int = 1 << 2;
pub const PTP_BLE: c_int = 1 << 3;

pub const PTP_OK: c_int = 0;
pub const PTP_NO_DEVICE: c_int = -1;
pub const PTP_NO_PERM: c_int = -2;
pub const PTP_OPEN_FAIL: c_int = -3;
pub const PTP_OUT_OF_MEM: c_int = -4;
pub const PTP_IO_ERR: c_int = -5;
pub const PTP_RUNTIME_ERR: c_int = -6;
pub const PTP_UNSUPPORTED: c_int = -7;
pub const PTP_CHECK_CODE: c_int = -8;
pub const PTP_CANCELLED: c_int = -9;
pub const PTP_COMMAND_IGNORED: c_int = -10;
pub const PTP_CLOSED: c_int = -11;

pub type PtpReadProgressFn = unsafe extern "C" fn(r: *mut PtpRuntime, size: c_uint);
pub type PtpExtraSocketSettingsFn = unsafe extern "C" fn(r: *mut PtpRuntime, sockfd: c_int) -> c_int;

#[repr(C)]
pub struct PtpPropAvail {
    pub next: *mut c_void,
    pub prev: *mut c_void,
    pub code: c_int,
    pub memb_size: c_uint,
    pub memb_cnt: c_uint,
    pub data: *mut c_void,
}

#[repr(C)]
pub struct PtpArray {
    pub length: u32,
    pub data: [u32; 0],
}

#[repr(C)]
pub struct PtpRuntime {
    pub io_kill_switch: u8,

    pub operation_kill_switch: u8,

    pub connection_type: u8,

    pub transaction: c_int,
    pub session: c_int,

    pub data: *mut u8,
    pub data_length: c_uint,
    pub data_filled_length: c_uint,

    pub max_packet_size: c_uint,

    pub di: *mut crate::cl_data::PtpDeviceInfo,

    pub data_phase_length: c_uint,

    pub comm_priv: *mut c_void,

    pub comm_backend: *mut c_void,

    pub report_read_progress: Option<PtpReadProgressFn>,

    pub set_extra_socket_settings: Option<PtpExtraSocketSettingsFn>,

    pub userdata: *mut c_void,

    pub priv_: *mut c_void,

    pub mutex: *mut c_void,

    pub wait_for_response: u8,

    pub response_wait_default: u8,

    pub avail: *mut PtpPropAvail,

    pub comm_dump: *mut c_void,
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ptp_runtime_layout() {
        if std::mem::size_of::<usize>() != 8 {
            return;
        }
        assert_eq!(std::mem::size_of::<PtpRuntime>(), 136);

        unsafe {
            let layout = std::alloc::Layout::new::<PtpRuntime>();
            let base = std::alloc::alloc_zeroed(layout) as *const PtpRuntime;
            assert!(!base.is_null());

            macro_rules! check {
                ($field:ident, $off:expr) => {{
                    let f = std::ptr::addr_of!((*base).$field) as *const u8;
                    let got = (f as usize) - (base as usize);
                    assert_eq!(got, $off, concat!(stringify!($field), " offset"));
                }};
            }

            check!(io_kill_switch, 0);
            check!(operation_kill_switch, 1);
            check!(connection_type, 2);
            check!(transaction, 4);
            check!(session, 8);
            check!(data, 16);
            check!(data_length, 24);
            check!(data_filled_length, 28);
            check!(max_packet_size, 32);
            check!(di, 40);
            check!(data_phase_length, 48);
            check!(comm_priv, 56);
            check!(comm_backend, 64);
            check!(report_read_progress, 72);
            check!(set_extra_socket_settings, 80);
            check!(userdata, 88);
            check!(priv_, 96);
            check!(mutex, 104);
            check!(wait_for_response, 112);
            check!(response_wait_default, 113);
            check!(avail, 120);
            check!(comm_dump, 128);

            std::alloc::dealloc(base as *mut u8, layout);
        }
    }

    #[test]
    fn ptp_array_layout() {
        assert_eq!(std::mem::size_of::<PtpArray>(), 4);
        assert_eq!(std::mem::offset_of!(PtpArray, data), 4);
    }

    #[test]
    fn ptp_prop_avail_layout() {
        assert_eq!(std::mem::size_of::<PtpPropAvail>(), 40);
        assert_eq!(std::mem::offset_of!(PtpPropAvail, code), 16);
    }

    #[allow(dead_code)]
    fn type_test() {
        let _ = (PTP_IP, PTP_IP_USB, PTP_USB, PTP_BLE);
        let _ = (
            PTP_OK,
            PTP_NO_DEVICE,
            PTP_NO_PERM,
            PTP_OPEN_FAIL,
            PTP_OUT_OF_MEM,
            PTP_IO_ERR,
            PTP_RUNTIME_ERR,
            PTP_UNSUPPORTED,
            PTP_CHECK_CODE,
            PTP_CANCELLED,
            PTP_COMMAND_IGNORED,
            PTP_CLOSED,
        );
        let _: Option<PtpReadProgressFn> = None;
        let _: Option<PtpExtraSocketSettingsFn> = None;
        let _: *const std::ffi::c_char = std::ptr::null();
        let _: c_uint = 0;
        let _: *mut c_void = std::ptr::null_mut();
    }
}

use std::ffi::c_char;

extern "C" {
    pub fn ptp_new(options: c_int) -> *mut PtpRuntime;
    pub fn ptp_device_close(r: *mut PtpRuntime) -> c_int;
    pub fn ptpip_device_close(r: *mut PtpRuntime) -> c_int;
    pub fn ptpip_connect(r: *mut PtpRuntime, addr: *const c_char, port: c_int, extra_tmout: c_int) -> c_int;
    pub fn ptpip_connect_events(r: *mut PtpRuntime, addr: *const c_char, port: c_int) -> c_int;
    pub fn ptp_close_session(r: *mut PtpRuntime) -> c_int;
    pub fn ptp_get_device_info(r: *mut PtpRuntime, di: *mut crate::cl_data::PtpDeviceInfo) -> c_int;
    pub fn ptp_get_thumbnail(r: *mut PtpRuntime, handle: c_int) -> c_int;
}
