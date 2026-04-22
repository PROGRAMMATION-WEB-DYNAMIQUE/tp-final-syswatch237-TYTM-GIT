use std::fmt;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use std::fs::OpenOptions;
use sysinfo::System;

#[derive(Debug)]
pub enum SysWatchError {
    SystemError(String),
    IoError(String),
}

impl fmt::Display for SysWatchError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            SysWatchError::SystemError(msg) => write!(f, "System Error: {}", msg),
            SysWatchError::IoError(msg) => write!(f, "IO Error: {}", msg),
        }
    }
}

impl std::error::Error for SysWatchError {}
pub struct CpuInfo {
    pub name: String,
    pub usage: f32,
}

impl fmt::Display for CpuInfo {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:<20} {:>6.2}%", self.name, self.usage)
    }
}

#[derive(Debug, Clone)]
pub struct MemInfo {
    pub total_gb: f32,
    pub used_gb: f32,
    pub available_gb: f32,
}

impl fmt::Display for MemInfo {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let percent = (self.used_gb / self.total_gb) * 100.0;
        write!(
            f,
            "Total: {:.2}GB | Used: {:.2}GB | Available: {:.2}GB | Usage: {:.1}%",
            self.total_gb, self.used_gb, self.available_gb, percent
        )
    }
}

#[derive(Debug, Clone)]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub cpu_usage: f32,
    pub memory_mb: f32,
}

impl fmt::Display for ProcessInfo {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "PID: {:>8} | Name: {:<25} | CPU: {:>6.2}% | Mem: {:>8.2} MB",
            self.pid, self.name, self.cpu_usage, self.memory_mb
        )
    }
}

#[derive(Debug, Clone)]
pub struct SystemSnapshot {
    pub timestamp: String,
    pub cpu_info: CpuInfo,
    pub mem_info: MemInfo,
    pub processes: Vec<ProcessInfo>,
}

impl fmt::Display for SystemSnapshot {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        writeln!(f, "\n╔════════════════════════════════════════════════════════════════╗")?;
        writeln!(f, "║          SYSWATCH - System Monitoring Report                  ║")?;
        writeln!(f, "║ Timestamp: {:<45}║", self.timestamp)?;
        writeln!(f, "╠════════════════════════════════════════════════════════════════╣")?;
        
        writeln!(f, "║ CPU USAGE                                                      ║")?;
        writeln!(f, "║ {}                                       ║", format!("{:<58}", self.cpu_info))?;
        writeln!(f, "╠════════════════════════════════════════════════════════════════╣")?;
        
        writeln!(f, "║ MEMORY INFO                                                    ║")?;
        writeln!(f, "║ {}║", format!("{:<64}", self.mem_info.to_string()))?;
        writeln!(f, "╠════════════════════════════════════════════════════════════════╣")?;
        
        writeln!(f, "║ TOP 5 PROCESSES (by CPU)                                       ║")?;
        for proc in &self.processes {
            writeln!(f, "║ {}║", format!("{:<64}", proc))?;
        }
        
        write!(f, "╚════════════════════════════════════════════════════════════════╝")
    }
}

pub fn collect_snapshot() -> Result<SystemSnapshot, SysWatchError> {
    let mut sys = System::new_all();
    sys.refresh_all();
    
    // Collecter les infos CPU
    let cpu_usage = sys.global_cpu_info().cpu_usage();
    let cpu_info = CpuInfo {
        name: "Global CPU".to_string(),
        usage: cpu_usage,
    };

    // Collecter les infos mémoire
    let total_memory = sys.total_memory() as f32 / (1024.0 * 1024.0); // Convertir en GB
    let used_memory = sys.used_memory() as f32 / (1024.0 * 1024.0);
    let available_memory = sys.available_memory() as f32 / (1024.0 * 1024.0);
    
    let mem_info = MemInfo {
        total_gb: total_memory,
        used_gb: used_memory,
        available_gb: available_memory,
    };

    // Collecter les top 5 processus par CPU
    let mut processes: Vec<ProcessInfo> = sys
        .processes()
        .iter()
        .map(|(_, proc)| ProcessInfo {
            pid: proc.pid().as_u32(),
            name: proc.name().to_string(),
            cpu_usage: proc.cpu_usage(),
            memory_mb: proc.memory() as f32 / (1024.0),
        })
        .collect();

    // Trier par usage CPU et garder top 5
    processes.sort_by(|a, b| b.cpu_usage.partial_cmp(&a.cpu_usage).unwrap());
    processes.truncate(5);

    let timestamp = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();

    Ok(SystemSnapshot {
        timestamp,
        cpu_info,
        mem_info,
        processes,
    })
}

pub fn format_response(snapshot: &SystemSnapshot, command: &str) -> String {
    match command.trim().to_lowercase().as_str() {
        "cpu" => {
            format!(
                "=== CPU INFO ===\n{}\nUsage: {:.2}%\n",
                snapshot.cpu_info.name, snapshot.cpu_info.usage
            )
        }
        "mem" => {
            let percent = (snapshot.mem_info.used_gb / snapshot.mem_info.total_gb) * 100.0;
            format!(
                "=== MEMORY INFO ===\nTotal: {:.2}GB\nUsed: {:.2}GB\nAvailable: {:.2}GB\nUsage: {:.1}%\n",
                snapshot.mem_info.total_gb, snapshot.mem_info.used_gb, 
                snapshot.mem_info.available_gb, percent
            )
        }
        "ps" => {
            let mut result = "=== TOP 5 PROCESSES ===\n".to_string();
            for proc in &snapshot.processes {
                result.push_str(&format!(
                    "PID: {} | Name: {} | CPU: {:.2}% | Mem: {:.2}MB\n",
                    proc.pid, proc.name, proc.cpu_usage, proc.memory_mb
                ));
            }
            result
        }
        "all" => format!("{}", snapshot),
        "help" => {
            "=== AVAILABLE COMMANDS ===\n\
             cpu     - Show CPU information\n\
             mem     - Show memory information\n\
             ps      - Show top 5 processes\n\
             all     - Show complete system snapshot\n\
             help    - Show this help message\n\
             quit    - Disconnect from server\n"
                .to_string()
        }
        "quit" => {
            "BYE\n".to_string()
        }
        _ => format!(
            "Unknown command: '{}'. Type 'help' for available commands.\n",
            command
        ),
    }
}

pub fn log_event(message: &str) {
    let timestamp = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    let log_entry = format!("[{}] {}\n", timestamp, message);
    
    match OpenOptions::new()
        .create(true)
        .append(true)
        .open("syswatch.log")
    {
        Ok(mut file) => {
            let _ = file.write_all(log_entry.as_bytes());
        }
        Err(e) => eprintln!("Error writing to log file: {}", e),
    }
}

fn main() {
    let addr = "127.0.0.1:7878";
    let listener = TcpListener::bind(addr).expect("Failed to bind to port");
    println!("SysWatch server listening on {}", addr);

    let snapshot = Arc::new(Mutex::new(match collect_snapshot() {
        Ok(s) => s,
        Err(_) => panic!("Failed to collect initial snapshot"),
    }));

    // Thread qui rafraîchit les données toutes les 5 secondes
    let snapshot_refresher = Arc::clone(&snapshot);
    thread::spawn(move || loop {
        thread::sleep(Duration::from_secs(5));
        if let Ok(new_snapshot) = collect_snapshot() {
            if let Ok(mut data) = snapshot_refresher.lock() {
                *data = new_snapshot;
            }
        }
    });

    // Accepter les connexions clients
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let snapshot_client = Arc::clone(&snapshot);
                thread::spawn(move || {
                    handle_client(stream, snapshot_client);
                });
            }
            Err(e) => eprintln!("Connection error: {}", e),
        }
    }
}

fn handle_client(mut stream: TcpStream, snapshot: Arc<Mutex<SystemSnapshot>>) {
    let peer_addr = stream.peer_addr().ok();
    if let Ok(addr) = peer_addr {
        println!("New client connected: {}", addr);
        log_event(&format!("CLIENT_CONNECTED: {}", addr));
    }

    let mut buffer = [0; 512];
    loop {
        match stream.read(&mut buffer) {
            Ok(n) if n > 0 => {
                let command = String::from_utf8_lossy(&buffer[..n]).trim().to_string();
                let response = {
                    let data = snapshot.lock().unwrap();
                    format_response(&*data, &command)
                };

                log_event(&format!("COMMAND from {}: {}", peer_addr.map_or("unknown".to_string(), |a| a.to_string()), command));

                if let Err(e) = stream.write_all(response.as_bytes()) {
                    eprintln!("Error writing to client: {}", e);
                    break;
                }

                if response.contains("BYE") {
                    println!("Client {} disconnected", peer_addr.map_or("unknown".to_string(), |a| a.to_string()));
                    log_event(&format!("CLIENT_DISCONNECTED: {}", peer_addr.map_or("unknown".to_string(), |a| a.to_string())));
                    break;
                }
            }
            _ => break,
        }
    }
}
