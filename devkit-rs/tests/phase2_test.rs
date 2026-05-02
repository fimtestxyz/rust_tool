use image::RgbImage;
use std::fs;
use std::path::Path;
use std::process::Command;

#[test]
fn test_image_conversion() {
    let test_dir = "tests/test_data";
    let output_dir = "test_output";
    
    // We are running from workspace root
    let devkit_path = Path::new("devkit-rs");
    let full_test_dir = devkit_path.join(test_dir);
    let full_output_dir = devkit_path.join(output_dir);

    fs::create_dir_all(&full_test_dir).unwrap();

    // Create a dummy image
    let mut img = RgbImage::new(10, 10);
    for x in 0..10 {
        for y in 0..10 {
            img.put_pixel(x, y, image::Rgb([x as u8 * 20, y as u8 * 20, 0]));
        }
    }
    img.save(full_test_dir.join("test.png")).unwrap();

    // Run the CLI
    let status = Command::new("cargo")
        .args([
            "run",
            "--",
            "media",
            "convert-image",
            "--input",
            test_dir,
            "--output",
            output_dir,
            "--img-format",
            "webp",
        ])
        .current_dir(devkit_path)
        .status()
        .expect("Failed to execute command");

    assert!(status.success());

    // Verify output
    assert!(full_output_dir.join("test.webp").exists());

    // Cleanup
    fs::remove_dir_all(&full_test_dir).unwrap();
    fs::remove_dir_all(&full_output_dir).unwrap();
}
