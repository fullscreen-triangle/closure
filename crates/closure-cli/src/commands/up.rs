//! `closure up`: start a city on this machine and open it in the browser.
//!
//! It runs `closure-server` from beside this program, serving the web client
//! from the `web` folder beside it, on the loopback interface only. Nothing
//! here leaves the machine: the server binds 127.0.0.1, and the session token
//! is minted here, as `closure session new` does.

use super::Context;
use anyhow::{Context as _, Result, bail};
use clap::Args as ClapArgs;
use closure_kernel::SessionToken;
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::time::{Duration, Instant};

/// `closure up`.
#[derive(Debug, ClapArgs)]
pub struct Args {
    /// The port on 127.0.0.1 to serve the city on.
    #[arg(long, default_value_t = 8080)]
    port: u16,

    /// The city to open. Any name: the name and the token seed the society.
    #[arg(long, default_value = "somewhere")]
    city: String,

    /// The folder of the built web client. Default: `web` beside this program.
    #[arg(long, env = "CLOSURE_WEB")]
    web: Option<PathBuf>,

    /// Do not open a browser.
    #[arg(long)]
    no_open: bool,
}

/// The folder this program lives in.
pub fn here() -> Result<PathBuf> {
    let exe = std::env::current_exe().context("could not find this program's path")?;
    Ok(exe
        .parent()
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf))
}

fn server_program(dir: &Path) -> PathBuf {
    let name = if cfg!(windows) {
        "closure-server.exe"
    } else {
        "closure-server"
    };
    let beside = dir.join(name);
    if beside.is_file() {
        beside
    } else {
        PathBuf::from(name)
    }
}

/// Kill the server when `up` ends, however it ends.
struct Server(Child);

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Run `closure up`.
pub fn run(ctx: &Context, args: &Args) -> Result<()> {
    let dir = here()?;
    let web = args.web.clone().unwrap_or_else(|| dir.join("web"));
    if !web.join("index.html").is_file() {
        bail!(
            "no web client at {} (expected index.html); pass --web or reinstall",
            web.display()
        );
    }
    let addr = SocketAddr::from(([127, 0, 0, 1], args.port));
    if TcpStream::connect_timeout(&addr, Duration::from_millis(200)).is_ok() {
        bail!("something already listens on {addr}; pass --port to choose another");
    }
    let mut server = Server(
        Command::new(server_program(&dir))
            .arg("--bind")
            .arg(addr.to_string())
            .arg("--web")
            .arg(&web)
            .spawn()
            .context("could not start closure-server")?,
    );
    let ready = Instant::now();
    while TcpStream::connect_timeout(&addr, Duration::from_millis(200)).is_err() {
        if let Some(status) = server.0.try_wait()? {
            bail!("closure-server stopped before it listened ({status})");
        }
        if ready.elapsed() > Duration::from_secs(30) {
            bail!("closure-server did not listen on {addr} within 30 s");
        }
        std::thread::sleep(Duration::from_millis(100));
    }

    let token = SessionToken::generate(&mut rand::rng());
    let mut url = reqwest::Url::parse(&format!("http://{addr}/join"))?;
    url.query_pairs_mut()
        .append_pair("token", token.as_str())
        .append_pair("city", &args.city);
    let url = url.to_string();
    let payload = serde_json::json!({
        "url": url,
        "token": token.as_str(),
        "city": args.city,
        "server": format!("http://{addr}"),
    });
    ctx.emit(&payload, || {
        println!();
        println!("  A city is running on this machine, at http://{addr}");
        println!();
        println!("      {token}   in {}", args.city);
        println!();
        println!("  Open {url}");
        println!("  Agents are tested with `closure test run FILE`; see the");
        println!("  examples folder beside this program. Ctrl+C stops the city.");
        println!();
    })?;
    if !args.no_open {
        let _ = super::session::open_browser(&url);
    }
    let status = server.0.wait()?;
    if !status.success() {
        bail!("closure-server stopped ({status})");
    }
    Ok(())
}
