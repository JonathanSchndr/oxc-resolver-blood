use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

use oxc_resolver::{ResolveOptions, Resolver, TsconfigDiscovery, TsconfigOptions, TsconfigReferences};

fn main() {
    let mut args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
        std::process::exit(2);
    }
    let cmd = args.remove(0);
    let flags = Flags::parse(&args);
    match cmd.as_str() {
        "resolve" => std::process::exit(cmd_resolve(&flags)),
        "batch" => std::process::exit(cmd_batch(&flags)),
        "bench" => std::process::exit(cmd_bench(&flags)),
        "-h" | "--help" => {
            usage();
        }
        _ => {
            usage();
            std::process::exit(2);
        }
    }
}

fn usage() {
    eprintln!("rust-oxc-resolver resolve --dir DIR [--tsconfig FILE] [--require] SPEC");
    eprintln!("rust-oxc-resolver batch --dir DIR --queries FILE [--tsconfig FILE] [--require]");
    eprintln!("rust-oxc-resolver bench --dir DIR --queries FILE [--tsconfig FILE] [--iters N] [--warm]");
}

struct Flags {
    dir: String,
    tsconfig: String,
    queries: String,
    specifier: String,
    require: bool,
    warm: bool,
    iters: u32,
}

impl Flags {
    fn parse(args: &[String]) -> Self {
        let mut f = Flags {
            dir: String::new(),
            tsconfig: String::new(),
            queries: String::new(),
            specifier: String::new(),
            require: false,
            warm: false,
            iters: 0,
        };
        let mut i = 0;
        while i < args.len() {
            match args[i].as_str() {
                "--dir" if i + 1 < args.len() => {
                    f.dir = args[i + 1].clone();
                    i += 2;
                }
                "--tsconfig" if i + 1 < args.len() => {
                    f.tsconfig = args[i + 1].clone();
                    i += 2;
                }
                "--queries" if i + 1 < args.len() => {
                    f.queries = args[i + 1].clone();
                    i += 2;
                }
                "--iters" if i + 1 < args.len() => {
                    f.iters = args[i + 1].parse().unwrap_or(0);
                    i += 2;
                }
                "--require" => {
                    f.require = true;
                    i += 1;
                }
                "--warm" => {
                    f.warm = true;
                    i += 1;
                }
                other if !other.starts_with('-') && f.specifier.is_empty() => {
                    f.specifier = other.to_string();
                    i += 1;
                }
                _ => i += 1,
            }
        }
        f
    }
}

fn options(flags: &Flags) -> ResolveOptions {
    let tsconfig = if flags.tsconfig.is_empty() {
        None
    } else {
        Some(TsconfigDiscovery::Manual(TsconfigOptions {
            config_file: PathBuf::from(&flags.tsconfig),
            references: TsconfigReferences::Disabled,
        }))
    };
    ResolveOptions {
        extensions: vec![
            ".ts".into(),
            ".tsx".into(),
            ".mts".into(),
            ".cts".into(),
            ".js".into(),
            ".jsx".into(),
            ".mjs".into(),
            ".cjs".into(),
            ".json".into(),
        ],
        main_fields: vec!["module".into(), "main".into()],
        condition_names: if flags.require {
            vec!["node".into(), "require".into()]
        } else {
            vec!["node".into(), "import".into()]
        },
        tsconfig,
        ..ResolveOptions::default()
    }
}

fn abs(path: &str) -> PathBuf {
    let p = PathBuf::from(path);
    if p.is_absolute() {
        p
    } else {
        env::current_dir().unwrap().join(p)
    }
}

fn cmd_resolve(flags: &Flags) -> i32 {
    if flags.dir.is_empty() || flags.specifier.is_empty() {
        usage();
        return 2;
    }
    let resolver = Resolver::new(options(flags));
    match resolver.resolve(abs(&flags.dir), &flags.specifier) {
        Ok(r) => {
            println!("{}", r.path().display());
            0
        }
        Err(e) => {
            println!("ERR\t{e}");
            1
        }
    }
}

fn load_queries(path: &str) -> Vec<(String, String)> {
    let text = fs::read_to_string(path).unwrap_or_default();
    let mut out = Vec::new();
    for line in text.lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((a, b)) = line.split_once('\t') {
            out.push((a.to_string(), b.to_string()));
        } else {
            out.push((String::new(), line.to_string()));
        }
    }
    out
}

fn from_dir(root: &Path, rel: &str) -> PathBuf {
    if rel.is_empty() {
        root.to_path_buf()
    } else {
        root.join(rel)
    }
}

fn cmd_batch(flags: &Flags) -> i32 {
    if flags.dir.is_empty() || flags.queries.is_empty() {
        usage();
        return 2;
    }
    let root = abs(&flags.dir);
    let resolver = Resolver::new(options(flags));
    for (rel, spec) in load_queries(&flags.queries) {
        let dir = from_dir(&root, &rel);
        match resolver.resolve(&dir, &spec) {
            Ok(r) => println!("{spec}\tOK\t{}", r.path().display()),
            Err(e) => println!("{spec}\tERR\t{e}"),
        }
    }
    0
}

fn cmd_bench(flags: &Flags) -> i32 {
    if flags.dir.is_empty() || flags.queries.is_empty() {
        usage();
        return 2;
    }
    let root = abs(&flags.dir);
    let queries = load_queries(&flags.queries);
    let iters = if flags.iters == 0 { 1 } else { flags.iters };
    let opts = options(flags);
    let mut resolver = Resolver::new(opts.clone());
    if flags.warm {
        for (rel, spec) in &queries {
            let dir = from_dir(&root, rel);
            let _ = resolver.resolve(&dir, spec);
        }
    }
    let start = Instant::now();
    let mut resolved = 0u64;
    for _ in 0..iters {
        if !flags.warm {
            resolver = Resolver::new(opts.clone());
        }
        for (rel, spec) in &queries {
            let dir = from_dir(&root, rel);
            let _ = resolver.resolve(&dir, spec);
            resolved += 1;
        }
    }
    let elapsed = start.elapsed().as_nanos();
    println!(
        "queries={} iters={} resolved={} elapsed_ns={} warm={}",
        queries.len(),
        iters,
        resolved,
        elapsed,
        flags.warm
    );
    0
}
