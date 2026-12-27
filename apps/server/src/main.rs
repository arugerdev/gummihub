//! The server as a program, and what whoever looks after it can ask for.

use std::env;
use std::net::SocketAddr;
use std::path::Path;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use gummi_community::{Refusal, Role};
use gumminet::community::{Outcome, Trouble, other};
use gumminet::{community, copies, router, server};

const HELP: &str = "\
gumminet serve                   Starts the server
gumminet role <handle> <role>    Gives a role: member, reviewer or admin
gumminet forget-code <handle>    Turns off the second factor of who has lost it
gumminet erase <handle>          Deletes an account and all that is theirs
gumminet keep                    Deletes what is over and leaves the copy of the day in the
                                 store. `serve` already does it each day
gumminet copies                  Says which copies there are in the store
gumminet backup <folder>         Leaves a copy with the pictures, and deletes from there its
                                 copies of over 30 days
gumminet check <copy>            Says if a copy of a folder is whole
gumminet restore <copy>          Goes back to a copy, from a folder or from the store

Set with environment variables:
DATABASE_URL             Address of PostgreSQL
GUMMINET_FILES           Folder for the files. Without it, a bucket that speaks as S3:
GUMMINET_BUCKET, AWS_ENDPOINT_URL_S3, AWS_REGION, AWS_ACCESS_KEY_ID, AWS_SECRET_ACCESS_KEY
GUMMINET_ROOM_GIB        How much the pictures and mods can take. 4 by default
GUMMINET_MODS_ENDPOINT   Another bucket only for the mods that have been checked, with
                         GUMMINET_MODS_BUCKET, GUMMINET_MODS_REGION, GUMMINET_MODS_KEY_ID and
                         GUMMINET_MODS_SECRET. Or a folder, in GUMMINET_MODS_FILES
GUMMINET_MODS_ROOM_GIB   How much they can take there. Needed if they are apart
GUMMINET_LISTEN          Address and port. 127.0.0.1:8790 by default
GUMMINET_APP_VERSION     Version of GummiHub that the website offers, once its installer is
                         published on GitHub, such as 0.1.0. Without it, there is none yet
GUMMINET_CONTACT         Who answers for the network and how to reach them. The website shows it
GUMMINET_CLIENT_HEADER   Header with the address of who asks, behind a proxy that writes it
CRON_SECRET              What has to be said to ask for `keep` over HTTP
";

fn main() -> ExitCode {
    let arguments: Vec<_> = env::args().skip(1).collect();
    let arguments: Vec<_> = arguments.iter().map(String::as_str).collect();
    match run(&arguments) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => {
            print!("{HELP}");
            ExitCode::from(2)
        }
        Err(Trouble::Refused(Refusal::NotFound)) => {
            eprintln!("there is no such account");
            ExitCode::FAILURE
        }
        Err(trouble) => {
            eprintln!("{trouble}");
            ExitCode::FAILURE
        }
    }
}

fn run(arguments: &[&str]) -> Outcome<bool> {
    match arguments {
        ["serve"] => serve()?,
        ["role", handle, role] => {
            let role: Role = serde_json::from_value((*role).into()).map_err(other)?;
            community()?.set_role(handle, role)?;
        }
        ["forget-code", handle] => community()?.end_second(handle)?,
        ["erase", handle] => community()?.erase(handle)?,
        ["keep"] => println!("{}", community()?.keep()?),
        ["copies"] => {
            for name in copies::list(&community()?)? {
                println!("{name}");
            }
        }
        ["backup", folder] => copies::back_up(&community()?, Path::new(folder))?,
        ["check", copy] => println!("whole: {}", copies::check(Path::new(copy))?),
        ["restore", copy] => copies::restore(&community()?, copy)?,
        _ => return Ok(false),
    }
    Ok(true)
}

fn serve() -> Outcome<()> {
    // Held here because its connections cannot be closed inside the runtime.
    let server = server()?;
    let runtime = tokio::runtime::Runtime::new().map_err(other)?;
    let served = runtime.block_on(listen(Arc::clone(&server)));
    drop(runtime);
    served
}

async fn listen(server: Arc<gumminet::Server>) -> Outcome<()> {
    let address = env::var("GUMMINET_LISTEN").unwrap_or_else(|_| "127.0.0.1:8790".into());
    let listener = tokio::net::TcpListener::bind(&address)
        .await
        .map_err(other)?;
    println!("listening on {}", listener.local_addr().map_err(other)?);
    let keeper = Arc::clone(&server);
    tokio::spawn(async move {
        let mut days = tokio::time::interval(Duration::from_secs(24 * 3600));
        loop {
            days.tick().await;
            let server = Arc::clone(&keeper);
            let done = tokio::task::spawn_blocking(move || server.community.keep()).await;
            match done {
                Ok(Ok(kept)) => println!("{kept}"),
                Ok(Err(trouble)) => eprintln!("{trouble}"),
                Err(error) => eprintln!("{error}"),
            }
        }
    });
    let service = router(server).into_make_service_with_connect_info::<SocketAddr>();
    axum::serve(listener, service)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await
        .map_err(other)
}
