//! xpilot-edge: co-located WebTransport + WSS sidecar for XPilot game servers.

use anyhow::Context;
use tokio_util::sync::CancellationToken;
use tracing::{error, info};
use xpilot_edge::config::Config;
use xpilot_edge::spawn;

fn install_crypto() -> anyhow::Result<()> {
    // rustls 0.23 requires an explicit crypto provider. Use ring (pure-Rust
    // assembly, no aws-lc C toolchain) so the musl/alpine build stays simple.
    rustls::crypto::ring::default_provider()
        .install_default()
        .map_err(|_| anyhow::anyhow!("rustls crypto provider already installed"))
        .or_else(|e| {
            // Already installed (e.g. by tests) is fine.
            let _ = e;
            Ok(())
        })
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    install_crypto()?;
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .with_target(false)
        .init();

    let cfg = Config::from_env().context("config")?;
    if std::env::args().nth(1).as_deref() == Some("health") {
        std::process::exit(health(&cfg));
    }
    info!(
        bind = %cfg.bind,
        game = %cfg.game_addr,
        host = %cfg.public_host,
        "starting xpilot-edge {}",
        env!("CARGO_PKG_VERSION")
    );

    let shutdown = CancellationToken::new();
    let stop = shutdown.clone();
    tokio::spawn(async move {
        let _ = tokio::signal::ctrl_c().await;
        info!("SIGINT, shutting down");
        stop.cancel();
    });
    // SIGTERM (docker/systemd)
    #[cfg(unix)]
    {
        let stop = shutdown.clone();
        tokio::spawn(async move {
            if let Ok(mut sig) =
                tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            {
                let _ = sig.recv().await;
                info!("SIGTERM, shutting down");
                stop.cancel();
            }
        });
    }

    let mut running = spawn(cfg, shutdown.clone()).await?;
    info!(
        addr = %running.addr,
        cert_hash = %running.cert_hash_b64(),
        "ready"
    );
    // biased: on SIGTERM/SIGINT both branches can be ready (the listeners end
    // because of the shutdown); prefer the clean path. A listener ending while
    // shutdown is not cancelled is a failure: exit 1 so the supervisor restarts us.
    let ended = tokio::select! {
        biased;
        _ = shutdown.cancelled() => None,
        res = running.wait() => Some(res),
    };
    match ended {
        None => running.stop().await?,
        Some(_) if shutdown.is_cancelled() => {}
        Some(res) => {
            let why = match res {
                Err(e) => format!("{e:#}"),
                Ok(()) => "listener task ended".to_string(),
            };
            error!("edge listener failed, exiting so the supervisor restarts us: {why}");
            std::process::exit(1);
        }
    }
    info!("bye");
    Ok(())
}

/// `xpilot-edge health`: container healthcheck. Healthy when both the TCP
/// (HTTPS/WSS) listener and the UDP (WebTransport) socket are held on the
/// configured port. The UDP probe tries to bind the same address: success
/// means nobody holds it, i.e. WebTransport is down.
fn health(cfg: &Config) -> i32 {
    use std::net::{SocketAddr, TcpStream, UdpSocket};
    use std::time::Duration;
    let port = cfg.bind.port();
    // Probe loopback in the configured family ([::] with bindv6only=1 does not
    // accept on 127.0.0.1).
    let tcp_target = if cfg.bind.ip().is_unspecified() {
        if cfg.bind.is_ipv6() {
            SocketAddr::from((std::net::Ipv6Addr::LOCALHOST, port))
        } else {
            SocketAddr::from(([127, 0, 0, 1], port))
        }
    } else {
        cfg.bind
    };
    if TcpStream::connect_timeout(&tcp_target, Duration::from_secs(3)).is_err() {
        eprintln!("unhealthy: no TCP listener on {tcp_target}");
        return 1;
    }
    match UdpSocket::bind(cfg.bind) {
        Ok(_) => {
            eprintln!(
                "unhealthy: UDP {} is not bound (WebTransport down)",
                cfg.bind
            );
            1
        }
        Err(e) if e.kind() == std::io::ErrorKind::AddrInUse => 0,
        Err(e) => {
            eprintln!("unhealthy: UDP probe on {}: {e}", cfg.bind);
            1
        }
    }
}
