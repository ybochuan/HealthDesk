// Isolated native account preflight only; OCR intentionally unavailable.
#[derive(Debug)]
pub struct OcrLine {
    pub text: String,
    pub confidence: f32,
    pub rect: [u16; 4],
}
pub struct OcrService;
impl OcrService {
    pub fn new(_: std::path::PathBuf) -> Self {
        Self
    }
    pub fn recognize(&mut self, _: &[u8]) -> super::Result<Vec<OcrLine>> {
        Err("ocrNotInSessionHarness")
    }
}
