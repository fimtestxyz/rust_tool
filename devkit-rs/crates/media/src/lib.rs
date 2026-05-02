use anyhow::Context;
use devkit_core::MediaSubcommands;
use indicatif::{ProgressBar, ProgressStyle};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

pub async fn handle_media_command(args: MediaSubcommands) -> anyhow::Result<()> {
    match args {
        MediaSubcommands::ConvertImage {
            input,
            output,
            img_format,
            quality,
        } => convert_images(&input, &output, &img_format, quality).await,
        MediaSubcommands::ExtractMeta { input } => extract_metadata(&input).await,
    }
}

async fn convert_images(
    input: &str,
    output: &str,
    format: &str,
    quality: u8,
) -> anyhow::Result<()> {
    let input_path = Path::new(input);
    let output_path = Path::new(output);

    if !output_path.exists() {
        std::fs::create_dir_all(output_path).context("Failed to create output directory")?;
    }

    let files: Vec<PathBuf> = if input_path.is_file() {
        vec![input_path.to_path_buf()]
    } else {
        WalkDir::new(input_path)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.path().is_file())
            .map(|e| e.path().to_path_buf())
            .collect()
    };

    let pb = ProgressBar::new(files.len() as u64);
    pb.set_style(
        ProgressStyle::default_bar()
            .template(
                "{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} ({eta})",
            )?
            .progress_chars("#>-"),
    );

    let mut tasks = Vec::new();
    for file in files {
        let output_dir = output_path.to_path_buf();
        let fmt = format.to_string();
        let q = quality;
        let pb_clone = pb.clone();

        tasks.push(tokio::spawn(async move {
            let result = process_single_image(&file, &output_dir, &fmt, q);
            pb_clone.inc(1);
            result
        }));
    }

    for task in tasks {
        task.await??;
    }

    pb.finish_with_message("Done");
    Ok(())
}

fn process_single_image(
    file: &Path,
    output_dir: &Path,
    format: &str,
    _quality: u8,
) -> anyhow::Result<()> {
    let img = image::open(file).context(format!("Failed to open image: {:?}", file))?;
    let file_stem = file
        .file_stem()
        .and_then(|s| s.to_str())
        .context("Invalid filename")?;
    let output_file = output_dir.join(format!("{}.{}", file_stem, format));

    match format.to_lowercase().as_str() {
        "webp" => {
            // Simple webp encoding using the image crate (which supports webp)
            img.save_with_format(&output_file, image::ImageFormat::WebP)
                .context("Failed to save WebP image")?;
        }
        "jpeg" | "jpg" => {
            img.save_with_format(&output_file, image::ImageFormat::Jpeg)
                .context("Failed to save JPEG image")?;
        }
        "png" => {
            img.save_with_format(&output_file, image::ImageFormat::Png)
                .context("Failed to save PNG image")?;
        }
        _ => anyhow::bail!("Unsupported format: {}", format),
    }

    Ok(())
}

async fn extract_metadata(input: &str) -> anyhow::Result<()> {
    println!("Extracting metadata from {} (using placeholder)", input);
    Ok(())
}
