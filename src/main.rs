#![forbid(unsafe_code)]
//! sigmaos-accelerate — hardware acceleration device/context CLI.
//!
//! Usage:
//!   sigmaos-accelerate [--store f] device add <id> <gpu|npu|dsp|vpu|fpga> |
//!                      device list | device get <id> | device remove <id> |
//!                      device by-type <type> | device available | device busy |
//!                      device utilization <id> <pct> | device temp <id> <c> |
//!                      device state <id> <available|busy|error|disabled>
//!   sigmaos-accelerate [--store f] ctx create <device-id> | ctx list |
//!                      ctx get <id> | ctx activate <id> | ctx delete <id>
//!   sigmaos-accelerate [--store f] stats
//!
//! Store: --store > $SIGMAOS_ACCEL_STORE > XDG state sigmaos-accelerate/accelerate.json.

use accelerate::{AccelManager, DeviceState, DeviceType};
use std::path::PathBuf;
use std::process::ExitCode;

fn store_path(args: &[String]) -> PathBuf {
    if let Some(i) = args.iter().position(|a| a == "--store") {
        if let Some(p) = args.get(i + 1) {
            return PathBuf::from(p);
        }
    }
    if let Ok(p) = std::env::var("SIGMAOS_ACCEL_STORE") {
        return PathBuf::from(p);
    }
    let base = std::env::var("XDG_STATE_HOME")
        .map(PathBuf::from)
        .or_else(|_| std::env::var("HOME").map(|h| PathBuf::from(h).join(".local/state")))
        .unwrap_or_else(|_| PathBuf::from("/tmp"));
    base.join("sigmaos-accelerate").join("accelerate.json")
}

fn strip_store(args: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let mut skip = false;
    for a in args {
        if skip {
            skip = false;
            continue;
        }
        if a == "--store" {
            skip = true;
            continue;
        }
        out.push(a.clone());
    }
    out
}

fn fail(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("sigmaos-accelerate: {msg}");
    ExitCode::FAILURE
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-accelerate [--store f] device|ctx|stats");
    std::process::exit(2);
}

fn parse_dtype(s: &str) -> Option<DeviceType> {
    Some(match s.to_ascii_lowercase().as_str() {
        "gpu" => DeviceType::GPU,
        "npu" => DeviceType::NPU,
        "dsp" => DeviceType::DSP,
        "vpu" => DeviceType::VPU,
        "fpga" => DeviceType::FPGA,
        _ => return None,
    })
}

fn parse_dstate(s: &str) -> Option<DeviceState> {
    Some(match s.to_ascii_lowercase().as_str() {
        "available" => DeviceState::Available,
        "busy" => DeviceState::Busy,
        "error" => DeviceState::Error,
        "disabled" => DeviceState::Disabled,
        _ => return None,
    })
}

fn save(m: &AccelManager, path: &std::path::Path) -> Result<(), String> {
    if let Some(p) = path.parent() {
        std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
    }
    m.save_to(path).map_err(|e| format!("save: {e}"))
}

fn print_device(d: &accelerate::AccelDevice) {
    println!(
        "{}\t{:?}\t{:?}\tutil={:.0}%\ttemp={:.0}C",
        d.id, d.device_type, d.state, d.utilization, d.temperature
    );
}

fn main() -> ExitCode {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let path = store_path(&raw);
    let args = strip_store(&raw);
    let Some(cmd) = args.first() else { usage() };
    let rest = &args[1..];

    let mut m = AccelManager::new();
    if let Err(e) = m.load_from(&path) {
        return fail(format!("load {}: {e}", path.display()));
    }

    let mut dirty = true;
    let result: Result<(), String> = match cmd.as_str() {
        "device" => match rest.first().map(String::as_str) {
            Some("add") => {
                let (Some(id), Some(ty)) = (rest.get(1), rest.get(2)) else {
                    usage()
                };
                let Some(dt) = parse_dtype(ty) else {
                    return fail("bad type (gpu|npu|dsp|vpu|fpga)");
                };
                let did = m.add_device(id.clone(), dt);
                println!("{did}");
                Ok(())
            }
            Some("list") => {
                for d in m.list_devices() {
                    print_device(d);
                }
                dirty = false;
                Ok(())
            }
            Some("get") => {
                let Some(id) = rest.get(1) else { usage() };
                match m.get_device(id) {
                    Some(d) => {
                        println!("id: {}", d.id);
                        println!("type: {:?}", d.device_type);
                        println!("state: {:?}", d.state);
                        println!("utilization: {:.1}%", d.utilization);
                        println!("temperature: {:.1}C", d.temperature);
                        println!("created_at: {}", d.created_at);
                        if let Some(mem) = &d.memory_info {
                            println!("memory: {:?}", mem);
                        }
                        dirty = false;
                        Ok(())
                    }
                    None => Err(format!("device '{id}' not found")),
                }
            }
            Some("remove") => {
                let Some(id) = rest.get(1) else { usage() };
                if m.remove_device(id) {
                    Ok(())
                } else {
                    Err(format!("device '{id}' not found"))
                }
            }
            Some("by-type") => {
                let Some(dt) = rest.get(1).and_then(|s| parse_dtype(s)) else {
                    return fail("bad type");
                };
                for d in m.get_devices_by_type(&dt) {
                    print_device(d);
                }
                dirty = false;
                Ok(())
            }
            Some("available") => {
                for d in m.get_available_devices() {
                    print_device(d);
                }
                dirty = false;
                Ok(())
            }
            Some("busy") => {
                for d in m.get_busy_devices() {
                    print_device(d);
                }
                dirty = false;
                Ok(())
            }
            Some("utilization") => {
                let (Some(id), Some(v)) = (rest.get(1), rest.get(2)) else {
                    usage()
                };
                let Ok(v) = v.parse::<f64>() else {
                    return fail("utilization must be a number");
                };
                if m.update_device_utilization(id, v) {
                    println!("{id}: {v}%");
                    Ok(())
                } else {
                    Err(format!("device '{id}' not found"))
                }
            }
            Some("temp") => {
                let (Some(id), Some(v)) = (rest.get(1), rest.get(2)) else {
                    usage()
                };
                let Ok(v) = v.parse::<f64>() else {
                    return fail("temperature must be a number");
                };
                if m.update_device_temperature(id, v) {
                    println!("{id}: {v}C");
                    Ok(())
                } else {
                    Err(format!("device '{id}' not found"))
                }
            }
            Some("state") => {
                let (Some(id), Some(st)) = (rest.get(1), rest.get(2)) else {
                    usage()
                };
                let Some(state) = parse_dstate(st) else {
                    return fail("bad state (available|busy|error|disabled)");
                };
                if m.set_device_state(id, state) {
                    println!("{id}: {st}");
                    Ok(())
                } else {
                    Err(format!("device '{id}' not found"))
                }
            }
            _ => usage(),
        },
        "ctx" => match rest.first().map(String::as_str) {
            Some("create") => {
                let Some(dev) = rest.get(1) else { usage() };
                match m.create_context(dev) {
                    Some(id) => {
                        println!("{id}");
                        Ok(())
                    }
                    None => Err(format!("device '{dev}' not found or unavailable")),
                }
            }
            Some("list") => {
                for c in m.list_contexts() {
                    println!(
                        "{}\t{:?}\tdevice={}\tmem={}MB",
                        c.id, c.state, c.device_id, c.memory_allocated_mb
                    );
                }
                dirty = false;
                Ok(())
            }
            Some("get") => {
                let Some(id) = rest.get(1) else { usage() };
                match m.get_context(id) {
                    Some(c) => {
                        println!("id: {}", c.id);
                        println!("state: {:?}", c.state);
                        println!("device: {}", c.device_id);
                        println!("memory_mb: {}", c.memory_allocated_mb);
                        println!("streams: {}", c.stream_count);
                        dirty = false;
                        Ok(())
                    }
                    None => Err(format!("context '{id}' not found")),
                }
            }
            Some("activate") => {
                let Some(id) = rest.get(1) else { usage() };
                if m.activate_context(id) {
                    println!("activated {id}");
                    Ok(())
                } else {
                    Err(format!("context '{id}' not found"))
                }
            }
            Some("delete") => {
                let Some(id) = rest.get(1) else { usage() };
                if m.delete_context(id) {
                    Ok(())
                } else {
                    Err(format!("context '{id}' not found"))
                }
            }
            _ => usage(),
        },
        "stats" => {
            let s = m.get_statistics();
            println!("{s:?}");
            dirty = false;
            Ok(())
        }
        _ => usage(),
    };

    match result {
        Ok(()) => {
            if dirty {
                if let Err(e) = save(&m, &path) {
                    return fail(e);
                }
            }
            ExitCode::SUCCESS
        }
        Err(e) => fail(e),
    }
}
