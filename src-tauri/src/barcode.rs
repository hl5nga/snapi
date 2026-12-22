//! QR·바코드 읽기 (macOS 는 Vision 을 쓴다). 기기 안에서 처리한다.
use crate::codes::Code;
use rxing::BarcodeFormat;

pub fn read(png: &[u8]) -> Vec<Code> {
    let Ok(image) = image::load_from_memory(png) else {
        return Vec::new();
    };
    let luma = image.to_luma8();
    let (width, height) = luma.dimensions();
    // 알 수 없는 그림에서 라이브러리가 멈춰도 글자 복사는 이어지게 한다.
    let results = std::panic::catch_unwind(|| rxing::helpers::detect_multiple_in_luma(luma.into_raw(), width, height));
    let mut found: Vec<Code> = Vec::new();
    for result in results.ok().and_then(Result::ok).unwrap_or_default() {
        let value = result.getText().to_string();
        let symbology = match result.getBarcodeFormat() {
            BarcodeFormat::QR_CODE => "QR",
            BarcodeFormat::EAN_13 => "EAN13",
            BarcodeFormat::UPC_A => "UPCA",
            BarcodeFormat::EAN_8 => "EAN8",
            BarcodeFormat::CODE_128 => "Code128",
            BarcodeFormat::CODE_39 => "Code39",
            BarcodeFormat::DATA_MATRIX => "DataMatrix",
            BarcodeFormat::PDF_417 => "PDF417",
            _ => continue, // 나머지 형식은 화면 무늬를 잘못 읽는 일이 많다
        };
        if !value.is_empty() && !found.iter().any(|c| c.value == value) {
            found.push(Code { symbology: symbology.into(), value });
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn qr_in_a_screenshot_is_read() {
        let found = read(include_bytes!("../tests/qr.png"));
        assert_eq!(found, [Code { symbology: "QR".into(), value: "https://example.com/한글".into() }]);
    }

    #[test]
    fn image_without_a_code_gives_nothing() {
        assert!(read(include_bytes!("../tests/text.png")).is_empty());
        assert!(read(b"not a png").is_empty());
    }
}
