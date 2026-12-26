//! Local everyday file tools (no sketchy online converter websites!):
//! 1. Multi-category local converter: Photos, Videos, Audio, Documents
//! 2. Photo GPS & EXIF metadata stripper
//! 3. Local multi-PDF merger

use crate::sys::{command_exists, run_command};
use crate::{PebbleError, Result};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConvertCategory {
    Photo,
    Video,
    Audio,
    Document,
}

impl ConvertCategory {
    pub const ALL: &'static [ConvertCategory] = &[
        ConvertCategory::Photo,
        ConvertCategory::Video,
        ConvertCategory::Audio,
        ConvertCategory::Document,
    ];

    pub fn title_uk(self) -> &'static str {
        match self {
            ConvertCategory::Photo => "Фото",
            ConvertCategory::Video => "Відео",
            ConvertCategory::Audio => "Аудіо",
            ConvertCategory::Document => "Документи",
        }
    }

    pub fn title_en(self) -> &'static str {
        match self {
            ConvertCategory::Photo => "Photos",
            ConvertCategory::Video => "Video",
            ConvertCategory::Audio => "Audio",
            ConvertCategory::Document => "Documents",
        }
    }

    pub fn hint_uk(self) -> &'static str {
        match self {
            ConvertCategory::Photo => "Приймає .heic, .webp, .png, .jpg, .bmp, .tiff, .avif",
            ConvertCategory::Video => "Приймає .mkv, .mov, .avi, .webm, .mp4 (можна навіть витягти звук у .mp3 або зробити .gif)",
            ConvertCategory::Audio => "Приймає .wav, .flac, .ogg, .m4a, .mp3, .opus",
            ConvertCategory::Document => "Приймає .docx, .odt, .rtf, .pptx, .xlsx, .txt (потрібен LibreOffice)",
        }
    }

    pub fn hint_en(self) -> &'static str {
        match self {
            ConvertCategory::Photo => "Accepts .heic, .webp, .png, .jpg, .bmp, .tiff, .avif",
            ConvertCategory::Video => "Accepts .mkv, .mov, .avi, .webm, .mp4 (can also extract .mp3 audio or make a .gif)",
            ConvertCategory::Audio => "Accepts .wav, .flac, .ogg, .m4a, .mp3, .opus",
            ConvertCategory::Document => "Accepts .docx, .odt, .rtf, .pptx, .xlsx, .txt (requires LibreOffice)",
        }
    }

    pub fn formats(self) -> &'static [&'static str] {
        match self {
            ConvertCategory::Photo => &["jpg", "png", "webp", "pdf"],
            ConvertCategory::Video => &["mp4", "webm", "mkv", "gif", "mp3"],
            ConvertCategory::Audio => &["mp3", "wav", "flac", "ogg", "m4a"],
            ConvertCategory::Document => &["pdf", "docx", "odt", "txt"],
        }
    }
}

/// Convert a file locally according to its category and target extension.
pub fn convert_file_in_category(
    input: &Path,
    category: ConvertCategory,
    target_ext: &str,
) -> Result<PathBuf> {
    let ext = target_ext.trim().trim_start_matches('.').to_lowercase();
    if ext.is_empty() || !ext.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Err(PebbleError::InvalidInput("Некоректний формат файлу".into()));
    }

    match category {
        ConvertCategory::Photo => convert_photo(input, &ext),
        ConvertCategory::Video => convert_video(input, &ext),
        ConvertCategory::Audio => convert_audio(input, &ext),
        ConvertCategory::Document => convert_document(input, &ext),
    }
}

/// Backward-compatible photo converter helper.
pub fn convert_file(input: &Path, target_ext: &str) -> Result<PathBuf> {
    convert_file_in_category(input, ConvertCategory::Photo, target_ext)
}

fn convert_photo(input: &Path, ext: &str) -> Result<PathBuf> {
    let output = unique_output_path(input, "", ext);
    let in_s = input.to_string_lossy();
    let out_s = output.to_string_lossy();

    let is_heic = input
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| {
            let l = e.to_ascii_lowercase();
            l == "heic" || l == "heif"
        })
        .unwrap_or(false);

    if is_heic && command_exists("heif-convert") && (ext == "jpg" || ext == "png") {
        run_command("heif-convert", &[&in_s, &out_s])?;
        return Ok(output);
    }

    if command_exists("magick") {
        run_command("magick", &[&in_s, &out_s])?;
        return Ok(output);
    }

    if command_exists("convert") {
        run_command("convert", &[&in_s, &out_s])?;
        return Ok(output);
    }

    if ext != "pdf" && command_exists("ffmpeg") {
        run_command("ffmpeg", &["-y", "-i", &in_s, &out_s])?;
        return Ok(output);
    }

    if command_exists("python3") {
        let script = "import sys; from PIL import Image; im = Image.open(sys.argv[1]); im = im.convert('RGB') if sys.argv[3] in ('jpg','jpeg','pdf') else im; im.save(sys.argv[2])";
        if run_command("python3", &["-c", script, &in_s, &out_s, ext]).is_ok() {
            return Ok(output);
        }
    }

    Err(PebbleError::CommandFailed(
        "Для конвертації фото встановіть imagemagick, ffmpeg або libheif-examples".into(),
    ))
}

fn convert_video(input: &Path, ext: &str) -> Result<PathBuf> {
    if !command_exists("ffmpeg") {
        return Err(PebbleError::CommandFailed(
            "Для конвертації відео потрібен ffmpeg (sudo apt install ffmpeg)".into(),
        ));
    }

    let output = unique_output_path(input, "", ext);
    let in_s = input.to_string_lossy();
    let out_s = output.to_string_lossy();

    match ext {
        "mp3" => {
            run_command(
                "ffmpeg",
                &["-y", "-i", &in_s, "-vn", "-q:a", "2", &out_s],
            )?;
        }
        "gif" => {
            run_command(
                "ffmpeg",
                &[
                    "-y",
                    "-i",
                    &in_s,
                    "-vf",
                    "fps=12,scale=640:-1:flags=lanczos",
                    &out_s,
                ],
            )?;
        }
        _ => {
            run_command("ffmpeg", &["-y", "-i", &in_s, &out_s])?;
        }
    }
    Ok(output)
}

fn convert_audio(input: &Path, ext: &str) -> Result<PathBuf> {
    if !command_exists("ffmpeg") {
        return Err(PebbleError::CommandFailed(
            "Для конвертації аудіо потрібен ffmpeg (sudo apt install ffmpeg)".into(),
        ));
    }

    let output = unique_output_path(input, "", ext);
    let in_s = input.to_string_lossy();
    let out_s = output.to_string_lossy();

    run_command("ffmpeg", &["-y", "-i", &in_s, "-vn", &out_s])?;
    Ok(output)
}

fn convert_document(input: &Path, ext: &str) -> Result<PathBuf> {
    let bin = if command_exists("libreoffice") {
        "libreoffice"
    } else if command_exists("soffice") {
        "soffice"
    } else {
        return Err(PebbleError::CommandFailed(
            "Для конвертації документів потрібен LibreOffice (можна встановити у розділі «Програми»)".into(),
        ));
    };

    let parent = input.parent().unwrap_or_else(|| Path::new("."));
    let in_s = input.to_string_lossy();
    let out_dir = parent.to_string_lossy();

    run_command(bin, &["--headless", "--convert-to", ext, "--outdir", &out_dir, &in_s])?;

    let stem = input
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("document");
    Ok(parent.join(format!("{stem}.{ext}")))
}

/// Create a clean copy of a photo with GPS coordinates, camera model, and EXIF stripped.
pub fn strip_photo_metadata(input: &Path) -> Result<PathBuf> {
    let ext = input
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("jpg")
        .to_lowercase();
    let output = unique_output_path(input, "-clean", &ext);
    let in_s = input.to_string_lossy();
    let out_s = output.to_string_lossy();

    if command_exists("exiftool") {
        std::fs::copy(input, &output)?;
        run_command("exiftool", &["-overwrite_original", "-all=", &out_s])?;
        return Ok(output);
    }

    if command_exists("magick") {
        run_command("magick", &[&in_s, "-strip", &out_s])?;
        return Ok(output);
    }

    if command_exists("convert") {
        run_command("convert", &[&in_s, "-strip", &out_s])?;
        return Ok(output);
    }

    if command_exists("ffmpeg") {
        run_command(
            "ffmpeg",
            &["-y", "-i", &in_s, "-map_metadata", "-1", &out_s],
        )?;
        return Ok(output);
    }

    if command_exists("python3") {
        let script = "import sys; from PIL import Image; im = Image.open(sys.argv[1]); clean = Image.new(im.mode, im.size); clean.putdata(list(im.getdata())); clean.save(sys.argv[2])";
        if run_command("python3", &["-c", script, &in_s, &out_s]).is_ok() {
            return Ok(output);
        }
    }

    Err(PebbleError::CommandFailed(
        "Для видалення метаданих встановіть exiftool, imagemagick або ffmpeg".into(),
    ))
}

/// Merge 2 or more PDF files locally into a single combined PDF.
pub fn merge_pdfs(inputs: &[PathBuf]) -> Result<PathBuf> {
    if inputs.len() < 2 {
        return Err(PebbleError::InvalidInput(
            "Оберіть щонайменше 2 PDF-файли для об'єднання".into(),
        ));
    }

    let first = &inputs[0];
    let output = unique_output_path(first, "-merged", "pdf");
    let out_s = output.to_string_lossy().to_string();

    if command_exists("pdfunite") {
        let mut owned: Vec<String> = inputs
            .iter()
            .map(|p| p.to_string_lossy().to_string())
            .collect();
        owned.push(out_s);
        let refs: Vec<&str> = owned.iter().map(String::as_str).collect();
        run_command("pdfunite", &refs)?;
        return Ok(output);
    }

    if command_exists("qpdf") {
        let mut owned = vec!["--empty".to_string(), "--pages".to_string()];
        for p in inputs {
            owned.push(p.to_string_lossy().to_string());
        }
        owned.push("--".to_string());
        owned.push(out_s);
        let refs: Vec<&str> = owned.iter().map(String::as_str).collect();
        run_command("qpdf", &refs)?;
        return Ok(output);
    }

    if command_exists("gs") {
        let mut owned = vec![
            "-dBATCH".to_string(),
            "-dNOPAUSE".to_string(),
            "-q".to_string(),
            "-sDEVICE=pdfwrite".to_string(),
            format!("-sOutputFile={out_s}"),
        ];
        for p in inputs {
            owned.push(p.to_string_lossy().to_string());
        }
        let refs: Vec<&str> = owned.iter().map(String::as_str).collect();
        run_command("gs", &refs)?;
        return Ok(output);
    }

    Err(PebbleError::CommandFailed(
        "Для об'єднання PDF потрібен poppler-utils (pdfunite), qpdf або ghostscript".into(),
    ))
}

fn unique_output_path(input: &Path, suffix: &str, new_ext: &str) -> PathBuf {
    let parent = input.parent().unwrap_or_else(|| Path::new("."));
    let stem = input
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("output");

    let candidate = parent.join(format!("{stem}{suffix}.{new_ext}"));
    if !candidate.exists() {
        return candidate;
    }

    for i in 2..1000 {
        let next = parent.join(format!("{stem}{suffix}-{i}.{new_ext}"));
        if !next.exists() {
            return next;
        }
    }
    candidate
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exposes_formats_for_all_categories() {
        for cat in ConvertCategory::ALL {
            assert!(!cat.formats().is_empty());
        }
    }
}
