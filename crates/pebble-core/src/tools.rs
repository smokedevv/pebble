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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VideoCompressTarget {
    Discord10Mb,
    Telegram25Mb,
}

impl VideoCompressTarget {
    pub fn target_mb(self) -> f64 {
        match self {
            VideoCompressTarget::Discord10Mb => 9.2,
            VideoCompressTarget::Telegram25Mb => 23.5,
        }
    }

    pub fn suffix(self) -> &'static str {
        match self {
            VideoCompressTarget::Discord10Mb => "-discord10mb",
            VideoCompressTarget::Telegram25Mb => "-telegram25mb",
        }
    }
}

/// Compress a video locally to fit comfortably under Discord (10 MB) or Telegram (25 MB) limits.
pub fn compress_video_for_messenger(input: &Path, target: VideoCompressTarget) -> Result<PathBuf> {
    if !command_exists("ffmpeg") {
        return Err(PebbleError::CommandFailed(
            "Для стиснення відео потрібен ffmpeg (sudo apt install ffmpeg)".into(),
        ));
    }

    let in_s = input.to_string_lossy();
    let duration_secs = probe_media_duration(&in_s).unwrap_or(60.0).max(2.0);
    let total_kbits = target.target_mb() * 8192.0;
    let audio_kbps = if duration_secs > 180.0 { 64.0 } else { 96.0 };
    let video_kbps = ((total_kbits / duration_secs) - audio_kbps).clamp(180.0, 4500.0) as u32;

    let output = unique_output_path(input, target.suffix(), "mp4");
    let out_s = output.to_string_lossy();
    let vb = format!("{video_kbps}k");
    let ab = format!("{}k", audio_kbps as u32);
    let maxrate = format!("{}k", (video_kbps as f64 * 1.15) as u32);
    let bufsize = format!("{}k", video_kbps * 2);

    run_command(
        "ffmpeg",
        &[
            "-y",
            "-i",
            &in_s,
            "-c:v",
            "libx264",
            "-preset",
            "fast",
            "-b:v",
            &vb,
            "-maxrate",
            &maxrate,
            "-bufsize",
            &bufsize,
            "-vf",
            "scale='min(1280,iw)':-2",
            "-c:a",
            "aac",
            "-b:a",
            &ab,
            "-movflags",
            "+faststart",
            &out_s,
        ],
    )?;

    Ok(output)
}

fn probe_media_duration(path: &str) -> Option<f64> {
    if !command_exists("ffprobe") {
        return None;
    }
    let out = run_command(
        "ffprobe",
        &[
            "-v",
            "error",
            "-show_entries",
            "format=duration",
            "-of",
            "default=noprint_wrappers=1:nokey=1",
            path,
        ],
    )
    .ok()?;
    out.trim().parse::<f64>().ok()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PdfQuality {
    Screen,
    Ebook,
    Printer,
}

impl PdfQuality {
    pub fn gs_preset(self) -> &'static str {
        match self {
            PdfQuality::Screen => "/screen",
            PdfQuality::Ebook => "/ebook",
            PdfQuality::Printer => "/printer",
        }
    }
}

/// Compress a PDF locally using Ghostscript without uploading it anywhere.
pub fn compress_pdf(input: &Path, quality: PdfQuality) -> Result<PathBuf> {
    if !command_exists("gs") {
        return Err(PebbleError::CommandFailed(
            "Для стиснення PDF потрібен Ghostscript (sudo apt install ghostscript)".into(),
        ));
    }

    let output = unique_output_path(input, "-compressed", "pdf");
    let in_s = input.to_string_lossy();
    let out_arg = format!("-sOutputFile={}", output.to_string_lossy());
    let preset_arg = format!("-dPDFSETTINGS={}", quality.gs_preset());

    run_command(
        "gs",
        &[
            "-sDEVICE=pdfwrite",
            "-dCompatibilityLevel=1.4",
            &preset_arg,
            "-dNOPAUSE",
            "-dQUIET",
            "-dBATCH",
            &out_arg,
            &in_s,
        ],
    )?;

    Ok(output)
}

/// Compress and optionally downscale an image locally (JPG output, 80% quality, max 1920px).
pub fn compress_image(input: &Path, quality: u8, max_dim: u32) -> Result<PathBuf> {
    let q = quality.clamp(35, 95);
    let output = unique_output_path(input, "-small", "jpg");
    let in_s = input.to_string_lossy();
    let out_s = output.to_string_lossy();
    let resize_arg = format!("{max_dim}x{max_dim}>");
    let q_str = q.to_string();

    if command_exists("magick") {
        run_command(
            "magick",
            &[&in_s, "-resize", &resize_arg, "-quality", &q_str, &out_s],
        )?;
        return Ok(output);
    }

    if command_exists("convert") {
        run_command(
            "convert",
            &[&in_s, "-resize", &resize_arg, "-quality", &q_str, &out_s],
        )?;
        return Ok(output);
    }

    if command_exists("python3") {
        let script = "import sys; from PIL import Image; im = Image.open(sys.argv[1]).convert('RGB'); im.thumbnail((int(sys.argv[3]), int(sys.argv[3]))); im.save(sys.argv[2], 'JPEG', quality=int(sys.argv[4]), optimize=True)";
        let dim_s = max_dim.to_string();
        if run_command("python3", &["-c", script, &in_s, &out_s, &dim_s, &q_str]).is_ok() {
            return Ok(output);
        }
    }

    if command_exists("ffmpeg") {
        let vf = format!("scale='min({max_dim},iw)':'min({max_dim},ih)':force_original_aspect_ratio=decrease");
        run_command("ffmpeg", &["-y", "-i", &in_s, "-vf", &vf, "-q:v", "4", &out_s])?;
        return Ok(output);
    }

    Err(PebbleError::CommandFailed(
        "Для стиснення фото встановіть imagemagick, python3-pil або ffmpeg".into(),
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
