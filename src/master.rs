use std::io::{Read, Write, BufRead, BufReader};
use std::net::TcpStream;
use std::collections::HashMap;

fn main() {
    println!("╔════════════════════════════════════════════════════════════════╗");
    println!("║           SYSWATCH - ADMIN CONTROL PANEL (MASTER)             ║");
    println!("╚════════════════════════════════════════════════════════════════╝\n");

    let mut connections: HashMap<String, TcpStream> = HashMap::new();
    let stdin = std::io::stdin();
    let mut reader = BufReader::new(stdin);
    let mut input = String::new();

    loop {
        println!("\n[Admin] Commands: connect <name> <host:port> | list | select <name> | send <cmd> | quit");
        print!("> ");
        std::io::stdout().flush().unwrap();
        
        input.clear();
        if reader.read_line(&mut input).is_err() {
            break;
        }

        let parts: Vec<&str> = input.trim().split_whitespace().collect();
        if parts.is_empty() {
            continue;
        }

        match parts[0] {
            "connect" => {
                if parts.len() < 3 {
                    eprintln!("Usage: connect <name> <host:port>");
                    continue;
                }
                let name = parts[1];
                let addr = parts[2];
                
                match TcpStream::connect(addr) {
                    Ok(stream) => {
                        connections.insert(name.to_string(), stream);
                        println!("✓ Connected to {} at {}", name, addr);
                    }
                    Err(e) => eprintln!("✗ Failed to connect: {}", e),
                }
            }
            "list" => {
                println!("\nConnected machines:");
                for (name, _) in &connections {
                    println!("  • {}", name);
                }
                if connections.is_empty() {
                    println!("  (None)");
                }
            }
            "select" => {
                if parts.len() < 2 {
                    eprintln!("Usage: select <name>");
                    continue;
                }
                let name = parts[1];
                interactive_client(&mut connections, name);
            }
            "send" => {
                if parts.len() < 3 {
                    eprintln!("Usage: send <name> <command>");
                    continue;
                }
                let name = parts[1];
                let command = parts[2..].join(" ");
                
                if let Some(stream) = connections.get_mut(name) {
                    send_command(stream, &command);
                }
            }
            "quit" | "exit" => {
                println!("Disconnecting all clients...");
                break;
            }
            _ => println!("Unknown command. Type 'help' for available commands."),
        }
    }
}

fn interactive_client(connections: &mut HashMap<String, TcpStream>, name: &str) {
    println!("\n╔════════════════════════════════════════════════════════════════╗");
    println!("║ Connected to: {} (type 'exit' to return)", name);
    println!("╚════════════════════════════════════════════════════════════════╝\n");

    let stdin = std::io::stdin();
    let mut reader = BufReader::new(stdin);
    let mut input = String::new();

    loop {
        print!("[{}]> ", name);
        std::io::stdout().flush().unwrap();
        
        input.clear();
        if reader.read_line(&mut input).is_err() {
            break;
        }

        let command = input.trim();
        if command == "exit" || command == "quit" {
            break;
        }

        if let Some(stream) = connections.get_mut(name) {
            send_command(stream, command);
        } else {
            eprintln!("✗ Not connected to {}", name);
            break;
        }
    }
}

fn send_command(stream: &mut TcpStream, command: &str) {
    match stream.write_all(command.as_bytes()) {
        Ok(_) => {
            let mut buffer = [0; 4096];
            match stream.read(&mut buffer) {
                Ok(n) if n > 0 => {
                    let response = String::from_utf8_lossy(&buffer[..n]);
                    println!("{}", response);
                }
                _ => eprintln!("✗ No response from server"),
            }
        }
        Err(e) => eprintln!("✗ Failed to send command: {}", e),
    }
}
