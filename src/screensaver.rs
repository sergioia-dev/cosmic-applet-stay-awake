// SPDX-License-Identifier: MPL-2.0

//! Holds a freedesktop `ScreenSaver` inhibitor cookie for as long as it is alive.
//!
//! cosmic-idle pauses its own idle lock and suspend timers while any
//! `org.freedesktop.ScreenSaver` inhibitor cookie is held.

const DESTINATION: &str = "org.freedesktop.ScreenSaver";
const PATH: &str = "/org/freedesktop/ScreenSaver";
const INTERFACE: &str = "org.freedesktop.ScreenSaver";

/// A `ScreenSaver` inhibitor. Dropping it releases the cookie.
#[derive(Debug)]
pub struct ScreenSaverInhibit {
    cookie: u32,
    // cosmic-idle drops inhibitors when the client's D-Bus name disconnects,
    // so the connection must outlive acquire().
    _connection: zbus::Connection,
}

/// Disables cosmic-idle's idle lock and suspend timers until the cookie is released.
pub async fn acquire() -> zbus::Result<ScreenSaverInhibit> {
    let connection = zbus::Connection::session().await?;
    let proxy = zbus::Proxy::new(&connection, DESTINATION, PATH, INTERFACE).await?;

    let cookie: u32 = proxy
        .call(
            "Inhibit",
            &("cosmic-applet-stay-awake", "Stay-awake applet active"),
        )
        .await?;

    Ok(ScreenSaverInhibit {
        cookie,
        _connection: connection,
    })
}

impl Drop for ScreenSaverInhibit {
    fn drop(&mut self) {
        let cookie = self.cookie;
        tokio::spawn(async move {
            if let Err(why) = uninhibit(cookie).await {
                eprintln!("failed to release screensaver inhibitor: {why}");
            }
        });
    }
}

async fn uninhibit(cookie: u32) -> zbus::Result<()> {
    let connection = zbus::Connection::session().await?;
    let proxy = zbus::Proxy::new(&connection, DESTINATION, PATH, INTERFACE).await?;
    let _: () = proxy.call("UnInhibit", &(cookie,)).await?;
    Ok(())
}
