use clap::Parser;
use clap::command;
use hex;
use rand;
use regex::Regex;
use std::collections::{HashSet, HashMap};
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

        /// max depth of directory to process
        #[arg(short, long, default_value_t = 1)]
        max_depth: u8,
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

/// 重命名图片文件（按目录分组，每个目录内序号独立）
fn rename_images(
    directory: &str,
    prefix: &str,
    keep_extension: bool,
    sequential: bool,
    max_depth: usize,
) {
    println!("start rename directory: {}", directory);

    // 1. 收集所有图片文件，并按父目录分组
    let mut dir_groups: HashMap<PathBuf, Vec<PathBuf>> = HashMap::new();

    WalkDir::new(directory)
        .min_depth(1)
        .max_depth(max_depth)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file() && is_image_file(e.path()))
        .for_each(|entry| {
            // 获取文件的父目录路径（作为分组key）
            let parent_dir = entry.path().parent().unwrap().to_path_buf();
            // 将文件路径加入对应目录的分组
            dir_groups
                .entry(parent_dir)
                .or_default()
                .push(entry.path().to_path_buf());
        });

    println!("found {} directories containing images", dir_groups.len());

    // 2. 遍历每个目录分组，单独处理重命名
    for (dir, image_paths) in dir_groups {
        println!("\nstart directory: {:?}", dir);
        println!("found {} images in this directory", image_paths.len());

        // 对当前目录的图片按修改时间排序
        let mut sorted_paths = image_paths;
        sorted_paths.sort_by_key(|path| {
            fs::metadata(path)
                .and_then(|m| m.modified())
                .unwrap_or_else(|_| std::time::SystemTime::UNIX_EPOCH)
        });

        // 收集当前目录下已存在的文件名（用于避免冲突）
        let existing_files: HashSet<String> = WalkDir::new(&dir)
            .min_depth(1)
            .max_depth(1) // 只看当前目录，不递归子目录
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_file())
            .filter_map(|e| e.file_name().to_str().map(|s| s.to_string()))
            .collect();

        // 3. 对当前目录的图片进行重命名（序号在当前目录内独立）
        for (i, path) in sorted_paths.iter().enumerate() {
            // 获取原始扩展名
            let ext = if keep_extension {
                path.extension()
                    .and_then(|e| e.to_str())
                    .map(|e| format!(".{}", e))
                    .unwrap_or_default()
            } else {
                String::new()
            };

            // 生成新文件名（每个目录内序号从1开始）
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

            // 构建新路径（当前目录下的新文件名）
            let new_path = dir.join(&new_name);

            // 执行重命名
            println!("renaming: {:?} -> {:?}", path.file_name().unwrap(), new_name);
            if let Err(e) = fs::rename(path, &new_path) {
                eprintln!("rename failed: {}", e);
            }
        }
    }

    println!("\nall directories renamed");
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
            max_depth,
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
            rename_images(
                &directory,
                &prefix,
                keep_extension,
                sequential,
                max_depth.into(),
            );
        }
    }
}
