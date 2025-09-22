fn main() {
    println!(
        "cargo:rustc-env=PKG_CONFIG_PATH={}",
        env::var("PKG_CONFIG_PATH").unwrap()
    );
    // 链接生成的库
    println!("cargo:rustc-link-lib=dylib=resolv");
    // let dst = cmake::build("cpp/ppocr_rec");
    // println!("cargo:rustc-link-search=native={}", dst.display());
    // println!("cargo:rustc-link-lib=static=ppocr_rec");
    let current_dir = std::env::current_dir().unwrap();
    println!(
        "cargo:rustc-link-search=native={}",
        format!("{}/cpp_lib", current_dir.display())
    );
    println!("cargo:rustc-link-lib=static=ppocr_rec");
    // let spdlog_dir = env::var("spdlog_DIR").expect("spdlog_DIR must be set");
    // println!("cargo:rustc-link-search={}", format!("{spdlog_dir}/lib"));
    // println!("cargo:rustc-link-lib={}", "spdlog");
    // let opencv_dir = env::var("OpenCV_DIR").expect("OpenCV_DIR must be set");
    println!("cargo:rustc-link-search=native=/opt/sophon/sophon-opencv-latest/lib");
    println!("cargo:rustc-link-lib=dylib=opencv_calib3d");
    println!("cargo:rustc-link-lib=dylib=opencv_core");
    println!("cargo:rustc-link-lib=dylib=opencv_dnn");
    println!("cargo:rustc-link-lib=dylib=opencv_features2d");
    println!("cargo:rustc-link-lib=dylib=opencv_flann");
    println!("cargo:rustc-link-lib=dylib=opencv_freetype");
    println!("cargo:rustc-link-lib=dylib=opencv_gapi");
    println!("cargo:rustc-link-lib=dylib=opencv_highgui");
    println!("cargo:rustc-link-lib=dylib=opencv_imgcodecs");
    println!("cargo:rustc-link-lib=dylib=opencv_imgproc");
    println!("cargo:rustc-link-lib=dylib=opencv_ml");
    println!("cargo:rustc-link-lib=dylib=opencv_stitching");
    println!("cargo:rustc-link-lib=dylib=opencv_photo");
    println!("cargo:rustc-link-lib=dylib=opencv_video");
    println!("cargo:rustc-link-lib=dylib=opencv_videoio");
    
    println!("cargo:rustc-link-search=native=/opt/sophon/libsophon-current/lib");
    println!("cargo:rustc-link-lib=static=bmcv");
    println!("cargo:rustc-link-lib=static=bmodel");
    println!("cargo:rustc-link-lib=static=vpp");
    println!("cargo:rustc-link-lib=static=yuv");
    println!("cargo:rustc-link-lib=dylib=bmion");
    println!("cargo:rustc-link-lib=dylib=bmjpuapi");
    println!("cargo:rustc-link-lib=dylib=bmlib");
    println!("cargo:rustc-link-lib=dylib=bmrt");
    println!("cargo:rustc-link-lib=dylib=bmvideo");
    println!("cargo:rustc-link-lib=dylib=bmvppapi");
    println!("cargo:rustc-link-lib=dylib=bmvpuapi");
    println!("cargo:rustc-link-lib=dylib=bmvpulite");
    println!("cargo:rustc-link-lib=dylib=cpuop");
    println!("cargo:rustc-link-lib=dylib=usercpu");
    println!("cargo:rustc-link-lib=dylib=video_bm");
    println!("cargo:rustc-link-lib={}", "stdc++");
}
