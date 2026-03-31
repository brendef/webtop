use std::net::SocketAddr;

use http_body_util::Full;
use hyper::{Request, Response, body::{Bytes, Incoming}, server::conn::http1, service::service_fn};
use sysinfo::System;
use askama::Template;

use tokio::net::TcpListener;
use hyper_util::rt::TokioIo;

#[derive(Template)]
#[template(path = "index.html")]
struct DashboardTemplate {
    computer_name: String,
}

// handlers 
fn dashboard_handler() -> String{

    let mut sys = System::new_all();
    sys.refresh_all();

    let computer_name = System::host_name().unwrap_or_else(|| "".to_string());

    let dashboard= DashboardTemplate { computer_name };
    dashboard.render().unwrap() // use unwrap for now but handle elegantly later
}

#[tokio::main]
async fn main() {

    // Create a server to render results 

    // Render on the network
     let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    let listener = TcpListener::bind(addr).await.unwrap(); // use unwrap for now but handle elegantly later

    // Continuously accept incoming connections
    loop {
        let (stream, _) = listener.accept().await.unwrap(); // use unwrap for now but handle elegantly later

        let io = TokioIo::new(stream);

        let router = async move |req: Request<Incoming>| -> Result<Response<Full<Bytes>>, hyper::Error>  {
            
            match req.uri().path() {
                "/" => {

                    // only handle GET requests for now
                    if req.method() != hyper::Method::GET {
                        return Ok(Response::builder()
                            .status(405)
                            .body(Full::new(Bytes::from("Method Not Allowed")))
                            .unwrap());
                    };

                    Ok(Response::new(Full::new(Bytes::from(dashboard_handler()))))
                }, 
                _ => {
                    Ok(Response::builder().status(404)
                        .body(Full::new(Bytes::from("Not Found")))
                        .unwrap())
                }
            }

        };

        tokio::task::spawn(async move {
            if let Err(err) = http1::Builder::new()
                .serve_connection(io, service_fn(router))
                .await
            {
                eprintln!("Error serving connection: {:?}", err);
            }
        });
    }

}
