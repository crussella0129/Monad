use monad_server::create_app;

#[tokio::main]
async fn main() {
    let app = create_app();
    let addr = "0.0.0.0:3001";
    println!("Monad server listening on {addr}");
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
