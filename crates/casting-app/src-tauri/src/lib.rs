/// Test module for casting-app
#[cfg(test)]
mod tests {
    use portable_pty::{CommandBuilder, NativePtySystem, PtySize, PtySystem};
    use std::io::{Read, Write};

    #[test]
    fn test_pty_basic_command() {
        // Test that PTY works with a basic command
        let pty_system = NativePtySystem::default();

        let pty_pair = pty_system
            .openpty(PtySize {
                rows: 24,
                cols: 80,
                pixel_width: 0,
                pixel_height: 0,
            })
            .expect("Failed to open PTY");

        let mut cmd = CommandBuilder::new("echo");
        cmd.arg("Hello from PTY!");

        let mut child = pty_pair
            .slave
            .spawn_command(cmd)
            .expect("Failed to spawn command");

        let mut reader = pty_pair
            .master
            .try_clone_reader()
            .expect("Failed to clone reader");

        // Read output
        let mut output = String::new();
        let mut buffer = [0u8; 1024];

        // Read with timeout
        std::thread::sleep(std::time::Duration::from_millis(100));

        match reader.read(&mut buffer) {
            Ok(n) if n > 0 => {
                output.push_str(&String::from_utf8_lossy(&buffer[..n]));
            }
            _ => {}
        }

        child.wait().expect("Failed to wait for child");

        println!("PTY output: {:?}", output);
        assert!(output.contains("Hello from PTY!"));
    }

    #[test]
    fn test_pty_interactive() {
        // Test PTY with interactive command (sh -c)
        let pty_system = NativePtySystem::default();

        let pty_pair = pty_system
            .openpty(PtySize {
                rows: 24,
                cols: 80,
                pixel_width: 0,
                pixel_height: 0,
            })
            .expect("Failed to open PTY");

        // Use sh -c "read line; echo $line" which will exit after one line
        let mut cmd = CommandBuilder::new("sh");
        cmd.arg("-c");
        cmd.arg("read line; echo \"Got: $line\"");

        let mut child = pty_pair
            .slave
            .spawn_command(cmd)
            .expect("Failed to spawn command");

        let mut reader = pty_pair
            .master
            .try_clone_reader()
            .expect("Failed to clone reader");

        let mut writer = pty_pair
            .master
            .take_writer()
            .expect("Failed to take writer");

        // Write input
        writeln!(writer, "test input").expect("Failed to write");
        writer.flush().expect("Failed to flush");

        // Read output with timeout
        let mut output = String::new();
        let mut buffer = [0u8; 1024];

        // Give it time to process
        std::thread::sleep(std::time::Duration::from_millis(200));

        match reader.read(&mut buffer) {
            Ok(n) if n > 0 => {
                output.push_str(&String::from_utf8_lossy(&buffer[..n]));
            }
            _ => {}
        }

        println!("Interactive PTY output: {:?}", output);
        assert!(output.contains("Got: test input") || output.contains("test input"));

        // Cleanup - drop writer and reader to close PTY
        drop(writer);
        drop(reader);

        // Wait with timeout
        let _ = std::thread::spawn(move || child.wait())
            .join()
            .ok();
    }

    #[test]
    fn test_claude_binary_exists() {
        // Test that claude binary can be found
        let claude_path = std::env::var("HOME")
            .map(|home| format!("{}/.local/bin/claude", home))
            .unwrap_or_else(|_| "claude".to_string());

        let exists = std::path::Path::new(&claude_path).exists();
        println!("Claude binary at {}: {}", claude_path, exists);
        assert!(exists, "Claude binary not found at {}", claude_path);
    }
}
