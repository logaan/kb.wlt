mod install_kit;
mod probe;
mod stack;

use kb_component_build::{
    Contract, compile_with_renderer,
    products::{self, Renderer},
};
use std::{
    env,
    error::Error,
    fs,
    path::{Path, PathBuf},
    process::Command,
};
use xtask::{
    FirmwareImage, NOSD_APPLICATION_START, S140_V7_APPLICATION_START, STOCK_APPLICATION_START,
    targets,
};

type Result<T = ()> = std::result::Result<T, Box<dyn Error>>;

fn main() {
    if let Err(error) = run() {
        eprintln!("error: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result {
    let args: Vec<_> = env::args().skip(1).collect();
    match args.as_slice() {
        [command, elf, output, options @ ..] if command == "uf2" => {
            let (target, options) = match options {
                [flag, board, rest @ ..] if flag == "--target" => {
                    (Some(targets::find(board).ok_or_else(|| format!("unknown firmware target: {board}"))?), rest)
                }
                options => (None, options),
            };
            let base = match options {
                [] => target.map_or(STOCK_APPLICATION_START, |target| target.flash_origin),
                [option] => application_start(option)?,
                _ => return Err("expected at most one flash origin".into()),
            };
            let end = target.map_or(xtask::application_end(base, true), |target| target.flash_end(base));
            convert(elf, output, base, end)
        }
        [command, board, images, output] if command == "install-kit" => install_kit::generate(board, Path::new(images), Path::new(output)),
        [command, name, options @ ..] if command == "build" => build(name, options),
        [command] if command == "check" => check(),
        [command, directory] if command == "verify-release" => {
            let names = fs::read_dir(directory)?
                .map(|entry| entry.map(|entry| entry.file_name().to_string_lossy().into_owned()))
                .collect::<std::io::Result<Vec<_>>>()?;
            targets::verify_release_names(&names)?;
            for target in targets::TARGETS {
                let image = Path::new(directory).join(format!("{}.uf2", target.name));
                xtask::verify_uf2_addresses(&fs::read(&image)?, target.flash_origin, target.flash_end(target.flash_origin))
                    .map_err(|error| format!("{}: {error}", image.display()))?;
            }
            println!("Release contains exactly the six supported UF2 images within their application flash ranges");
            Ok(())
        }
        [command] if command == "targets" => {
            for target in targets::TARGETS {
                println!("{}|{}|{}|{:#x}|{}", target.name, target.binary, target.features, target.flash_origin,
                    if target.flash_origin == S140_V7_APPLICATION_START { "--s140v7" } else { "" });
            }
            Ok(())
        }
        [command, directory] if command == "probe-firmware" => {
            for product in products::FIRMWARE {
                let core = Path::new(directory)
                    .join(product.directory)
                    .join(format!("{}.core.wasm", product.contract.name()));
                probe::check(product.contract, &[core], product.renderer)?;
            }
            Ok(())
        }
        [command, contract, paths @ ..] if command == "probe" && !paths.is_empty() => {
            let contract = match contract.as_str() {
                "braille" => Contract::Braille,
                "keyboard" => Contract::Keyboard,
                _ => return Err("probe contract must be braille or keyboard".into()),
            };
            let (display, paths) = match paths {
                [flag, paths @ ..] if flag == "--display" && !paths.is_empty() => (Renderer::Preview, paths),
                paths => (Renderer::None, paths),
            };
            let paths = paths.iter().map(PathBuf::from).collect::<Vec<_>>();
            probe::check(contract, &paths, display)?;
            println!("Component execution probe passed");
            Ok(())
        }
        _ => Err("usage: cargo xtask targets\n       cargo xtask build TARGET [--source file.wlt] [--nosd|--s140v7|--s140v6]\n       cargo xtask uf2 firmware.elf output.uf2 [--target TARGET] [--nosd|--s140v7|--s140v6]\n       cargo xtask probe-firmware DIRECTORY\n       cargo xtask probe <braille|keyboard> [--display] entry.core.wasm [leaf.core.wasm]\n       cargo xtask verify-release DIRECTORY\n       cargo xtask check".into()),
    }
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

fn checked(command: &mut Command) -> Result {
    let status = command.status()?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("command failed with {status}: {command:?}").into())
    }
}

fn check() -> Result {
    checked(Command::new("cargo").current_dir(root()).args([
        "test",
        "--workspace",
        "--locked",
        "--features",
        "kb-display/lvgl,kb-display/oled",
    ]))?;
    checked(Command::new("cargo").current_dir(root()).args([
        "check",
        "--locked",
        "-p",
        "kb-core",
        "-p",
        "kb-component-runtime",
        "-p",
        "kb-display",
        "--features",
        "kb-display/lvgl,kb-display/oled",
        "--target",
        "thumbv7em-none-eabihf",
    ]))
}

fn application_start(option: &str) -> Result<u32> {
    match option {
        "--nosd" => Ok(NOSD_APPLICATION_START),
        "--s140v7" => Ok(S140_V7_APPLICATION_START),
        "--s140v6" => Ok(STOCK_APPLICATION_START),
        _ => Err(format!("unsupported flash origin: {option}").into()),
    }
}

fn build(name: &str, options: &[String]) -> Result {
    let target = targets::find(name)
        .ok_or_else(|| format!("unknown firmware target: {name}; run cargo xtask targets"))?;
    let root = root();
    let mut source = root.join(target.source());
    let mut base = target.flash_origin;
    let mut options = options.iter();
    while let Some(option) = options.next() {
        match option.as_str() {
            "--source" => source = PathBuf::from(options.next().ok_or("--source requires a path")?),
            _ => base = application_start(option)?,
        }
    }
    let suffix = if base == NOSD_APPLICATION_START {
        "-nosd"
    } else if base == target.flash_origin {
        ""
    } else if base == S140_V7_APPLICATION_START {
        "-s140v7"
    } else {
        "-s140v6"
    };
    let artifact_name = format!("{name}{suffix}");
    let component_dir = root.join("target/components").join(&artifact_name);
    let source = source.canonicalize()?;
    let product = target.product;
    let artifacts =
        compile_with_renderer(&source, &component_dir, product.contract, product.renderer)?;
    probe::check(
        product.contract,
        core::slice::from_ref(&artifacts.core_path),
        product.renderer,
    )?;
    println!("Component execution probe passed");
    let firmware_target = root.join("firmware/nrf52840/target");
    checked(
        Command::new("cargo")
            .current_dir(root.join("firmware/nrf52840"))
            .args([
                "build",
                "--release",
                "--locked",
                "--target",
                "thumbv7em-none-eabihf",
                "--no-default-features",
                "--features",
                target.features,
                "--bin",
                target.binary,
            ])
            .env("CARGO_TARGET_DIR", &firmware_target)
            .env("KB_FLASH_ORIGIN", format!("{base:#x}"))
            .env(
                match product.contract {
                    Contract::Braille => "KB_BRAILLE_WASM",
                    Contract::Keyboard => "KB_KEYBOARD_WASM",
                },
                &artifacts.core_path,
            ),
    )?;
    let dist = root.join("dist");
    fs::create_dir_all(&dist)?;
    let elf = dist.join(format!("{artifact_name}.elf"));
    fs::copy(
        firmware_target
            .join("thumbv7em-none-eabihf/release")
            .join(target.binary),
        &elf,
    )?;
    fs::copy(
        artifacts.component_path,
        dist.join(format!("{artifact_name}.component.wasm")),
    )?;
    convert(
        &elf,
        dist.join(format!("{artifact_name}.uf2")),
        base,
        target.flash_end(base),
    )
}

fn convert(elf: impl AsRef<Path>, output: impl AsRef<Path>, base: u32, end: u32) -> Result {
    let elf = elf.as_ref();
    let bytes = fs::read(elf)?;
    let firmware = FirmwareImage::from_elf_with_limit(&bytes, base, end)?;
    let reserve = xtask::ram_reserve(&bytes)?;
    if reserve < 16 * 1024 {
        return Err(format!("firmware leaves {reserve} bytes of RAM for the native stack; at least 16384 are required").into());
    }
    let peak = stack::verify(elf, reserve)?;
    let output = output.as_ref();
    if let Some(parent) = output
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent)?;
    }
    fs::write(output, firmware.uf2_with_limit(end)?)?;
    println!(
        "{}: {} flash bytes at {base:#x}; {reserve} bytes native RAM reserve, {peak} bytes estimated direct-call stack",
        output.display(),
        firmware.data.len()
    );
    Ok(())
}
