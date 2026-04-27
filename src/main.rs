use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4};

use tokio::{
    io,
    net::{TcpListener, TcpStream},
};

fn process_socket(socket: TcpStream) {
    let origin_ip: SocketAddr = match socket.peer_addr() {
        Ok(ip_address) => ip_address,
        Err(_) => panic!(),
    };

    println!("{:?}", origin_ip.to_string());
}

#[tokio::main]
async fn main() -> io::Result<()> {
    let address: SocketAddrV4 = SocketAddrV4::new(Ipv4Addr::new(127, 0, 0, 1), 8080);

    let listener: TcpListener = TcpListener::bind(address.to_string()).await?;

    loop {
        let (socket, _) = listener.accept().await?;
        process_socket(socket);
    }
}
