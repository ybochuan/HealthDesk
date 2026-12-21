fn main() {
    println!("cargo:rerun-if-env-changed=HEALTHDESK_APP_UPDATE_ENDPOINT");
    println!("cargo:rerun-if-env-changed=HEALTHDESK_APP_UPDATE_PUBLIC_KEY");
    let models = [
        "models/ch_PP-OCRv5_det_mobile.onnx",
        "models/ch_PP-OCRv5_rec_mobile.onnx",
        "models/ch_ppocr_mobile_v2.0_cls_mobile.onnx",
        "models/ppocrv5_dict.txt",
    ];
    for model in models {
        println!("cargo:rerun-if-changed={model}");
        if !std::path::Path::new(model).is_file() {
            panic!(
                "missing {model}; run p1/fetch-ocr-models.ps1 to download the pinned OCR models"
            );
        }
    }
    tauri_build::build()
}
