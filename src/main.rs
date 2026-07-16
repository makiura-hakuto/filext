//! filext
//!
//! ディレクトリ内のファイルを拡張子ごとに集計するCLIツール。

mod gencomp;

use clap::Parser;
use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::Path;

/// コマンドライン引数
#[derive(Parser)]
#[command(name = "filext")]
#[command(version)]
#[command(about = "ディレクトリ内のファイルを拡張子ごとに集計するCLIツール")]
pub(crate) struct Args {
    /// 集計対象のディレクトリ
    #[arg(default_value = ".")]
    path: String,

    /// 補完ファイルを生成する
    #[arg(long, default_value_t = false)]
    completions: bool,
}

/// 指定されたディレクトリ内のファイルを拡張子ごとに集計する。
///
/// 戻り値は、拡張子をキー、ファイル数と合計サイズを値とするHashMapである。
fn count_extensions(path: &str) -> io::Result<HashMap<String, (usize, u64)>> {
    let mut counts = HashMap::new();

    let entries = fs::read_dir(path)?;

    for entry in entries {
        let entry = entry?;
        let path = entry.path();

        if !path.is_file() {
            continue;
        }

        if let Some(ext) = path.extension() {
            let ext = ext.to_string_lossy().to_string();
            let size = fs::metadata(&path)?.len();

            let entry = counts.entry(ext).or_insert((0, 0));
            entry.0 += 1;
            entry.1 += size;
        }
    }

    Ok(counts)
}

/// 拡張子ごとの集計結果を標準出力に表示する。
fn print_counts(counts: &HashMap<String, (usize, u64)>) {
    for (ext, (count, size)) in counts {
        println!("{}: {} files, {} bytes", ext, count, size);
    }
}

/// コマンドライン引数を解析し、集計処理を実行する。
fn main() {
    let args = Args::parse();

    if args.completions {
        gencomp::generate(Path::new("completions"));
        println!("Completion files generated in completions/");
        return;
    }

    match count_extensions(&args.path) {
        Ok(counts) => print_counts(&counts),
        Err(e) => eprintln!("Error: {}", e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count_extensions() {
        let result = count_extensions(".");
        assert!(result.is_ok());
    }

    #[test]
    fn test_invalid_directory() {
        let result = count_extensions("this_directory_does_not_exist");
        assert!(result.is_err());
    }
}