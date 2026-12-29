use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    process::Command,
};

const HEADROOM: usize = 4096;

#[derive(Default)]
struct Function<'a> {
    name: &'a str,
    frame: usize,
    calls: Vec<u32>,
}

fn objdump() -> super::Result<PathBuf> {
    if let Some(path) = std::env::var_os("LLVM_OBJDUMP") {
        return Ok(path.into());
    }
    let output = Command::new("rustc")
        .args(["--print", "target-libdir"])
        .output()?;
    let dir = std::str::from_utf8(&output.stdout)?.trim();
    let tool = Path::new(dir)
        .with_file_name("bin")
        .join(format!("llvm-objdump{}", std::env::consts::EXE_SUFFIX));
    if !tool.is_file() {
        return Err("install the stack checker with rustup component add llvm-tools-preview or set LLVM_OBJDUMP".into());
    }
    Ok(tool)
}

fn number(value: &str) -> Option<u32> {
    match value.strip_prefix("0x") {
        Some(hex) => u32::from_str_radix(hex, 16).ok(),
        None => value.parse().ok(),
    }
}

fn functions(text: &str) -> super::Result<BTreeMap<u32, Function<'_>>> {
    let mut functions = BTreeMap::new();
    let mut current = None;
    for line in text.lines() {
        if let Some((address, name)) = line
            .strip_suffix(">:")
            .and_then(|line| line.split_once(" <"))
        {
            let address = u32::from_str_radix(address.trim(), 16)?;
            current = Some(functions.entry(address).or_insert_with(|| Function {
                name,
                ..Default::default()
            }));
            continue;
        }
        let Some(f) = current.as_deref_mut() else {
            continue;
        };
        let Some((_, instruction)) = line.split_once(':') else {
            continue;
        };
        let Some((op, args)) = instruction.trim().split_once(char::is_whitespace) else {
            continue;
        };
        let args = args.split('@').next().unwrap().trim();
        match op.trim_end_matches(".w") {
            "push" | "vpush" => {
                let size = if args.starts_with("{d") { 8 } else { 4 };
                f.frame += size * args.split(',').count();
            }
            "sub" | "subw" if args.starts_with("sp,") => {
                let amount = args
                    .split_once('#')
                    .and_then(|(_, n)| number(n))
                    .ok_or_else(|| {
                        format!("unknown stack allocation in {}: {instruction}", f.name)
                    })?;
                f.frame += amount as usize;
            }
            "bl" | "blx" => {
                if let Some(target) = args.split_whitespace().next().and_then(number) {
                    f.calls.push(target);
                }
            }
            _ => {}
        }
    }
    if !functions.values().any(|f| f.frame > 0)
        || !functions
            .values()
            .any(|f| f.calls.iter().any(|a| functions.contains_key(a)))
    {
        return Err("missing stack frames or direct calls in ARM disassembly".into());
    }
    Ok(functions)
}

fn depth(
    address: u32,
    functions: &BTreeMap<u32, Function>,
    depths: &mut BTreeMap<u32, (usize, Option<u32>)>,
) -> usize {
    if let Some((size, _)) = depths.get(&address) {
        return *size;
    }
    let f = &functions[&address];
    depths.insert(address, (0, None));
    let mut child = None;
    let mut peak = 0;
    for &callee in &f.calls {
        if functions.contains_key(&callee) {
            let size = depth(callee, functions, depths);
            if size > peak {
                peak = size;
                child = Some(callee);
            }
        }
    }
    let total = f.frame + peak;
    depths.insert(address, (total, child));
    total
}

fn check(text: &str, reserve: usize) -> super::Result<usize> {
    let functions = functions(text)?;
    let mut depths = BTreeMap::new();
    let (peak, root) = functions
        .keys()
        .map(|&a| (depth(a, &functions, &mut depths), a))
        .max()
        .unwrap();
    if peak + HEADROOM > reserve {
        let path = std::iter::successors(Some(root), |a| depths[a].1)
            .map(|a| format!("{} ({} bytes)", functions[&a].name, functions[&a].frame))
            .collect::<Vec<_>>()
            .join(" -> ");
        return Err(format!("native stack estimate {peak} bytes plus {HEADROOM} bytes headroom exceeds {reserve} bytes available: {path}").into());
    }
    Ok(peak)
}

pub fn verify(elf: &Path, reserve: usize) -> super::Result<usize> {
    let output = Command::new(objdump()?)
        .args(["--disassemble", "--no-show-raw-insn", "--demangle"])
        .arg(elf)
        .output()?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into_owned().into());
    }
    check(std::str::from_utf8(&output.stdout)?, reserve)
}

#[cfg(test)]
mod tests {
    use super::*;
    const BOOT: &str = "00027574 <main>:
27574: push {r4, r5, r6, r7, lr}
2757a: push.w {r8, r9, r10, r11}
2757c: sub.w sp, sp, #0x23c0
27580: sub sp, #4
281f6: bl 0x418a8 <load_all>
000418a8 <load_all>:
418a8: push {r4, r5, r6, r7, lr}
418ac: push.w {r8, r9, r10, r11}
418b0: sub.w sp, sp, #0x6300
418b4: sub sp, #12";

    #[test]
    fn rejects_the_toucan_boot_overflow_even_when_both_frames_fit_individually() {
        let error = check(BOOT, 32600).unwrap_err().to_string();
        assert!(error.contains("34584") && error.contains("main") && error.contains("load_all"));
    }

    #[test]
    fn sibling_calls_reuse_stack_and_headroom_is_reserved() {
        let text = "10 <main>:
10: sub sp, #512
12: bl 0x20
16: bl 0x30
20 <a>:
20: subw sp, sp, #1024
30 <b>:
30: sub sp, #512";
        assert_eq!(check(text, 1536 + HEADROOM).unwrap(), 1536);
        assert!(check(text, 1535 + HEADROOM).is_err());
        assert!(check("", 32600).is_err());
    }
}
