//! Offline PP-OCRv5 Mobile text detection and recognition on ONNX Runtime (CPU).
//! Models are embedded in the binary and materialized into the app data directory
//! on first use, so recognition never needs the network or a vault connection.
use super::*;
use crate::error_codes as ec;
use rapidocr_core::{
    config::{ClsConfig, InferenceOptions},
    model::PPOCRV5_CH_MOBILE,
    RapidOcr,
};

const DET: &[u8] = include_bytes!("../models/ch_PP-OCRv5_det_mobile.onnx");
const REC: &[u8] = include_bytes!("../models/ch_PP-OCRv5_rec_mobile.onnx");
const CLS: &[u8] = include_bytes!("../models/ch_ppocr_mobile_v2.0_cls_mobile.onnx");
const DICT: &[u8] = include_bytes!("../models/ppocrv5_dict.txt");
const MODEL_FILES: [(&str, &[u8]); 4] = [
    ("ch_PP-OCRv5_det_mobile.onnx", DET),
    ("ch_PP-OCRv5_rec_mobile.onnx", REC),
    ("ch_ppocr_mobile_v2.0_cls_mobile.onnx", CLS),
    ("ppocrv5_dict.txt", DICT),
];
const MAX_SIDE: u32 = 2400;
const MAX_PIXELS: u64 = 16_000_000;

/// One recognized text line. `rect` is [x, y, width, height] normalized to 0..1000
/// so it shares the coordinate space of the stored PDF source anchors.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct OcrLine {
    pub text: String,
    pub confidence: f32,
    pub rect: [u16; 4],
}

pub struct OcrService {
    dir: PathBuf,
    engine: Option<RapidOcr>,
}

impl OcrService {
    pub fn new(root: PathBuf) -> Self {
        Self {
            dir: root.join("ocr-models"),
            engine: None,
        }
    }

    pub fn loaded(&self)->bool { self.engine.is_some() }
    pub fn self_test(&mut self)->Result<()>{
        use base64::{engine::general_purpose::STANDARD,Engine};
        let bytes=STANDARD.decode(include_str!("support_ocr_fixture.b64").trim()).map_err(|_|ec::REPORT_OCR_FAILED)?;
        let lines=self.recognize(&bytes)?;
        // This exact, repository-owned synthetic raster already exercises the PP-OCRv5
        // pipeline in the Windows regression. It is never imported into a profile.
        if lines.len()<40
            || !lines.iter().any(|l|l.text.contains("采样日期"))
            || !lines.iter().any(|l|l.text.contains("2026-12-05"))
            || lines.iter().any(|l|{
                let [x,y,w,h]=l.rect;
                !(w>0&&h>0&&x+w<=1000&&y+h<=1000&&(0.0..=1.0).contains(&l.confidence))
            })
        {return Err(ec::REPORT_OCR_FAILED);}
        Ok(())
    }
    fn load(&mut self) -> Result<()> {
        if self.engine.is_some() {
            return Ok(());
        }
        fs::create_dir_all(&self.dir).storage()?;
        if !regular_path(&fs::symlink_metadata(&self.dir).storage()?,true){return Err(ec::STORAGE_FAILED);}
        for (name, bytes) in MODEL_FILES {
            let path = self.dir.join(name);
            if let Ok(meta)=fs::symlink_metadata(&path){
                if !regular_path(&meta,false){return Err(ec::STORAGE_FAILED);}
            }
            if fs::symlink_metadata(&path)
                .is_ok_and(|m| regular_path(&m,false) && m.len() as usize == bytes.len())
                && fs::read(&path).is_ok_and(|data| data == *bytes)
            {
                continue;
            }
            let tmp = self.dir.join(format!("{name}.{}.tmp", id()?));
            fs::write(&tmp, bytes).storage()?;
            fs::rename(&tmp, &path).storage()?;
        }
        let mut cfg = PPOCRV5_CH_MOBILE.config(&self.dir);
        cfg.inference = InferenceOptions::new()
            .with_intra_threads(4)
            .with_inter_threads(1);
        // Same classifier and parameters as RapidOCR's PP-OCRv5 Mobile pipeline in the trial.
        cfg.cls = Some(ClsConfig::new(
            self.dir.join("ch_ppocr_mobile_v2.0_cls_mobile.onnx"),
            [3, 48, 192],
            6,
            0.9,
            vec!["0".into(), "180".into()],
        ));
        self.engine = Some(RapidOcr::new(cfg).map_err(|_| ec::REPORT_OCR_FAILED)?);
        Ok(())
    }

    /// Recognize one page image (PNG/JPEG bytes) and return lines in reading order.
    /// The caller is responsible for session checks; this service never reads the vault.
    pub fn recognize(&mut self, bytes: &[u8]) -> Result<Vec<OcrLine>> {
        let image = image::load_from_memory(bytes)
            .map_err(|_| ec::REPORT_OCR_INPUT_INVALID)?
            .to_rgb8();
        let (w, h) = image.dimensions();
        if w < 16 || h < 16 || w > MAX_SIDE || h > MAX_SIDE || (w as u64) * (h as u64) > MAX_PIXELS
        {
            return Err(ec::REPORT_OCR_INPUT_INVALID);
        }
        self.load()?;
        let output = self
            .engine
            .as_mut()
            .ok_or(ec::REPORT_OCR_FAILED)?
            .run_image(&image)
            .map_err(|_| ec::REPORT_OCR_FAILED)?;
        let sx = 1000.0 / w as f32;
        let sy = 1000.0 / h as f32;
        let mut lines = Vec::new();
        for line in output.lines {
            let text = line.text.trim().to_string();
            if text.is_empty() || !line.score.is_finite() {
                continue;
            }
            let (mut x0, mut y0, mut x1, mut y1) = (
                f32::INFINITY,
                f32::INFINITY,
                f32::NEG_INFINITY,
                f32::NEG_INFINITY,
            );
            for [x, y] in line.bbox.points {
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x);
                y1 = y1.max(y);
            }
            if !(x0.is_finite() && y0.is_finite() && x1.is_finite() && y1.is_finite()) {
                continue;
            }
            let nx0 = (x0.max(0.0) * sx).floor().clamp(0.0, 999.0) as u16;
            let ny0 = (y0.max(0.0) * sy).floor().clamp(0.0, 999.0) as u16;
            let nx1 = (x1.min(w as f32) * sx)
                .ceil()
                .clamp((nx0 + 1) as f32, 1000.0) as u16;
            let ny1 = (y1.min(h as f32) * sy)
                .ceil()
                .clamp((ny0 + 1) as f32, 1000.0) as u16;
            lines.push(OcrLine {
                text,
                confidence: line.score.clamp(0.0, 1.0),
                rect: [nx0, ny0, nx1 - nx0, ny1 - ny0],
            });
        }
        lines.sort_by(|a, b| a.rect[1].cmp(&b.rect[1]).then(a.rect[0].cmp(&b.rect[0])));
        Ok(lines)
    }
}
