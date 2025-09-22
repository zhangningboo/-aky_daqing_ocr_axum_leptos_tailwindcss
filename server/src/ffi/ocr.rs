
use std::ffi::{c_uint, CString};
use crate::ffi::entity::{CBboxArray, CppCvMat};

#[link(name = "ppocr_rec", kind = "static")]
unsafe extern "C" {
    unsafe fn create_engine(dev_id: c_uint, model_file: *const std::os::raw::c_char, label_file: *const std::os::raw::c_char) -> OCREngine;
    
    unsafe fn run_inference(engine: OCREngine, mat: *mut CppCvMat) -> *mut std::os::raw::c_char;

    unsafe fn destroy_engine(engine: OCREngine) -> bool;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OCREngine(*mut std::ffi::c_void);

impl OCREngine {

    fn new(dev_id: u32, model_file: &str, label_file: &str) -> OCREngine {
        let model_file_c_str = std::ffi::CString::new(model_file).unwrap();
        let label_file_c_str = std::ffi::CString::new(label_file).unwrap();
        unsafe {
            create_engine(dev_id, model_file_c_str.as_ptr(), label_file_c_str.as_ptr())
        }
    }

    fn run_inference(&self, mat: &mut CppCvMat) -> Option<String> {
        unsafe {
            let res = run_inference(*self, mat);
            match CString::from_raw(res).into_string() {
                Ok(res) => Some(res),
                Err(e) => {

                    None
                }
            }
        }
    }
}