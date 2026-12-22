//! Windows 내장 글자 인식(Windows.Media.Ocr). 기기 안에서 처리한다. 표의 칸은 나누지 못한다.
use crate::{clip::Block, i18n::tr};
use image::GenericImageView as _;
use windows::{
    Graphics::Imaging::BitmapDecoder,
    Media::Ocr::OcrEngine,
    Storage::Streams::{DataWriter, InMemoryRandomAccessStream},
};

/// 작은 글자는 키워야 잘 읽힌다.
fn enlarge(png: &[u8]) -> Option<Vec<u8>> {
    let image = image::load_from_memory(png).ok()?;
    let (width, height) = image.dimensions();
    if width.max(height) > 1200 {
        return None;
    }
    let mut out = std::io::Cursor::new(Vec::new());
    image
        .resize(width * 2, height * 2, image::imageops::FilterType::CatmullRom)
        .write_to(&mut out, image::ImageFormat::Png)
        .ok()?;
    Some(out.into_inner())
}

fn lines(png: &[u8]) -> windows::core::Result<Vec<String>> {
    let engine = OcrEngine::TryCreateFromUserProfileLanguages()?;
    let stream = InMemoryRandomAccessStream::new()?;
    let writer = DataWriter::CreateDataWriter(&stream)?;
    writer.WriteBytes(png)?;
    writer.StoreAsync()?.join()?;
    writer.DetachStream()?;
    stream.Seek(0)?;
    let bitmap = BitmapDecoder::CreateAsync(&stream)?.join()?.GetSoftwareBitmapAsync()?.join()?;
    let result = engine.RecognizeAsync(&bitmap)?.join()?;
    result
        .Lines()?
        .into_iter()
        .map(|line| {
            let words = line.Words()?.into_iter().map(|w| Ok(w.Text()?.to_string())).collect::<windows::core::Result<Vec<_>>>()?;
            Ok(crate::ocr_text::join(&words))
        })
        .collect()
}

pub fn read(png: &[u8]) -> Result<Vec<Block>, String> {
    let large = enlarge(png);
    let found = lines(large.as_deref().unwrap_or(png)).map_err(|e| {
        let message = tr(
            "Windows 글자 인식을 쓸 수 없습니다. Windows 설정 > 시간 및 언어 > 언어에서 쓰는 언어의 글자 인식(광학 문자 인식)을 설치하세요.",
            "Windows text recognition isn’t available. In Windows Settings > Time & language > Language, install optical character recognition for your language.",
            "Không dùng được nhận dạng chữ của Windows. Trong Cài đặt Windows > Thời gian và ngôn ngữ > Ngôn ngữ, hãy cài nhận dạng ký tự quang học cho ngôn ngữ của bạn.",
        );
        format!("{message} ({:#x})", e.code().0)
    })?;
    if found.is_empty() {
        return Err(tr(
            "이미지에서 읽을 수 있는 글자를 찾지 못했습니다.",
            "No readable text found in the image.",
            "Không tìm thấy chữ đọc được trong ảnh.",
        )
        .into());
    }
    Ok(vec![Block { text: Some(found.join("\n")), rows: None }])
}

#[cfg(test)]
mod tests {
    #[test]
    fn english_text_is_read() {
        let found = super::read(include_bytes!("../../tests/text.png")).expect("글자 인식 언어가 없는 Windows");
        let text = found[0].text.clone().unwrap();
        assert!(text.contains("Hello") && text.contains("2026"), "{text}");
    }
}
