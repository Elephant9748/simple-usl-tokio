use tokio::io::AsyncReadExt;
use tokio::net::UnixStream;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let instance_signature =
        std::env::var("HYPRLAND_INSTANCE_SIGNATURE").expect("HYPRLAND_INSTANCE_SIGNATURE not set");
    let socket_path = format!("/run/user/1000/hypr/{}/.socket2.sock", instance_signature);

    let mut stream = UnixStream::connect(socket_path).await?;
    let mut buffer = [0u8; 10]; // 10-byte fixed buffer
    let mut leftover = Vec::new();

    println!("Listening for events...");

    loop {
        let n = stream.read(&mut buffer).await?;
        if n == 0 {
            break; // EOF
        }

        for &byte in &buffer[..n] {
            if byte == b'\n' {
                if let Ok(s) = String::from_utf8(leftover.clone())
                    && (s.starts_with("workspace>>") || s.starts_with("activewindow>>"))
                {
                    println!("{s}");
                }
                leftover.clear();
            } else {
                leftover.push(byte);
            }
        }
    }
    Ok(())
}
