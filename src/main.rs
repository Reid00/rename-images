use clap::Parser;
use clap::command;
use hex;
use rand;
use regex::Regex;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

use crate::show::show_ascii;

pub mod show;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
enum Cli {
    /// Rename images in a directory
    Rename {
        /// need to prcocess directory
        #[arg(short, long)]
        directory: String,

        /// prefix for new file name
        #[arg(short, long, default_value_t = String::from("image"))]
        prefix: String,

        /// keep original extension [default ture]
        #[arg(short, long, default_value_t = true)]
        keep_extension: bool,

        /// use sequential number instead of random string [default false]
        #[arg(short, long, default_value_t = false)]
        sequential: bool,
    },
}

// 支持的图片扩展名
const SUPPORTED_EXTENSIONS: [&str; 8] = ["jpg", "jpeg", "png", "gif", "bmp", "webp", "tiff", "svg"];

/// 检查文件是否为支持的图片类型
fn is_image_file(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| SUPPORTED_EXTENSIONS.contains(&ext.to_lowercase().as_str()))
        .unwrap_or(false)
}

/// 生成随机文件名
fn generate_random_name() -> String {
    let random_bytes: [u8; 16] = rand::random();
    hex::encode(random_bytes)
}

/// 重命名图片文件
fn rename_images(directory: &str, prefix: &str, keep_extension: bool, sequential: bool) {
    println!("start rename directory: {}", directory);

    // 收集所有图片文件
    let mut image_paths: Vec<PathBuf> = WalkDir::new(directory)
        .min_depth(1)
        .max_depth(1) // 只处理当前目录，不递归
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file() && is_image_file(e.path()))
        .map(|e| e.path().to_path_buf())
        .collect();

    println!("found {} images", image_paths.len());

    // 按修改时间排序
    image_paths.sort_by_key(|path| {
        fs::metadata(path)
            .and_then(|m| m.modified())
            .unwrap_or_else(|_| std::time::SystemTime::UNIX_EPOCH)
    });

    // 处理已存在的前缀文件，避免命名冲突
    let existing_files: HashSet<String> = WalkDir::new(directory)
        .min_depth(1)
        .max_depth(1)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
        .filter_map(|e| e.file_name().to_str().map(|s| s.to_string()))
        .collect();

    // 重命名文件
    for (i, path) in image_paths.iter().enumerate() {
        // 获取原始扩展名
        let ext = if keep_extension {
            path.extension()
                .and_then(|e| e.to_str())
                .map(|e| format!(".{}", e))
                .unwrap_or_default()
        } else {
            String::new()
        };

        // 生成新文件名
        let new_name = if sequential {
            format!("{}_{}{}", prefix, i + 1, ext)
        } else {
            let mut name;
            loop {
                name = format!("{}_{}{}", prefix, generate_random_name(), ext);
                if !existing_files.contains(&name) {
                    break;
                }
            }
            name
        };

        // 构建新路径
        let new_path = path.parent().unwrap().join(&new_name);

        // 执行重命名
        println!("rename: {:?} -> {:?}", path.file_name().unwrap(), new_name);
        if let Err(e) = fs::rename(path, &new_path) {
            eprintln!("rename failed: {}", e);
        }
    }

    println!("rename completed");
}

fn main() {
    show_ascii();
    let cli = Cli::parse();

    match cli {
        Cli::Rename {
            directory,
            prefix,
            keep_extension,
            sequential,
        } => {
            // 验证前缀是否合法
            let re = Regex::new(r"^[\u4e00-\u9fa5a-zA-Z0-9_-]+$").unwrap();
            if !re.is_match(&prefix) {
                // eprintln!("错误: 前缀只能包含字母、数字、下划线和连字符");
                eprintln!(
                    "error: only contains letters, numbers, underscores, and hyphens and chinese characters"
                );
                std::process::exit(1);
            }
            rename_images(&directory, &prefix, keep_extension, sequential);
        }
    }
}
