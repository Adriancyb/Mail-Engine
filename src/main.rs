use mail_engine::run;
use std::net::TcpListener;

#[tokio::main]
async fn main() -> Result<(), std::io::Error> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    println!("Escuchando en http://127.0.0.1:{port}");

    run(listener)?.await;
    Ok(())
}