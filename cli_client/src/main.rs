use std::io::{self, BufRead, BufReader, Read, Write};
use std::thread::{self};

use interprocess::TryClone;
use interprocess::local_socket::traits::Stream;
use interprocess::local_socket::{GenericFilePath, ToFsName};

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() != 2 {
        eprintln!("Usage: {} <socket_path|pipe_path>", args[0]);
        eprint!("On Windows, use a named pipe path like \\\\.\\pipe\\homelab-manager.sock\n");
        std::process::exit(1);
    }

    let socket_path = &args[1];

    let path = socket_path
        .clone()
        .to_fs_name::<GenericFilePath>()
        .expect("Failed to convert socket path to GenericFilePath");

    let conn = interprocess::local_socket::Stream::connect(path).expect(&format!(
        "Failed to connect to server at path: {socket_path}"
    ));

    let mut reader = BufReader::new(conn.try_clone().expect("Failed to clone reader"));
    let mut writer = conn;

    let stdin_thread = thread::spawn(move || -> io::Result<()> {
        let stdin = io::stdin();
        let mut stdin = stdin.lock();

        let mut buffer = String::new();

        loop {
            buffer.clear();

            if stdin.read_line(&mut buffer)? == 0 {
                break;
            }

            writer.write_all(buffer.as_bytes())?;
            writer.flush()?;
        }

        Ok(())
    });

    let stdout_thread = thread::spawn(move || -> io::Result<()> {
        let stdout = io::stdout();
        let mut stdout = stdout.lock();

        let mut chunk = [0u8; 4096];

        loop {
            let buffered_len = {
                let buf = reader.buffer();
                if !buf.is_empty() {
                    stdout.write_all(buf)?;
                    stdout.flush()?;
                    buf.len()
                } else {
                    0
                }
            };
            if buffered_len > 0 {
                reader.consume(buffered_len);
                continue;
            }

            let n = reader.read(&mut chunk)?;
            if n == 0 {
                break;
            }

            stdout.write_all(&chunk[..n])?;
            stdout.flush()?;
        }

        Ok(())
    });

    stdin_thread
        .join()
        .expect("stdin thread panicked")
        .expect("stdin thread failed");
    stdout_thread
        .join()
        .expect("stdout thread panicked")
        .expect("stdout thread failed");
}
