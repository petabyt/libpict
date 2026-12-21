use std::ffi::{c_char, c_int, c_void};

#[repr(C)]
pub struct PtpDeviceInfo {
    pub standard_version: u16,
    pub vendor_ext_id: u32,
    pub version: u16,
    pub extensions: [c_char; 128],
    pub functional_mode: u16,
    pub ops_supported_length: c_int,
    pub ops_supported: [u16; 256],
    pub events_supported_length: c_int,
    pub events_supported: [u16; 256],
    pub props_supported_length: c_int,
    pub props_supported: [u16; 512],
    pub capture_formats_length: c_int,
    pub capture_formats: [u16; 32],
    pub playback_formats_length: c_int,
    pub playback_formats: [u16; 32],
    pub manufacturer: [c_char; 128],
    pub model: [c_char; 128],
    pub device_version: [c_char; 64],
    pub serial_number: [c_char; 128],
}

#[repr(C)]
pub struct PtpStorageInfo {
    pub storage_type: u16,
    pub fs_type: u16,
    pub access_capability: u16,
    pub max_capacity: u64,
    pub free_space: u64,
    pub free_objects: u32,
    pub storage_desc: [c_char; 128],
    pub volume_identifier: [c_char; 128],
}

#[repr(C)]
pub struct PtpObjectInfo {
    pub storage_id: u32,
    pub obj_format: u16,
    pub protection: u16,
    pub compressed_size: u32,
    pub thumb_format: u16,
    pub thumb_compressed_size: u32,
    pub thumb_width: u32,
    pub thumb_height: u32,
    pub img_width: u32,
    pub img_height: u32,
    pub img_bit_depth: u32,
    pub parent_obj: u32,
    pub assoc_type: u16,
    pub assoc_desc: u32,
    pub sequence_num: u32,
    pub filename: [c_char; 64],
    pub date_created: [c_char; 32],
    pub date_modified: [c_char; 32],
    pub keywords: [c_char; 64],
}

/// The C flexible array member starts at `data`; storage must be allocated separately.
#[repr(C)]
pub struct PtpEnumerationForm {
    pub length: u16,
    pub data: [u8; 0],
}

#[repr(C)]
pub struct PtpRangeForm { pub min: c_int, pub max: c_int, pub step: c_int }

#[repr(C)]
pub struct PtpPropDesc {
    pub code: u16,
    pub data_type: u16,
    pub read_only: u8,
    pub default_value32: u32,
    pub current_value32: u32,
    pub current_value: *mut c_void,
    pub default_value: *mut c_void,
    pub form_type: u8,
    pub range_form: PtpRangeForm,
    pub enum_form: *mut PtpEnumerationForm,
}

#[repr(C)]
pub struct PtpObjPropDesc {
    pub property_code: u32,
    pub data_type: u32,
    pub get_set: u8,
    pub default_value: u32,
    pub group_code: u32,
    pub form_flag: u32,
}

#[repr(C)]
pub struct PtpCanonEvent { pub r#type: c_int, pub code: c_int, pub value: c_int, pub def: c_int }

#[repr(C)]
pub struct PtpEOSViewFinderData { pub length: u32, pub r#type: u32 }

#[repr(C)]
pub struct PtpMlLvInfo { pub lv_pitch: u32, pub lv_width: u32, pub lcd_palette: [u32; 256] }

#[repr(C)]
pub struct PtpMlLvHeader { pub digic: u8, pub v1: u8, pub v2: u8, pub v3: u8 }

// These are C enum constants, not Rust enums: a Rust enum cannot represent
// arbitrary values that C callers may pass. The headers do not pass these enums
// as function parameters or store them in structs.
pub const PTP_ML_BMP_LV_GET_FRAME: c_int = 0;
pub const PTP_ML_BMP_LV_GET_SPEC: c_int = 1;
pub const PTP_CHDK_Version: c_int = 0;
pub const PTP_CHDK_UploadFile: c_int = 5;
