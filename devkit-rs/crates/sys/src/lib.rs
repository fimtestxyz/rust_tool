use anyhow::Result;
use devkit_core::{OutputFormat, SysSubcommands};
use serde::{Deserialize, Serialize};
use std::time::Duration;
use sysinfo::{Pid, System};

#[derive(Serialize, Deserialize, Debug)]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub cpu_usage: f32,
    pub memory_mb: u64,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct PortMapping {
    pub port: u16,
    pub pid: i32,
    pub process_name: String,
}

pub async fn handle_sys_command(command: SysSubcommands, format: OutputFormat) -> Result<()> {
    match command {
        SysSubcommands::Proc { sort, limit } => list_processes(sort, limit, format),
        SysSubcommands::Port { port } => list_ports(port, format),
        SysSubcommands::Top { interval, watch } => show_top(interval, watch, format).await,
        SysSubcommands::Kill { pid, force } => kill_process(pid, force),
    }
}

fn list_processes(sort: String, limit: Option<usize>, format: OutputFormat) -> Result<()> {
    let mut sys = System::new_all();
    sys.refresh_all();

    let mut processes: Vec<ProcessInfo> = sys
        .processes()
        .iter()
        .map(|(pid, process)| ProcessInfo {
            pid: pid.as_u32(),
            name: process.name().to_string(),
            cpu_usage: process.cpu_usage(),
            memory_mb: process.memory() / 1024 / 1024,
        })
        .collect();

    match sort.as_str() {
        "cpu" => processes.sort_by(|a, b| b.cpu_usage.partial_cmp(&a.cpu_usage).unwrap()),
        "mem" => processes.sort_by(|a, b| b.memory_mb.cmp(&a.memory_mb)),
        "pid" => processes.sort_by(|a, b| a.pid.cmp(&b.pid)),
        "name" => processes.sort_by(|a, b| a.name.cmp(&b.name)),
        _ => {}
    }

    if let Some(l) = limit {
        processes.truncate(l);
    }

    match format {
        OutputFormat::Json => println!("{}", serde_json::to_string_pretty(&processes)?),
        OutputFormat::Csv => {
            let mut wtr = csv::Writer::from_writer(std::io::stdout());
            for proc in processes {
                wtr.serialize(proc)?;
            }
            wtr.flush()?;
        }
        OutputFormat::Pretty => {
            use comfy_table::Table;
            let mut table = Table::new();
            table.set_header(vec!["PID", "Name", "CPU %", "Mem (MB)"]);
            for proc in processes {
                table.add_row(vec![
                    proc.pid.to_string(),
                    proc.name,
                    format!("{:.1}", proc.cpu_usage),
                    proc.memory_mb.to_string(),
                ]);
            }
            println!("{table}");
        }
    }

    Ok(())
}

fn list_ports(port_filter: Option<u16>, format: OutputFormat) -> Result<()> {
    #[cfg(target_os = "macos")]
    {
        use libproc::libproc::file_info::{ListFDs, ProcFDType, pidfdinfo};
        use libproc::libproc::net_info::{SocketFDInfo, SocketInfoKind};
        use libproc::libproc::proc_pid::{listpidinfo, name};
        use libproc::processes::{ProcFilter, pids_by_type};

        let mut results = Vec::new();

        if let Ok(pids) = pids_by_type(ProcFilter::All) {
            for pid in pids {
                if let Ok(fds) = listpidinfo::<ListFDs>(pid as i32, 1024) {
                    for fd in fds {
                        if fd.proc_fdtype == ProcFDType::Socket as u32 {
                            if let Ok(socket) = pidfdinfo::<SocketFDInfo>(pid as i32, fd.proc_fd) {
                                if socket.psi.soi_kind == SocketInfoKind::Tcp as i32 {
                                    unsafe {
                                        let port = u16::from_be(
                                            socket.psi.soi_proto.pri_tcp.tcpsi_ini.insi_lport
                                                as u16,
                                        );
                                        if port_filter.is_none() || port_filter == Some(port) {
                                            let process_name = name(pid as i32).unwrap_or_default();
                                            results.push(PortMapping {
                                                port,
                                                pid: pid as i32,
                                                process_name,
                                            });
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        match format {
            OutputFormat::Json => println!("{}", serde_json::to_string_pretty(&results)?),
            OutputFormat::Csv => {
                let mut wtr = csv::Writer::from_writer(std::io::stdout());
                for res in results {
                    wtr.serialize(res)?;
                }
                wtr.flush()?;
            }
            OutputFormat::Pretty => {
                use comfy_table::Table;
                let mut table = Table::new();
                table.set_header(vec!["Port", "PID", "Process"]);
                for res in results {
                    table.add_row(vec![
                        res.port.to_string(),
                        res.pid.to_string(),
                        res.process_name,
                    ]);
                }
                println!("{table}");
            }
        }
    }

    #[cfg(not(target_os = "macos"))]
    {
        println!("Port mapping is currently only optimized for macOS in this demo.");
    }

    Ok(())
}

async fn show_top(interval_ms: u64, watch: bool, _format: OutputFormat) -> Result<()> {
    let mut sys = System::new_all();
    let interval = Duration::from_millis(interval_ms);

    loop {
        sys.refresh_all();

        if watch {
            print!("{}[2J", 27 as char); // Clear screen
        }

        println!("System Metrics (Interval: {}ms)", interval_ms);
        println!("Total Memory: {} MB", sys.total_memory() / 1024 / 1024);
        println!("Used Memory: {} MB", sys.used_memory() / 1024 / 1024);

        for cpu in sys.cpus() {
            println!("CPU {}: {:.1}%", cpu.name(), cpu.cpu_usage());
        }

        if !watch {
            break;
        }
        tokio::time::sleep(interval).await;
    }

    Ok(())
}

fn kill_process(pid: u32, _force: bool) -> Result<()> {
    let mut sys = System::new_all();
    sys.refresh_all();
    if let Some(process) = sys.process(Pid::from(pid as usize)) {
        process.kill();
        println!("Sent kill signal to process {}", pid);
    } else {
        anyhow::bail!("Process {} not found", pid);
    }
    Ok(())
}
