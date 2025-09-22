use std::ffi::{c_int, c_float};

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Bbox {
    pub x1: c_float,
    pub y1: c_float,
    pub x2: c_float,
    pub y2: c_float,
    pub score: c_float,
    pub class_id: c_int,
}

#[repr(C)]
pub struct CBboxArray {
    pub data: *mut Bbox,
    pub len: c_int,
}

impl CBboxArray {
    pub fn to_vec(&self) -> Vec<Bbox> {
        unsafe {
            let slice = std::slice::from_raw_parts(self.data, self.len as c_int as usize);
            slice.to_vec()
        }
    }
}

#[repr(C)]
pub struct CppCvMat {
    pub data: *mut u8,
    pub size: u32,
    pub width: u32,
    pub height: u32,
    pub channels: u32,
}